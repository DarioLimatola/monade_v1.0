//! Shadow-only prediction of an empirical prefix mode. Only the context
//! reaches the predictor. Labels update counters on training episodes only.
use super::{audit, build, mix64, teacher, Checked, Mode, Panel, ALL, ORIGINAL};
use crate::archive::{truth, Columns};
use std::path::Path;

#[path = "curve/checkpoint.rs"]
mod checkpoint;
#[cfg(test)]
#[path = "curve/tests.rs"]
mod tests;

const STEPS: [u32; 6] = [0, 100, 1_000, 10_000, 100_000, 1_000_000];
const CONTEXTS: usize = 256;
type Counts = [u32; 9];
type Choice = Option<usize>;

fn mode(counts: &Counts) -> Choice {
    let best = counts.iter().copied().max()?;
    let mut keys = counts.iter().enumerate().filter(|(_, n)| **n == best);
    let first = keys.next()?.0;
    (best != 0 && keys.next().is_none()).then_some(first)
}

#[derive(Clone, PartialEq, Eq)]
struct Learner {
    next: u32,
    counts: [Counts; CONTEXTS],
}

impl Learner {
    fn new() -> Self {
        Self {
            next: 0,
            counts: [[0; 9]; CONTEXTS],
        }
    }

    fn observe(&mut self, context: u8, column: u16, table: &Columns) -> Checked<()> {
        if self.next >= STEPS[5] {
            return Err("training exhausted");
        }
        let mut fits = table.iter().enumerate().filter(|(_, t)| **t == column);
        let id = fits.next().ok_or("unmatched training trace")?.0;
        if fits.next().is_some() || id % 3 == 2 {
            return Err("ambiguous or excluded training trace");
        }
        self.counts[usize::from(context)][id / 3] += 1;
        self.next += 1;
        Ok(())
    }

    fn advance(&mut self, stop: u32, table: &Columns) -> Checked<()> {
        if stop < self.next || stop > STEPS[5] {
            return Err("invalid stage");
        }
        while self.next < stop {
            let h = mix64(u64::from(self.next));
            let c = h as u8;
            let source = 3 * target(c, h) + ((h >> 13) & 1) as usize;
            self.observe(c, truth(source), table)?;
        }
        Ok(())
    }

    fn choices(&self) -> [Choice; CONTEXTS] {
        std::array::from_fn(|c| mode(&self.counts[c]))
    }

    fn global(&self) -> Choice {
        let mut totals = [0; 9];
        for row in &self.counts {
            for (n, x) in totals.iter_mut().zip(row) {
                *n += x;
            }
        }
        mode(&totals)
    }
}

// Fixture only. No generator state or program identity enters observe.
fn preferred(c: u8) -> usize {
    (mix64(0x1000_0000 + u64::from(c)) % 9) as usize
}
fn target(c: u8, h: u64) -> usize {
    let offset = if (h >> 8) & 3 == 0 {
        1 + ((h >> 10) & 7) as usize
    } else {
        0
    };
    (preferred(c) + offset) % 9
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Score {
    correct: usize,
    wrong: usize,
    abstain: usize,
}
impl Score {
    fn add(&mut self, choice: Choice, p: usize) {
        match choice {
            None => self.abstain += 1,
            Some(i) if i == p => self.correct += 1,
            _ => self.wrong += 1,
        }
    }
}

fn judge(panel: &Panel, p: usize, k: usize) -> Checked<usize> {
    let y = teacher(p * 9 + 3 * k + 2);
    let mut ids = panel.columns.iter().enumerate().filter(|(_, t)| **t == y);
    let id = ids.next().ok_or("missing held program")?.0;
    if ids.next().is_some() || id / 9 != p {
        return Err("ambiguous held program");
    }
    Ok(id / 9)
}

const ARMS: [&str; 5] = ["context", "swapped", "global", "shift", "balanced"];
fn evaluate(model: &Learner, panel: &Panel) -> Checked<[Score; 5]> {
    // Freeze every guess before the judge constructs a single label.
    let chosen = model.choices();
    let global = model.global();
    let mut scores: [Score; 5] = Default::default();
    for i in 0..1024 {
        let c = i % CONTEXTS;
        let h = mix64(0x3000_0000 + i as u64);
        let p = target(c as u8, h);
        let k = i % 3;
        let label = judge(panel, p, k)?;
        scores[0].add(chosen[c], label);
        scores[1].add(chosen[c ^ 128], label);
        scores[2].add(global, label);
        scores[3].add(chosen[c], judge(panel, (p + 1) % 9, k)?);
    }
    for choice in chosen {
        for p in 0..9 {
            for k in 0..3 {
                scores[4].add(choice, judge(panel, p, k)?);
            }
        }
    }
    if scores[4].wrong != scores[4].correct * 8 {
        return Err("imbalanced null");
    }
    Ok(scores)
}

fn report(mut model: Learner, dir: Option<&Path>) -> Checked<()> {
    let table = audit(ALL, Mode::Expanded, ORIGINAL)?.columns;
    let panel = build(ALL, true)?;
    let mut resumed = model.clone();
    let start = model.next;
    println!("episodes,arm,correct,wrong,abstain,image_blake3");
    for stop in STEPS.into_iter().filter(|n| *n >= start) {
        model.advance(stop, &table)?;
        resumed.advance(stop, &table)?;
        if resumed != model {
            return Err("training continuation mismatch");
        }
        let image = model.encode();
        let digest = blake3::hash(&image);
        resumed = if let Some(dir) = dir {
            let file = dir.join(format!("{stop}.ru"));
            checkpoint::save(&file, &image)?;
            checkpoint::load(&file, digest)?
        } else {
            Learner::restore(&image, digest)?
        };
        let scores = evaluate(&model, &panel)?;
        if resumed != model
            || resumed.choices() != model.choices()
            || evaluate(&resumed, &panel)? != scores
        {
            return Err("frozen checkpoint mismatch");
        }
        for (arm, score) in ARMS.into_iter().zip(scores) {
            println!(
                "{stop},{arm},{},{},{},{digest}",
                score.correct, score.wrong, score.abstain
            );
        }
    }
    Ok(())
}

pub(crate) fn run(dir: Option<&Path>) -> Checked<()> {
    if let Some(path) = dir {
        std::fs::create_dir(path).map_err(|_| "curve output requires a new directory")?;
    }
    report(Learner::new(), dir)
}

pub(crate) fn resume(file: &Path, digest: &str) -> Checked<()> {
    let expected = blake3::Hash::from_hex(digest).map_err(|_| "invalid curve digest")?;
    report(checkpoint::load(file, expected)?, None)
}
