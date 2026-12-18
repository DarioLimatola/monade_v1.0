//! `monade-run learn`: the saved mind reads the training works of a corpus.
//!
//! Only the training split (never validation, never the sealed test), in the fixed
//! order of [`bench::training`]. Resumable: the works already read are listed in the
//! arena `learned`, saved with the mind under one manifest; a new run goes on from there.
//! Works listed in an exclude list (by [`bench::work_key`]: Wikidata id, else file stem) are
//! never read: the held-out works of another corpus (`bench --write-held`) stay unseen.

use crate::{bench, mindstore};
use monade_core::mind::Mind;
use monade_core::net::Reads;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// The settings of a learning run.
pub struct Settings {
    /// Memory ceiling of the mind, in bytes.
    pub memory: u64,
    /// Stop after so many bytes read in this run (none: all).
    pub limit: Option<u64>,
    /// Save after every so many bytes read.
    pub save_every: u64,
    /// Keys of works never to read ([`bench::work_key`]); empty: none.
    pub exclude: BTreeSet<String>,
    /// Learn for the octal mixer too: the contexts over words go in the table and the mixer
    /// learns on the first so many bytes of every work ([`bench::tune_mixer`]). None: off, the
    /// mind is the one `learn` always made.
    pub tune: Option<u64>,
    /// Give the mind the network beside the contexts ([`Mind::set_net`]) if it has none. A mind
    /// that has it goes on teaching it in any case.
    pub net: Option<Reads>,
}

/// The keys in an exclude list: one per line; blank lines and lines starting with `#` are
/// skipped; spaces around a key are ignored.
pub fn parse_exclude(text: &str) -> BTreeSet<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect()
}

/// The keys in the exclude list `file`, or what went wrong, in words.
pub fn read_exclude(file: &Path) -> Result<BTreeSet<String>, String> {
    std::fs::read(file)
        .map(|b| parse_exclude(&String::from_utf8_lossy(&b)))
        .map_err(|e| format!("cannot read the exclude list {}: {e}", file.display()))
}

/// Live training state. Its mutex covers both the model and the work ledger.
pub struct TrainingMind {
    pub mind: Mind,
    learned: BTreeSet<String>,
    /// The works read, in the order they were read (saved so: `bench --replay-window` replays
    /// the training in its order).
    order: Vec<String>,
    revision: mindstore::Revision,
}

fn parse_learned(bytes: &[u8]) -> Result<BTreeSet<String>, mindstore::MindStoreError> {
    let list = std::str::from_utf8(bytes)
        .map_err(|e| mindstore::MindStoreError::Invalid(format!("invalid work list: {e}")))?;
    Ok(list.lines().map(str::to_owned).collect())
}

impl TrainingMind {
    pub fn load(dir: &Path) -> Result<Self, mindstore::MindStoreError> {
        let checkpoint = mindstore::load_with_learned(dir)?;
        let learned = parse_learned(&checkpoint.learned)?;
        let mut seen = BTreeSet::new();
        let order = String::from_utf8_lossy(&checkpoint.learned)
            .lines()
            .filter(|l| seen.insert(l.to_string()))
            .map(str::to_owned)
            .collect();
        Ok(Self {
            mind: checkpoint.mind,
            learned,
            order,
            revision: checkpoint.revision,
        })
    }

    pub fn save(&mut self, dir: &Path) -> Result<(), mindstore::MindStoreError> {
        let mut text = String::new();
        for id in &self.order {
            text.push_str(id);
            text.push('\n');
        }
        mindstore::save_revision(dir, &self.mind, text.as_bytes(), &mut self.revision)
    }
}

fn read_learned(dir: &Path) -> Result<BTreeSet<String>, mindstore::MindStoreError> {
    parse_learned(&mindstore::load_learned(dir)?)
}

/// How many training works there are and how many the mind in `dir` has read.
pub fn status(corpus: &Path, dir: &Path) -> String {
    let Ok(all) = bench::works(corpus) else {
        return format!("no corpus in {}", corpus.display());
    };
    let count = |s: &str| all.iter().filter(|w| bench::split(w.bucket) == s).count();
    let learned = match read_learned(dir) {
        Ok(ids) => ids,
        Err(e) => return format!("cannot read learned works: {e}"),
    };
    let read = bench::training(&all)
        .iter()
        .filter(|w| learned.contains(&w.id))
        .count();
    format!(
        "corpus {}: {} works · training {} · validation {} · test {} (sealed)\nthe mind in {} has read {read} of {} training works\n",
        corpus.display(),
        all.len(),
        count("training"),
        count("validation"),
        count("test"),
        dir.display(),
        count("training")
    )
}

/// Reads the training works not read yet into the mind; saves as it goes.
/// `progress` receives a line after every work; `stop` ends the run after the current work.
pub fn learn(
    corpus: &Path,
    dir: &Path,
    mind: &Mutex<TrainingMind>,
    s: &Settings,
    progress: &dyn Fn(String),
    stop: &AtomicBool,
) -> Result<String, String> {
    bench::ready(corpus)?;
    let all = bench::works(corpus).map_err(|e| e.to_string())?;
    let training = bench::training(&all);
    let excluded = training
        .iter()
        .filter(|w| s.exclude.contains(&bench::work_key(&w.id)))
        .count();
    let lock = || mind.lock().unwrap_or_else(|p| p.into_inner());
    let todo: Vec<&bench::Work> = {
        let state = lock();
        training
            .into_iter()
            .filter(|w| {
                !state.learned.contains(&w.id) && !s.exclude.contains(&bench::work_key(&w.id))
            })
            .collect()
    };
    if !s.exclude.is_empty() {
        progress(format!(
            "excluded · {excluded} training works skipped (listed in the exclude list of {} ids)",
            s.exclude.len()
        ));
    }
    {
        // A new mind gets the table it will learn into (fixed for its life).
        let mut m = lock();
        if m.mind.stats().units == 0 && m.mind.memory_bytes() < s.memory / 2 {
            m.mind = Mind::with_memory(s.memory);
            if s.tune.is_some() {
                // Units and words: `learn` builds no lexicon, so no plane of concepts.
                m.mind.set_levels(monade_core::mixer::Levels::Two);
            }
        }
        // A mind made with --mixer on (two levels, or a network) is never learned without it:
        // the new works would add no contexts of words and no tuning.
        let made_mixed =
            m.mind.levels() != monade_core::mixer::Levels::One || m.mind.net() != Reads::Off;
        if made_mixed && s.tune.is_none() {
            return Err(
                "this mind was made with --mixer on: use --mixer on again, or a new folder with --mind"
                    .into(),
            );
        }
        // Not saved with the mind: said at every run.
        m.mind.set_mixer(s.tune.is_some());
        m.mind.set_words(s.tune.is_some());
        match (s.net, m.mind.net()) {
            (None, _) => {}
            (Some(want), have) if want == have => {}
            (Some(want), Reads::Off) => {
                if m.mind.stats().units > 0 {
                    progress(
                        "the network is new: it learns from the works read from now on".into(),
                    );
                }
                m.mind.set_net(want);
            }
            _ => return Err("this mind has another kind of network, which is kept: use --net as when it was made, or a new folder with --mind".into()),
        }
    }
    let start = Instant::now();
    let (mut bytes, mut since_save, mut n) = (0u64, 0u64, 0usize);
    let mut lessons = bench::Lessons::default();
    for item in bench::prefetch(&todo) {
        if stop.load(Ordering::Relaxed) || s.limit.is_some_and(|l| bytes >= l) {
            break;
        }
        let (id, text, _) = item.map_err(|e| e.to_string())?;
        let evicted = {
            let mut m = lock();
            bench::tune_mixer(&mut m.mind, &text, s.tune.unwrap_or(0));
            m.mind.learn_bulk(&text);
            if m.learned.insert(id.clone()) {
                m.order.push(id.clone());
            }
            let size = text.len() as u64;
            bytes += size;
            since_save += size;
            lessons.add(&mut m.mind, text);
            m.mind.evicted()
        };
        n += 1;
        let secs = start.elapsed().as_secs().max(1);
        progress(format!(
            "running · {n} of {} works · {} MB · {}.{} MB/s · {evicted} records given way for room · {} s · last: {id}",
            todo.len(),
            bytes >> 20,
            bytes * 10 / (secs << 20) / 10,
            bytes * 10 / (secs << 20) % 10,
            start.elapsed().as_secs()
        ));
        if since_save >= s.save_every {
            lessons.rest(&mut lock().mind);
            lock().save(dir).map_err(|e| e.to_string())?;
            since_save = 0;
        }
    }
    lessons.rest(&mut lock().mind);
    lock().save(dir).map_err(|e| e.to_string())?;
    let (table, evicted) = {
        let m = lock();
        (m.mind.contexts_bytes(), m.mind.evicted())
    };
    let left = todo.len() - n;
    let secs = start.elapsed().as_secs().max(1);
    let skipped = if s.exclude.is_empty() {
        String::new()
    } else {
        format!(" · {excluded} works skipped (excluded)")
    };
    Ok(format!(
        "learned {n} works ({} MB) in {secs} s · {} MB/s · table {} MB · {} records given way for room · {left} works left{skipped}\nmind saved in {}\n",
        bytes >> 20,
        (bytes >> 20) / secs,
        table >> 20,
        evicted,
        dir.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learns_only_training_and_resumes() {
        let base = std::env::temp_dir().join(format!("monade-learn-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let corpus = base.join("corpus");
        std::fs::create_dir_all(&corpus).unwrap();
        for i in 0..40 {
            std::fs::write(
                corpus.join(format!("w{i}.txt")),
                format!("opera {i}: la selva oscura "),
            )
            .unwrap();
        }
        let dir = base.join("mind");
        let mind = Mutex::new(TrainingMind::load(&dir).unwrap());
        let s = Settings {
            memory: 64 << 20,
            limit: None,
            save_every: 1 << 20,
            exclude: BTreeSet::new(),
            tune: None,
            net: None,
        };
        let stop = AtomicBool::new(false);
        let out = learn(&corpus, &dir, &mind, &s, &|_| {}, &stop).unwrap();
        assert!(out.contains("0 works left"), "{out}");
        let all = bench::works(&corpus).unwrap();
        let learned = read_learned(&dir).unwrap();
        assert_eq!(learned.len(), bench::training(&all).len());
        assert!(all
            .iter()
            .filter(|w| bench::split(w.bucket) != "training")
            .all(|w| !learned.contains(&w.id)));
        let again = learn(&corpus, &dir, &mind, &s, &|_| {}, &stop).unwrap();
        assert!(again.starts_with("learned 0 works"), "{again}");
        assert!(status(&corpus, &dir).contains("has read"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn loaded_work_list_follows_the_in_memory_model() {
        let dir = std::env::temp_dir().join(format!("monade-work-list-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut mind = Mind::new();
        mind.learn_bulk("first training item");
        mindstore::save_with(&dir, &mind, b"first.txt\n").unwrap();
        let mut state = TrainingMind::load(&dir).unwrap();
        mind.learn_bulk("a later training item");
        mindstore::save_with(&dir, &mind, b"first.txt\nsecond.txt\n").unwrap();
        assert_eq!(state.learned.len(), 1);
        assert!(state.learned.contains("first.txt"));
        assert_ne!(state.mind.stats().units, mind.stats().units);
        assert!(state
            .save(&dir)
            .unwrap_err()
            .to_string()
            .contains("changed after load"));
        assert_eq!(TrainingMind::load(&dir).unwrap().learned.len(), 2);

        mindstore::save_with(&dir, &mind, &[255]).unwrap();
        assert!(TrainingMind::load(&dir).is_err());
        assert!(read_learned(&dir).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// With the mixer (`--mixer on`) the mixer learns in training, and what it learned is saved:
    /// text of the same kind, never read, costs less than with the weights it was born with.
    #[test]
    fn the_mixer_learns_and_is_saved() {
        let base = std::env::temp_dir().join(format!("monade-learn-mixer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let corpus = base.join("corpus");
        std::fs::create_dir_all(&corpus).unwrap();
        for i in 0..60 {
            std::fs::write(
                corpus.join(format!("w{i}.txt")),
                format!("work {i}: the dark wood and the straight way of voice {i}, ").repeat(12),
            )
            .unwrap();
        }
        let cost = |tune: Option<u64>, net: Option<Reads>| {
            let dir = base.join(format!("mind-{tune:?}-{net:?}"));
            let mind = Mutex::new(TrainingMind::load(&dir).unwrap());
            let s = Settings {
                memory: 64 << 20,
                limit: None,
                save_every: 1 << 20,
                exclude: BTreeSet::new(),
                tune,
                net,
            };
            learn(&corpus, &dir, &mind, &s, &|_| {}, &AtomicBool::new(false)).unwrap();
            let mut m = mindstore::load_with_learned(&dir).unwrap().mind;
            assert_eq!(m.net(), net.unwrap_or(Reads::Off));
            m.set_mixer(true);
            m.set_words(true);
            m.measure_frozen("work 99: the straight way of voice 99 and the dark wood, ")
                .cost_q16
        };
        let some = Some(bench::TUNE_DEFAULT);
        let (born, taught) = (cost(Some(0), None), cost(some, None));
        assert!(taught < born, "{taught} against {born}");
        for net in [Reads::Thoughts, Reads::Attention, Reads::Tree] {
            assert_ne!(
                cost(some, Some(net)),
                taught,
                "the saved network has its say"
            );
        }
        // A mind made with --mixer on is not learned on without it.
        let dir = base.join(format!("mind-{some:?}-None"));
        let mind = Mutex::new(TrainingMind::load(&dir).unwrap());
        std::fs::write(corpus.join("w60.txt"), "work 60: a new work. ".repeat(12)).unwrap();
        let s = Settings {
            memory: 64 << 20,
            limit: None,
            save_every: 1 << 20,
            exclude: BTreeSet::new(),
            tune: None,
            net: None,
        };
        let refused = learn(&corpus, &dir, &mind, &s, &|_| {}, &AtomicBool::new(false));
        assert!(refused.is_err_and(|e| e.contains("--mixer on")));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn exclude_lists() {
        let keys = parse_exclude("Q1\n\n  Q2  \r\n# a note\nInferno\nQ1\n");
        let want: BTreeSet<String> = ["Q1", "Q2", "Inferno"].map(String::from).into();
        assert_eq!(keys, want);
        assert!(read_exclude(Path::new("no-such-exclude-list.txt")).is_err());
    }

    #[test]
    fn excluded_works_are_never_read() {
        let base = std::env::temp_dir().join(format!("monade-exclude-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let corpus = base.join("corpus");
        std::fs::create_dir_all(corpus.join("en")).unwrap();
        std::fs::create_dir_all(corpus.join("de")).unwrap();
        for i in 0..40 {
            std::fs::write(
                corpus.join("en").join(format!("en-Q{i}.txt")),
                format!("work {i}: the dark wood "),
            )
            .unwrap();
        }
        for i in 0..10 {
            std::fs::write(
                corpus.join("de").join(format!("h{i:04}.txt")),
                format!("Werk {i}: der dunkle Wald "),
            )
            .unwrap();
        }
        let all = bench::works(&corpus).unwrap();
        let training = bench::training(&all);
        // Exclude every other training work, by Wikidata id or by stem, plus unknown ids.
        let mut exclude: BTreeSet<String> = training
            .iter()
            .step_by(2)
            .map(|w| bench::work_key(&w.id))
            .collect();
        let skipped = exclude.len();
        exclude.insert("Q999999".into());
        let file = base.join("held.txt");
        let mut text = String::from("# held-out works\n");
        for k in &exclude {
            text.push_str(k);
            text.push('\n');
        }
        std::fs::write(&file, text).unwrap();
        let s = Settings {
            memory: 64 << 20,
            limit: None,
            save_every: 1 << 20,
            exclude: read_exclude(&file).unwrap(),
            tune: None,
            net: None,
        };
        let dir = base.join("mind");
        let mind = Mutex::new(TrainingMind::load(&dir).unwrap());
        let stop = AtomicBool::new(false);
        let lines = Mutex::new(Vec::new());
        let progress = |l: String| lines.lock().unwrap().push(l);
        let out = learn(&corpus, &dir, &mind, &s, &progress, &stop).unwrap();
        assert!(
            out.contains(&format!("{skipped} works skipped (excluded)")),
            "{out}"
        );
        assert!(out.contains("0 works left"), "{out}");
        assert!(lines.lock().unwrap()[0].contains(&format!("{skipped} training works skipped")));
        let learned = read_learned(&dir).unwrap();
        assert_eq!(learned.len(), training.len() - skipped);
        for w in &training {
            let key = bench::work_key(&w.id);
            assert_eq!(
                learned.contains(&w.id),
                !s.exclude.contains(&key),
                "{}",
                w.id
            );
        }
        // Resumed, the excluded works stay unread.
        let again = learn(&corpus, &dir, &mind, &s, &|_| {}, &stop).unwrap();
        assert!(again.starts_with("learned 0 works"), "{again}");
        let _ = std::fs::remove_dir_all(&base);
    }
}
