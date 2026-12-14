//! Development comparison of one native gate, a threshold and fixed XOR features.
//! Run cargo run --locked --release -p monade-core --example readout_eval.
//! Validation curves are descriptive. No tuning or selection on evaluation data.
//! Active fits share a forward-term budget, not equal CPU time or label exposures.
#[path = "common/gate.rs"]
mod gate;
use gate::{GateReadout, Sample};
use monade_core::{
    atom::{input_gates, Atom, Logic, Tensor8},
    mix::mix64,
    ticks::{
        adaptive::{AdaptiveNetwork, Readout},
        Context, Lanes, Network, Source, Unit, UnitId,
    },
};

const TRAIN: usize = 96;
const VALID: usize = 32;
const EPOCHS: usize = 16;
const ID: UnitId = UnitId(1);
const SEEDS: u64 = 16;

#[derive(Clone, Copy, Debug)]
enum Task {
    Adjacent,
    Separated,
    Majority,
    Parity,
}

// The oracle counts bits independently of the gate implementations. Rotate
// the relevant lanes and vary the polarity across the 16 paired trials.
fn label(task: Task, seed: u64, x: u8) -> i16 {
    let mask = match task {
        Task::Adjacent => 3u8,
        Task::Separated => 9,
        Task::Majority | Task::Parity => 7,
    }
    .rotate_left((seed % 8) as u32);
    let count = (x & mask).count_ones();
    let positive = match task {
        Task::Majority => count >= 2,
        _ => count % 2 == 1,
    };
    if positive == (seed < 8) {
        1
    } else {
        -1
    }
}

fn ring() -> Tensor8 {
    Tensor8(std::array::from_fn(|i| {
        Atom::new(Logic::Xor, ((i + 1) % 8) as u8).unwrap()
    }))
}

// Each complement pair shares one ring vector. Assign it as a group,
// then independently permute within partitions to remove pair ordering.
fn split(seed: u64) -> [u8; 256] {
    let mut reps: [u8; 128] = std::array::from_fn(|i| i as u8);
    let group = mix64(seed ^ 0x4752_4f55_5053);
    reps.sort_by_key(|&x| mix64(group ^ u64::from(x)));
    let mut bytes = std::array::from_fn(|i| {
        let x = reps[i / 2];
        if i % 2 == 0 {
            x
        } else {
            !x
        }
    });
    let (fit, rest) = bytes.split_at_mut(TRAIN);
    let (valid, held) = rest.split_at_mut(VALID);
    for (i, part) in [fit, valid, held].into_iter().enumerate() {
        let order = mix64(0x4f52_4445_5200 ^ (seed << 8) ^ i as u64);
        part.sort_by_key(|&x| mix64(order ^ u64::from(x)));
    }
    bytes
}

fn shuffled(train: &[Sample], seed: u64) -> Vec<Sample> {
    let key = mix64(seed ^ 0x4c41_4245_4c53);
    let mut reordered = train.to_vec();
    reordered.sort_by_key(|&(x, _)| mix64(key ^ u64::from(x)));
    train
        .iter()
        .zip(reordered)
        .map(|(&(x, _), (_, y))| (x, y))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    True,
    Shuffled,
    Frozen,
}

struct Fit {
    curve: [Readout; 3],
    mistakes: usize,
    terms: usize,
    snapshot_bytes: usize,
}

fn fit(gates: Tensor8, context: Context, train: &[Sample]) -> Fit {
    let unit = Unit {
        id: ID,
        gates,
        inputs: std::array::from_fn(|i| Source::Input(i as u8)),
    };
    let mut model =
        AdaptiveNetwork::new(Network::new(&[unit], 1, context).unwrap(), &[ID]).unwrap();
    let mut mistakes = 0;
    let mut terms = 0;
    let mut previous = 0;
    let curve = [1, 4, EPOCHS].map(|end| {
        for _ in previous..end {
            for &(x, y) in train {
                let t = model.advance(context, Lanes::new(x, 255), 1).unwrap();
                mistakes += usize::from(model.teach(context, t, ID, Some(y > 0)).unwrap());
                terms += 8 + 8;
            }
        }
        previous = end;
        model.readout(ID).unwrap()
    });
    Fit {
        curve,
        mistakes,
        terms,
        snapshot_bytes: model.snapshot().len(),
    }
}

fn hits(data: &[Sample], mut predict: impl FnMut(u8) -> i16) -> usize {
    data.iter().filter(|&&(x, y)| predict(x) == y).count()
}

// Stateless evaluation of a copied model. All eight input bits are known.
fn score(gates: Tensor8, model: Readout, data: &[Sample]) -> usize {
    hits(data, |x| {
        if model.predict(Lanes::new(gates.step(x), 255)).unwrap() {
            1
        } else {
            -1
        }
    })
}

fn main() {
    println!("task,seed,route,control,fit_terms,fit_presentations,updates,snapshot_bytes,valid1,valid4,valid_final,held_correct,held_positive");
    for seed in 0..SEEDS {
        let keys = split(seed);
        for task in [
            Task::Adjacent,
            Task::Separated,
            Task::Majority,
            Task::Parity,
        ] {
            let samples = keys.map(|x| (x, label(task, seed, x)));
            let (train, rest) = samples.split_at(TRAIN);
            let (valid, held) = rest.split_at(VALID);
            let positives = held.iter().filter(|s| s.1 > 0).count();
            let permuted = shuffled(train, seed);
            for control in [Control::True, Control::Shuffled, Control::Frozen] {
                let fit_data = match control {
                    Control::True => train,
                    Control::Shuffled => permuted.as_slice(),
                    Control::Frozen => &[],
                };
                if control != Control::Frozen {
                    let gate = GateReadout::fit(fit_data);
                    let val = hits(valid, |x| gate.predict(x));
                    let correct = hits(held, |x| gate.predict(x));
                    let presentations = 32 * fit_data.len();
                    println!("{task:?},{seed},Logic,{control:?},{},{presentations},0,,,,{val},{correct},{positives}", presentations*8);
                }
                for (route, gates) in [("Threshold", input_gates()), ("Hybrid", ring())] {
                    let context = Context {
                        world: task as u64,
                        episode: 3 * seed + control as u64,
                    };
                    let result = fit(gates, context, fit_data);
                    let [first, fourth, last] = result.curve.map(|m| score(gates, m, valid));
                    let correct = score(gates, result.curve[2], held);
                    println!("{task:?},{seed},{route},{control:?},{},{},{},{},{first},{fourth},{last},{correct},{positives}",
                        result.terms, EPOCHS * fit_data.len(), result.mistakes, result.snapshot_bytes);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn disjoint_bytes_and_ring_features_even_under_complement() {
        for seed in 0..SEEDS {
            let keys = split(seed);
            assert_eq!(keys.into_iter().collect::<BTreeSet<_>>().len(), 256);
            let (train, rest) = keys.split_at(TRAIN);
            let (valid, held) = rest.split_at(VALID);
            let mut seen = BTreeSet::new();
            for part in [train, valid, held] {
                let mut features = BTreeSet::new();
                for &x in part {
                    assert!(part.contains(&!x));
                    assert_eq!(ring().step(x), ring().step(!x));
                    features.insert(ring().step(x));
                }
                assert_eq!(features.len() * 2, part.len());
                assert!(seen.is_disjoint(&features));
                seen.extend(features);
            }
        }
    }

    #[test]
    fn fit_budget_shuffle_and_odd_function_ceiling() {
        for seed in 0..SEEDS {
            for task in [Task::Majority, Task::Parity] {
                let samples = split(seed).map(|x| (x, label(task, seed, x)));
                let (train, rest) = samples.split_at(TRAIN);
                let control = shuffled(train, seed);
                assert_ne!(train, control);
                assert!(train.iter().zip(&control).all(|(a, b)| a.0 == b.0));
                assert_eq!(
                    control.iter().map(|s| s.1).sum::<i16>(),
                    train.iter().map(|s| s.1).sum::<i16>()
                );
                let result = fit(
                    ring(),
                    Context {
                        world: 1,
                        episode: seed,
                    },
                    train,
                );
                assert_eq!(result.terms, 32 * 8 * TRAIN);
                assert_eq!(result.snapshot_bytes, 161);
                for m in result.curve {
                    assert_eq!(score(ring(), m, &rest[VALID..]), 64);
                }
            }
        }
    }
}
