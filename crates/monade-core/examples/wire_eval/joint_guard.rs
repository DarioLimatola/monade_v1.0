//! Reconstructed DJ-GUARD. The radius is fixed before scoring. A better
//! incumbent must never shrink it. The pilot only eliminates wires when
//! even a free truth table would exceed that radius on aligned rows.
use super::*;

const RADIUS: usize = 2;

fn screen(pilot: &[(Pair, bool); PILOT]) -> u16 {
    losses(pilot)
        .into_iter()
        .enumerate()
        .fold(0, |mask, (i, n)| mask | (u16::from(n <= RADIUS) << i))
}

#[derive(Default, Debug)]
struct Compatible {
    wires: u16,
    ids: u64,
    episodes: usize,
}

fn select_set(route: Route, seed: u64, world: u64, rows: &[Pair], labels: &[bool]) -> Compatible {
    assert_eq!((rows.len(), labels.len()), (TRAIN, TRAIN));
    let (wires, gates) = if route == Route::Exact {
        let pilot = sample(seed).map(|i| (rows[i], labels[i]));
        (screen(&pilot), &GATES[..])
    } else {
        let (p, g) = candidates(route, seed, rows, labels);
        (p.mask, g)
    };
    let mut fit = Compatible {
        wires,
        ..Compatible::default()
    };
    if wires == 0 {
        return fit;
    }
    for &gate in gates {
        let votes = predict_logic(rows, world, wires, gate, &mut fit.episodes);
        let mut pending = wires;
        while pending != 0 {
            let bit = 1u16 << pending.trailing_zeros();
            pending &= pending - 1;
            let errors = votes
                .iter()
                .zip(labels)
                .filter(|&(&v, &y)| (v & bit != 0) != y)
                .count();
            if errors <= RADIUS {
                fit.ids |= u64::from(bit) << (16 * gate.code());
            }
        }
    }
    fit
}

fn experiment(route: Route, seed: u64, history: History) {
    let keys = split(seed);
    let (keys, rest) = keys.split_at(TRAIN);
    let pairs = training(keys, seed, history);
    let world = 0x444a_4700_0000 + (seed * 5 + history as u64) * 4;
    let mut fits = Vec::with_capacity(56);
    for gate in GATES {
        for source in (1..8).chain(9..16) {
            let t = Teacher { gate, source };
            let y = t.labels(&pairs, history);
            fits.push((t, select_set(route, seed, world, &pairs, &y)));
        }
    }
    let (valid, held) = rest.split_at(VALID);
    let validation = balanced(valid, seed);
    let neutral = balanced(held, seed);
    let stress = reversed(held);
    for (t, fit) in fits {
        let mut episodes = 0;
        let v = assess(fit.ids, world + 1, &validation, t, &mut episodes);
        let b = assess(fit.ids, world + 2, &neutral, t, &mut episodes);
        let r = assess(fit.ids, world + 3, &stress, t, &mut episodes);
        println!(
            "{seed},{history:?},{:?},{},{route:?},{},{},{},{episodes},{},{},{},{},{},{}",
            t.gate,
            t.source,
            fit.wires,
            fit.ids,
            fit.episodes,
            v.hits,
            v.answered,
            b.hits,
            b.answered,
            r.hits,
            r.answered
        );
    }
}

pub(crate) fn run(filter: Option<&str>) {
    if filter.is_some_and(|s| !ROUTES.iter().any(|r| format!("{r:?}") == s)) {
        eprintln!("available routes: {ROUTES:?}");
        std::process::exit(2);
    }
    println!("seed,history,gate,source,route,wire_mask,compatible,fit_episodes,eval_episodes,valid_hits,valid_answered,balanced_hits,balanced_answered,reversed_hits,reversed_answered");
    for route in ROUTES {
        if filter.is_some_and(|s| format!("{route:?}") != s) {
            continue;
        }
        for seed in 2 * SEEDS..3 * SEEDS {
            for history in HISTORIES {
                experiment(route, seed, history);
            }
        }
    }
}

// This audit shares the network signatures across teachers and corruptions.
// It checks membership, without attributing a new network run to each mask.
fn signatures(rows: &[Pair], world: u64, work: &mut usize) -> [u128; 64] {
    assert_eq!(rows.len(), TRAIN);
    let mut table = [0; 64];
    for gate in GATES {
        let votes = predict_logic(rows, world, u16::MAX, gate, work);
        for wire in 0..16 {
            table[usize::from(gate.code()) * 16 + wire] =
                guard::pack(votes.iter().map(|&v| v & (1 << wire) != 0));
        }
    }
    table
}

pub(crate) fn audit() {
    println!("seed,swaps,gate,source,ambiguous0,ambiguous1,ambiguous2");
    let mut work = 0;
    let mut cases = 0;
    for seed in 2 * SEEDS..3 * SEEDS {
        let keys = split(seed);
        let pilot = sample(seed);
        let pilot_mask = pilot.iter().fold(0u128, |m, &i| m | (1 << i));
        assert_eq!(pilot_mask.count_ones() as usize, PILOT);
        for swaps in 0..=5 {
            let rows = contrasts(&keys[..TRAIN], swaps);
            let world = 0x444a_4100_0000 + seed * 8 + swaps as u64;
            let table = signatures(&rows, world, &mut work);
            // At most 37 distinct pilot perturbations for each teacher.
            // Reuse the screen only for identical observed pilot labels.
            let mut screens = [None; 1 << PILOT];
            for gate in GATES {
                for source in (1..8).chain(9..16) {
                    let t = Teacher { gate, source };
                    let clean = guard::pack(rows.iter().map(|&p| t.target(p)));
                    let id = 16 * usize::from(gate.code()) + source;
                    assert_eq!(table[id], clean);
                    let mut ambiguous = [0; RADIUS + 1];
                    for flips in guard::patterns() {
                        let observed = clean ^ flips;
                        let key =
                            guard::pack(pilot.iter().map(|&i| observed >> i & 1 != 0)) as usize;
                        let proposed = *screens[key].get_or_insert_with(|| {
                            let wires = screen(&pilot.map(|i| (rows[i], observed >> i & 1 != 0)));
                            u64::from(wires) * 0x0001_0001_0001_0001
                        });
                        let mut full = 0u64;
                        for (i, column) in table.iter().enumerate() {
                            if (column ^ observed).count_ones() <= RADIUS as u32 {
                                full |= 1 << i
                            }
                        }
                        assert_ne!(full & (1 << id), 0);
                        assert_eq!(full & proposed, full);
                        ambiguous[flips.count_ones() as usize] +=
                            usize::from(full.count_ones() > 1);
                        cases += 1;
                    }
                    let [a, b, c] = ambiguous;
                    println!("{seed},{swaps},{gate:?},{source},{a},{b},{c}");
                }
            }
        }
    }
    eprintln!("checked {cases} perturbations using {work} training episodes");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn both(rows: &[Pair], y: &[bool]) -> Compatible {
        let full = select_set(Route::Full, 32, 1, rows, y);
        let exact = select_set(Route::Exact, 32, 2, rows, y);
        assert_eq!(full.ids, exact.ids);
        assert_eq!(full.episodes, 64 * TRAIN);
        assert_eq!(
            exact.episodes,
            4 * TRAIN * exact.wires.count_ones() as usize
        );
        exact
    }

    #[test]
    fn equality_in_both_bounds_and_highest_id_are_kept() {
        let pairs = varied(&split(32)[..TRAIN], 32);
        let mut y = Teacher {
            gate: Logic::Not,
            source: 15,
        }
        .labels(&pairs, History::Varied);
        for i in [2, 48] {
            y[i] = !y[i];
        }
        let pilot = sample(32).map(|i| (pairs[i], y[i]));
        assert_eq!(losses(&pilot)[15], RADIUS);
        let fit = both(&pairs, &y);
        assert_eq!(fit.ids, 1u64 << 63);
        assert_ne!(fit.wires & (1 << 15), 0);
        // Shuffling breaks the alignment premise even for a clean teacher.
        let clean = Teacher {
            gate: Logic::Xor,
            source: 9,
        };
        let inputs: [Pair; PILOT] = std::array::from_fn(|i| Pair {
            now: (i as u8) << 1,
            prev: if i < 4 { 0 } else { 2 },
        });
        let valid = inputs.map(|p| (p, clean.target(p)));
        let wrong = std::array::from_fn(|i| (inputs[i], valid[(i + 2) % PILOT].1));
        assert_eq!(losses(&valid)[9], 0);
        assert_eq!(losses(&wrong)[9], 4);
        assert_eq!(screen(&wrong) & (1 << 9), 0);
    }

    #[test]
    fn empty_pilot_and_empty_consensus_require_no_network_replay() {
        let pairs = [Pair { now: 0, prev: 0 }; TRAIN];
        let mut y = [false; TRAIN];
        for &i in &sample(32)[..4] {
            y[i] = true
        }
        let fit = both(&pairs, &y);
        assert_eq!((fit.wires, fit.ids, fit.episodes), (0, 0, 0));
        let mut n = 0;
        assert_eq!(
            assess_by(0, 0, &pairs, |_| panic!(), &mut n),
            Score::default()
        );
        assert_eq!(n, 0);
    }

    #[test]
    fn a_nonwinner_prevents_error_until_the_budget_is_breached() {
        let keys = split(32);
        let pairs = contrasts(&keys[..TRAIN], 1);
        let stress = reversed(&keys[TRAIN + VALID..]);
        let t = Teacher {
            gate: Logic::Xor,
            source: 9,
        };
        let now = 1u64 << (16 * Logic::Xor.code() + 1);
        for (flips, expected, answers) in [(3u8, now | (now << 8), 0), (7, now, 128), (28, 0, 0)] {
            let mut y = t.labels(&pairs, History::Contrast);
            for (i, label) in y[..8].iter_mut().enumerate() {
                *label ^= flips >> i & 1 != 0
            }
            let fit = both(&pairs, &y);
            assert_eq!(fit.ids, expected);
            if flips == 3 {
                assert_eq!(train(Route::Full, 32, 3, &pairs, &y).leaders, now)
            }
            assert_eq!(
                assess(fit.ids, 4, &stress, t, &mut 0),
                Score {
                    hits: 0,
                    answered: answers
                }
            );
        }
    }

    #[test]
    fn two_unanimous_in_family_votes_can_fail_on_an_unseen_dependency() {
        let keys = split(32);
        let pairs = contrasts(&keys[..TRAIN], 0);
        let stress = reversed(&keys[TRAIN + VALID..]);
        let outside = |p: Pair| (p.now & 3 == 3) ^ ((p.now ^ p.prev) & 4 != 0);
        let y = pairs.iter().copied().map(outside).collect::<Vec<_>>();
        let fit = both(&pairs, &y);
        assert_eq!(fit.ids, (1 << 1) | (1 << 9));
        assert_eq!(
            assess_by(fit.ids, 4, &stress, outside, &mut 0),
            Score {
                hits: 0,
                answered: 64
            }
        );
    }
}
