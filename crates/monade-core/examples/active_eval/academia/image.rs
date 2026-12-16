//! Fixed-size private images. The version binds the schedule and seeds.
//! As in --curve, each digest must be obtained from the trusted run.
use super::{Checked, Model, Path, World, STAGES};
use std::fs::File;
use std::io::{Read, Write};

const MAGIC: &[u8; 8] = b"ACADEMI\x01";
const SIZE: usize = 12 + 4 * (6 * 72 + 3 * 96);

pub(super) fn encode(step: u32, worlds: &[World; 4]) -> Vec<u8> {
    let mut out = Vec::with_capacity(SIZE);
    out.extend(MAGIC);
    out.extend(step.to_le_bytes());
    for w in worlds {
        for m in w.skills.iter().chain(&w.shuffled) {
            m.encode(&mut out);
        }
        for ids in w.ids {
            out.extend(ids);
        }
    }
    out
}

pub(super) fn decode(bytes: &[u8], hash: blake3::Hash) -> Checked<(u32, [World; 4])> {
    if bytes.len() != SIZE || !bytes.starts_with(MAGIC) || blake3::hash(bytes) != hash {
        return Err("invalid Academia image");
    }
    let step = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    if !STAGES.contains(&step) {
        return Err("unknown stage");
    }
    let mut worlds = std::array::from_fn(|_| World::new());
    let mut at = 12;
    for w in &mut worlds {
        for m in w.skills.iter_mut().chain(&mut w.shuffled) {
            *m = Model::decode(&bytes[at..at + 72])?;
            at += 72;
        }
        if w.skills.iter().map(Model::total).sum::<u64>() != u64::from(step)
            || w.skills
                .iter()
                .zip(&w.shuffled)
                .any(|(a, b)| a.total() != b.total())
        {
            return Err("invalid training counts");
        }
        for ids in &mut w.ids {
            ids.copy_from_slice(&bytes[at..at + 96]);
            if ids
                .iter()
                .enumerate()
                .any(|(i, x)| *x > 2 || ((i >= 48 || i % 2 == 0) && *x != 0))
            {
                return Err("invalid identity evidence");
            }
            at += 96;
        }
    }
    Ok((step, worlds))
}

pub(super) fn write(file: &Path, bytes: &[u8]) -> Checked<()> {
    let mut f = File::create_new(file).map_err(|_| "new Academia file required")?;
    f.write_all(bytes)
        .and_then(|_| f.sync_all())
        .map_err(|_| "Academia write failed")
}
pub(super) fn read(file: &Path, hash: blake3::Hash) -> Checked<(u32, [World; 4])> {
    let mut bytes = Vec::with_capacity(SIZE + 1);
    File::open(file)
        .and_then(|f| f.take((SIZE + 1) as u64).read_to_end(&mut bytes))
        .map_err(|_| "Academia read failed")?;
    decode(&bytes, hash)
}

#[test]
fn restart_and_corruption() {
    let mut worlds = std::array::from_fn(|_| World::new());
    for w in &mut worlds {
        w.study(11, 0, 100).unwrap();
    }
    let bytes = encode(100, &worlds);
    let hash = blake3::hash(&bytes);
    let (_, mut copy) = decode(&bytes, hash).unwrap();
    worlds[0].study(11, 100, 1000).unwrap();
    copy[0].study(11, 100, 1000).unwrap();
    assert!(worlds == copy);
    for i in [7, 8, 12, 20, SIZE - 1] {
        let mut bad = bytes.clone();
        bad[i] ^= 128;
        assert!(decode(&bad, hash).is_err());
        assert!(decode(&bad, blake3::hash(&bad)).is_err());
    }
    assert!(decode(&bytes[1..], hash).is_err());
}
