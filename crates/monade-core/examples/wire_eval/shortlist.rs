//! Candidate proposals for a single supplied two-input XOR unit.
//! Screens use only raw training inputs and binary labels. Network execution
//! starts after proposal. The exhaustive reference is a separate fit.
use super::*;

#[path = "joint.rs"]
pub(super) mod joint;

const LIMIT: usize = 4;
const PILOT: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arm {
    Full,
    Blind,
    Charged,
    Shuffled,
    Ranked,
    Paired,
    BlindPairs,
    Exact,
}

const ARMS: [Arm; 7] = [
    Arm::Full,
    Arm::Blind,
    Arm::Charged,
    Arm::Shuffled,
    Arm::Ranked,
    Arm::Paired,
    Arm::BlindPairs,
];

fn sample(seed: u64) -> [usize; PILOT] {
    let key = mix64(seed ^ 0x5049_4c4f_5400);
    let mut indices: [usize; TRAIN] = std::array::from_fn(|i| i);
    indices.sort_unstable_by_key(|&i| mix64(key ^ i as u64));
    std::array::from_fn(|i| indices[i])
}

// The best free Boolean table makes at least the minority count of errors
// in each bin. This bounds fixed-gate errors only on genuine pilot labels.
fn losses(rows: &[(Pair, bool); PILOT]) -> [usize; 16] {
    let mut counts = [[[0usize; 2]; 4]; 16];
    for &(p, y) in rows {
        let signals = u16::from_le_bytes([p.now, p.prev]);
        let own = usize::from(p.now & 1);
        for (wire, bins) in counts.iter_mut().enumerate() {
            let other = usize::from((signals >> wire) & 1);
            bins[2 * own + other][usize::from(y)] += 1;
        }
    }
    counts.map(|bins| bins.into_iter().map(|[a, b]| a.min(b)).sum())
}

#[derive(Debug, PartialEq, Eq)]
struct Proposal {
    mask: u16,
    bounds: Option<[usize; 16]>,
    pilot_rows: usize,
    diagnostics: usize,
}

fn propose(arm: Arm, seed: u64, pairs: &[Pair], labels: &[bool]) -> Proposal {
    assert_eq!((pairs.len(), labels.len()), (TRAIN, TRAIN));
    if arm == Arm::Full {
        return Proposal {
            mask: u16::MAX,
            bounds: None,
            pilot_rows: 0,
            diagnostics: 0,
        };
    }
    let key = mix64(seed ^ 0x5749_5245_4f52_4400);
    let mut blind: [usize; 16] = std::array::from_fn(|i| i);
    blind.sort_unstable_by_key(|&i| mix64(key ^ i as u64));
    let mut order = blind;
    let mut bounds = None;
    let mut pilot_rows = 0;
    let mut diagnostics = 0;
    if arm != Arm::Blind {
        let indices = sample(seed);
        pilot_rows = PILOT;
        diagnostics = indices.iter().filter(|&&i| i < 2).count();
        let mut outcomes = indices.map(|i| labels[i]);
        if arm == Arm::Shuffled {
            let key = mix64(seed ^ 0x5348_5546_464c_4500);
            let mut permutation: [usize; PILOT] = std::array::from_fn(|i| i);
            permutation.sort_unstable_by_key(|&i| mix64(key ^ i as u64));
            outcomes = permutation.map(|i| outcomes[i]);
        }
        let rows = std::array::from_fn(|i| (pairs[indices[i]], outcomes[i]));
        let lower = losses(&rows);
        order.sort_by_key(|&i| lower[i]);
        if matches!(arm, Arm::Charged | Arm::BlindPairs) {
            // Pay for exactly the same aligned ranking but ignore it.
            std::hint::black_box(order);
            order = blind;
        }
        if matches!(arm, Arm::Ranked | Arm::Paired | Arm::Exact) {
            bounds = Some(lower);
        }
    }
    let mut mask = 0u16;
    for wire in order {
        mask |= 1 << wire;
        if matches!(arm, Arm::Paired | Arm::BlindPairs) {
            mask |= 1 << (wire ^ 8);
        }
        if mask.count_ones() as usize == LIMIT {
            break;
        }
    }
    Proposal {
        mask,
        bounds,
        pilot_rows,
        diagnostics,
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Search {
    proposal: Proposal,
    // One bit per (logic code, wire), including all equal-loss choices.
    leaders: u64,
    errors: usize,
    certified: bool,
    episodes: usize,
}

impl Search {
    fn xor_wires(&self) -> u16 {
        (self.leaders >> (16 * Logic::Xor.code())) as u16
    }

    // The reported mask includes any extra wires needed to certify the fit.
    fn extend(&mut self, mask: u16, world: u64, pairs: &[Pair], labels: &[bool], gates: &[Logic]) {
        assert_eq!(self.proposal.mask & mask, 0);
        self.proposal.mask |= mask;
        for &gate in gates {
            let votes = predict_logic(pairs, world, mask, gate, &mut self.episodes);
            for wire in 0..16 {
                let bit = 1 << wire;
                if mask & bit == 0 {
                    continue;
                }
                let missed = votes
                    .iter()
                    .zip(labels)
                    .filter(|&(&v, &y)| (v & bit != 0) != y)
                    .count();
                if missed < self.errors {
                    self.leaders = 0;
                    self.errors = missed;
                }
                if missed == self.errors {
                    self.leaders |= u64::from(bit) << (16 * gate.code());
                }
            }
        }
    }

    // Expand one lower-bound level at a time. A better incumbent can
    // eliminate later levels. Equality must be explored to preserve ties.
    fn next_level(&self) -> Option<u16> {
        let lower = self.proposal.bounds.as_ref()?;
        let mut threshold = self.errors;
        let mut next = 0;
        for (i, &bound) in lower.iter().enumerate() {
            if self.proposal.mask & (1 << i) != 0 || bound > threshold {
                continue;
            }
            if bound < threshold {
                threshold = bound;
                next = 0;
            }
            next |= 1 << i;
        }
        Some(next)
    }
}

fn select(arm: Arm, seed: u64, world: u64, pairs: &[Pair], labels: &[bool]) -> Search {
    search(
        propose(arm, seed, pairs, labels),
        arm == Arm::Exact,
        world,
        pairs,
        labels,
        &[Logic::Xor],
    )
}

fn search(
    mut proposal: Proposal,
    expand: bool,
    world: u64,
    pairs: &[Pair],
    labels: &[bool],
    gates: &[Logic],
) -> Search {
    let initial = std::mem::take(&mut proposal.mask);
    let mut result = Search {
        proposal,
        leaders: 0,
        errors: usize::MAX,
        certified: false,
        episodes: 0,
    };
    result.extend(initial, world, pairs, labels, gates);
    while let Some(next) = result.next_level() {
        if next == 0 {
            result.certified = true;
            break;
        }
        if !expand {
            break;
        }
        result.extend(next, world, pairs, labels, gates);
    }
    result
}

// Fit a pair of opposed tasks on the same examples. The learners see no
// task or source identifier. A slot stores a complete, possibly tied, mask.
fn experiment(arm: Arm, seed: u64, mode: History, fit_only: bool) {
    let xs = split(seed);
    let (train, rest) = xs.split_at(TRAIN);
    let rows = training(train, seed, mode);
    let dataset = seed * HISTORIES.len() as u64 + mode as u64;
    let fits: Vec<_> = (1..8)
        .map(|lane| {
            [lane, lane + 8].map(|source| {
                select(
                    arm,
                    seed,
                    0x5352_4348_0000 + dataset,
                    &rows,
                    &labels(&rows, source, mode),
                )
            })
        })
        .collect();
    if fit_only {
        std::hint::black_box(fits);
        return;
    }
    let (valid, held) = rest.split_at(VALID);
    let validation = balanced(valid, seed);
    let neutral = balanced(held, seed);
    let stress = reversed(held);
    for (index, tasks) in fits.iter().enumerate() {
        let slots = tasks.each_ref().map(Search::xor_wires);
        for (slot, fit) in tasks.iter().enumerate() {
            let source = index + 1 + 8 * slot;
            let world = 0x534c_4f54_0000 + dataset * 8;
            let mut episodes = 0;
            let choice = slots[slot];
            let valid_votes = predict_mask(&validation, world, choice, &mut episodes);
            let test_votes = predict_mask(&neutral, world + 1, choice, &mut episodes);
            let reversed_votes = predict_mask(&stress, world + 2, choice, &mut episodes);
            let val = evaluate(choice, &valid_votes, &validation, source);
            let held = evaluate(choice, &test_votes, &neutral, source);
            let stress_score = evaluate(choice, &reversed_votes, &stress, source);
            // Counterfactual A -> B -> A in both task orders. One slot
            // overwritten by B versus explicit retrieval from two u16 slots.
            let mut revisit = 0;
            let overwritten = slots[1 - slot];
            let other = predict_mask(&neutral, world + 3, overwritten, &mut revisit);
            let after = evaluate(overwritten, &other, &neutral, source);
            let restored = predict_mask(&neutral, world + 4, slots[slot], &mut revisit);
            assert_eq!(restored, test_votes);

            let mask = fit.proposal.mask;
            let errors = fit.errors;
            let pilot = fit.proposal.pilot_rows;
            let sampled = fit.proposal.diagnostics;
            let certified = u8::from(fit.certified);
            let fit_episodes = fit.episodes;
            println!("{seed},{mode:?},{source},{arm:?},{mask},{choice},{errors},{pilot},{sampled},{certified},{fit_episodes},{episodes},{revisit},{},{},{},{},{},{},{},{}",
                val.hits,val.answered,held.hits,held.answered,stress_score.hits,stress_score.answered,after.hits,after.answered);
        }
    }
}

pub(super) fn run(filter: Option<&str>, fit_only: bool) {
    if filter.is_some_and(|name| name != "Exact" && !ARMS.iter().any(|a| format!("{a:?}") == name))
    {
        eprintln!("available arms: {ARMS:?} and Exact");
        std::process::exit(2);
    }
    if !fit_only {
        println!("seed,history,source,arm,proposal,leaders,errors,pilot_rows,first_two_rows,certified,fit_episodes,eval_episodes,revisit_episodes,valid_hits,valid_answered,balanced_hits,balanced_answered,reversed_hits,reversed_answered,overwrite_hits,overwrite_answered");
    }
    // Keep the fixed-width comparison and the variable-cost run separate.
    let arms: &[Arm] = if filter == Some("Exact") {
        &[Arm::Exact]
    } else {
        &ARMS
    };
    for &arm in arms {
        if filter.is_some_and(|name| name != format!("{arm:?}")) {
            continue;
        }
        for seed in 0..2 * SEEDS {
            for mode in HISTORIES {
                experiment(arm, seed, mode, fit_only);
            }
        }
    }
}

#[cfg(test)]
#[path = "shortlist_tests.rs"]
mod tests;
