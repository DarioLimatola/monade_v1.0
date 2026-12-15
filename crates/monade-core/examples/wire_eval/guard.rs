//! Finite version space under a declared bound of two flipped training labels.
//! Retain every compatible wire. An empty set or disagreement forces abstention.
//! The guarantee assumes a fixed teacher inside this supplied family.
use super::*;
use std::collections::BTreeMap;

const LIMIT: u32 = 2;

pub(super) fn patterns() -> impl Iterator<Item = u128> {
    std::iter::once(0)
        .chain((0..TRAIN).map(|i| 1u128 << i))
        .chain((0..TRAIN).flat_map(|i| (0..i).map(move |j| (1u128 << i) | (1u128 << j))))
}

pub(super) fn pack(bits: impl Iterator<Item = bool>) -> u128 {
    bits.enumerate()
        .fold(0, |mask, (i, value)| mask | (u128::from(value) << i))
}

fn signatures(pairs: &[Pair], world: u64) -> [u128; 16] {
    assert_eq!(pairs.len(), TRAIN);
    let votes = predict(pairs, world);
    std::array::from_fn(|wire| pack(votes.iter().map(|v| v & (1 << wire) != 0)))
}

fn compatible(signatures: &[u128; 16], observed: u128) -> u16 {
    signatures.iter().enumerate().fold(0, |mask, (i, s)| {
        mask | (u16::from((s ^ observed).count_ones() <= LIMIT) << i)
    })
}

// Equal candidate sets behave identically on every query. Evaluate once
// per set and retain multiplicities by number of label flips.
fn census(signatures: &[u128; 16], clean: u128) -> BTreeMap<(u32, u16), usize> {
    let mut counts = BTreeMap::new();
    for flips in patterns() {
        let set = compatible(signatures, clean ^ flips);
        *counts.entry((flips.count_ones(), set)).or_default() += 1;
    }
    counts
}

pub(super) fn run() {
    println!("seed,pairs,source,flips,choice_mask,patterns,valid_hits,valid_answered,balanced_hits,balanced_answered,reversed_hits,reversed_answered");
    for seed in 0..SEEDS {
        let world = 0x4755_4152_4400 + seed * 8;
        let xs = split(seed);
        let (train, rest) = xs.split_at(TRAIN);
        let (validation, held) = rest.split_at(VALID);
        let mut locked = Vec::new();
        for swaps in 0..=3 {
            let pairs = contrasts(train, swaps);
            let table = signatures(&pairs, world + swaps as u64);
            for source in (1..8).chain(9..16) {
                let clean = pack(pairs.iter().map(|&p| target(p, source)));
                locked.push((swaps, source, census(&table, clean)));
            }
        }
        let validation = balanced(validation, seed);
        let neutral = balanced(held, seed);
        let stress = reversed(held);
        let valid = predict(&validation, world + 4);
        let test = predict(&neutral, world + 5);
        let reverse = predict(&stress, world + 6);
        for (swaps, source, counts) in locked {
            for ((flips, choice), patterns) in counts {
                let v = evaluate(choice, &valid, &validation, source);
                let b = evaluate(choice, &test, &neutral, source);
                let r = evaluate(choice, &reverse, &stress, source);
                println!(
                    "{seed},{swaps},{source},{flips},{choice},{patterns},{},{},{},{},{},{}",
                    v.hits, v.answered, b.hits, b.answered, r.hits, r.answered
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
    fn complete_pattern_space_including_high_bits() {
        let all: BTreeSet<_> = patterns().collect();
        assert_eq!(all.len(), 1 + 96 + 4560);
        assert!(all
            .iter()
            .all(|x| x.count_ones() <= LIMIT && *x >> TRAIN == 0));
        assert!(all.contains(&((1 << 63) | (1 << 95))));
        assert!(all.contains(&(1 << 64)));
    }

    #[test]
    fn separation_and_ambiguity_match_the_hamming_bound() {
        let ambiguous = [[1, 96, 4560], [1, 2, 189], [0, 0, 6], [0, 0, 0]];
        for seed in 0..SEEDS {
            let train = &split(seed)[..TRAIN];
            for (swaps, expected) in ambiguous.iter().enumerate() {
                let pairs = contrasts(train, swaps);
                let table = signatures(&pairs, seed);
                for source in (1..8).chain(9..16) {
                    let clean = pack(pairs.iter().map(|&p| target(p, source)));
                    assert_eq!(table[source], clean);
                    // The opposite-time wire differs exactly on swapped rows.
                    assert_eq!(table[source ^ 8] ^ clean, (1 << (2 * swaps)) - 1);
                    for (i, &other) in table.iter().enumerate() {
                        if i % 8 != source % 8 {
                            assert!((other ^ clean).count_ones() > 2 * LIMIT);
                        }
                    }
                    // One representative per distance, with every corruption.
                    if seed == 0 && source == 9 {
                        let mut counts = [0; 3];
                        for ((flips, set), n) in census(&table, clean) {
                            assert_ne!(set & (1 << source), 0);
                            if set.count_ones() > 1 {
                                assert_eq!(set, (1 << 9) | (1 << 1));
                                counts[flips as usize] += n;
                            }
                        }
                        assert_eq!(&counts, expected);
                    }
                }
            }
        }
    }

    #[test]
    fn exceeding_the_assumed_error_budget_can_force_a_wrong_wire() {
        let xs = split(0);
        let table = signatures(&contrasts(&xs[..TRAIN], 3), 0);
        let source = 9;
        let clean = table[source];
        let none = compatible(&table, clean ^ 0b111);
        let wrong = compatible(&table, clean ^ 0b1111);
        assert_eq!(none, 0);
        assert_eq!(wrong, 1 << 1);
        let stress = reversed(&xs[TRAIN + VALID..]);
        let votes = predict(&stress, 1);
        assert_eq!(evaluate(none, &votes, &stress, source), Score::default());
        assert_eq!(
            evaluate(wrong, &votes, &stress, source),
            Score {
                hits: 0,
                answered: 128
            }
        );
    }
}
