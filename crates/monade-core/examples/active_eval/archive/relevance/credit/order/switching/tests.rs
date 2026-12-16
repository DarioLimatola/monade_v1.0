use super::*;

#[test]
fn independent_scalar_census() {
    // Collected independently by grouping scalar truth tables by reply.
    for (layout, sizes, survivors, known, yes) in [
        (A, [28704, 1816, 2248], 10368, 116101, 55595),
        (B, [28671, 1794, 2303], 10368, 117248, 56264),
        (C, [31280, 941, 547], 2304, 45170, 20888),
    ] {
        assert_eq!(
            audit(&layout.build().unwrap()).unwrap(),
            Counts {
                sizes,
                survivors,
                known,
                yes
            }
        );
    }
}

#[test]
fn changed_ids_and_changed_votes_are_separate_failures() {
    for layout in PATH {
        let p = layout.build().unwrap();
        let engine = Engine::new(&p, true).unwrap();
        assert_eq!(
            p.units,
            match layout {
                C => 28,
                D => 126,
                _ => 120,
            }
        );
        if layout == C {
            continue;
        }
        let query = Query {
            support: (1 << 27) | (1 << 45),
            obs: observe(1 << 27, u32::MAX),
        };
        let expected = if layout == B { 27 } else { 45 };
        assert_eq!(engine.answer(query).unwrap().0, 1 << expected);
        let (ids, v) = engine
            .answer(Query {
                support: 1 << 9,
                obs: Observations::default(),
            })
            .unwrap();
        assert_eq!(ids, 1 << 9);
        assert_eq!(v.known, u32::MAX);
        assert_eq!(v.yes >> 28 & 1, u32::from(layout != B));
    }
}

#[test]
fn unknown_false_empty_and_out_of_panel() {
    let p = C.build().unwrap();
    let high = 1u128 << 80;
    let both = high | 1;
    for rows in [true, false] {
        let engine = Engine::new(&p, rows).unwrap();
        let ask = |support, seen, raw| {
            engine
                .answer(Query {
                    support,
                    obs: observe(seen, raw),
                })
                .unwrap()
        };
        assert_eq!(
            ask(both, 0, u32::MAX),
            (
                both,
                Vote {
                    known: 0xe9969669,
                    yes: 0x80000000
                }
            )
        );
        assert_eq!(ask(both, 2, !2).0, 1);
        assert_eq!(ask(both, 2, 2).0, high);
        assert_eq!(ask(both, 1 << 31, 0), (0, Vote::default()));
        assert_eq!(ask(p.ids, 1, 0).0, p.ids);
        assert_eq!(ask(0, 0, 0), (0, Vote::default()));
        for support in [1 << 9, 1 << 81, 1 << 127] {
            assert!(engine
                .answer(Query {
                    support,
                    obs: Observations::default()
                })
                .is_err());
        }
        assert!(engine
            .answer(Query {
                support: both,
                obs: Observations { seen: 0, yes: 2 }
            })
            .is_err());
    }
}

#[test]
fn cold_replay_at_each_boundary() {
    let path = timing::visits(8, super::super::FULL).unwrap();
    let mut expected = vec![(0, Vote::default()); 8 * PATH.len()];
    let mut actual = expected.clone();
    timing::sample(&path, false, false, 8, &mut expected).unwrap();
    timing::sample(&path, true, true, 8, &mut actual).unwrap();
    assert_eq!(expected, actual);
}

#[test]
fn ternary_evidence_across_sparse_supports() {
    // All ternary labels on eight widely separated rows, including bit 31.
    // Unknown payload bits cannot affect either lookup.
    for layout in [A, B, C] {
        let p = layout.build().unwrap();
        let rows = Engine::new(&p, true).unwrap();
        let full = Engine::new(&p, false).unwrap();
        for code in 0..3usize.pow(8) {
            let (values, known) = crate::fork::ternary(code, 8);
            let scatter = |byte: u8| {
                [0, 1, 3, 9, 15, 26, 27, 31]
                    .into_iter()
                    .enumerate()
                    .fold(0u32, |m, (i, r)| m | (u32::from(byte >> i & 1) << r))
            };
            let seen = scatter(known);
            let yes = scatter(values);
            for support in [p.ids, p.ids & 0x0001_5555_5555_5555_5555_5555, 1 << 80, 0] {
                let query = Query {
                    support,
                    obs: observe(seen, yes | !seen),
                };
                let result = rows.answer(query).unwrap();
                assert_eq!(
                    result,
                    full.answer(Query {
                        support,
                        obs: Observations { seen, yes }
                    })
                    .unwrap()
                );
                assert_eq!(result.0 & !support, 0);
                if seen != 0 {
                    let less = Query {
                        support,
                        obs: observe(seen & (seen - 1), yes),
                    };
                    assert_eq!(result.0 & !rows.answer(less).unwrap().0, 0);
                }
            }
        }
    }
}
