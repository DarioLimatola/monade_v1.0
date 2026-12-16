use super::*;

fn experiment(full: &Panel, a: usize, b: usize) -> Experiment<'_> {
    let mask = (1 << a) | (1 << b);
    Experiment {
        keys: [a, b],
        full,
        bank: build(mask, false).unwrap(),
        syntax: build(mask, true).unwrap(),
    }
}

#[test]
fn positive_credit_can_still_lose_twenty_hidden_votes() {
    let full = build(ALL, true).unwrap();
    let exp = experiment(&full, 0, 5);
    let journal = Journal::generate(exp.keys, 22, Protocol::Primary);
    let [_, b] = Journal::restore(journal.bytes(), &exp, 22, Protocol::Primary).unwrap();
    assert_eq!(b.points, [-24, 24]);
    let choice = unique(exp.keys, b.points);
    assert_eq!(choice, Some(5));
    let y = teacher(8);
    let seen = cut(4141);
    let obs = Observations {
        seen,
        yes: y & seen,
    };
    let baseline = exp.decide(ALL, None, obs).unwrap();
    let proposed = exp.decide(ALL, choice, obs).unwrap();
    assert_eq!(baseline.ids, (1 << 0) | (1 << 8) | (1 << 45) | (1 << 72));
    assert_eq!(proposed.ids, 1 << 45);
    assert_eq!(
        utility(proposed.vote, seen, y) - utility(baseline.vote, seen, y),
        -80
    );
    assert_eq!(exp.decide(1, choice, obs).unwrap(), baseline);
    assert_eq!(exp.decide(ALL, Some(7), obs).unwrap(), baseline);
}

#[test]
fn strict_ties_and_no_observation_leakage() {
    assert_eq!(unique([0, 5], [2, 2]), None);
    assert_eq!(unique([0, 5], [-3, 0]), None);
    assert_eq!(unique([0, 5], [1, -1]), Some(0));
    let full = build(ALL, true).unwrap();
    let exp = experiment(&full, 0, 1);
    let log = Journal::generate(exp.keys, 0, Protocol::Primary);
    let credits = Journal::restore(log.bytes(), &exp, 0, Protocol::Primary).unwrap();
    assert_eq!(credits.map(|c| c.points), [[25, -19], [1, 34]]);
    assert_eq!(credits.map(|c| c.counts), [[4, 1], [1, 4]]);
    let seen = cut(4096);
    for id in 0..81 {
        let y = teacher(id);
        let obs = Observations {
            seen,
            yes: y & seen,
        };
        for p in exp.keys {
            let d = exp.decide(ALL, Some(p), obs).unwrap();
            let full_ids = obs.fit(&full.columns, FULL);
            let filtered = full_ids & group(p);
            assert_eq!(d.ids, if filtered == 0 { full_ids } else { filtered });
            assert_eq!(d.local, filtered != 0);
            assert_eq!(d.vote, vote(&full.columns, d.ids));
        }
    }
}

#[test]
fn exact_replay_rejects_resealed_or_substituted_evidence() {
    let full = build(ALL, true).unwrap();
    let exp = experiment(&full, 2, 7);
    let journal = Journal::generate(exp.keys, 9, Protocol::Novel);
    let restore = |bytes: &[u8]| Journal::restore(bytes, &exp, 9, Protocol::Novel);
    let expected = restore(journal.bytes()).unwrap();
    let original = journal.bytes();
    assert_eq!(original.len(), 140);
    for i in 0..original.len() {
        assert!(restore(&original[..i]).is_err());
        let mut bad = original.to_vec();
        bad[i] ^= 1;
        assert!(restore(&bad).is_err());
        if i < 108 {
            let check = blake3::hash(&bad[..108]);
            bad[108..].copy_from_slice(check.as_bytes());
            assert!(restore(&bad).is_err());
        }
    }
    let mut dup = original.to_vec();
    dup.copy_within(12..20, 20);
    let check = blake3::hash(&dup[..108]);
    dup[108..].copy_from_slice(check.as_bytes());
    assert!(restore(&dup).is_err());
    dup.push(0);
    assert!(restore(&dup).is_err());
    for stale in [
        Journal::generate(exp.keys, 10, Protocol::Novel),
        Journal::generate(exp.keys, 9, Protocol::Primary),
        Journal::generate([2, 8], 9, Protocol::Novel),
    ] {
        assert!(restore(stale.bytes()).is_err());
    }
    assert_eq!(restore(original), Ok(expected));
}

#[test]
fn rejected_cycle_does_not_change_live_archive() {
    let table = audit(ALL, Mode::Expanded, ORIGINAL).unwrap().columns;
    let mut trial = Trial::pair(&table, sources(0, 2), sources(1, 2)).unwrap();
    let before = (trial.mask(), trial.bytes());
    let aborted = trial.cycle(&table, |mask| {
        assert_eq!(mask, 0);
        Err("injected abort")
    });
    assert_eq!(aborted, Err("injected abort"));
    assert_eq!((trial.mask(), trial.bytes()), before);
    trial.cycle(&table, |_| Ok(())).unwrap();
    assert_eq!(trial.mask(), before.0);
    assert_eq!(trial.bytes(), 139);
}
