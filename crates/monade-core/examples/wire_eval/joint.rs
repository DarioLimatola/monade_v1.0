//! The teacher now chooses both a native logic and a temporal source.
//! A unique fit means one best supplied configuration within the search.
use super::*;

#[path = "joint_guard.rs"]
pub(crate) mod budget;

const GATES: [Logic; 4] = [Logic::And, Logic::Or, Logic::Xor, Logic::Not];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    Full,
    Exact,
    Ranked,
    Blind,
    WireOnly,
    GateOnly,
}

const ROUTES: [Route; 6] = [
    Route::Full,
    Route::Exact,
    Route::Ranked,
    Route::Blind,
    Route::WireOnly,
    Route::GateOnly,
];

#[derive(Clone, Copy)]
struct Teacher {
    gate: Logic,
    source: usize,
}

impl Teacher {
    fn target(self, p: Pair) -> bool {
        let own = p.now & 1;
        let byte = if self.source < 8 { p.now } else { p.prev };
        let second = (byte >> (self.source % 8)) & 1;
        match self.gate {
            Logic::And => own + second == 2,
            Logic::Or => own + second > 0,
            Logic::Xor => own + second == 1,
            Logic::Not => second == 0,
        }
    }

    fn labels(self, rows: &[Pair], history: History) -> Vec<bool> {
        rows.iter()
            .enumerate()
            .map(|(i, &p)| {
                let corrupt = match history {
                    History::OneWrong => i == 0,
                    History::BothWrong => i < 2,
                    _ => false,
                };
                self.target(p) ^ corrupt
            })
            .collect()
    }
}

fn candidates(route: Route, seed: u64, pairs: &[Pair], y: &[bool]) -> (Proposal, &'static [Logic]) {
    let arm = match route {
        Route::Full | Route::GateOnly | Route::WireOnly => Arm::Full,
        Route::Exact => Arm::Exact,
        Route::Ranked => Arm::Ranked,
        Route::Blind => Arm::Charged,
    };
    let mut proposal = propose(arm, seed, pairs, y);
    // The restricted references keep either current lane 1 or XOR fixed.
    if route == Route::GateOnly {
        proposal.mask = 1 << 1;
    }
    let gates: &[Logic] = if route == Route::WireOnly {
        &[Logic::Xor]
    } else {
        &GATES
    };
    (proposal, gates)
}

fn train(route: Route, seed: u64, world: u64, pairs: &[Pair], y: &[bool]) -> Search {
    let (proposal, gates) = candidates(route, seed, pairs, y);
    search(proposal, route == Route::Exact, world, pairs, y, gates)
}

// Replay only the frozen best configurations. Disagreement means abstention.
fn assess(
    leaders: u64,
    world: u64,
    rows: &[Pair],
    teacher: Teacher,
    episodes: &mut usize,
) -> Score {
    assess_by(leaders, world, rows, |p| teacher.target(p), episodes)
}

fn assess_by(
    leaders: u64,
    world: u64,
    rows: &[Pair],
    target: impl Fn(Pair) -> bool,
    episodes: &mut usize,
) -> Score {
    if leaders == 0 {
        return Score::default();
    }
    let mut counts = vec![0u32; rows.len()];
    for gate in GATES {
        let mask = (leaders >> (16 * gate.code())) as u16;
        if mask == 0 {
            continue;
        }
        let votes = predict_logic(rows, world, mask, gate, episodes);
        for (sum, vote) in counts.iter_mut().zip(votes) {
            *sum += vote.count_ones();
        }
    }
    let mut result = Score::default();
    for (count, &p) in counts.into_iter().zip(rows) {
        if count == 0 || count == leaders.count_ones() {
            result.answered += 1;
            result.hits += usize::from((count != 0) == target(p));
        }
    }
    result
}

fn experiment(route: Route, seed: u64, history: History, fit_only: bool) {
    let keys = split(seed);
    let (keys, rest) = keys.split_at(TRAIN);
    let pairs = training(keys, seed, history);
    let world = 0x4a4f_494e_0000 + (seed * 5 + history as u64) * 4;
    let mut fits = Vec::new();
    for gate in GATES {
        for source in (1..8).chain(9..16) {
            let teacher = Teacher { gate, source };
            let y = teacher.labels(&pairs, history);
            let result = train(route, seed, world, &pairs, &y);
            let constant = y.iter().filter(|&&b| b).count() > y.len() / 2;
            fits.push((teacher, result, constant));
        }
    }
    if fit_only {
        std::hint::black_box(fits);
        return;
    }
    let (valid, held) = rest.split_at(VALID);
    let validation = balanced(valid, seed);
    let neutral = balanced(held, seed);
    let stress = reversed(held);
    for (teacher, fit, constant) in fits {
        let mut episodes = 0;
        let winners = fit.leaders;
        let v = assess(winners, world + 1, &validation, teacher, &mut episodes);
        let b = assess(winners, world + 2, &neutral, teacher, &mut episodes);
        let r = assess(winners, world + 3, &stress, teacher, &mut episodes);
        let base = neutral
            .iter()
            .filter(|&&p| constant == teacher.target(p))
            .count();
        let gate = teacher.gate;
        let source = teacher.source;
        let mask = fit.proposal.mask;
        let errors = fit.errors;
        let certified = u8::from(fit.certified);
        let training = fit.episodes;
        println!("{seed},{history:?},{gate:?},{source},{route:?},{mask},{winners},{errors},{certified},{training},{episodes},{base},{},{},{},{},{},{}",v.hits,v.answered,b.hits,b.answered,r.hits,r.answered);
    }
}

pub(in super::super) fn run(filter: Option<&str>, fit_only: bool) {
    if filter.is_some_and(|s| !ROUTES.iter().any(|r| format!("{r:?}") == s)) {
        eprintln!("available routes: {ROUTES:?}");
        std::process::exit(2);
    }
    if !fit_only {
        println!("seed,history,gate,source,route,wire_mask,leaders,errors,certified,fit_episodes,eval_episodes,constant_hits,valid_hits,valid_answered,balanced_hits,balanced_answered,reversed_hits,reversed_answered");
    }
    for route in ROUTES {
        if filter.is_some_and(|s| format!("{route:?}") != s) {
            continue;
        }
        for seed in 2 * SEEDS..3 * SEEDS {
            for history in HISTORIES {
                experiment(route, seed, history, fit_only);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn id(gate: Logic, source: usize) -> u64 {
        1u64 << (16 * usize::from(gate.code()) + source)
    }

    #[test]
    fn known_witnesses_separate_every_function_except_the_identity_pair() {
        // Toggle one candidate input with each setting of the own bit.
        let rows: Vec<_> = (0..16)
            .flat_map(|j| {
                [0, 1].map(move |own| {
                    let bits = if j == 0 { own } else { (1 << j) | own };
                    Pair {
                        now: bits as u8,
                        prev: (bits >> 8) as u8,
                    }
                })
            })
            .collect();
        let mut classes = BTreeMap::new();
        for gate in GATES {
            let votes = predict_logic(&rows, 0, u16::MAX, gate, &mut 0);
            for source in 0..16 {
                let teacher = Teacher { gate, source };
                let mut signature = 0u32;
                for (i, (&p, &v)) in rows.iter().zip(&votes).enumerate() {
                    let predicted = v & (1 << source) != 0;
                    assert_eq!(predicted, teacher.target(p));
                    signature |= u32::from(predicted) << i;
                }
                *classes.entry(signature).or_insert(0u64) |= id(gate, source);
            }
        }
        assert_eq!(classes.len(), 63);
        assert!(classes
            .values()
            .any(|&v| v == id(Logic::And, 0) | id(Logic::Or, 0)));
    }

    #[test]
    fn temporal_ties_have_gate_dependent_coverage() {
        let xs = split(32);
        let pairs = training(&xs[..TRAIN], 32, History::Aliased);
        let neutral = balanced(&xs[TRAIN + VALID..], 32);
        let stress = reversed(&xs[TRAIN + VALID..]);
        for gate in GATES {
            let teacher = Teacher { gate, source: 15 };
            let y = teacher.labels(&pairs, History::Aliased);
            let result = train(Route::Exact, 32, 1, &pairs, &y);
            assert!(result.certified);
            assert_eq!(result.leaders, id(gate, 7) | id(gate, 15));
            let (n, s) = if matches!(gate, Logic::And | Logic::Or) {
                (192, 64)
            } else {
                (128, 0)
            };
            let mut episodes = 0;
            assert_eq!(
                assess(result.leaders, 2, &neutral, teacher, &mut episodes),
                Score {
                    hits: n,
                    answered: n
                }
            );
            assert_eq!(
                assess(result.leaders, 3, &stress, teacher, &mut episodes),
                Score {
                    hits: s,
                    answered: s
                }
            );
            assert_eq!(episodes, 2 * (neutral.len() + stress.len()));
        }
    }

    #[test]
    fn exact_preserves_all_joint_winners_including_noisy_training() {
        for mode in HISTORIES {
            let pairs = training(&split(34)[..TRAIN], 34, mode);
            for gate in GATES {
                let teacher = Teacher { gate, source: 10 };
                let y = teacher.labels(&pairs, mode);
                let full = train(Route::Full, 34, 7, &pairs, &y);
                let exact = train(Route::Exact, 34, 8, &pairs, &y);
                assert!(exact.certified);
                assert_eq!((full.leaders, full.errors), (exact.leaders, exact.errors));
                assert_eq!(full.episodes, 64 * TRAIN);
                assert_eq!(
                    exact.episodes,
                    4 * TRAIN * exact.proposal.mask.count_ones() as usize
                );
                match mode {
                    History::Varied | History::Contrast => assert_eq!(full.leaders, id(gate, 10)),
                    History::Aliased => assert_eq!(full.leaders, id(gate, 10) | id(gate, 2)),
                    History::BothWrong => assert_eq!(full.leaders, id(gate, 2)),
                    History::OneWrong => assert_eq!(
                        full.leaders.count_ones(),
                        if matches!(gate, Logic::And | Logic::Or) {
                            1
                        } else {
                            2
                        }
                    ),
                }
            }
        }
    }

    #[test]
    fn restricted_controls_do_not_use_the_teacher_to_set_the_gate_or_wire() {
        let pairs = training(&split(35)[..TRAIN], 35, History::Varied);
        let y = Teacher {
            gate: Logic::And,
            source: 12,
        }
        .labels(&pairs, History::Varied);
        let wire = train(Route::WireOnly, 35, 0, &pairs, &y);
        let gate = train(Route::GateOnly, 35, 0, &pairs, &y);
        assert_eq!(wire.episodes, 16 * TRAIN);
        assert_eq!(gate.episodes, 4 * TRAIN);
        assert_ne!(wire.xor_wires(), 0);
        assert_eq!(gate.proposal.mask, 2);
        assert!(wire.errors > 0 && gate.errors > 0);
        for route in [Route::Ranked, Route::Blind] {
            let matched = train(route, 35, 0, &pairs, &y);
            assert_eq!(matched.episodes, 16 * TRAIN);
            assert_eq!(matched.proposal.pilot_rows, PILOT);
        }
    }
}
