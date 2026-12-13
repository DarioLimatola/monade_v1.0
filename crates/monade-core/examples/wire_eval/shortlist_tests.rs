use super::*;

fn dataset(seed: u64, mode: History, source: usize) -> (Vec<Pair>, Vec<bool>) {
    let rows = training(&split(seed)[..TRAIN], seed, mode);
    let observed = labels(&rows, source, mode);
    (rows, observed)
}

#[test]
fn minority_loss_matches_all_boolean_tables_and_bounds_xor() {
    for seed in 0..2 * SEEDS {
        let (pairs, y) = dataset(seed, History::OneWrong, 9);
        let pilot = sample(seed).map(|i| (pairs[i], y[i]));
        for (wire, loss) in losses(&pilot).into_iter().enumerate() {
            // Independently enumerate the sixteen possible two-input truth tables.
            let oracle = (0u8..16)
                .map(|table| {
                    pilot
                        .iter()
                        .filter(|&&(p, label)| {
                            let x = if wire < 8 { p.now } else { p.prev };
                            let index = (p.now & 1) + 2 * ((x >> (wire % 8)) & 1);
                            (table & (1 << index) != 0) != label
                        })
                        .count()
                })
                .min()
                .unwrap();
            assert_eq!(loss, oracle);
            let actual = pairs
                .iter()
                .zip(&y)
                .filter(|&(&p, &label)| target(p, wire) != label)
                .count();
            assert!(loss <= actual);
        }
    }
}

#[test]
fn pilot_ignores_all_unsampled_data_and_has_no_task_identifier() {
    let mut diagnostic_seeds = Vec::new();
    for seed in 0..2 * SEEDS {
        let indices = sample(seed);
        assert_eq!(
            indices
                .into_iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            PILOT
        );
        let (mut pairs, mut y) = dataset(seed, History::Contrast, 11);
        let before = propose(Arm::Ranked, seed, &pairs, &y);
        for i in 0..TRAIN {
            if !indices.contains(&i) {
                pairs[i] = Pair {
                    now: !pairs[i].now,
                    prev: !pairs[i].prev,
                };
                y[i] = !y[i];
            }
        }
        assert_eq!(propose(Arm::Ranked, seed, &pairs, &y), before);
        if before.diagnostics == 0 {
            for mode in [
                History::Aliased,
                History::Contrast,
                History::OneWrong,
                History::BothWrong,
            ] {
                for source in [3, 11] {
                    let (p, l) = dataset(seed, mode, source);
                    assert_eq!(propose(Arm::Ranked, seed, &p, &l), before);
                }
            }
        } else {
            assert_eq!(before.diagnostics, 1);
            diagnostic_seeds.push(seed);
        }
    }
    assert_eq!(diagnostic_seeds, [0, 7, 8, 9, 16, 22, 23, 26]);
}

#[test]
fn execute_and_score_only_proposals_under_matched_budgets() {
    for mode in HISTORIES {
        let (pairs, y) = dataset(4, mode, 3);
        let votes = predict(&pairs, 3);
        let oracle = fit(&votes, &y);
        let blind = propose(Arm::Blind, 4, &pairs, &y);
        for arm in ARMS {
            let result = select(arm, 4, 8, &pairs, &y);
            let mask = result.proposal.mask;
            let k = if arm == Arm::Full { 16 } else { LIMIT };
            assert_eq!(mask.count_ones() as usize, k);
            assert_eq!(result.episodes, k * TRAIN);
            assert_eq!(result.xor_wires() & !mask, 0);
            let mut episodes = 0;
            let partial = predict_mask(&pairs, 99, mask, &mut episodes);
            assert_eq!(episodes, k * TRAIN);
            assert!(partial.iter().zip(&votes).all(|(&x, &v)| x == v & mask));
            for wire in 0..16 {
                if mask & (1 << wire) == 0 {
                    continue;
                }
                let errors = pairs
                    .iter()
                    .zip(&y)
                    .filter(|&(&p, &label)| target(p, wire) != label)
                    .count();
                assert!(errors >= result.errors);
                assert_eq!(
                    errors == result.errors,
                    result.xor_wires() & (1 << wire) != 0
                );
            }
            if arm == Arm::Charged {
                assert_eq!(mask, blind.mask);
            }
            if matches!(arm, Arm::Paired | Arm::BlindPairs) {
                assert_eq!(mask, mask.rotate_left(8));
            }
            if arm == Arm::Full || result.certified {
                assert_eq!(result.xor_wires(), oracle.top);
                assert_eq!(result.errors, TRAIN - oracle.hits);
            }
            if !matches!(arm, Arm::Ranked | Arm::Paired) {
                assert!(!result.certified);
            }
        }
    }
}

#[test]
fn an_excluded_equal_loss_can_create_a_confidently_wrong_singleton() {
    let (pairs, y) = dataset(4, History::Aliased, 3);
    let full = select(Arm::Full, 4, 1, &pairs, &y);
    let ranked = select(Arm::Ranked, 4, 2, &pairs, &y);
    assert_eq!(full.xor_wires(), (1 << 3) | (1 << 11));
    assert_eq!(ranked.xor_wires(), 1 << 11);
    assert_eq!(ranked.errors, 0);
    assert_eq!(ranked.proposal.bounds.unwrap()[3], 0);
    assert!(!ranked.certified);
    let stress = reversed(&split(4)[TRAIN + VALID..]);
    let votes = predict(&stress, 3);
    assert_eq!(
        evaluate(ranked.xor_wires(), &votes, &stress, 3),
        Score {
            hits: 0,
            answered: 128
        }
    );
    assert_eq!(
        evaluate(full.xor_wires(), &votes, &stress, 3),
        Score::default()
    );
}

#[test]
fn indistinguishable_corrupted_tasks_produce_identical_choices() {
    let (a, y) = dataset(19, History::BothWrong, 4);
    let (b, z) = dataset(19, History::Contrast, 12);
    assert_eq!(a, b);
    assert_eq!(y, z);
    for arm in ARMS {
        assert_eq!(select(arm, 19, 3, &a, &y), select(arm, 19, 77, &b, &z));
    }
}

#[test]
fn exact_recovers_the_missing_tie_and_never_rescores_a_wire() {
    let (pairs, y) = dataset(4, History::Aliased, 3);
    let exact = select(Arm::Exact, 4, 0, &pairs, &y);
    assert_eq!(exact.xor_wires(), (1 << 3) | (1 << 11));
    assert!(exact.certified);
    assert!(exact.episodes > 4 * TRAIN);
    assert_eq!(
        exact.episodes,
        exact.proposal.mask.count_ones() as usize * TRAIN
    );
}

#[test]
fn exact_matches_all_leaders_even_for_unrepresentable_labels() {
    for seed in 0..8 {
        for mode in HISTORIES {
            let (pairs, mut y) = dataset(seed, mode, 1 + seed as usize % 7);
            // Change labels outside the original two-row corruption model.
            for (i, label) in y.iter_mut().enumerate() {
                if mix64((seed << 8) + i as u64) % 3 == 1 {
                    *label = !*label;
                }
            }
            let full = fit(&predict(&pairs, seed), &y);
            let result = select(Arm::Exact, seed, 0, &pairs, &y);
            assert!(result.certified);
            assert_eq!(result.xor_wires(), full.top);
            assert_eq!(result.errors, TRAIN - full.hits);
            assert_eq!(
                result.episodes,
                result.proposal.mask.count_ones() as usize * TRAIN
            );
        }
    }
}

#[test]
fn uninformative_pilot_can_require_the_whole_search() {
    let rows = vec![Pair { now: 0, prev: 0 }; TRAIN];
    let result = select(Arm::Exact, 0, 0, &rows, &[false; TRAIN]);
    assert!(result.certified);
    assert_eq!(result.xor_wires(), u16::MAX);
    assert_eq!(result.episodes, 16 * TRAIN);
}
