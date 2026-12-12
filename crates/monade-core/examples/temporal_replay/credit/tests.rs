use super::*;
use std::collections::BTreeSet;

fn trial(seed: u64, masked: bool) -> Trial {
    Trial {
        seed,
        task: Task::Parity,
        masked,
    }
}

#[test]
fn assignments_and_contexts_are_disjoint_masks_are_balanced() {
    let mut contexts = BTreeSet::new();
    for seed in 0..SEEDS {
        let keys = groups(seed);
        assert_eq!(keys.into_iter().collect::<BTreeSet<_>>().len(), 8);
        for masked in [false, true] {
            let trial = trial(seed, masked);
            let samples = trial.samples(&keys);
            for (abc, group) in keys.into_iter().zip(samples.chunks_exact(GROUP_SIZE)) {
                for pair in group.chunks_exact(2) {
                    assert_ne!(pair[0].target, pair[1].target);
                    let left = &pair[0].episode;
                    let right = &pair[1].episode;
                    assert_eq!(left.at, right.at);
                    for i in 0..TICKS {
                        let (x, m) = left.inputs[i].parts();
                        let (y, n) = right.inputs[i].parts();
                        assert_eq!(m, n);
                        assert_eq!(x ^ y, if i == left.at + 1 { m & 64 } else { 0 });
                    }
                    for row in pair {
                        let e = &row.episode;
                        assert!(contexts.insert((e.context.world, e.context.episode)));
                        assert!((1..=5).contains(&e.at));
                        if !masked {
                            let x = e.inputs[e.at].parts().0;
                            let c = if trial.signal() == 7 {
                                (e.inputs[e.at - 1].parts().0 & 3).count_ones() as u8 % 2
                            } else {
                                (x >> trial.signal()) & 1
                            };
                            assert_eq!((x & 3) | (c << 2), abc);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn shuffled_controls_keep_assignment_labels_together_and_preserve_counts() {
    for seed in 0..SEEDS {
        let mut rows = trial(seed, true).samples(&groups(seed)[..4]);
        let before: Vec<_> = rows.iter().map(|r| r.target).collect();
        let changed = shuffle(seed, &mut rows);
        assert_eq!(
            before.iter().filter(|&&b| b).count(),
            rows.iter().filter(|r| r.target).count()
        );
        assert_eq!(
            changed * GROUP_SIZE,
            rows.iter()
                .zip(before)
                .filter(|(r, b)| r.target != *b)
                .count()
        );
        for group in rows.chunks_exact(GROUP_SIZE) {
            assert!(group
                .chunks_exact(2)
                .all(|p| p[0].target == group[0].target && p[1].target != p[0].target));
        }
    }
}

// One-step scorer independent of Network, substitution and Tensor8. For
// known observations d cancels and the gate is scored against target XOR b XOR d.
#[test]
fn full_training_scores_match_static_reduction_for_every_atom() {
    for seed in 0..6 {
        let rows = trial(seed, false).samples(&groups(seed)[..4]);
        let mut hits = [0; 32];
        for row in &rows {
            let e = &row.episode;
            let prior = (e.inputs[e.at - 1].parts().0 & 3).count_ones() == 1;
            let value = e.inputs[e.at].parts().0;
            let a = value & 1 != 0;
            let b = value & 2 != 0;
            let d = e.inputs[e.at + 1].parts().0 & 64 != 0;
            for (code, hit) in hits.iter_mut().enumerate() {
                let j = code % 8;
                let other = if j == 7 { prior } else { value & (1 << j) != 0 };
                let gate = match code / 8 {
                    0 => a && other,
                    1 => a || other,
                    2 => a != other,
                    _ => !other,
                };
                *hit += usize::from(gate == (row.target ^ b ^ d));
            }
        }
        let result = fit(Arm::Aligned, seed, rows, &mut Cost::default());
        assert_eq!(result.scores.map(|s| s.hits), hits);
    }
}

#[test]
fn actual_cut_preserves_missingness_and_shift_erases_every_intervention() {
    let gates = std::array::from_fn::<_, 32, _>(|i| Atom::from_byte(i as u8).unwrap());
    for row in trial(5, true).samples(&groups(5)) {
        let e = &row.episode;
        let normal = replay(e, Arm::Aligned, gates, &mut Cost::default());
        let cut = replay(e, Arm::Cut, gates, &mut Cost::default());
        let d = lane(e.inputs[e.at + 1], 6);
        for (i, &gate) in gates.iter().enumerate() {
            let oracle = reference(&e.inputs, e.at, gate);
            assert_eq!(normal[i][0], lane(oracle[e.at + 1][1], 6));
            assert_eq!(normal[i][1], normal[0][1]);
            assert_eq!(cut[i][1], normal[i][1]);
            assert_eq!(cut[i][0], normal[i][0].and(d));
        }
    }
}

#[test]
fn matched_replay_costs_and_nulls() {
    for masked in [false, true] {
        let trial = trial(5, masked);
        let keys = groups(5);
        for arm in ARMS {
            let mut cost = Cost::default();
            let fit = fit(arm, 5, trial.samples(&keys[..4]), &mut cost);
            assert_eq!(cost.restores, 32 * 4 * GROUP_SIZE);
            let valid = evaluate(arm, fit.choice, &trial.samples(&keys[4..6]), &mut cost);
            let held = evaluate(arm, fit.choice, &trial.samples(&keys[6..]), &mut cost);
            assert_eq!(cost.prefix_ticks, 3 * 8 * GROUP_SIZE);
            assert_eq!(cost.restores, 32 * 4 * GROUP_SIZE + 4 * GROUP_SIZE);
            assert_eq!(cost.suffix_ticks, 3 * cost.restores);
            assert_eq!((valid.total, held.total), (80, 80));
            if arm == Arm::Shifted {
                assert_eq!(fit.ties, 32);
                assert_eq!(fit.choice, input_gates().0[0]);
            }
            if arm == Arm::Masks {
                assert_eq!(held.hits * 2, held.known);
                assert_eq!(valid.hits * 2, valid.known);
            }
            if masked {
                assert!(held.known < held.total);
            }
        }
    }
}

#[test]
fn reversing_validation_labels_changes_only_correctness() {
    let trial = trial(7, true);
    let keys = groups(trial.seed);
    let mut valid = trial.samples(&keys[4..6]);
    let run = |validation: &[Sample]| {
        let mut cost = Cost::default();
        let fit = fit(
            Arm::Aligned,
            trial.seed,
            trial.samples(&keys[..4]),
            &mut cost,
        );
        let score = evaluate(Arm::Aligned, fit.choice, validation, &mut cost);
        (fit, score)
    };
    let (a, original) = run(&valid);
    for row in &mut valid {
        row.target = !row.target;
    }
    let (b, inverted) = run(&valid);
    assert_eq!(a, b);
    assert_eq!(original.known, inverted.known);
    assert_eq!(original.hits + inverted.hits, original.known);
    assert!(original.known > 0 && original.known < original.total);
}

#[test]
fn context_ids_do_not_predict_and_observed_overlap_is_explicit() {
    let gates = std::array::from_fn::<_, 32, _>(|i| Atom::from_byte(i as u8).unwrap());
    for masked in [false, true] {
        let mut overlaps = 0;
        for seed in 0..SEEDS {
            let study = trial(seed, masked);
            let keys = groups(seed);
            let seen: BTreeSet<_> = study
                .samples(&keys[..4])
                .iter()
                .map(|r| observation(&r.episode, Arm::Aligned))
                .collect();
            for mut row in study.samples(&keys[6..]) {
                let e = &mut row.episode;
                assert!(e.context.world >= 2);
                overlaps += usize::from(seen.contains(&observation(e, Arm::Aligned)));
                if seed == 5 {
                    let before = replay(e, Arm::Aligned, gates, &mut Cost::default());
                    e.context = Context {
                        world: 50,
                        episode: 0,
                    };
                    assert_eq!(replay(e, Arm::Aligned, gates, &mut Cost::default()), before);
                }
            }
        }
        // Independent count: 50 pairs differ at one hidden bit, four views per pair.
        assert_eq!(overlaps, if masked { 200 } else { 0 });
    }
}
