//! Private deterministic fixture. The version pins the entire teaching
//! schedule. Loading also requires a digest retained outside the image.
use super::{Checked, Learner, Path, CONTEXTS, STEPS};
use std::fs::File;
use std::io::{Read, Write};

const MAGIC: &[u8; 8] = b"P9CURVE\x01";
const SIZE: usize = 8 + 4 + 4 * 9 * CONTEXTS;

impl Learner {
    pub(super) fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(SIZE);
        bytes.extend(MAGIC);
        bytes.extend(self.next.to_le_bytes());
        for n in self.counts.iter().flatten() {
            bytes.extend(n.to_le_bytes());
        }
        bytes
    }

    pub(super) fn restore(bytes: &[u8], expected: blake3::Hash) -> Checked<Self> {
        if bytes.len() != SIZE || !bytes.starts_with(MAGIC) || blake3::hash(bytes) != expected {
            return Err("invalid curve image");
        }
        let mut fields = bytes[8..].chunks_exact(4);
        let mut read = || {
            let b = fields.next().ok_or("short curve field")?;
            Ok::<_, &'static str>(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        };
        let mut model = Self::new();
        model.next = read()?;
        let mut sum = 0u64;
        for n in model.counts.iter_mut().flatten() {
            *n = read()?;
            sum += u64::from(*n);
        }
        if !STEPS.contains(&model.next) || sum != u64::from(model.next) {
            return Err("invalid curve counters");
        }
        Ok(model)
    }
}

pub(super) fn save(file: &Path, bytes: &[u8]) -> Checked<()> {
    let mut out = File::create_new(file).map_err(|_| "cannot create curve image")?;
    out.write_all(bytes)
        .and_then(|_| out.sync_all())
        .map_err(|_| "curve write failed")
}

pub(super) fn load(file: &Path, expected: blake3::Hash) -> Checked<Learner> {
    let mut bytes = Vec::with_capacity(SIZE + 1);
    File::open(file)
        .and_then(|f| f.take((SIZE + 1) as u64).read_to_end(&mut bytes))
        .map_err(|_| "cannot read curve image")?;
    Learner::restore(&bytes, expected)
}
