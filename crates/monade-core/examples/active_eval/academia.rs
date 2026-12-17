//! Finite WP5 pilot. The observer sees a skill slot and a supplied cue.
//! Training, frozen evaluation and the composition judge have separate inputs.
use super::Checked;
use monade_core::mix::mix64;
use std::path::Path;
#[path = "academia/adaptive.rs"]
mod adaptive;
#[path = "academia/compose.rs"]
mod compose;
#[path = "academia/growth.rs"]
mod growth;
#[path = "academia/image.rs"]
mod image;
#[path = "academia/programs.rs"]
mod programs;
#[path = "academia/stimuli.rs"]
mod stimuli;
use adaptive::Model;
pub(crate) use compose::robust;
use programs::{primitive, Programs};

const SEEDS: [u64; 4] = [11, 29, 47, 83];
const STAGES: [u32; 12] = [
    0, 100, 1000, 10_000, 100_000, 100_030, 100_300, 550_000, 550_030, 550_300, 900_000, 1_000_000,
];
const ODD: [u8; 4] = [1, 3, 5, 7];

fn teachers(seed: u64, changed: bool) -> [usize; 3] {
    let mut ids: [usize; 9] = std::array::from_fn(|i| i);
    ids.sort_unstable_by_key(|&i| mix64(seed * 16 + i as u64));
    [ids[if changed { 3 } else { 0 }], ids[1], ids[2]]
}

#[derive(Clone, PartialEq, Eq)]
struct World {
    skills: [Model; 3],
    shuffled: [Model; 3],
    // Last observed label by skill, channel and context. Held keys occupy
    // the second disjoint half. 0 denotes no evidence.
    ids: [[u8; 96]; 3],
}

impl World {
    fn new() -> Self {
        Self {
            skills: Default::default(),
            shuffled: Default::default(),
            ids: [[0; 96]; 3],
        }
    }

    fn study(&mut self, seed: u64, from: u32, to: u32) -> Checked<()> {
        if from > to || to > 1_000_000 {
            return Err("invalid stage");
        }
        let a = teachers(seed, false);
        let b = teachers(seed, true);
        for i in from..to {
            let h = mix64((seed << 32) | u64::from(i));
            let slot = match i {
                0..100 => 0,
                100..1000 => 1,
                1000..10_000 => 2,
                _ => (h % 3) as usize,
            };
            let kind = ((h >> 16) % 6) as usize;
            let row = ODD[((h >> 8) & 3) as usize];
            let cue = stimuli::observe(kind, row, h)?;
            let active = if (100_000..550_000).contains(&i) {
                b
            } else {
                a
            };
            let label = primitive(active[slot], row);
            self.skills[slot].observe(cue, label)?;
            self.shuffled[slot].observe(cue ^ 6, label)?;
            self.ids[slot][kind * 8 + row as usize] = 1 + u8::from(label);
        }
        Ok(())
    }

    fn audit(&self, seed: u64, step: u32, t: &Programs) -> Checked<()> {
        let target = teachers(seed, step > 100_000 && step <= 550_000);
        for (slot, &id) in target.iter().enumerate() {
            let m = &self.skills[slot];
            let masks = [
                0x1ff,
                self.shuffled[slot].fits(&t.primitives, true),
                m.fits(&t.primitives, false),
                m.fits(&t.primitives, true),
            ];
            let mut scores = [Score::default(); 6];
            for kind in 0..6 {
                for row in [0u8, 2, 4, 6] {
                    let x = stimuli::observe(
                        kind,
                        row,
                        0x8000_0000_0000_0000
                            | (seed << 16)
                            | ((kind as u64) << 8)
                            | u64::from(row),
                    )?;
                    let exact = match self.ids[slot][48 + kind * 8 + row as usize] {
                        1 => Some(false),
                        2 => Some(true),
                        _ => None,
                    };
                    let guesses = masks.map(|mask| consensus(&t.primitives, mask, x));
                    let y = primitive(id, row);
                    for (s, v) in scores
                        .iter_mut()
                        .zip(guesses.into_iter().chain([m.global(), exact]))
                    {
                        s.record(v, y);
                    }
                }
            }
            for (i, name) in [
                "fresh",
                "shuffled",
                "cumulative",
                "recent",
                "frequency",
                "identity",
            ]
            .iter()
            .enumerate()
            {
                let hits = scores[i];
                let mask = masks.get(i).copied().unwrap_or(0);
                println!(
                    "skill,{seed},{step},{slot},{name},{mask},{},{},{},{}",
                    mask == 1 << id,
                    hits.correct,
                    hits.wrong,
                    hits.skip
                );
            }
        }
        Ok(())
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
struct Score {
    correct: usize,
    wrong: usize,
    skip: usize,
}

impl Score {
    fn record(&mut self, vote: Option<bool>, truth: bool) {
        match vote {
            None => self.skip += 1,
            Some(y) if y == truth => self.correct += 1,
            _ => self.wrong += 1,
        }
    }
}

fn consensus(table: &[u8; 9], mask: u16, row: u8) -> Option<bool> {
    let mut votes = table
        .iter()
        .enumerate()
        .filter(|(i, _)| mask >> i & 1 != 0)
        .map(|(_, col)| col >> row & 1 != 0);
    let first = votes.next()?;
    votes.all(|v| v == first).then_some(first)
}

pub(crate) fn run(save: Option<&Path>, resume: Option<(&Path, &str)>) -> Checked<()> {
    let table = programs::build()?;
    let (mut cursor, mut worlds) = if let Some((file, digest)) = resume {
        image::read(
            file,
            blake3::Hash::from_hex(digest).map_err(|_| "invalid digest")?,
        )?
    } else {
        (0, std::array::from_fn(|_| World::new()))
    };
    if let Some(dir) = save {
        std::fs::create_dir(dir).map_err(|_| "need new Academia directory")?;
    }
    println!(
        "programs,{},{},{}",
        table.units,
        table.columns.len(),
        table.units * 729
    );
    for step in STAGES {
        if step < cursor {
            continue;
        }
        for (w, seed) in worlds.iter_mut().zip(SEEDS) {
            let before = w.skills;
            w.study(seed, cursor, step)?;
            if (step == 1000 && before[0] != w.skills[0])
                || (step == 10_000 && before[..2] != w.skills[..2])
            {
                return Err("inactive skill changed");
            }
        }
        cursor = step;
        let bytes = image::encode(step, &worlds);
        let hash = blake3::hash(&bytes);
        let restored = if let Some(dir) = save {
            let file = dir.join(format!("{step}.pa"));
            image::write(&file, &bytes)?;
            image::read(&file, hash)?
        } else {
            image::decode(&bytes, hash)?
        };
        if restored.0 != step || restored.1 != worlds {
            return Err("state replay mismatch");
        }
        println!("stage,{step},{hash}");
        for (w, seed) in worlds.iter().zip(SEEDS) {
            w.audit(seed, step, &table)?;
            if matches!(step, 10_000 | 100_030 | 550_000 | 550_030 | 1_000_000) {
                let evidence = compose::run(&table, w, seed, step)?;
                evidence.print(seed, step);
                growth::run(&table, &evidence, seed, step)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn held_signatures_are_weaker_than_ids() {
        let t = programs::build().unwrap();
        assert_eq!(consensus(&t.primitives, 0x1ff, 0), Some(false));
        assert_eq!(consensus(&t.primitives, 0x1ff, 6), None);
        for (i, &p) in t.primitives.iter().enumerate() {
            assert!(t.primitives[..i].iter().all(|q| (q ^ p) & 0xaa != 0));
        }
        assert_eq!((t.primitives[1] ^ t.primitives[2]) & 0x55, 0);
    }

    #[test]
    fn an_intermediate_unique_fit_can_be_wrong() {
        let t = programs::build().unwrap();
        let mut m = Model::default();
        for _ in 0..3 {
            for r in ODD {
                m.observe(r, primitive(0, r)).unwrap();
            }
        }
        for _ in 0..2 {
            m.observe(5, primitive(1, 5)).unwrap();
        }
        assert_eq!(m.fits(&t.primitives, true), 1 << 3);
        for _ in 0..2 {
            m.observe(3, primitive(1, 3)).unwrap();
        }
        assert_eq!(m.fits(&t.primitives, true), 1 << 1);
    }
}
