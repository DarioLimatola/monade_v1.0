//! Single-connection selection in two fixed Tensor8 units. Each example is
//! a fresh two-tick episode. Run cargo run --locked --release -p monade-core
//! --example wire_eval. The contrast is provided by the experimenter.
//! Append `-- --guard` for the two-label corruption census.
//! Append `-- --shortlist [ARM]` to compare four proposals with full search.
//! Use `-- --shortlist Exact` to preserve all optima with variable work.
//! Use `-- --shortlist-fit ARM` to measure training without evaluation.
//! Use `-- --joint [ARM]` or `-- --joint-fit ARM` for the unknown gate task.
//! Use `-- --joint-guard [ARM]` to retain every fit within two errors.
//! Use `-- --joint-guard-audit` for all zero, one and two-label corruptions.
#[path = "wire_eval/guard.rs"]
mod guard;
#[path = "wire_eval/shortlist.rs"]
mod shortlist;

use monade_core::{
    atom::{input_gates, Atom, Logic},
    mix::mix64,
    ticks::{Context, Lanes, Network, Source, Unit, UnitId},
};

const SENSOR: UnitId = UnitId(1);
const OUT: UnitId = UnitId(2);
const TRAIN: usize = 96;
const VALID: usize = 32;
const SEEDS: u64 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum History {
    Varied,
    Aliased,
    Contrast,
    OneWrong,
    BothWrong,
}

const HISTORIES: [History; 5] = [
    History::Varied,
    History::Aliased,
    History::Contrast,
    History::OneWrong,
    History::BothWrong,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pair {
    now: u8,
    prev: u8,
}

// The teacher sees raw bytes and counts bits. Never use a candidate's
// output as a target. Lane zero is already supplied as the first operand.
fn target(p: Pair, source: usize) -> bool {
    let second = if source < 8 { p.now } else { p.prev };
    ((p.now & 1) + ((second >> (source % 8)) & 1)) == 1
}

fn split(seed: u64) -> [u8; 256] {
    let mut keys: [u8; 128] = std::array::from_fn(|i| i as u8);
    let key = mix64(0x5749_5245_5300 ^ seed);
    keys.sort_by_key(|&x| mix64(key ^ u64::from(x)));
    std::array::from_fn(|i| {
        if i % 2 == 0 {
            keys[i / 2]
        } else {
            !keys[i / 2]
        }
    })
}

// History bytes never leave the corresponding partition.
fn varied(xs: &[u8], seed: u64) -> Vec<Pair> {
    let key = mix64(0x4849_5354_0000 ^ seed);
    let mut history = xs.to_vec();
    history.sort_by_key(|&x| mix64(key ^ u64::from(x)));
    xs.iter()
        .zip(history)
        .map(|(&now, prev)| Pair { now, prev })
        .collect()
}

fn training(xs: &[u8], seed: u64, mode: History) -> Vec<Pair> {
    if mode == History::Varied {
        return varied(xs, seed);
    }
    contrasts(xs, usize::from(mode != History::Aliased))
}

// Swapping whole complementary pairs preserves both byte marginals.
fn contrasts(xs: &[u8], count: usize) -> Vec<Pair> {
    assert!(count <= xs.len() / 2);
    xs.iter()
        .enumerate()
        .map(|(i, &now)| Pair {
            now,
            prev: if i < 2 * count { !now } else { now },
        })
        .collect()
}

fn balanced(xs: &[u8], seed: u64) -> Vec<Pair> {
    varied(xs, seed)
        .into_iter()
        .flat_map(|p| [p, Pair { prev: !p.prev, ..p }])
        .collect()
}

fn reversed(xs: &[u8]) -> Vec<Pair> {
    xs.iter().map(|&now| Pair { now, prev: !now }).collect()
}

fn network(wire: usize, logic: Logic, c: Context) -> Network {
    let sensor = Unit {
        id: SENSOR,
        gates: input_gates(),
        inputs: std::array::from_fn(|i| Source::Input(i as u8)),
    };
    let mut out = Unit {
        id: OUT,
        gates: input_gates(),
        inputs: [Source::Empty; 8],
    };
    out.gates.0[0] = Atom::new(logic, 1).unwrap();
    out.inputs[0] = Source::Current(SENSOR, 0);
    out.inputs[1] = match wire {
        0..=7 => Source::Current(SENSOR, wire as u8),
        8..=15 => Source::Previous(SENSOR, (wire - 8) as u8),
        _ => unreachable!(),
    };
    Network::new(&[sensor, out], 2, c).unwrap()
}

// Share the executable truth table across the fourteen teacher tasks.
// A bit of each u16 is the observed prediction of one rewired network.
fn predict(pairs: &[Pair], world: u64) -> Vec<u16> {
    predict_mask(pairs, world, u16::MAX, &mut 0)
}

// Excluded bits are placeholders. Callers must mask them out of scoring.
fn predict_mask(pairs: &[Pair], world: u64, selected: u16, episodes: &mut usize) -> Vec<u16> {
    predict_logic(pairs, world, selected, Logic::Xor, episodes)
}

fn predict_logic(
    pairs: &[Pair],
    world: u64,
    selected: u16,
    logic: Logic,
    episodes: &mut usize,
) -> Vec<u16> {
    let mut out = vec![0; pairs.len()];
    for wire in 0..16 {
        if selected & (1 << wire) == 0 {
            continue;
        }
        let mut net = network(wire, logic, Context { world, episode: 0 });
        for (i, p) in pairs.iter().enumerate() {
            let c = Context {
                world,
                episode: i as u64,
            };
            net.reset(c);
            *episodes += 1;
            for x in [p.prev, p.now] {
                net.advance(c, Lanes::new(x, 255), 2).unwrap();
            }
            let (bits, known) = net.output(OUT).unwrap().parts();
            assert_eq!(known & 1, 1);
            out[i] |= u16::from(bits & 1) << wire;
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fit {
    top: u16,
    current: u16,
    gap: usize,
    hits: usize,
}

fn first(set: u16) -> u16 {
    set & set.wrapping_neg()
}

fn fit(predictions: &[u16], labels: &[bool]) -> Fit {
    assert_eq!(predictions.len(), labels.len());
    let mut scores = [0usize; 16];
    for (&votes, &label) in predictions.iter().zip(labels) {
        for (wire, score) in scores.iter_mut().enumerate() {
            *score += usize::from((votes & (1 << wire) != 0) == label);
        }
    }
    let leaders = |subset: &[usize]| {
        let max = subset.iter().max().unwrap();
        subset.iter().enumerate().fold(
            0u16,
            |mask, (i, n)| if n == max { mask | (1 << i) } else { mask },
        )
    };
    let top = leaders(&scores);
    let current = first(leaders(&scores[..8]));
    scores.sort_unstable();
    Fit {
        top,
        current,
        gap: scores[15] - scores[14],
        hits: scores[15],
    }
}

impl Fit {
    // All choices are locked before computing predictions on either split.
    fn policies(self, seed: u64) -> [(&'static str, u16); 6] {
        let blind = 1 << (mix64(0x424c_494e_4400 ^ seed) % 16);
        [
            ("Greedy", first(self.top)),
            (
                "Unique",
                if self.top.is_power_of_two() {
                    self.top
                } else {
                    0
                },
            ),
            ("Consensus", self.top),
            ("CurrentOnly", self.current),
            ("Blind", blind),
            ("Frozen", 1 << 1),
        ]
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Score {
    hits: usize,
    answered: usize,
}

fn evaluate(choice: u16, predictions: &[u16], pairs: &[Pair], source: usize) -> Score {
    let mut score = Score::default();
    assert_eq!(pairs.len(), predictions.len());
    for (&votes, &p) in predictions.iter().zip(pairs) {
        let positive = votes & choice;
        if choice != 0 && (positive == 0 || positive == choice) {
            score.answered += 1;
            score.hits += usize::from((positive != 0) == target(p, source));
        }
    }
    score
}

fn labels(pairs: &[Pair], source: usize, mode: History) -> Vec<bool> {
    let corrupt = match mode {
        History::OneWrong => 1,
        History::BothWrong => 2,
        _ => 0,
    };
    pairs
        .iter()
        .enumerate()
        .map(|(i, &p)| target(p, source) ^ (i < corrupt))
        .collect()
}

fn main() {
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => (),
        [flag] if flag == "--guard" => return guard::run(),
        [flag] if flag == "--joint-guard-audit" => return shortlist::joint::budget::audit(),
        [flag] if flag == "--joint-guard" => return shortlist::joint::budget::run(None),
        [flag, arm] if flag == "--joint-guard" => return shortlist::joint::budget::run(Some(arm)),
        [flag] if flag == "--joint" => return shortlist::joint::run(None, false),
        [flag, arm] if flag == "--joint" || flag == "--joint-fit" => {
            return shortlist::joint::run(Some(arm), flag == "--joint-fit")
        }
        [flag] if flag == "--shortlist" => return shortlist::run(None, false),
        [flag, arm] if flag == "--shortlist" || flag == "--shortlist-fit" => {
            return shortlist::run(Some(arm), flag == "--shortlist-fit")
        }
        _ => {
            eprintln!("usage: wire_eval [--guard | --shortlist [ARM] | --shortlist-fit ARM | --joint [ARM] | --joint-fit ARM | --joint-guard [ARM] | --joint-guard-audit]");
            std::process::exit(2);
        }
    }
    println!("seed,history,source,policy,train_best,train_gap,tied,choice_mask,exact_wire,valid_hits,valid_answered,balanced_hits,balanced_answered,reversed_hits,reversed_answered");
    for seed in 0..SEEDS {
        let xs = split(seed);
        let (train, rest) = xs.split_at(TRAIN);
        let (validation, held) = rest.split_at(VALID);
        let world = 0x5749_5245_0000 + seed * 8;
        let mut locked = Vec::new();
        for mode in HISTORIES {
            let pairs = training(train, seed, mode);
            let votes = predict(&pairs, world + mode as u64);
            for source in (1..8).chain(9..16) {
                let fit = fit(&votes, &labels(&pairs, source, mode));
                locked.push((mode, source, fit, fit.policies(seed)));
            }
        }
        let validation = balanced(validation, seed);
        let neutral = balanced(held, seed);
        let stress = reversed(held);
        let valid = predict(&validation, world + 5);
        let test = predict(&neutral, world + 6);
        let reverse = predict(&stress, world + 7);
        for (mode, source, fit, policies) in locked {
            for (name, choice) in policies {
                let v = evaluate(choice, &valid, &validation, source);
                let b = evaluate(choice, &test, &neutral, source);
                let r = evaluate(choice, &reverse, &stress, source);
                println!(
                    "{seed},{mode:?},{source},{name},{},{},{},{choice},{},{},{},{},{},{},{}",
                    fit.hits,
                    fit.gap,
                    fit.top.count_ones(),
                    u8::from(choice == 1 << source),
                    v.hits,
                    v.answered,
                    b.hits,
                    b.answered,
                    r.hits,
                    r.answered
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn disjoint_byte_support_and_matched_training_marginals() {
        for seed in 0..SEEDS {
            let xs = split(seed);
            assert_eq!(xs.into_iter().collect::<BTreeSet<_>>().len(), 256);
            let (train, rest) = xs.split_at(TRAIN);
            let (validation, held) = rest.split_at(VALID);
            for mode in HISTORIES {
                let pairs = training(train, seed, mode);
                assert_eq!(pairs.len(), TRAIN);
                assert!(pairs.iter().map(|p| p.now).eq(train.iter().copied()));
                assert_eq!(
                    pairs.iter().map(|p| p.prev).collect::<BTreeSet<_>>(),
                    train.iter().copied().collect()
                );
            }
            for part in [validation, held] {
                let views = balanced(part, seed);
                for pair in views.chunks_exact(2) {
                    assert_eq!(pair[0].now, pair[1].now);
                    assert_eq!(pair[0].prev, !pair[1].prev);
                    assert!(pair
                        .iter()
                        .all(|p| part.contains(&p.prev) && part.contains(&p.now)));
                }
                assert!(reversed(part).iter().all(|p| part.contains(&p.prev)));
            }
        }
    }

    #[test]
    fn all_wires_match_oracle_and_never_reuse_the_prior_episode() {
        let c = Context {
            world: 0,
            episode: 0,
        };
        for wire in 0..16 {
            let mut net = network(wire, Logic::Xor, c);
            for episode in 0..2 {
                let c = Context { episode, ..c };
                net.reset(c);
                net.advance(c, Lanes::new(0, 255), 2).unwrap();
                assert_eq!(net.output(OUT).unwrap().parts().1 & 1, u8::from(wire < 8));
                net.advance(c, Lanes::new(255, 255), 2).unwrap();
            }
        }
        let pairs: Vec<_> = (0..=u8::MAX)
            .map(|now| Pair {
                now,
                prev: now.rotate_left(2) ^ 0x69,
            })
            .collect();
        for (pair, votes) in pairs.iter().zip(predict(&pairs, 1)) {
            for wire in 0..16 {
                assert_eq!(votes & (1 << wire) != 0, target(*pair, wire));
            }
        }
    }

    #[test]
    fn forced_choice_and_consensus_diverge_under_ambiguity() {
        let xs = split(0);
        let pairs = training(&xs[..TRAIN], 0, History::Aliased);
        let source = 11;
        let result = fit(
            &predict(&pairs, 1),
            &labels(&pairs, source, History::Aliased),
        );
        assert_eq!(result.top, (1 << 3) | (1 << 11));
        let neutral = balanced(&xs[TRAIN + VALID..], 0);
        let votes = predict(&neutral, 2);
        let score = |choice| evaluate(choice, &votes, &neutral, source);
        assert_eq!(
            score(first(result.top)),
            Score {
                hits: 128,
                answered: 256
            }
        );
        assert_eq!(
            score(result.top),
            Score {
                hits: 128,
                answered: 128
            }
        );
        assert_eq!(score(0), Score::default());
        let stress = reversed(&xs[TRAIN + VALID..]);
        let votes = predict(&stress, 3);
        assert_eq!(
            evaluate(result.top, &votes, &stress, source),
            Score::default()
        );
        assert_eq!(
            evaluate(first(result.top), &votes, &stress, source),
            Score {
                hits: 0,
                answered: 128
            }
        );
    }

    #[test]
    fn paired_intervention_breaks_the_tie_but_reversed_labels_flip_it() {
        for seed in 0..SEEDS {
            let train = &split(seed)[..TRAIN];
            let pairs = training(train, seed, History::Contrast);
            let votes = predict(&pairs, seed);
            for source in (1..8).chain(9..16) {
                let run = |mode| fit(&votes, &labels(&pairs, source, mode));
                let clean = run(History::Contrast);
                assert_eq!((clean.top, clean.hits, clean.gap), (1 << source, 96, 2));
                let noisy = run(History::OneWrong);
                assert_eq!(
                    (noisy.top, noisy.hits, noisy.gap),
                    ((1 << source) | (1 << (source ^ 8)), 95, 0)
                );
                let wrong = run(History::BothWrong);
                assert_eq!(
                    (wrong.top, wrong.hits, wrong.gap),
                    (1 << (source ^ 8), 96, 2)
                );
            }
        }
    }
}
