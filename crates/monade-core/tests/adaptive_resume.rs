//! Exercise the sparse readouts through their public tick and persistence boundary.
use monade_core::{
    atom::input_gates,
    ticks::{
        adaptive::{AdaptiveNetwork, Readout},
        Context, Lanes, Network, Source, Unit, UnitId,
    },
};

const C: Context = Context {
    world: 1,
    episode: 7,
};
const NOW: UnitId = UnitId(999);
const PAST: UnitId = UnitId(3);

fn base(c: Context, delayed: bool) -> Network {
    let source = Unit {
        id: NOW,
        gates: input_gates(),
        inputs: std::array::from_fn(|i| Source::Input(i as u8)),
    };
    let other = Unit {
        id: PAST,
        gates: input_gates(),
        inputs: std::array::from_fn(|i| {
            if delayed {
                Source::Previous(NOW, i as u8)
            } else {
                Source::Current(NOW, i as u8)
            }
        }),
    };
    Network::new(&[source, other], 2, c).unwrap()
}

fn model(ids: &[UnitId]) -> AdaptiveNetwork {
    AdaptiveNetwork::new(base(C, true), ids).unwrap()
}

#[test]
fn sparse_binding_requires_unique_existing_ids_and_fresh_ticks() {
    for ids in [&[][..], &[NOW, NOW], &[UnitId(0)]] {
        assert!(AdaptiveNetwork::new(base(C, true), ids).is_err());
    }
    let mut net = base(C, true);
    net.advance(C, Lanes::default(), 2).unwrap();
    assert!(AdaptiveNetwork::new(net, &[NOW]).is_err());
    let mut sparse = model(&[NOW]);
    assert!(sparse.predict(PAST).is_err());
    assert!(sparse.teach(C, 0, NOW, Some(true)).is_err());
    sparse.advance(C, Lanes::new(0, 255), 2).unwrap();
    assert!(sparse.teach(C, 1, PAST, Some(false)).is_err());
}

#[test]
fn missing_evidence_and_rejected_operations_do_not_train_or_reopen_slots() {
    let mut m = model(&[PAST, NOW]);
    let input = Lanes::new(0, 1);
    let t = m.advance(C, input, 2).unwrap();
    assert_eq!(m.predict(PAST), Ok(None));
    assert_eq!(m.teach(C, t, PAST, Some(false)), Ok(false));
    assert_eq!(m.readout(PAST), Ok(Readout::default()));
    assert_eq!(m.teach(C, t, NOW, None), Ok(false));
    assert_eq!(m.teach(C, t, NOW, Some(true)), Ok(false));
    let before = m.snapshot();
    assert!(m.advance(C, input, 1).is_err());
    for id in [NOW, PAST] {
        assert!(m.teach(C, t, id, Some(false)).is_err());
    }
    assert_eq!(m.snapshot(), before);
    let next = m.advance(C, input, 2).unwrap();
    let before = m.snapshot();
    assert!(m.teach(C, t, NOW, Some(false)).is_err());
    for wrong in [Context { world: 2, ..C }, Context { episode: 0, ..C }] {
        assert!(m.advance(wrong, input, 2).is_err());
        assert!(m.teach(wrong, next, NOW, Some(false)).is_err());
    }
    assert_eq!(m.snapshot(), before);
    assert_eq!(m.teach(C, next, PAST, Some(false)), Ok(true));
    assert_eq!(
        m.readout(PAST),
        Ok(Readout::new([1, 0, 0, 0, 0, 0, 0, 0], -1))
    );
}

#[test]
fn resume_mid_feedback_reproduces_the_uninterrupted_stream() {
    let mut live = model(&[NOW, PAST]);
    let mut resumed = model(&[PAST, NOW]);
    assert_eq!(live.snapshot(), resumed.snapshot());
    for x in 0..=u8::MAX {
        let lanes = Lanes::new(x, x.rotate_left(3) | 1);
        let t = live.advance(C, lanes, 2).unwrap();
        assert_eq!(resumed.advance(C, lanes, 2), Ok(t));
        for id in [NOW, PAST] {
            assert_eq!(resumed.predict(id), live.predict(id));
            let label = Some(x.count_ones() >= 4);
            let changed = live.teach(C, t, id, label).unwrap();
            assert_eq!(resumed.teach(C, t, id, label), Ok(changed));
            if id == NOW && x % 17 == 0 {
                resumed = model(&[PAST, NOW]);
                resumed.restore(&live.snapshot()).unwrap();
                assert!(resumed.teach(C, t, NOW, label).is_err());
            }
        }
        assert_eq!(live.snapshot(), resumed.snapshot());
    }
}

fn resign(bytes: &mut [u8]) {
    let (body, digest) = bytes.split_at_mut(bytes.len() - 32);
    digest.copy_from_slice(blake3::hash(body).as_bytes());
}

#[test]
fn restore_errors_are_atomic_even_with_valid_outer_digest() {
    let mut m = model(&[NOW]);
    let empty = m.snapshot();
    m.advance(C, Lanes::new(7, 255), 2).unwrap();
    m.teach(C, 1, NOW, Some(false)).unwrap();
    let saved = m.snapshot();
    for n in 0..saved.len() {
        assert!(m.restore(&saved[..n]).is_err());
    }
    let mut corrupt = saved.clone();
    corrupt[12] ^= 1;
    assert!(m.restore(&corrupt).is_err());
    // Version, count, stable identity, nonzero initial weight, feedback flag, inner digest.
    for offset in [5, 6, 8, 12, 32, empty.len() - 33] {
        let mut malformed = empty.clone();
        malformed[offset] ^= 2;
        resign(&mut malformed);
        assert!(m.restore(&malformed).is_err());
    }
    for incompatible in [
        model(&[PAST]),
        AdaptiveNetwork::new(base(C, false), &[NOW]).unwrap(),
        AdaptiveNetwork::new(base(Context { episode: 8, ..C }, true), &[NOW]).unwrap(),
    ] {
        assert!(m.restore(&incompatible.snapshot()).is_err());
    }
    assert_eq!(m.snapshot(), saved);
}

#[test]
fn rejected_final_record_cannot_install_an_earlier_head_or_tick() {
    let mut dst = model(&[PAST, NOW]);
    let initial = dst.snapshot();
    let mut src = model(&[NOW, PAST]);
    let mut bare = base(C, true);
    for byte in [13, 31] {
        let lanes = Lanes::new(byte, 255);
        bare.advance(C, lanes, 2).unwrap();
        src.advance(C, lanes, 2).unwrap();
    }
    assert_eq!(src.teach(C, 2, PAST, Some(false)), Ok(true));
    let mut data = src.snapshot();
    assert_eq!(&data[58..data.len() - 32], bare.snapshot());
    data[57] = 2; // second head's flag
    resign(&mut data);
    assert!(dst.restore(&data).is_err());
    assert_eq!(dst.snapshot(), initial);
    let mut overlong = src.snapshot();
    overlong.push(0);
    resign(&mut overlong);
    assert!(dst.restore(&overlong).is_err());
    assert_eq!(dst.snapshot(), initial);
}
