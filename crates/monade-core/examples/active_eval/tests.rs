use super::*;

#[test]
fn shared_fork_matches_the_independent_clean_specification() {
    let t = Table::build().unwrap();
    t.validate().unwrap();
    assert_eq!(t.fixed(), Ok(0xa0aab0ba));
    let mut broken = t;
    for yes in &mut broken.yes {
        *yes &= !2;
        *yes |= (*yes & 1) << 1;
    }
    assert!(broken.fixed().is_err());
    assert!(broken.validate().is_err());
}

#[test]
fn stable_or_hybrid_the_complete_transcript_can_be_identical() {
    let t = Table::build().unwrap();
    for policy in POLICIES {
        let plan = Plan::new(&t, policy).unwrap();
        let same = plan.play(&[], 0, |r| oracle(37, r)).unwrap();
        let changed = plan
            .play(&[], 0, |r| oracle(if r < 16 { 64 } else { 40 }, r))
            .unwrap();
        assert_eq!(changed, same);
        assert_eq!(changed.state.joint(), 1 << 37);
        if matches!(policy, Policy::Challenge | Policy::Blocked) {
            assert_eq!(
                changed.state.ids,
                [(1 << 37) | (1 << 64), (1 << 37) | (1 << 40) | (1 << 43)]
            );
        }
    }
}

#[test]
fn replay_validates_before_advancing_and_never_asks_twice() {
    let t = Table::build().unwrap();
    let plan = Plan::new(&t, Policy::Challenge).unwrap();
    let original = plan.play(&[], 0, |r| oracle(80, r)).unwrap();
    for cut in 0..=BUDGET {
        let mut calls = 0;
        let result = plan
            .play(&original.history[..cut], cut, |r| {
                calls += 1;
                oracle(80, r)
            })
            .unwrap();
        assert_eq!(calls, BUDGET - cut);
        assert_eq!(result, original);
    }
    let mut bad = original.history;
    bad.swap(0, 1);
    assert_eq!(plan.play(&bad, BUDGET, |_| panic!()), Err("replay order"));
    assert_eq!(plan.play(&[], usize::MAX, |_| panic!()), Err("bad cursor"));
    let mut s = State::NEW;
    assert!(s.update(&t, 32, false).is_err());
    assert!(s.update(&t, 0, true).is_err());
    assert_eq!(s, State::NEW);
    s.update(&t, 31, oracle(80, 31)).unwrap();
    let old = s;
    assert!(s.update(&t, 31, false).is_err());
    assert_eq!(s, old);
}

#[test]
fn last_dissent_and_rejection_preserve_both_marginals() {
    let t = Table::build().unwrap();
    let plan = Plan::new(&t, Policy::Challenge).unwrap();
    for left in [31, 58] {
        let ep = plan
            .play(&[], 0, |r| oracle(if r < 16 { left } else { 34 }, r))
            .unwrap();
        let mut s = State::NEW;
        for (n, item) in ep.history.iter().enumerate() {
            s.update(&t, item.row as usize, item.value).unwrap();
            assert_eq!(s.joint() == 0, n >= 12);
            assert_ne!(s.ids[0] & (1 << left), 0);
            assert_ne!(s.ids[1] & (1 << 34), 0);
        }
        assert_eq!(ep.history[12].row, 28);
    }
}

#[test]
fn context_classes_bound_the_worst_case_for_separate_queries() {
    let t = Table::build().unwrap();
    let plan = Plan::new(&t, Policy::Blocked).unwrap();
    for (side, classes) in [(0, 40usize), (1, 79)] {
        let mut functions = std::collections::BTreeSet::new();
        let mut longest = 0;
        for task in 0..81 {
            let ep = plan.play(&[], 0, |r| oracle(task, r)).unwrap();
            let d = ep.history[..usize::from(ep.required)]
                .iter()
                .filter(|o| usize::from(o.row) / 16 == side)
                .count();
            longest = longest.max(d);
            assert_eq!(ep.switches, 1);
            let col = (0..16).fold(0u16, |v, r| {
                v | (u16::from(oracle(task, r + 16 * side)) << r)
            });
            functions.insert(col);
        }
        assert_eq!(functions.len(), classes);
        assert_eq!(longest, classes.next_power_of_two().ilog2() as usize);
    }
}
