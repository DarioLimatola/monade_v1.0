//! Delayed supervised selection over a supplied gate family. Every label is
//! available to the scorer, even if the corresponding observation is masked.
//! Only the training partition can affect the executable choice.
use super::*;
use monade_core::mix::mix64;
use std::collections::BTreeSet;

const SEEDS: u64 = 16;
const ORIGINAL: usize = 8; // OR self at A0
const VIEWS: usize = 10; // intact, hide A0..A7 singly, hide next A6
const GROUP_SIZE: usize = VIEWS * 2 * 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arm {
    Aligned,
    Shifted,
    Shuffled,
    Blind,
    Frozen,
    Projection,
    Masks,
    Cut,
}

const ARMS: [Arm; 8] = [
    Arm::Aligned,
    Arm::Shifted,
    Arm::Shuffled,
    Arm::Blind,
    Arm::Frozen,
    Arm::Projection,
    Arm::Masks,
    Arm::Cut,
];

#[derive(Clone, Copy, Debug)]
enum Task {
    Parity,
    Majority,
}

fn label(task: Task, abc: u8, d: bool) -> bool {
    let count = abc.count_ones();
    let latent = match task {
        Task::Parity => count % 2 == 1,
        Task::Majority => count >= 2,
    };
    latent != d
}

fn groups(seed: u64) -> [u8; 8] {
    let mut keys = std::array::from_fn(|i| i as u8);
    let key = mix64(0x4752_4f55_5000 ^ seed);
    keys.sort_by_key(|&x| mix64(key ^ u64::from(x)));
    keys
}

#[derive(Clone, Copy)]
struct Trial {
    seed: u64,
    task: Task,
    masked: bool,
}

struct Episode {
    context: Context,
    at: usize,
    inputs: [Lanes; TICKS],
}

struct Sample {
    episode: Episode,
    target: bool,
}

impl Trial {
    fn signal(self) -> u8 {
        2 + (self.seed % 6) as u8
    }

    // Repeat the same nuisance pair, timing and masks across all eight
    // assignments. No current-tick cue predicts which assignment came before.
    fn episode(self, abc: u8, view: usize, flip: bool, d: bool) -> Episode {
        let id = (self.seed << 8) | view as u64;
        let key = mix64(0x4550_4953_0000 ^ id);
        let at = 1 + (self.seed as usize + view) % (TICKS - 3);
        let mut bytes: [u8; TICKS] = std::array::from_fn(|i| mix64(key ^ i as u64) as u8);
        let mut masks = [255; TICKS];
        bytes[at] = (bytes[at] & !3) | (abc & 3);
        if flip {
            bytes[at] ^= 0x7c;
            bytes[at - 1] ^= 1;
        }
        let c = (abc >> 2) & 1;
        if self.signal() == 7 {
            // Previous B0 is parity of the preceding two low bits.
            // Vary both inputs per c to remove a single-bit shortcut.
            let p = bytes[at - 1] & 1;
            bytes[at - 1] = (bytes[at - 1] & !3) | p | ((p ^ c) << 1);
        } else {
            let j = self.signal();
            bytes[at] = (bytes[at] & !(1 << j)) | (c << j);
        }
        bytes[at + 1] = (bytes[at + 1] & !64) | (u8::from(d) << 6);
        if self.masked {
            match view {
                0 => (),
                1..=7 => masks[at] &= !(1 << (view - 1)),
                8 => masks[at - 1] &= !1,
                9 => masks[at + 1] &= !64,
                _ => unreachable!(),
            }
        }
        Episode {
            context: Context {
                world: 2 + 2 * (self.task as u64) + u64::from(self.masked),
                episode: mix64(
                    (id << 5) | (u64::from(abc) << 2) | (u64::from(flip) << 1) | u64::from(d),
                ),
            },
            at,
            inputs: std::array::from_fn(|i| Lanes::new(bytes[i], masks[i])),
        }
    }

    fn samples(self, assignments: &[u8]) -> Vec<Sample> {
        let mut rows = Vec::with_capacity(assignments.len() * GROUP_SIZE);
        for &abc in assignments {
            for view in 0..VIEWS {
                for flip in [false, true] {
                    for d in [false, true] {
                        rows.push(Sample {
                            episode: self.episode(abc, view, flip, d),
                            target: label(self.task, abc, d),
                        });
                    }
                }
            }
        }
        rows
    }
}

// Shuffle whole training groups. d remains paired. Return the number of
// changed latent labels so that ineffective permutations remain visible.
fn shuffle(seed: u64, train: &mut [Sample]) -> usize {
    assert_eq!(train.len(), 4 * GROUP_SIZE);
    let mut order = [0, 1, 2, 3];
    let key = mix64(0x4e55_4c4c_0000 ^ seed);
    order.sort_by_key(|&i| mix64(key ^ i as u64));
    let targets = order.map(|i| train[i * GROUP_SIZE].target);
    let mut changed = 0;
    for (group, latent) in train.chunks_exact_mut(GROUP_SIZE).zip(targets) {
        changed += usize::from(group[0].target != latent);
        for pair in group.chunks_exact_mut(2) {
            pair[0].target = latent;
            pair[1].target = !latent;
        }
    }
    changed
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Score {
    hits: usize,
    known: usize,
    total: usize,
}

impl Score {
    fn plus(self, other: Self) -> Self {
        Self {
            hits: self.hits + other.hits,
            known: self.known + other.known,
            total: self.total + other.total,
        }
    }

    fn add(&mut self, prediction: Option<bool>, target: bool) {
        self.total += 1;
        self.known += usize::from(prediction.is_some());
        self.hits += usize::from(prediction == Some(target));
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Cost {
    prefix_ticks: usize,
    restores: usize,
    suffix_ticks: usize,
}

// For the cut control route the same delayed bit through unused external
// lane 7. At t+1 alone clamp its value to zero, retaining the known mask.
fn input(net: &Network, x: Lanes, arm: Arm, cut_now: bool) -> Lanes {
    let (bits, mask) = x.parts();
    match arm {
        Arm::Masks => Lanes::new(0, mask),
        Arm::Cut => {
            let delayed = lane(net.output(B).unwrap(), 0);
            let value = !cut_now && delayed == Some(true);
            Lanes::new(
                (bits & 127) | (u8::from(value) << 7),
                (mask & 127) | (u8::from(delayed.is_some()) << 7),
            )
        }
        _ => x,
    }
}

// One shared prefix and N identical-length forks. Targets are inaccessible
// here. Each fork emits B6 at t+1 and t+2, including explicit abstentions.
fn replay<const N: usize>(
    e: &Episode,
    arm: Arm,
    gates: [Atom; N],
    cost: &mut Cost,
) -> [[Option<bool>; 2]; N] {
    let make = || {
        if arm == Arm::Cut {
            wired(e.context, input_gates().0[0], Source::Input(7))
        } else {
            base(e.context)
        }
    };
    let mut live = make();
    for &x in &e.inputs[..e.at] {
        let x = input(&live, x, arm, false);
        step(&mut live, e.context, x);
        cost.prefix_ticks += 1;
    }
    let snapshot = live.snapshot();
    let mut branch = make();
    let results = gates.map(|gate| {
        branch.restore(&snapshot).unwrap();
        cost.restores += 1;
        let x = input(&branch, e.inputs[e.at], arm, false);
        let x = substitute(&branch, x, gate);
        step(&mut branch, e.context, x);
        cost.suffix_ticks += 1;
        [1, 2].map(|offset| {
            let x = input(&branch, e.inputs[e.at + offset], arm, offset == 1);
            let states = step(&mut branch, e.context, x);
            cost.suffix_ticks += 1;
            lane(states[1], 6)
        })
    });
    assert_eq!(live.snapshot(), snapshot);
    results
}

#[derive(Debug, PartialEq, Eq)]
struct Fit {
    scores: [Score; 32],
    choice: Atom,
    ties: usize,
    changed: usize,
}

fn fit(arm: Arm, seed: u64, mut train: Vec<Sample>, cost: &mut Cost) -> Fit {
    let changed = if arm == Arm::Shuffled {
        shuffle(seed, &mut train)
    } else {
        0
    };
    let gates = std::array::from_fn::<_, 32, _>(|i| Atom::from_byte(i as u8).unwrap());
    let mut scores = [Score::default(); 32];
    for row in train {
        let outputs = replay(&row.episode, arm, gates, cost);
        let shifted = usize::from(arm == Arm::Shifted);
        for (score, predictions) in scores.iter_mut().zip(outputs) {
            score.add(predictions[shifted], row.target);
        }
    }
    // Blind, frozen and projection controls pay for the same score table.
    std::hint::black_box(&scores);
    choose(arm, seed, scores, changed)
}

fn choose(arm: Arm, seed: u64, scores: [Score; 32], changed: usize) -> Fit {
    let best = scores.iter().map(|s| s.hits).max().unwrap();
    let ties = scores.iter().filter(|s| s.hits == best).count();
    let index = match arm {
        Arm::Blind => (mix64(0x424c_494e_4400 ^ seed) % 32) as usize,
        Arm::Frozen => ORIGINAL,
        Arm::Projection => 16, // A0 XOR itself reduces B6 to b XOR d on known inputs
        _ if scores[ORIGINAL].hits == best => ORIGINAL,
        _ => scores.iter().position(|s| s.hits == best).unwrap(),
    };
    Fit {
        scores,
        choice: Atom::from_byte(index as u8).unwrap(),
        ties,
        changed,
    }
}

// All choices, including the deliberately shifted fit, are evaluated at t+1.
fn evaluate(arm: Arm, gate: Atom, data: &[Sample], cost: &mut Cost) -> Score {
    let mut score = Score::default();
    for row in data {
        let [pair] = replay(&row.episode, arm, [gate], cost);
        score.add(pair[0], row.target);
    }
    score
}

// Identity of the observable inputs to this decision. An occlusion may
// collapse two different latent groups to the same eight A lanes and d.
// This diagnostic never changes the chosen gate or the primary denominator.
fn observation(e: &Episode, arm: Arm) -> (u8, u8, Option<bool>) {
    let previous = e.inputs[e.at - 1];
    let (bits, known) = e.inputs[e.at].parts();
    let delayed = lane(previous, 0)
        .zip(lane(previous, 1))
        .map(|(x, y)| x != y);
    let known = (known & 127) | (u8::from(delayed.is_some()) << 7);
    let d = lane(e.inputs[e.at + 1], 6);
    if arm == Arm::Masks {
        return (0, known, d.map(|_| false));
    }
    (
        (bits & 127) | (u8::from(delayed == Some(true)) << 7),
        known,
        d,
    )
}

fn report(trial: Trial, arm: Arm) {
    let keys = groups(trial.seed);
    let mut cost = Cost::default();
    let train = trial.samples(&keys[..4]);
    let seen: BTreeSet<_> = train.iter().map(|s| observation(&s.episode, arm)).collect();
    let result = fit(arm, trial.seed, train, &mut cost);
    let choice = result.choice;
    let valid = evaluate(arm, choice, &trial.samples(&keys[4..6]), &mut cost);
    let (new, repeated): (Vec<_>, Vec<_>) = trial
        .samples(&keys[6..])
        .into_iter()
        .partition(|s| !seen.contains(&observation(&s.episode, arm)));
    let novel = evaluate(arm, choice, &new, &mut cost);
    let held = novel.plus(evaluate(arm, choice, &repeated, &mut cost));
    let code = choice.byte();
    let train = result.scores[usize::from(code)];
    let comparisons: usize = result.scores.iter().map(|s| s.known).sum();
    let Score { hits, known, total } = novel;
    println!(
        "{:?},{},{},{arm:?},{code},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{hits},{known},{total}",
        trial.task,
        trial.seed,
        trial.masked,
        result.ties,
        result.changed,
        train.hits,
        train.known,
        train.total,
        valid.hits,
        valid.known,
        valid.total,
        held.hits,
        held.known,
        held.total,
        cost.prefix_ticks,
        cost.restores,
        cost.suffix_ticks,
        comparisons,
        trial.signal()
    );
}

pub(super) fn run(filter: Option<&str>) {
    if filter.is_some_and(|name| !ARMS.iter().any(|a| format!("{a:?}") == name)) {
        eprintln!("available arms: {ARMS:?}");
        std::process::exit(2);
    }
    println!("task,seed,masked,arm,gate,fit_best_ties,changed_groups,train_hits,train_known,train_total,valid_hits,valid_known,valid_total,held_hits,held_known,held_total,prefix_ticks,restores,suffix_ticks,fit_known_comparisons,signal_lane,novel_hits,novel_known,novel_total");
    for arm in ARMS {
        if filter.is_some_and(|name| name != format!("{arm:?}")) {
            continue;
        }
        for task in [Task::Parity, Task::Majority] {
            for seed in 0..SEEDS {
                for masked in [false, true] {
                    report(Trial { seed, task, masked }, arm);
                }
            }
        }
    }
}

#[path = "credit/census.rs"]
mod census;
pub(super) use census::run as census;

#[cfg(test)]
#[path = "credit/tests.rs"]
mod tests;
