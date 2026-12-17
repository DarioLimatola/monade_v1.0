use super::*;

#[test]
fn every_binary_reply_and_priority_on_the_held_masks() {
    let full = build(ALL, true).unwrap();
    let index = Index::new(&full).unwrap();
    let mut sizes = [0u32; 3];
    let mut probes = [0u32; 10];
    let mut rows = 0u32;
    for seed in 4096..4224 {
        let seen = cut(seed);
        let mut yes = seen;
        loop {
            let obs = Observations { seen, yes };
            let target = obs.fit(&full.columns, FULL);
            let direct = index.intersect(obs);
            assert_eq!(direct.ids, target);
            rows += u32::from(direct.intersections);
            sizes[target.count_ones().min(2) as usize] += 1;
            for (p, count) in probes.iter_mut().enumerate() {
                let scan = index.witness(obs, (p < 9).then_some(p), |_| {}).unwrap();
                assert_eq!(scan.ids, target);
                assert_eq!(
                    u32::from(scan.probes),
                    target.count_ones() + u32::from(scan.intersections)
                );
                assert!(scan.intersections <= direct.intersections);
                *count += u32::from(scan.probes);
            }
            if yes == 0 {
                break;
            }
            yes = (yes - 1) & seen;
        }
    }
    assert_eq!(sizes, [28704, 1816, 2248]);
    assert_eq!(rows, 155244);
    assert_eq!(
        probes,
        [116081, 117355, 117239, 116473, 118699, 118827, 116066, 118384, 118198, 116081]
    );
}

#[test]
fn order_and_source_are_separate() {
    let full = build(ALL, true).unwrap();
    let index = Index::new(&full).unwrap();
    let obs = observe(cut(4141), teacher(8));
    let fixed = index.trace(obs, None).unwrap();
    let credit = index.trace(obs, Some(5)).unwrap();
    assert_eq!(credit.scan.ids, 1 | (1 << 8) | (1 << 45) | (1 << 72));
    assert_eq!(credit.scan, fixed.scan);
    assert_eq!((fixed.pivots[0], credit.pivots[0]), (0, 45));
    for p in 0..9 {
        let seen = cut(4171);
        let a = index.trace(observe(seen, teacher(23)), Some(p)).unwrap();
        let b = index.trace(observe(seen, majority(7)), Some(p)).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.scan.ids, 1 << 23);
    }
    assert_eq!((teacher(23) ^ majority(7)).count_ones(), 18);
}

#[test]
fn high_bits_and_malformed_inputs() {
    let mut full = build(ALL, true).unwrap();
    let index = Index::new(&full).unwrap();
    let obs = observe(cut(4097), teacher(80));
    let t = index.trace(obs, Some(8)).unwrap();
    assert_eq!(t.scan.ids, 1 << 80);
    assert_eq!(&t.pivots[..5], &[72, 76, 79, 80, 53]);
    assert_eq!((full.columns[53] ^ obs.yes) & obs.seen, 1 << 31);
    assert_eq!(
        index.intersect(observe(cut(4096), majority(0))),
        Scan {
            ids: 0,
            probes: 0,
            intersections: 5
        }
    );
    assert_eq!(
        index.trace(Observations::default(), None).unwrap().scan.ids,
        FULL
    );
    assert!(index.trace(obs, Some(9)).is_err());
    assert!(index.trace(Observations { seen: 0, yes: 1 }, None).is_err());
    full.ids ^= 1;
    assert!(Index::new(&full).is_err());
}
