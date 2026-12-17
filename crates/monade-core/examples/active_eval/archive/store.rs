//! Single-writer experiment in a fresh directory. BLAKE3 checks errors, not authorship.
use super::{
    audit, discover, sources, Checked, Columns, Evidence, Mode, Trace, ALL, MOVED, ORIGINAL,
};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Entry {
    p: usize,
    active: bool,
    evidence: Evidence,
}
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub(super) struct Bank(Vec<Entry>);

#[derive(Clone, Copy)]
pub(super) enum Change {
    Admit(Evidence),
    Sleep(usize),
    Wake(usize),
}

impl Bank {
    pub(super) fn changed(&self, table: &Columns, change: Change) -> Checked<Self> {
        let mut next = self.clone();
        match change {
            Change::Admit(evidence) => {
                if self.0.len() >= 2 {
                    return Err("bank full");
                }
                let p = discover(table, evidence)?;
                let i = next
                    .0
                    .binary_search_by_key(&p, |e| e.p)
                    .err()
                    .ok_or("already present")?;
                next.0.insert(
                    i,
                    Entry {
                        p,
                        active: true,
                        evidence,
                    },
                );
            }
            Change::Sleep(p) | Change::Wake(p) => {
                let e = next
                    .0
                    .iter_mut()
                    .find(|e| e.p == p)
                    .ok_or("missing prefix")?;
                let active = matches!(change, Change::Wake(_));
                if active == e.active {
                    return Err("no change");
                }
                e.active = active;
            }
        }
        Ok(next)
    }
    pub(super) fn mask(&self) -> u16 {
        self.0
            .iter()
            .filter(|e| e.active)
            .fold(0, |m, e| m | (1 << e.p))
    }
    fn adjacent(&self, next: &Self, table: &Columns) -> bool {
        next.0.iter().any(|e| {
            let change = match self.0.iter().find(|old| old.p == e.p) {
                None => Change::Admit(e.evidence),
                Some(_) if e.active => Change::Wake(e.p),
                Some(_) => Change::Sleep(e.p),
            };
            self.changed(table, change).as_ref() == Ok(next)
        })
    }
    pub(super) fn health(&self, table: &Columns) -> Checked<()> {
        // Test latent entries as well, even when both are asleep.
        for e in &self.0 {
            let one = 1 << e.p;
            let shared = audit(one, Mode::Archive(one), MOVED)?;
            let baseline = audit(one, Mode::Expanded, MOVED)?;
            if shared.units >= baseline.units || shared.columns != baseline.columns {
                return Err("no verified fanout gain");
            }
        }
        let deployed = audit(ALL, Mode::Archive(self.mask()), MOVED)?;
        if deployed.columns != *table
            || deployed.units != 81 - 4 * self.mask().count_ones() as usize
        {
            return Err("unhealthy archive");
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug, PartialEq, Eq)]
struct Image {
    generation: u64,
    live: Bank,
    prior: Option<Bank>,
    rolled_back: bool,
}
const MAGIC: &[u8; 8] = b"MP9A\x01\0\0\0";
const MAX: usize = 8 + 8 + 1 + 2 * (1 + 2 * 22) + 32;
const FILE: &str = "archive.p9";

fn take<const N: usize>(r: &mut &[u8]) -> Checked<[u8; N]> {
    let (a, b) = r.split_first_chunk().ok_or("short archive")?;
    *r = b;
    Ok(*a)
}
fn decode_bank(r: &mut &[u8], table: &Columns) -> Checked<Bank> {
    let [n] = take(r)?;
    if n > 2 {
        return Err("bad capacity");
    }
    let mut bank = Bank::default();
    for _ in 0..n {
        let [key, flag] = take(r)?;
        let p = usize::from(key);
        if flag > 1 || bank.0.last().is_some_and(|e| e.p >= p) {
            return Err("noncanonical entry");
        }
        let mut trace = || -> Checked<Trace> {
            Ok(Trace {
                seed: u64::from_le_bytes(take(r)?),
                replies: u16::from_le_bytes(take(r)?),
            })
        };
        let evidence = [trace()?, trace()?];
        if discover(table, evidence)? != p {
            return Err("evidence mismatch");
        }
        bank.0.push(Entry {
            p,
            active: flag == 1,
            evidence,
        });
    }
    Ok(bank)
}

impl Image {
    fn next(&self, table: &Columns, change: Option<Change>) -> Checked<Self> {
        let live = match change {
            Some(c) => self.live.changed(table, c)?,
            None if !self.rolled_back => self.prior.clone().ok_or("no previous bank")?,
            None => return Err("rollback consumed"),
        };
        Ok(Self {
            generation: self
                .generation
                .checked_add(1)
                .ok_or("generation overflow")?,
            live,
            prior: Some(self.live.clone()),
            rolled_back: change.is_none(),
        })
    }
    fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(MAX);
        buf.extend(MAGIC);
        buf.extend(self.generation.to_le_bytes());
        buf.push(u8::from(self.prior.is_some()) + u8::from(self.rolled_back));
        for bank in std::iter::once(&self.live).chain(self.prior.iter()) {
            buf.push(bank.0.len() as u8);
            for e in &bank.0 {
                buf.extend([e.p as u8, u8::from(e.active)]);
                for trace in e.evidence {
                    buf.extend(trace.seed.to_le_bytes());
                    buf.extend(trace.replies.to_le_bytes());
                }
            }
        }
        buf.extend(*blake3::hash(&buf).as_bytes());
        buf
    }
    fn decode(b: &[u8], table: &Columns) -> Checked<Self> {
        if !(50..=MAX).contains(&b.len()) {
            return Err("bad length");
        }
        let (mut r, sum) = b.split_at(b.len() - 32);
        if blake3::hash(r).as_bytes() != sum || &take::<8>(&mut r)? != MAGIC {
            return Err("bad checksum or version");
        }
        let generation = u64::from_le_bytes(take(&mut r)?);
        let [flag] = take(&mut r)?;
        let live = decode_bank(&mut r, table)?;
        let prior = match flag {
            0 if generation == 0 && live.0.is_empty() => None,
            1 | 2 if generation >= u64::from(flag) => {
                let old = decode_bank(&mut r, table)?;
                let (from, to) = if flag == 1 {
                    (&old, &live)
                } else {
                    (&live, &old)
                };
                let min = from.0.len() + from.0.iter().filter(|e| !e.active).count();
                let earliest = min as u64 + u64::from(flag);
                if generation < earliest
                    || !(generation - earliest).is_multiple_of(2)
                    || !from.adjacent(to, table)
                {
                    return Err("invalid transition");
                }
                Some(old)
            }
            _ => return Err("invalid generation or action"),
        };
        if !r.is_empty() {
            return Err("trailing data");
        }
        Ok(Self {
            generation,
            live,
            prior,
            rolled_back: flag == 2,
        })
    }
    fn load(path: &Path, expected: blake3::Hash, table: &Columns) -> Checked<Self> {
        let mut data = Vec::with_capacity(MAX + 1);
        File::open(path)
            .and_then(|f| f.take((MAX + 1) as u64).read_to_end(&mut data))
            .map_err(|_| "archive read")?;
        Self::verify(&data, expected, table)
    }
    fn verify(data: &[u8], expected: blake3::Hash, table: &Columns) -> Checked<Self> {
        if blake3::hash(data) != expected {
            return Err("unexpected archive identity");
        }
        let image = Self::decode(data, table)?;
        image.live.health(table)?;
        if let Some(old) = &image.prior {
            old.health(table)?
        }
        Ok(image)
    }
    fn digest(&self) -> blake3::Hash {
        blake3::hash(&self.encode())
    }

    fn publish(&mut self, dir: &Path, table: &Columns, next: Self) -> Checked<()> {
        let path = dir.join(FILE);
        let stage = dir.join("candidate.tmp");
        let bytes = next.encode();
        let mut file = File::create_new(&stage).map_err(|_| "cannot stage")?;
        let result = (|| {
            file.write_all(&bytes)
                .and_then(|()| file.sync_all())
                .map_err(|_| "stage write")?;
            drop(file);
            let checked = Self::load(&stage, next.digest(), table)?;
            if checked != next {
                return Err("readback mismatch");
            }
            if next.generation != 0 && Self::load(&path, self.digest(), table)? != *self {
                return Err("stale live state");
            }
            fs::rename(&stage, &path).map_err(|_| "archive replace")?;
            *self = checked;
            Ok(())
        })();
        if result.is_err() {
            fs::remove_file(stage).map_err(|_| "stage cleanup")?
        }
        result
    }
    fn report(&self) {
        println!(
            "{},{},{},{},{}",
            self.generation,
            self.live.mask(),
            self.rolled_back,
            self.encode().len(),
            self.digest()
        );
    }
}

pub(crate) fn demo(dir: &Path) -> Checked<()> {
    use Change::*;
    let table = audit(ALL, Mode::Expanded, ORIGINAL)?.columns;
    fs::create_dir(dir).map_err(|_| "a new directory is required")?;
    let mut image = Image::default();
    let a = sources(1, 2);
    let b = sources(7, 0);
    println!("generation,active_mask,rollback,bytes,blake3");
    image.publish(dir, &table, Image::default())?;
    image.report();
    for action in [
        Some(Admit(a)),
        Some(Sleep(1)),
        Some(Admit(b)),
        Some(Sleep(7)),
        Some(Wake(1)),
        Some(Sleep(1)),
        None,
    ] {
        let next = image.next(&table, action)?;
        image.publish(dir, &table, next)?;
        image.report();
    }
    if image.live.mask() != 2 || image.live.0.iter().map(|e| e.evidence).ne([a, b]) {
        return Err("retention failure");
    }
    resume(dir, &image.digest().to_string())
}

pub(crate) fn resume(dir: &Path, digest: &str) -> Checked<()> {
    let table = audit(ALL, Mode::Expanded, ORIGINAL)?.columns;
    let hash = blake3::Hash::from_hex(digest).map_err(|_| "invalid digest")?;
    let image = match Image::load(&dir.join(FILE), hash, &table) {
        Ok(image) => image,
        Err(reason) => {
            let fallback = audit(ALL, Mode::Expanded, MOVED)?;
            if fallback.columns != table {
                return Err("fallback mismatch");
            }
            eprintln!("Verified expanded fallback for all 27 programs. Restore rejected.");
            return Err(reason);
        }
    };
    image.report();
    Ok(())
}

// A trial retains the verified generation for subsequent sleep changes.
// Keep all evidence and serialization details outside the selector.
pub(super) struct Trial(Image);
impl Trial {
    pub(super) fn pair(table: &Columns, a: Evidence, b: Evidence) -> Checked<Self> {
        let image = Image::default()
            .next(table, Some(Change::Admit(a)))?
            .next(table, Some(Change::Admit(b)))?;
        Self::reload(image, table)
    }
    fn reload(image: Image, table: &Columns) -> Checked<Self> {
        let bytes = image.encode();
        let checked = Image::verify(&bytes, image.digest(), table)?;
        if checked != image {
            return Err("trial readback");
        }
        Ok(Self(checked))
    }
    pub(super) fn mask(&self) -> u16 {
        self.0.live.mask()
    }
    pub(super) fn bytes(&self) -> usize {
        self.0.encode().len()
    }
    // A real two-step suspension and reactivation, one change per image.
    // The generation advances even though entries and evidence must return.
    pub(super) fn cycle(
        &mut self,
        table: &Columns,
        dormant: impl FnOnce(u16) -> Checked<()>,
    ) -> Checked<()> {
        let before = &self.0.live;
        let mut staged = Self(self.0.clone());
        for entry in &before.0 {
            if entry.active {
                staged.sleep(table, entry.p)?;
            }
        }
        dormant(staged.mask())?;
        for entry in &before.0 {
            if entry.active {
                staged = Self::reload(staged.0.next(table, Some(Change::Wake(entry.p)))?, table)?;
            }
        }
        if staged.0.live != *before {
            return Err("trial retention failure");
        }
        *self = staged;
        Ok(())
    }
    pub(super) fn sleep(&mut self, table: &Columns, p: usize) -> Checked<()> {
        *self = Self::reload(self.0.next(table, Some(Change::Sleep(p)))?, table)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Change::*;

    fn table() -> Columns {
        audit(ALL, Mode::Expanded, ORIGINAL).unwrap().columns
    }

    #[test]
    fn bounded_state_space_and_rollback() {
        let t = table();
        let mut states = vec![Image::default()];
        let mut accepted = [0; 3];
        let mut i = 0;
        while i < states.len() {
            let state = states[i].clone();
            for p in 0..9 {
                for (j, change) in [Admit(sources(p, 2)), Sleep(p), Wake(p)]
                    .into_iter()
                    .enumerate()
                {
                    if let Ok(next) = state.next(&t, Some(change)) {
                        accepted[j] += 1;
                        assert_eq!(Image::decode(&next.encode(), &t), Ok(next.clone()));
                        let undo = next.next(&t, None).unwrap();
                        assert_eq!(undo.live, state.live);
                        assert_eq!(Image::decode(&undo.encode(), &t), Ok(undo.clone()));
                        assert!(undo.next(&t, None).is_err());
                        if states.iter().all(|old| old.live != next.live) {
                            states.push(next);
                        }
                    }
                }
            }
            i += 1;
        }
        assert_eq!((i, accepted), (163, [153; 3]));
        assert!(Image {
            generation: u64::MAX,
            ..Image::default()
        }
        .next(&t, Some(Admit(sources(0, 0))))
        .is_err());
    }

    #[test]
    fn reject_corruption_even_with_recomputed_checksum() {
        let t = table();
        let mut state = Image::default();
        for change in [Admit(sources(1, 2)), Admit(sources(2, 0)), Sleep(1)] {
            state = state.next(&t, Some(change)).unwrap();
        }
        let b = state.encode();
        assert_eq!(b.len(), MAX);
        assert!(Image::decode(&[0; MAX + 1], &t).is_err());
        for i in 0..MAX {
            assert!(Image::decode(&b[..i], &t).is_err());
            let mut bad = b.clone();
            bad[i] ^= 1;
            assert!(Image::decode(&bad, &t).is_err());
        }
        // Magic/version, generation, history, count, key, status, seed, labels,
        // duplicate prefix, invalid prior, and two individually valid changes.
        for (i, v) in [
            (4, 2),
            (8, 4),
            (16, 3),
            (17, 3),
            (18, 8),
            (19, 2),
            (20, 30),
            (28, b[28] ^ 1),
            (40, 1),
            (62, 3),
            (64, 0),
            (41, 0),
        ] {
            let mut bad = b.clone();
            bad[i] = v;
            let hash = blake3::hash(&bad[..MAX - 32]);
            bad[MAX - 32..].copy_from_slice(hash.as_bytes());
            assert!(Image::decode(&bad, &t).is_err(), "offset {i}");
        }
    }

    #[test]
    fn stale_valid_disk_blocks_commit_after_staging() {
        let dir = std::env::temp_dir().join(format!(
            "pa-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let path = dir.join(FILE);
        fs::create_dir(&dir).unwrap();
        let t = table();
        let mut image = Image::default();
        image.publish(&dir, &t, Image::default()).unwrap();
        for change in [
            Admit(sources(1, 2)),
            Sleep(1),
            Admit(sources(7, 0)),
            Sleep(7),
            Wake(1),
        ] {
            let next = image.next(&t, Some(change)).unwrap();
            image.publish(&dir, &t, next).unwrap();
            assert_eq!(Image::load(&path, image.digest(), &t), Ok(image.clone()));
        }
        let live = image.clone();
        let next = live.next(&t, Some(Sleep(1))).unwrap();
        for bad in [Image::default().encode(), vec![0; MAX + 1]] {
            fs::write(&path, &bad).unwrap();
            assert!(image.publish(&dir, &t, next.clone()).is_err());
            assert_eq!(image, live);
            assert_eq!(fs::read(&path).unwrap(), bad);
            assert!(!dir.join("candidate.tmp").exists());
            assert!(resume(&dir, &live.digest().to_string()).is_err());
        }
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
