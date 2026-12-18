//! `monade-run quick`: a small paired measure for daily work, in seconds where `bench` takes
//! minutes. Every arm learns the same little training text and is measured on the same
//! beginnings of the validation works; only the differences between its rows mean something.
//! The numbers to publish are those of `bench`.

use crate::bench;
use crate::stats::{self, fmt_micro};
use monade_core::mind::{Mind, Reading};
use monade_core::mixer::Levels;
use monade_core::net::Reads;
use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

/// The characters measured of every held-out work.
const HEAD: usize = 8 << 10;
/// The held-out works measured.
const WORKS: usize = 40;

struct Arm {
    name: &'static str,
    net: Reads,
}

const ARMS: [Arm; 7] = [
    Arm {
        name: "mixer",
        net: Reads::Off,
    },
    Arm {
        name: "+ network that reads nothing",
        net: Reads::Nothing,
    },
    Arm {
        name: "+ network, last words",
        net: Reads::Words,
    },
    Arm {
        name: "+ network, last words and thoughts",
        net: Reads::Thoughts,
    },
    Arm {
        name: "+ attention among the words",
        net: Reads::Attention,
    },
    Arm {
        name: "+ words found by the address tree",
        net: Reads::Tree,
    },
    Arm {
        name: "+ found by drawn addresses (control)",
        net: Reads::TreeControl,
    },
];

struct Outcome {
    frozen: Vec<stats::Work>,
    reading: Vec<stats::Work>,
    learn_ms: u128,
    read_ms: u128,
}

fn cost(id: &str, r: &Reading) -> stats::Work {
    stats::Work {
        id: id.to_owned(),
        chars: r.chars,
        cost_q16: r.cost_q16,
    }
}

/// The table of every mind: 256 MB, and from 8 MB of training on 32 bytes for each byte read,
/// up to 2 GB (two minds at a time).
fn memory(bytes: u64) -> u64 {
    bytes.saturating_mul(32).clamp(256 << 20, 2 << 30)
}

fn measure(net: Reads, training: &[String], held: &[(String, String)]) -> Outcome {
    let start = Instant::now();
    let mut m = Mind::with_memory(memory(training.iter().map(|t| t.len() as u64).sum()));
    m.set_levels(Levels::Two);
    m.set_mixer(true);
    m.set_words(true);
    m.set_net(net);
    let mut lessons = bench::Lessons::default();
    for text in training {
        bench::tune_mixer(&mut m, text, bench::TUNE_DEFAULT);
        m.learn_bulk(text);
        lessons.add(&mut m, text.clone());
    }
    lessons.rest(&mut m);
    let learn_ms = start.elapsed().as_millis();
    let frozen = held
        .iter()
        .map(|(id, t)| cost(id, &m.measure_frozen(t)))
        .collect();
    let start = Instant::now();
    let reading = held.iter().map(|(id, t)| cost(id, &m.read(t))).collect();
    Outcome {
        frozen,
        reading,
        learn_ms,
        read_ms: start.elapsed().as_millis(),
    }
}

/// Runs the arms, two at a time; returns the report.
pub fn run(dir: &Path, limit: u64) -> std::io::Result<String> {
    let all = bench::works(dir)?;
    let (mut training, mut bytes) = (Vec::new(), 0u64);
    for w in bench::training(&all) {
        if bytes >= limit {
            break;
        }
        let t = bench::read_text(&w.path)?;
        bytes += t.len() as u64;
        training.push(t);
    }
    let mut works: Vec<_> = all
        .iter()
        .filter(|w| bench::split(w.bucket) == "validation")
        .collect();
    works.sort_by_key(|w| *blake3::hash(format!("held {}", w.id).as_bytes()).as_bytes());
    let mut held = Vec::new();
    for w in works.into_iter().take(WORKS) {
        let text: String = bench::read_text(&w.path)?.chars().take(HEAD).collect();
        held.push((w.id.clone(), text));
    }
    if training.is_empty() || held.is_empty() {
        return Err(std::io::Error::other(
            "the corpus is too small: no training or no validation works",
        ));
    }
    let mut done: Vec<Outcome> = Vec::new();
    for pair in ARMS.chunks(2) {
        let (training, held) = (&training, &held);
        done.extend(std::thread::scope(|s| {
            let runs: Vec<_> = pair
                .iter()
                .map(|a| s.spawn(|| measure(a.net, training, held)))
                .collect();
            runs.into_iter()
                .map(|r| {
                    r.join()
                        .map_err(|_| std::io::Error::other("a worker panicked"))
                })
                .collect::<std::io::Result<Vec<_>>>()
        })?);
    }
    let mut out = format!(
        "quick · {} training works, {} KB · the first {} characters of {} validation works\nbits per character (lower is better), the mind untouched | learning while it reads\n",
        training.len(),
        bytes >> 10,
        HEAD,
        held.len()
    );
    for (i, (a, o)) in ARMS.iter().zip(&done).enumerate() {
        let _ = writeln!(
            out,
            "  {}. {:<36} {} | {}   learned in {} ms, read in {} ms",
            i + 1,
            a.name,
            mean(&o.frozen),
            mean(&o.reading),
            o.learn_ms,
            o.read_ms
        );
    }
    let _ = writeln!(
        out,
        "differences, with their 95 % interval over the works (below 0: the second is better)"
    );
    for (a, b) in [
        (0, 1),
        (0, 2),
        (1, 2),
        (2, 3),
        (3, 4),
        (4, 5),
        (4, 6),
        (6, 5),
    ] {
        let _ = writeln!(
            out,
            "  {:<36} untouched {}\n  {:<36} learning  {}",
            format!("{} → {}", a + 1, b + 1),
            difference(&done[a].frozen, &done[b].frozen)?,
            "",
            difference(&done[a].reading, &done[b].reading)?
        );
    }
    Ok(out)
}

fn mean(works: &[stats::Work]) -> String {
    let chars: i128 = works.iter().map(|w| i128::from(w.chars)).sum();
    let cost: i128 = works.iter().map(|w| i128::from(w.cost_q16)).sum();
    fmt_micro((cost * 1_000_000 / chars.max(1)) >> 16)
}

/// The line of [`stats::compare`] that holds the difference.
fn difference(a: &[stats::Work], b: &[stats::Work]) -> std::io::Result<String> {
    let text = stats::compare(a, b).map_err(std::io::Error::other)?;
    let line = text.lines().find_map(|l| l.strip_prefix("B − A"));
    let line = line.unwrap_or(&text).trim();
    Ok(line
        .replace(" (bootstrap over the works, 2000 rounds)", "")
        .replace("95 % interval ", "")
        .replace("B better", "better"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_grows_with_the_text() {
        assert_eq!(memory(1 << 20), 256 << 20);
        assert_eq!(memory(20 << 20), 640 << 20);
        assert_eq!(memory(1 << 40), 2 << 30);
    }

    #[test]
    fn every_arm_measures_the_same_text() {
        let held = vec![("a".to_owned(), "the cat and the dog and the cat ".repeat(4))];
        let training = vec!["the dog and the cat and the dog ".repeat(20)];
        let done: Vec<Outcome> = ARMS
            .iter()
            .map(|a| measure(a.net, &training, &held))
            .collect();
        for o in &done {
            assert_eq!(o.frozen[0].chars, done[0].frozen[0].chars);
            assert!(difference(&done[0].frozen, &o.frozen)
                .unwrap()
                .contains("bpc"));
        }
    }
}
