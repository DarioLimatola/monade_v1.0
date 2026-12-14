//! Single-atom counterfactuals in a supplied two-stage feedforward graph.
//! Run cargo run --locked --release -p monade-core --example gate_replay.
//! Known byte inputs only. No temporal edges, hidden state or production edits.
use monade_core::{
    atom::{input_gates, Atom, Logic, Tensor8},
    mix::mix64,
    ticks::{Context, Lanes, Network, Source, Unit, UnitId},
};

const FIRST: UnitId = UnitId(1);
const LAST: UnitId = UnitId(2);
const TRAIN: usize = 96;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Plan {
    context: Context,
    front: Tensor8,
    back: Tensor8,
    slot: usize,
}

impl Plan {
    fn new(context: Context, slot: usize) -> Self {
        assert!(slot < 8);
        Self {
            context,
            slot,
            front: input_gates(),
            back: Tensor8(std::array::from_fn(|i| {
                Atom::new(Logic::Xor, ((i + 1) % 8) as u8).unwrap()
            })),
        }
    }

    fn replace(mut self, atom: Atom) -> Self {
        self.front.0[self.slot] = atom;
        self
    }

    fn build(self) -> Network {
        let first = Unit {
            id: FIRST,
            gates: self.front,
            inputs: std::array::from_fn(|i| Source::Input(i as u8)),
        };
        let last = Unit {
            id: LAST,
            gates: self.back,
            inputs: std::array::from_fn(|i| Source::Current(FIRST, i as u8)),
        };
        Network::new(&[first, last], 2, self.context).unwrap()
    }
}

// Store pre-intervention states only for the supplied fitting bytes.
// Topology consists of the two tensors plus fixed identity wiring above.
struct Cache {
    plan: Plan,
    rows: Vec<(u8, u8)>,
}

impl Cache {
    fn new(plan: Plan, keys: &[u8]) -> Self {
        assert!(keys.len() <= 256);
        Self {
            plan,
            rows: keys.iter().map(|&x| (x, plan.front.step(x))).collect(),
        }
    }

    fn replay(
        &self,
        plan: Plan,
        atom: Atom,
    ) -> Result<impl Iterator<Item = (u8, u8)> + '_, &'static str> {
        if self.plan != plan {
            return Err("intervention on incompatible state");
        }
        let bit = 1 << plan.slot;
        Ok(self.rows.iter().map(move |&(x, before)| {
            let set = atom
                .logic()
                .apply(x & bit != 0, x & (1 << atom.quantity()) != 0);
            let after = (before & !bit) | (u8::from(set) << plan.slot);
            (after, plan.back.step(after))
        }))
    }
}

struct Scores {
    hits: [usize; 32],
    projection: [usize; 8],
}

fn score(plan: Plan, train: &[(u8, bool)]) -> Scores {
    let keys: Vec<_> = train.iter().map(|s| s.0).collect();
    let cache = Cache::new(plan, &keys);
    let hits = std::array::from_fn(|code| {
        let atom = Atom::from_byte(code as u8).unwrap();
        cache
            .replay(plan, atom)
            .unwrap()
            .zip(train)
            .filter(|&((_, y), &(_, target))| (y & (1 << plan.slot) != 0) == target)
            .count()
    });
    let projection = std::array::from_fn(|i| {
        train
            .iter()
            .filter(|&&(x, y)| (x & (1 << i) != 0) == y)
            .count()
    });
    Scores { hits, projection }
}

// Preserve the original gate on a tie with it, then use stable byte order.
fn best(scores: &[usize], original: usize) -> usize {
    (0..scores.len()).fold(original, |a, b| if scores[b] > scores[a] { b } else { a })
}

// Evaluation goes through the rebuilt network, independently of the replay cache.
fn evaluate(plan: Plan, data: &[(u8, bool)]) -> usize {
    let mut net = plan.build();
    data.iter()
        .filter(|&&(x, target)| {
            net.advance(plan.context, Lanes::new(x, 255), 2).unwrap();
            let (y, known) = net.output(LAST).unwrap().parts();
            assert_eq!(known, 255);
            (y & (1 << plan.slot) != 0) == target
        })
        .count()
}

fn task_mask(seed: u64) -> u8 {
    // The intervention slot and its successor are supplied. Hide the third lane.
    let third = 2 + mix64(0x5448_4952_4400 ^ seed) % 6;
    (3u8 | (1 << third)).rotate_left((seed % 8) as u32)
}

fn data(seed: u64, grouped: bool, majority: bool) -> [(u8, bool); 256] {
    let mask = task_mask(seed);
    let key = mix64(0x464f_524b_0000 ^ seed);
    let mut bytes: [u8; 256] = std::array::from_fn(|i| i as u8);
    // Grouped arm partitions by the eight assignments to all relevant
    // bits, exposing 3 to fitting, 1 to validation and 4 to evaluation.
    bytes.sort_by_key(|&x| mix64(key ^ u64::from(if grouped { x & mask } else { x })));
    bytes.map(|x| {
        let count = (x & mask).count_ones();
        (x, if majority { count >= 2 } else { count % 2 == 1 })
    })
}

fn main() {
    println!("task,seed,grouped,route,choice,fit_ties,valid_correct,held_correct");
    for seed in 0..16 {
        for grouped in [false, true] {
            for majority in [false, true] {
                let task = if majority { "Majority" } else { "Parity" };
                let plan = Plan::new(
                    Context {
                        world: u64::from(majority),
                        episode: 2 * seed + u64::from(grouped),
                    },
                    (seed % 8) as usize,
                );
                let samples = data(seed, grouped, majority);
                let (train, rest) = samples.split_at(TRAIN);
                let (valid, held) = rest.split_at(32);
                let original = usize::from(plan.front.0[plan.slot].byte());
                let scores = score(plan, train);
                let mut shuffled = train.to_vec();
                let key = mix64(0x5348_5546_0000 ^ seed);
                shuffled.sort_by_key(|&(x, _)| mix64(key ^ u64::from(x)));
                for (s, actual) in shuffled.iter_mut().zip(train) {
                    s.0 = actual.0;
                }
                let null = score(plan, &shuffled);
                // Blind and frozen ignore the shared real-label score table.
                for (route, table, choice) in [
                    ("Selected", &scores.hits, best(&scores.hits, original)),
                    ("Shuffled", &null.hits, best(&null.hits, original)),
                    (
                        "Blind",
                        &scores.hits,
                        (mix64(0x424c_494e_4400 ^ seed) % 32) as usize,
                    ),
                    ("Frozen", &scores.hits, original),
                ] {
                    let chosen = plan.replace(Atom::from_byte(choice as u8).unwrap());
                    let ties = table.iter().filter(|&&s| s == table[choice]).count();
                    println!(
                        "{task},{seed},{grouped},{route},{choice},{ties},{},{}",
                        evaluate(chosen, valid),
                        evaluate(chosen, held)
                    );
                }
                let lane = best(&scores.projection, 0);
                let hits = |part: &[(u8, bool)]| {
                    part.iter()
                        .filter(|&&(x, y)| (x & (1 << lane) != 0) == y)
                        .count()
                };
                println!(
                    "{task},{seed},{grouped},Projection,{lane},,{},{}",
                    hits(valid),
                    hits(held)
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_matches_both_layers_of_every_rebuilt_graph() {
        let keys = std::array::from_fn::<_, 256, _>(|i| i as u8);
        for slot in 0..8 {
            let plan = Plan::new(
                Context {
                    world: 1,
                    episode: 0,
                },
                slot,
            );
            let cache = Cache::new(plan, &keys);
            for code in 0..32 {
                let atom = Atom::from_byte(code).unwrap();
                let mut net = plan.replace(atom).build();
                let replay = cache.replay(plan, atom).unwrap();
                // Only the chosen lane and the preceding ring lane can change.
                let affected = (1u8 << slot) | (1u8 << ((slot + 7) % 8));
                for (x, (a, b)) in keys.into_iter().zip(replay) {
                    assert_eq!((b ^ plan.back.step(x)) & !affected, 0);
                    net.advance(plan.context, Lanes::new(x, 255), 2).unwrap();
                    assert_eq!(net.output(FIRST), Some(Lanes::new(a, 255)));
                    assert_eq!(net.output(LAST), Some(Lanes::new(b, 255)));
                }
            }
        }
    }

    #[test]
    fn cache_bound_to_original_context_slot_and_both_layers() {
        let plan = Plan::new(
            Context {
                world: 1,
                episode: 2,
            },
            3,
        );
        let cache = Cache::new(plan, &[3, 5]);
        let atom = Atom::from_byte(0).unwrap();
        for other in [
            Plan {
                context: Context {
                    world: 2,
                    episode: 2,
                },
                ..plan
            },
            Plan { slot: 4, ..plan },
            plan.replace(atom),
            Plan {
                back: input_gates(),
                ..plan
            },
        ] {
            assert!(cache.replay(other, atom).is_err());
        }
        assert_eq!(best(&[3; 32], 11), 11);
    }

    #[test]
    fn relevant_assignments_disjoint_and_finite_ceilings() {
        for seed in 0..16 {
            let plan = Plan::new(
                Context {
                    world: 0,
                    episode: seed,
                },
                (seed % 8) as usize,
            );
            for majority in [false, true] {
                let samples = data(seed, true, majority);
                let mut seen = [false; 256];
                for chunk in samples.chunks_exact(32) {
                    let k = usize::from(chunk[0].0 & task_mask(seed));
                    assert!(!seen[k]);
                    seen[k] = true;
                    assert!(chunk
                        .iter()
                        .all(|&(x, _)| usize::from(x & task_mask(seed)) == k));
                }
                let scores = score(plan, &samples);
                assert_eq!(
                    scores.hits.into_iter().max(),
                    Some(if majority { 192 } else { 256 })
                );
                assert_eq!(
                    scores.projection.into_iter().max(),
                    Some(if majority { 192 } else { 128 })
                );
            }
        }
    }
}
