use super::*;

#[test]
fn feedback_is_verified_and_atomic() {
    let mut m = Learner::new();
    let mut table = audit(ALL, Mode::Expanded, ORIGINAL).unwrap().columns;
    assert!(m.observe(7, truth(2), &table).is_err());
    table[1] = table[0];
    assert!(m.observe(7, truth(0), &table).is_err());
    assert!(m == Learner::new());
    m.observe(7, truth(3), &table).unwrap();
    assert_eq!(m.choices()[7], Some(1));
    m.observe(7, truth(6), &table).unwrap();
    assert_eq!(m.choices()[7], None);
    assert_eq!(m.next, 2);
}

#[test]
fn exact_image_or_failure() {
    let mut m = Learner::new();
    let table = audit(ALL, Mode::Expanded, ORIGINAL).unwrap().columns;
    m.advance(100, &table).unwrap();
    let bytes = m.encode();
    let digest = blake3::hash(&bytes);
    assert_eq!(bytes.len(), 9228);
    assert!(Learner::restore(&bytes, digest).unwrap() == m);
    let mut altered = bytes.clone();
    altered[7] ^= 1;
    let mut trailing = bytes.clone();
    trailing.push(0);
    let mut overflow = bytes.clone();
    overflow[12..].fill(255);
    let mut bad_cursor = bytes.clone();
    bad_cursor[8..12].copy_from_slice(&1000u32.to_le_bytes());
    for bad in [
        &bytes[..bytes.len() - 1],
        &trailing,
        &altered,
        &overflow,
        &bad_cursor,
    ] {
        assert!(Learner::restore(bad, blake3::hash(bad)).is_err());
    }
    m.counts.rotate_left(1);
    assert!(Learner::restore(&m.encode(), digest).is_err());
}

#[test]
fn scalar_reference_and_restart() {
    let table = audit(ALL, Mode::Expanded, ORIGINAL).unwrap().columns;
    let panel = build(ALL, true).unwrap();
    let mut m = Learner::new();
    let mut resumed = m.clone();
    // Independent scalar enumeration, frozen before the Rust run.
    for (stop, expected) in STEPS.into_iter().zip([
        [0, 0, 0, 0, 0],
        [185, 143, 32, 149, 59],
        [624, 248, 89, 143, 208],
        [772, 252, 102, 143, 256],
        [772, 252, 102, 143, 256],
        [772, 252, 102, 143, 256],
    ]) {
        m.advance(stop, &table).unwrap();
        resumed.advance(stop, &table).unwrap();
        assert!(m == resumed);
        let bytes = m.encode();
        resumed = Learner::restore(&bytes, blake3::hash(&bytes)).unwrap();
        let scores = evaluate(&resumed, &panel).unwrap();
        let known = m
            .choices()
            .into_iter()
            .enumerate()
            .filter(|(c, p)| *p == Some(preferred(*c as u8)))
            .count();
        assert_eq!(
            [
                scores[0].correct,
                scores[0].wrong,
                scores[1].correct,
                scores[2].correct,
                known
            ],
            expected
        );
        assert_eq!(scores[0].abstain, 1024 - expected[0] - expected[1]);
        if stop >= 10_000 {
            assert_eq!(scores[3].correct, 32);
            assert_eq!(scores[4].correct, 768);
        }
        assert_eq!(resumed.encode(), bytes);
    }
    assert!(resumed.observe(0, truth(0), &table).is_err());
    assert!(resumed.advance(0, &table).is_err());
}
