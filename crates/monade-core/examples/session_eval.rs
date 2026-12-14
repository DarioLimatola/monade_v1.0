//! Controlled byte-learning pilot for the four-mode session. Run with
//! `cargo run -p monade-core --release --example session_eval`.
//! Seven offsets, five permutations each. Addition and XOR agree when the offset
//! bit is clear. All final queries have it set. Report hits, coverage, admission
//! and rollbacks separately. Public synthetic controls cannot certify general learning.

use monade_core::modes::{Event, Observation, Phase, QuestionPolicy, Session};

const SEEDS: u8 = 35;
const QUERIES: usize = 64;
const FUEL: usize = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arm {
    Balanced,
    Shuffled,
    Identity,
    Confounded,
    JudgeChallenge,
    DelayedChallenge,
    QueryAdd(QuestionPolicy),
    QueryXor(QuestionPolicy),
}

impl Arm {
    fn policy(self) -> Option<QuestionPolicy> {
        match self {
            Self::QueryAdd(policy) | Self::QueryXor(policy) => Some(policy),
            _ => None,
        }
    }
}

#[derive(Default, Debug)]
struct Counts {
    proposed: usize,
    admitted: usize,
    rolled_back: usize,
    answered: usize,
    hits: usize,
    identity_hits: usize,
    fuel: usize,
}

// Independent of Library, which evaluates wrapping operations on bytes.
fn oracle(input: u8, offset: u8, arm: Arm) -> u8 {
    if arm == Arm::Identity {
        return input;
    }
    if matches!(arm, Arm::QueryXor(_)) {
        // Toggle a single bit by arithmetic on a wider type.
        let x = u16::from(input);
        let step = u16::from(offset);
        return (if (x / step).is_multiple_of(2) {
            x + step
        } else {
            x - step
        }) as u8;
    }
    ((u16::from(input) + u16::from(offset)) % 256) as u8
}

// Domain-separated ordering within each stratum. Reserve the entire final
// query block before assigning any fit, validation, judge or feedback cases.
fn partition(seed: u8, offset: u8, arm: Arm) -> (Vec<u8>, Vec<u8>) {
    let (mut clear, mut set): (Vec<_>, Vec<_>) = (0..=255).partition(|x| x & offset == 0);
    for (domain, inputs) in [(0, &mut clear), (1, &mut set)] {
        inputs.sort_by_cached_key(|&x| *blake3::hash(&[domain, seed, x]).as_bytes());
    }
    let sealed = set.split_off(128 - QUERIES);
    let support = match arm {
        Arm::Balanced | Arm::Shuffled | Arm::Identity => clear
            .into_iter()
            .zip(set)
            .flat_map(|(a, b)| [a, b])
            .take(48)
            .collect(),
        Arm::QueryAdd(_) | Arm::QueryXor(_) => {
            // The first 48 observations hide the difference. Eight inputs from
            // each stratum form a separate unlabeled acquisition pool.
            let mut pool = clear[48..56].to_vec();
            pool.extend(&set[..8]);
            pool.sort_by_cached_key(|&x| *blake3::hash(&[3, seed, x]).as_bytes());
            clear.truncate(48);
            clear.extend(pool);
            clear
        }
        Arm::JudgeChallenge => {
            clear.truncate(32);
            clear.extend(&set[..16]);
            clear
        }
        Arm::Confounded | Arm::DelayedChallenge => {
            clear.truncate(48);
            if arm == Arm::DelayedChallenge {
                clear.push(set[0]);
            }
            clear
        }
    };
    (support, sealed)
}

fn evaluate(seed: u8, arm: Arm, totals: &mut Counts) -> Result<(), &'static str> {
    let offset = 1 << (seed % 7);
    let (inputs, queries) = partition(seed, offset, arm);
    let sample = |source, input| Observation {
        source,
        input,
        target: oracle(input, offset, arm),
    };
    let split = |i: usize| {
        inputs[i * 16..i * 16 + 16]
            .iter()
            .map(|&x| sample(i as u64 + 1, x))
            .collect::<Vec<_>>()
    };
    let fuel = if arm.policy().is_some() { 30_000 } else { FUEL };
    let mut session = Session::new(fuel);
    let mut fit = split(0);
    if arm == Arm::Shuffled {
        // Preserve the label histogram, break every fitting pair.
        let mut labels: Vec<_> = fit.iter().map(|e| e.target).collect();
        labels.sort_by_cached_key(|&y| *blake3::hash(&[2, seed, y]).as_bytes());
        for e in &mut fit {
            let i = labels.iter().position(|&y| y == e.target).unwrap();
            e.target = labels[(i + 1) % labels.len()];
        }
    }
    session.study(&fit)?;
    if let Some(policy) = arm.policy() {
        let x = session.question(&inputs[48..], policy)?;
        session.teach(sample(4, x))?;
    }
    session.explore(&split(1))?;
    if session.phase() == Phase::Somnium {
        totals.proposed += 1;
        totals.admitted += usize::from(session.consolidate(&split(2))?);
    }
    if arm == Arm::DelayedChallenge {
        let (r, _) = session.respond(inputs[48])?;
        session.feedback(r, sample(4, inputs[48]))?;
    }
    totals.rolled_back += session
        .events()
        .iter()
        .filter(|e| matches!(e, Event::RolledBack(_)))
        .count();

    // Commit every response before computing final labels. No feedback on these inputs.
    let mut answers = Vec::with_capacity(QUERIES);
    for &x in &queries {
        answers.push(session.respond(x)?.1);
    }
    totals.fuel += session.signals().reserved_fuel;
    drop(session);
    for (x, answer) in queries.into_iter().zip(answers) {
        let target = oracle(x, offset, arm);
        totals.answered += usize::from(answer.is_some());
        totals.hits += usize::from(answer == Some(target));
        totals.identity_hits += usize::from(x == target);
    }
    Ok(())
}

fn main() -> Result<(), &'static str> {
    println!(
        "arm,seeds,proposed,admitted,rolled_back,queries,answered,hits,identity_hits,reserved_fuel"
    );
    for arm in [
        Arm::Balanced,
        Arm::Shuffled,
        Arm::Identity,
        Arm::Confounded,
        Arm::JudgeChallenge,
        Arm::DelayedChallenge,
        Arm::QueryAdd(QuestionPolicy::First),
        Arm::QueryAdd(QuestionPolicy::Disagreement),
        Arm::QueryXor(QuestionPolicy::First),
        Arm::QueryXor(QuestionPolicy::Disagreement),
    ] {
        let mut c = Counts::default();
        // New permutations for the acquisition comparison. The four query
        // arms share data partitions, oracle call counts and fuel limits.
        let start = if arm.policy().is_some() { 105 } else { 0 };
        for seed in start..start + SEEDS {
            evaluate(seed, arm, &mut c)?;
        }
        println!(
            "{arm:?},{SEEDS},{},{},{},{},{},{},{},{}",
            c.proposed,
            c.admitted,
            c.rolled_back,
            usize::from(SEEDS) * QUERIES,
            c.answered,
            c.hits,
            c.identity_hits,
            c.fuel,
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matched_disjoint_queries_across_conditions() {
        for seed in 0..SEEDS {
            let offset = 1 << (seed % 7);
            let (_, held) = partition(seed, offset, Arm::Balanced);
            for arm in [
                Arm::Balanced,
                Arm::Confounded,
                Arm::JudgeChallenge,
                Arm::DelayedChallenge,
            ] {
                let (support, queries) = partition(seed, offset, arm);
                assert_eq!(queries, held);
                assert_eq!(queries.len(), QUERIES);
                assert!(queries
                    .iter()
                    .all(|x| x & offset != 0 && !support.contains(x)));
            }
        }
    }

    #[test]
    fn acquisition_never_uses_held_inputs_and_policies_share_the_same_budget() {
        for seed in 140..161 {
            let offset = 1 << (seed % 7);
            let mut fuel = None;
            let mut assignment = None;
            for family in [Arm::QueryAdd, Arm::QueryXor] {
                for policy in [QuestionPolicy::First, QuestionPolicy::Disagreement] {
                    let arm = family(policy);
                    let split = partition(seed, offset, arm);
                    assert!(split.1.iter().all(|x| !split.0.contains(x)));
                    assert_eq!(&split, assignment.get_or_insert_with(|| split.clone()));
                    let mut c = Counts::default();
                    evaluate(seed, arm, &mut c).unwrap();
                    assert_eq!(c.fuel, *fuel.get_or_insert(c.fuel));
                    assert_eq!(c.answered, QUERIES);
                    if policy == QuestionPolicy::Disagreement {
                        assert_eq!(c.hits, QUERIES);
                    }
                }
            }
        }
    }

    #[test]
    fn tie_and_counterevidence_suppress_unsupported_answers() {
        for seed in 70..77 {
            let mut positive = Counts::default();
            evaluate(seed, Arm::Balanced, &mut positive).unwrap();
            assert_eq!(positive.hits, QUERIES);
            for arm in [
                Arm::Identity,
                Arm::JudgeChallenge,
                Arm::DelayedChallenge,
                Arm::Shuffled,
            ] {
                let mut c = Counts::default();
                evaluate(seed, arm, &mut c).unwrap();
                assert_eq!(c.answered, 0);
                assert_eq!(
                    c.identity_hits,
                    if arm == Arm::Identity { QUERIES } else { 0 }
                );
                assert_eq!(c.rolled_back, usize::from(arm == Arm::DelayedChallenge));
                assert!(c.fuel <= FUEL);
            }
        }
    }
}
