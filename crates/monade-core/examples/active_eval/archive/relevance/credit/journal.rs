//! Private deterministic evidence. Validate schedule and world separately
//! from the digest. No persisted scores or selections are trusted.
use super::{cut, teacher, Checked, Credit, Experiment, Observations};
const HEADER: usize = 12;
const END: usize = HEADER + 12 * 8;
const SIZE: usize = END + 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Protocol {
    Primary,
    Novel,
}

#[derive(Clone)]
pub(super) struct Journal([u8; SIZE]);

impl Journal {
    pub(super) fn generate(keys: [usize; 2], w: usize, protocol: Protocol) -> Self {
        let mut data = [0; SIZE];
        data[..8].copy_from_slice(b"PCREDIT\x01");
        data[8..HEADER].copy_from_slice(&[keys[0] as u8, keys[1] as u8, w as u8, protocol as u8]);
        for c in 0..2 {
            let [p, q] = [keys[c ^ (w & 1)], keys[1 ^ c ^ (w & 1)]];
            let z = (0..9)
                .filter(|x| !keys.contains(x))
                .nth(c)
                .expect("seven outsiders");
            let ids = match protocol {
                Protocol::Primary => [9 * p, 9 * p + 1, 9 * p + 3, 9 * p + 4, 9 * q + 6, 9 * z + 1],
                Protocol::Novel => [9 * p, 9 * p + 1, 9 * p + 3, 9 * q + 4, 9 * z + 1, 9 * z + 3],
            };
            for (j, id) in ids.into_iter().enumerate() {
                let slot = c * 6 + j;
                let start = HEADER + 8 * slot;
                data[start..start + 4]
                    .copy_from_slice(&cut((1024 + 12 * w + slot) as u64).to_le_bytes());
                data[start + 4..start + 8].copy_from_slice(&teacher(id).to_le_bytes());
            }
        }
        let hash = blake3::hash(&data[..END]);
        data[END..].copy_from_slice(hash.as_bytes());
        Self(data)
    }

    pub(super) fn bytes(&self) -> &[u8] {
        &self.0
    }

    pub(super) fn restore(
        bytes: &[u8],
        exp: &Experiment,
        w: usize,
        protocol: Protocol,
    ) -> Checked<[Credit; 2]> {
        if w >= 64 || bytes.len() != SIZE || blake3::hash(&bytes[..END]).as_bytes() != &bytes[END..]
        {
            return Err("invalid journal");
        }
        // Independent expected identity from the experiment protocol.
        let expected = Self::generate(exp.keys, w, protocol);
        if bytes != expected.0 {
            return Err("different evidence or schedule");
        }
        let mut credits = [Credit::default(); 2];
        let mut verified = [0u32; 12];
        for (i, record) in bytes[HEADER..END].chunks_exact(8).enumerate() {
            let seen = u32::from_le_bytes(record[..4].try_into().unwrap());
            let truth = u32::from_le_bytes(record[4..].try_into().unwrap());
            if seen.count_ones() != 8 || verified[..i].contains(&truth) {
                return Err("invalid or duplicate episode");
            }
            verified[i] = truth;
            credits[i / 6].update(
                exp,
                Observations {
                    seen,
                    yes: truth & seen,
                },
                truth,
            )?;
        }
        Ok(credits)
    }
}
