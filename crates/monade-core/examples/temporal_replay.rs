//! Finite trajectory check for one transient gate intervention. Run with
//! cargo run --locked --release -p monade-core --example temporal_replay.
//! This graph deliberately isolates external lane zero behind one identity
//! gate. Substituting its value can emulate a one-tick replacement of that
//! gate without importing a checkpoint under a different topology.
//! Append `-- --credit` for the separate development experiment or
//! `-- --credit-census` for the full-observation subset diagnostic.
#[path = "temporal_replay/credit.rs"]
mod credit;
use monade_core::{
    atom::{input_gates, Atom, Logic, Tensor8},
    ticks::{Context, Lanes, Network, Source, Unit, UnitId},
};

const A: UnitId = UnitId(1);
const B: UnitId = UnitId(2);
const TICKS: usize = 8;
type State = [Lanes; 2];

fn graph(c: Context, gate: Atom) -> Network {
    wired(c, gate, Source::Previous(B, 0))
}

fn wired(c: Context, gate: Atom, delay: Source) -> Network {
    let mut first = Unit {
        id: A,
        gates: input_gates(),
        inputs: std::array::from_fn(|i| Source::Input(i as u8)),
    };
    first.inputs[7] = delay;
    first.gates.0[0] = gate;
    let last = Unit {
        id: B,
        gates: Tensor8(std::array::from_fn(|i| {
            Atom::new(Logic::Xor, ((i + 1) % 8) as u8).unwrap()
        })),
        inputs: std::array::from_fn(|i| Source::Current(A, i as u8)),
    };
    Network::new(&[first, last], 2, c).unwrap()
}

fn base(c: Context) -> Network {
    graph(c, input_gates().0[0])
}

fn lane(lanes: Lanes, i: u8) -> Option<bool> {
    let (bits, known) = lanes.parts();
    (known & (1 << i) != 0).then_some(bits & (1 << i) != 0)
}

fn pack(values: [Option<bool>; 8]) -> Lanes {
    let (mut bits, mut known) = (0, 0);
    for (i, value) in values.into_iter().enumerate() {
        if let Some(bit) = value {
            known |= 1 << i;
            bits |= u8::from(bit) << i;
        }
    }
    Lanes::new(bits, known)
}

// Independent full-episode oracle. Directly replace the gate, recompute
// its successors and carry only the explicitly delayed bit across ticks.
fn reference(inputs: &[Lanes; TICKS], at: usize, atom: Atom) -> [State; TICKS] {
    let mut previous = None;
    std::array::from_fn(|t| {
        let mut a: [Option<bool>; 8] = std::array::from_fn(|i| lane(inputs[t], i as u8));
        a[7] = previous;
        if t == at {
            let neighbor = a[atom.quantity() as usize];
            a[0] = match atom.logic() {
                Logic::Not => neighbor.map(|x| !x),
                Logic::And => a[0].zip(neighbor).map(|(x, y)| x && y),
                Logic::Or => a[0].zip(neighbor).map(|(x, y)| x || y),
                Logic::Xor => a[0].zip(neighbor).map(|(x, y)| x != y),
            };
        }
        let b: [Option<bool>; 8] =
            std::array::from_fn(|i| a[i].zip(a[(i + 1) % 8]).map(|(x, y)| x != y));
        previous = b[0];
        [pack(a), pack(b)]
    })
}

fn step(net: &mut Network, c: Context, input: Lanes) -> State {
    net.advance(c, input, 2).unwrap();
    [net.output(A).unwrap(), net.output(B).unwrap()]
}

fn substitute(net: &Network, x: Lanes, atom: Atom) -> Lanes {
    let q = atom.quantity();
    let other = if q == 7 {
        lane(net.output(B).unwrap(), 0)
    } else {
        lane(x, q)
    };
    let own = lane(x, 0);
    let known = other.is_some() && (own.is_some() || atom.logic() == Logic::Not);
    let value = atom
        .logic()
        .apply(own.unwrap_or_default(), other.unwrap_or_default());
    let (bits, mask) = x.parts();
    Lanes::new((bits & !1) | u8::from(value), (mask & !1) | u8::from(known))
}

fn audit(c: Context, inputs: &[Lanes; TICKS]) -> (usize, usize) {
    let mut live = base(c);
    let mut branch = base(c);
    let mut cases = 0;
    let mut delayed = 0;
    let original = reference(inputs, 0, input_gates().0[0]);
    for at in 0..TICKS {
        let checkpoint = live.snapshot();
        for code in 0..32 {
            let atom = Atom::from_byte(code).unwrap();
            let oracle = reference(inputs, at, atom);
            assert_eq!(oracle[..at], original[..at]);
            branch.restore(&checkpoint).unwrap();
            for t in at..TICKS {
                let x = if t == at {
                    substitute(&branch, inputs[t], atom)
                } else {
                    inputs[t]
                };
                let actual = step(&mut branch, c, x);
                assert_eq!(actual, oracle[t]);
                if t == at + 1 {
                    // The single delay can reach only A7 and B6/B7.
                    for (unit, unaffected) in [(0, 0x7f), (1, 0x3f)] {
                        let (x, k) = actual[unit].parts();
                        let (y, m) = original[t][unit].parts();
                        assert_eq!(((x ^ y) | (k ^ m)) & unaffected, 0);
                    }
                    delayed += usize::from(actual[1] != original[t][1]);
                } else if t > at + 1 {
                    assert_eq!(actual, original[t]);
                }
            }
            cases += 1;
        }
        assert_eq!(live.snapshot(), checkpoint);
        assert_eq!(step(&mut live, c, inputs[at]), original[at]);
    }
    (cases, delayed)
}

fn inputs(seed: u8, partial: bool) -> [Lanes; TICKS] {
    std::array::from_fn(|t| {
        let x = seed.rotate_left(t as u32).wrapping_add(t as u8);
        let mask = if partial {
            seed.rotate_right(t as u32)
        } else {
            255
        };
        Lanes::new(x, mask)
    })
}

fn main() {
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => (),
        [flag] if flag == "--credit-census" => return credit::census(),
        [flag] if flag == "--credit" => return credit::run(None),
        [flag, arm] if flag == "--credit" => return credit::run(Some(arm)),
        _ => {
            eprintln!("usage: temporal_replay [--credit [ARM] | --credit-census]");
            std::process::exit(2);
        }
    }
    for partial in [false, true] {
        let mut cases = 0;
        let mut delayed = 0;
        for seed in 0..=u8::MAX {
            let (n, d) = audit(
                Context {
                    world: u64::from(partial),
                    episode: seed.into(),
                },
                &inputs(seed, partial),
            );
            cases += n;
            delayed += d;
        }
        println!("partial={partial} matched_trajectories={cases} changed_next_outputs={delayed}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const C: Context = Context {
        world: 1,
        episode: 2,
    };

    #[test]
    fn exact_replay_including_missing_operands_and_episode_edges() {
        for seed in [0, 1, 7, 85, 254, 255] {
            for partial in [false, true] {
                let (cases, changes) = audit(C, &inputs(seed, partial));
                assert_eq!(cases, 32 * TICKS);
                if !partial {
                    assert!(changes > 0);
                }
            }
        }
    }

    #[test]
    fn raw_cross_topology_and_context_restore_remain_forbidden() {
        let mut live = base(C);
        step(&mut live, C, Lanes::new(13, 255));
        let snapshot = live.snapshot();
        for mut other in [
            graph(C, Atom::new(Logic::Not, 0).unwrap()),
            base(Context { episode: 3, ..C }),
            base(Context { world: 0, ..C }),
        ] {
            let before = other.snapshot();
            assert!(other.restore(&snapshot).is_err());
            assert_eq!(other.snapshot(), before);
        }
    }

    #[test]
    fn a_single_change_reaches_the_successor_only_through_the_delay() {
        let xs = [Lanes::new(0, 255); TICKS];
        let normal = reference(&xs, 1, input_gates().0[0]);
        let changed = reference(&xs, 1, Atom::new(Logic::Not, 0).unwrap());
        assert_eq!(changed[0], normal[0]);
        assert_eq!(changed[2][1].parts(), (0xc0, 255));
        assert_eq!(normal[2][1].parts(), (0, 255));
        assert_eq!(changed[3..], normal[3..]);
    }
}
