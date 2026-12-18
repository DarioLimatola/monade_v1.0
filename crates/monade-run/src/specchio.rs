//! Specchio, the interface of the Monade: one page served **on this computer only**
//! (127.0.0.1). It reads, predicts, sleeps, shows the mind, learns from the corpus,
//! runs the crawler, the checks and the bench.
//!
//! Every answer is built by [`Specchio::handle`], so it can be tested without a server;
//! [`serve`] only moves bytes. Commands are accepted only as POST with the header
//! `X-Monade: 1`, which a page of another site cannot send here (the browser blocks
//! it), and only when the `Host` is this computer (no DNS rebinding). Long work runs
//! as one background job at a time, shown at the bottom of the page.

use crate::learn::TrainingMind;
use crate::{bench, learn, mindstore};
use std::io::{BufRead as _, Read as _};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

/// Default port.
pub const PORT: u16 = 8088;
/// Largest body accepted (a pasted text): 16 MB.
const MAX_BODY: u64 = 16 << 20;

/// One answer: status, type, body.
#[derive(Debug, PartialEq, Eq)]
pub struct Reply {
    /// HTTP status code.
    pub status: u16,
    /// Content type.
    pub content_type: &'static str,
    /// The body.
    pub body: String,
}

fn text(status: u16, body: String) -> Reply {
    Reply {
        status,
        content_type: "text/plain; charset=utf-8",
        body,
    }
}

fn json(body: String) -> Reply {
    Reply {
        status: 200,
        content_type: "application/json; charset=utf-8",
        body,
    }
}

/// The index 0..512 of a concept address, the most general digit first (`d0 * 64 + d1 * 8 + d2`).
fn concept_index(a: u16) -> usize {
    let a = usize::from(a);
    (a & 7) * 64 + ((a >> 3) & 7) * 8 + ((a >> 6) & 7)
}

/// The geometry of two D34 coordinates on the selected axes, as JSON (body: `A`, `B` and
/// the axes, one per line; `A` and `B` are 8 octal digits, the axes 8 bits `0`/`1`, `D0` first).
pub fn geometry_json(body: &str) -> String {
    use monade_core::geometry;
    use monade_core::vector::Address;
    let mut lines = body.lines().map(str::trim);
    let addr = |s: Option<&str>| -> Option<Address> {
        let d: Vec<u8> = s?
            .bytes()
            .filter(|b| !b.is_ascii_whitespace())
            .map(|b| b.wrapping_sub(b'0'))
            .collect();
        Address::from_digits(d.try_into().ok()?).ok()
    };
    let (Some(a), Some(b)) = (addr(lines.next()), addr(lines.next())) else {
        return r#"{"error":"A and B need 8 octal digits (0-7) each"}"#.into();
    };
    let axes = lines
        .next()
        .unwrap_or("11111111")
        .bytes()
        .take(8)
        .enumerate()
        .fold(0u8, |m, (i, c)| if c == b'1' { m | 1 << i } else { m });
    let d = geometry::distances(a, b, axes);
    let mask = geometry::project(Address::from_bits(a.bits() ^ b.bits()), axes);
    let mut near = 0u32;
    geometry::one_axis_neighborhood(a, axes, |_| near += 1);
    let mut balls = Vec::new();
    for r in 0..=3u8 {
        let mut n = 0u32;
        let _ = geometry::bit_neighborhood(a, axes, r, |_| n += 1);
        balls.push(n);
    }
    let mut reversed = [0u8; 8];
    for (i, x) in reversed.iter_mut().enumerate() {
        *x = 7 - i as u8;
    }
    let back = geometry::xor_mask(geometry::xor_mask(a, mask.bits()).unwrap_or(a), mask.bits());
    serde_json::json!({
        "a": a.digits(), "b": b.digits(), "axes": axes,
        "projected_a": geometry::project(a, axes).digits(),
        "xor": mask.digits(),
        "a_xor_twice": back.map(|x| x == a),
        "reversed_a": geometry::permute(a, reversed).map(|x| x.digits()),
        "bits": d.bits, "axes_differ": d.axes, "manhattan": d.manhattan,
        "squared_euclidean": d.squared_euclidean,
        "one_axis_neighbours": near, "bit_balls": balls,
    })
    .to_string()
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// The background job: one at a time.
#[derive(Default)]
struct Job {
    name: String,
    text: String,
    running: bool,
}

/// Whether the `Host` header names this computer on `port` (against DNS rebinding).
pub fn host_ok(host: Option<&str>, port: u16) -> bool {
    host.is_some_and(|h| h == format!("127.0.0.1:{port}") || h == format!("localhost:{port}"))
}

/// A path pasted from Windows: spaces and quotes ("Copy as path") removed.
pub fn clean_path(s: &str) -> PathBuf {
    let t = s.trim();
    let t = t
        .strip_prefix('"')
        .and_then(|x| x.strip_suffix('"'))
        .or_else(|| t.strip_prefix('\'').and_then(|x| x.strip_suffix('\'')))
        .unwrap_or(t);
    PathBuf::from(t.trim())
}

/// The state of the interface: the mind in memory, the job, and where things are.
pub struct Specchio {
    /// Folder of point 0 and the specifications.
    pub dir: PathBuf,
    /// Folder of the runs of `check`.
    pub runs: PathBuf,
    /// Folder of the mind.
    pub mind_dir: PathBuf,
    /// The corpus (made by `tools library export`).
    pub corpus: PathBuf,
    mind: Arc<Mutex<TrainingMind>>,
    job: Arc<Mutex<Job>>,
    stop: Arc<AtomicBool>,
    child: Arc<Mutex<Option<Child>>>,
}

impl Specchio {
    /// Loads the mind (a new one if none is saved).
    pub fn new(
        dir: PathBuf,
        runs: PathBuf,
        mind_dir: PathBuf,
        corpus: PathBuf,
    ) -> Result<Specchio, mindstore::MindStoreError> {
        let mind = TrainingMind::load(&mind_dir)?;
        Ok(Specchio {
            dir,
            runs,
            mind_dir,
            corpus,
            mind: Arc::new(Mutex::new(mind)),
            job: Arc::new(Mutex::new(Job::default())),
            stop: Arc::new(AtomicBool::new(false)),
            child: Arc::new(Mutex::new(None)),
        })
    }

    /// Reads and answers with the mixer instead of the vote; what is learned later teaches it.
    pub fn use_mixer(&self, on: bool) {
        let mut m = lock(&self.mind);
        m.mind.set_mixer(on);
        m.mind.set_words(on);
    }

    fn save(&self) -> String {
        match lock(&self.mind).save(&self.mind_dir) {
            Ok(()) => format!("mind saved in {}", self.mind_dir.display()),
            Err(e) => format!("NOT SAVED: {e}"),
        }
    }

    fn cli(&self, args: &[&str]) -> String {
        let mut v: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        v.extend(["--dir".into(), self.dir.display().to_string()]);
        if args.first() == Some(&"check") {
            v.extend(["--runs".into(), self.runs.display().to_string()]);
        }
        match crate::run(&v, &crate::now()) {
            Ok(s) => s,
            Err(e) => e.to_string(),
        }
    }

    fn stats(&self) -> String {
        let guard = lock(&self.mind);
        let m = &guard.mind;
        let (st, life, mem) = (m.stats(), m.life(), m.memory_bytes());
        format!(
            "units     {}\ncontexts  {}\nlinks     {}  (score 1: {} · 2-3: {} · 4-15: {} · 16-63: {} · 64-253: {} · 254: {})\nscars     {}\nsleeps    {}\nread      {} characters · {}.{:03} bits per character\nmemory    about {} MB\nfolder    {}\n",
            st.units,
            st.contexts,
            st.links,
            st.bands[0],
            st.bands[1],
            st.bands[2],
            st.bands[3],
            st.bands[4],
            st.bands[5],
            st.scars,
            st.sleeps,
            life.chars,
            life.milli_bpc() / 1000,
            life.milli_bpc() % 1000,
            mem >> 20,
            self.mind_dir.display()
        )
    }

    fn read(&self, t: &str) -> String {
        let r = lock(&self.mind).mind.read(t);
        format!(
            "{} characters · {} units ({} new) · {}.{:03} bits per character · first choice right {}‰\n{}\n",
            r.chars,
            r.units,
            r.novel,
            r.milli_bpc() / 1000,
            r.milli_bpc() % 1000,
            (r.hits * 1000).checked_div(r.units).unwrap_or(0),
            self.save()
        )
    }

    /// Body: first line the length of the continuation, then the prompt.
    fn predict(&self, body: &str) -> String {
        let (first, prompt) = body.split_once('\n').unwrap_or(("24", body));
        let n = first.trim().parse::<usize>().unwrap_or(24).min(400);
        crate::talk::prediction(&lock(&self.mind).mind, prompt, n)
    }

    /// The state of the mind as JSON, for the tiles and the bar of the bands.
    fn stats_json(&self) -> String {
        let guard = lock(&self.mind);
        let m = &guard.mind;
        let (st, life) = (m.stats(), m.life());
        serde_json::json!({
            "units": st.units, "contexts": st.contexts, "links": st.links,
            "bands": st.bands, "scars": st.scars, "sleeps": st.sleeps,
            "chars": life.chars, "milli_bpc": life.milli_bpc(),
            "memory_mb": m.memory_bytes() >> 20,
            "folder": self.mind_dir.display().to_string(),
        })
        .to_string()
    }

    /// The last run of `check` as JSON (read from `runs`, nothing is run here).
    fn checks_json(&self) -> String {
        let last = std::fs::read_dir(&self.runs).ok().and_then(|d| {
            d.filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.join("results.jsonl").is_file())
                .max_by(|a, b| a.file_name().cmp(&b.file_name()))
        });
        let Some(dir) = last else {
            return r#"{"run":null,"checks":[]}"#.into();
        };
        let meta = std::fs::read_to_string(dir.join("run.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .unwrap_or(serde_json::Value::Null);
        let checks: Vec<serde_json::Value> = std::fs::read_to_string(dir.join("results.jsonl"))
            .unwrap_or_default()
            .lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect();
        serde_json::json!({ "run": meta, "checks": checks }).to_string()
    }

    /// As [`Specchio::predict`], as JSON: the candidates and the continuation unit by unit.
    fn predict_json(&self, body: &str) -> String {
        let (first, prompt) = body.split_once('\n').unwrap_or(("24", body));
        let n = first.trim().parse::<usize>().unwrap_or(24).min(400);
        let guard = lock(&self.mind);
        let cands: Vec<serde_json::Value> = guard
            .mind
            .predict(prompt)
            .into_iter()
            .map(|c| serde_json::json!({"unit": c.unit, "order": c.order, "count": c.count, "permille": c.permille}))
            .collect();
        let cont: Vec<serde_json::Value> = guard
            .mind
            .continue_units(prompt, n)
            .into_iter()
            .map(|(u, o)| serde_json::json!([u, o]))
            .collect();
        serde_json::json!({
            "prompt": prompt, "candidates": cands, "continuation": cont,
            "max_order": monade_core::mind::MAX_ORDER,
        })
        .to_string()
    }

    /// The concepts of the mind as JSON: the words per octal address (3 digits, the most
    /// general first) and the 6 most frequent words of each address.
    fn concepts_json(&self) -> String {
        use monade_core::concepts::NONE;
        let guard = lock(&self.mind);
        let lex = guard.mind.concepts();
        let mut counts = vec![0u64; 512];
        let mut words: Vec<Vec<&str>> = vec![Vec::new(); 512];
        for (w, a) in lex.entries() {
            if a == NONE {
                continue;
            }
            let i = concept_index(a);
            counts[i] += 1;
            if words[i].len() < 6 {
                words[i].push(w);
            }
        }
        serde_json::json!({ "words": lex.len(), "by_ending": lex.by_ending(), "counts": counts, "top": words })
            .to_string()
    }

    /// The concept of one word (by its ending, for a rare word) as JSON.
    fn concept_of(&self, word: &str) -> String {
        let word = word.trim();
        let guard = lock(&self.mind);
        let lex = guard.mind.concepts();
        let a = lex.get(word);
        if a == monade_core::concepts::NONE {
            return serde_json::json!({ "word": word, "index": null }).to_string();
        }
        serde_json::json!({ "word": word, "index": concept_index(a), "own": lex.has(word) })
            .to_string()
    }

    fn job_text(&self) -> String {
        let j = lock(&self.job);
        if j.name.is_empty() {
            "no job yet".into()
        } else {
            format!(
                "{} · {}\n{}",
                j.name,
                if j.running { "running" } else { "done" },
                j.text
            )
        }
    }

    /// Starts `work` in the background as job `name`, unless a job is running.
    fn spawn(
        &self,
        name: &str,
        work: impl FnOnce(Arc<Mutex<Job>>) -> String + Send + 'static,
    ) -> String {
        {
            let mut j = lock(&self.job);
            if j.running {
                return format!("busy: {} is running; wait or press Stop", j.name);
            }
            *j = Job {
                name: name.into(),
                text: "started".into(),
                running: true,
            };
        }
        self.stop.store(false, Ordering::Relaxed);
        let job = Arc::clone(&self.job);
        let worker = std::thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    work(Arc::clone(&job))
                }));
                let mut j = lock(&job);
                j.text = result.unwrap_or_else(|_| "job failed: worker panicked".into());
                j.running = false;
            });
        if let Err(e) = worker {
            let mut j = lock(&self.job);
            j.running = false;
            j.text = format!("could not start {name}: {e}");
            return j.text.clone();
        }
        format!("{name} started")
    }

    fn job_readfile(&self, body: &str) -> String {
        let path = clean_path(body);
        if !path.is_file() {
            let shown = std::fs::canonicalize(&path).unwrap_or(path.clone());
            return format!(
                "no file at {} (paste the full path, e.g. D:\\monade-data\\corpus\\it\\it-Q1.txt)",
                shown.display()
            );
        }
        let mind = Arc::clone(&self.mind);
        let dir = self.mind_dir.clone();
        self.spawn("read file", move |_| {
            // .txt.zst works of the corpus are decompressed (before: read as bytes, 16 bpc of noise).
            let text = match bench::read_text(&path) {
                Ok(t) => t,
                Err(e) => return format!("cannot read {}: {e}", path.display()),
            };
            // By pieces of about 1 MB cut at a line end, so that the other rooms are not kept waiting.
            let mut r = monade_core::mind::Reading::default();
            let mut rest: &str = &text;
            while !rest.is_empty() {
                let mut cut = rest.len().min(1 << 20);
                while !rest.is_char_boundary(cut) {
                    cut -= 1;
                }
                if cut < rest.len() {
                    cut = rest[..cut].rfind('\n').map_or(cut, |i| i + 1);
                }
                let x = lock(&mind).mind.read(&rest[..cut]);
                r.chars += x.chars;
                r.units += x.units;
                r.novel += x.novel;
                r.cost_q16 += x.cost_q16;
                rest = &rest[cut..];
            }
            let saved = lock(&mind).save(&dir)
                .map_or_else(|e| format!("NOT SAVED: {e}"), |()| "saved".into());
            format!(
                "{}: {} characters · {} units ({} new) · {}.{:03} bits per character · mind {saved}",
                path.display(),
                r.chars,
                r.units,
                r.novel,
                r.milli_bpc() / 1000,
                r.milli_bpc() % 1000
            )
        })
    }

    /// Library › Learn: the first line the table in GB (a new mind), the second the flags of
    /// `learn` for a new mind. A new mind gets the whole training (as `learn`); a mind that
    /// exists reads the training works not read yet.
    fn job_learn(&self, body: &str) -> String {
        let mut lines = body.lines();
        let gb = lines
            .next()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(3)
            .clamp(1, 12);
        let flags = lines.next().unwrap_or("").to_string();
        let (mind, dir, corpus, stop) = (
            Arc::clone(&self.mind),
            self.mind_dir.clone(),
            self.corpus.clone(),
            Arc::clone(&self.stop),
        );
        if let Err(e) = bench::ready(&corpus) {
            return e;
        }
        let new = lock(&mind).mind.stats().units == 0;
        if new {
            let s = match crate::specchio_learn_settings(&flags, gb, &dir) {
                Ok(s) => s,
                Err(e) => return format!("learn flags: {e}"),
            };
            return self.spawn("learn", move |_| {
                let out = match bench::run(&corpus, &s) {
                    Ok(out) => out,
                    Err(e) => return format!("learn failed: {e}"),
                };
                match TrainingMind::load(&dir) {
                    Ok(m) => {
                        let on = lock(&mind).mind.mixer();
                        *lock(&mind) = m;
                        lock(&mind).mind.set_mixer(on);
                        lock(&mind).mind.set_words(on);
                        out
                    }
                    Err(e) => format!("{out}the new mind cannot be loaded: {e}"),
                }
            });
        }
        if !flags.trim().is_empty() {
            return "the flags are for a new mind: this one exists and goes on reading".into();
        }
        self.spawn("learn", move |job| {
            let made_mixed = {
                let m = lock(&mind);
                m.mind.levels() != monade_core::mixer::Levels::One
                    || m.mind.net() != monade_core::net::Reads::Off
            };
            let s = learn::Settings {
                memory: gb << 30,
                limit: None,
                save_every: 2 << 30,
                exclude: std::collections::BTreeSet::new(),
                tune: made_mixed.then_some(bench::TUNE_DEFAULT),
                net: None,
            };
            let progress = |line: String| lock(&job).text = line;
            learn::learn(&corpus, &dir, &mind, &s, &progress, &stop).unwrap_or_else(|e| e)
        })
    }

    /// Bench: the saved mind measured on the held-out works of the corpus (first line; empty:
    /// the default), with the flags of `bench --mind` (second line); the mind is not touched.
    fn job_bench(&self, body: &str) -> String {
        let mut lines = body.lines();
        let corpus = lines
            .next()
            .map(clean_path)
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| self.corpus.clone());
        let flags = lines.next().unwrap_or("");
        if let Err(e) = bench::ready(&corpus) {
            return e;
        }
        if !mindstore::exists(&self.mind_dir) {
            return format!(
                "no mind saved in {}: Library › Learn first",
                self.mind_dir.display()
            );
        }
        let s = match crate::specchio_bench_settings(flags, &self.mind_dir) {
            Ok(s) => s,
            Err(e) => return format!("bench flags: {e}"),
        };
        self.spawn("bench", move |_| match bench::run(&corpus, &s) {
            Ok(out) => out,
            Err(e) => format!("bench failed: {e}"),
        })
    }

    /// Runs the Python tools (needs uv), showing their output as it comes.
    fn job_tools(&self, name: &str, args: &[&str]) -> String {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let child_slot = Arc::clone(&self.child);
        self.spawn(name, move |job| {
            let mut child = match crate::uv(&args)
                .env("PYTHONUNBUFFERED", "1")
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
            {
                Ok(c) => c,
                Err(e) => {
                    return format!(
                        "cannot start uv ({e}). Install it in PowerShell:\npowershell -ExecutionPolicy ByPass -c \"irm https://astral.sh/uv/install.ps1 | iex\"\nthen restart Specchio. Tools folder: {}",
                        crate::tools_dir().display()
                    )
                }
            };
            let out = child.stdout.take();
            let mut err = child.stderr.take();
            *lock(&child_slot) = Some(child);
            let mut all = String::new();
            if let Some(out) = out {
                for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                    all.push_str(&line);
                    all.push('\n');
                    let tail: Vec<&str> = all.lines().rev().take(40).collect();
                    lock(&job).text = tail.into_iter().rev().collect::<Vec<_>>().join("\n");
                }
            }
            let mut e = String::new();
            if let Some(err) = err.as_mut() {
                let _ = err.read_to_string(&mut e);
            }
            let status = lock(&child_slot).take().and_then(|mut c| c.wait().ok());
            let tail: Vec<&str> = all.lines().rev().take(60).collect();
            format!(
                "{}\n{e}{}",
                tail.into_iter().rev().collect::<Vec<_>>().join("\n"),
                status.map_or("stopped".into(), |s| format!("ended: {s}"))
            )
        })
    }

    fn stop_job(&self) -> String {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(c) = lock(&self.child).as_mut() {
            let _ = c.kill();
        }
        "stop asked: the job ends after the current work (learning saves first)".into()
    }

    /// The answer to one request. `allowed` is true for a POST marked `X-Monade: 1`
    /// from this computer.
    pub fn handle(&self, path: &str, body: &str, allowed: bool) -> Reply {
        let ok = |b: String| text(200, b);
        match path {
            "/" => Reply {
                status: 200,
                content_type: "text/html; charset=utf-8",
                body: PAGE.replace("{VERSION}", env!("CARGO_PKG_VERSION")),
            },
            "/api/stats" => ok(self.stats()),
            "/api/stats.json" => json(self.stats_json()),
            "/api/checks.json" => json(self.checks_json()),
            "/api/concepts.json" => json(self.concepts_json()),
            "/api/show" => ok(self.cli(&["show"])),
            "/api/job" => ok(self.job_text()),
            "/api/library" => ok(format!(
                "{}\nThe steps: (1) Build corpus: every work of the downloaded Wikisource dumps (it, de, en), cleaned and deduplicated; (2) PMC: scientific articles (commercial use allowed), 500 MB per run; (3) Learn: the mind reads the training works. Crawl adds authors and links to the library.",
                learn::status(&self.corpus, &self.mind_dir)
            )),
            p if p.starts_with("/api/") && !allowed => {
                text(403, "commands need a POST from Specchio itself\n".into())
            }
            "/api/read" => ok(self.read(body)),
            "/api/predict" => ok(self.predict(body)),
            "/api/predict.json" => json(self.predict_json(body)),
            "/api/concept.json" => json(self.concept_of(body)),
            "/api/geometry.json" => json(geometry_json(body)),
            "/api/sleep" => {
                let s = lock(&self.mind).mind.sleep();
                ok(format!(
                    "{} links before · {} deleted (scarred) · {} contexts removed\n{}\n",
                    s.links_before,
                    s.deleted,
                    s.contexts_removed,
                    self.save()
                ))
            }
            "/api/check" => ok(self.cli(&["check"])),
            "/api/stop" => ok(self.stop_job()),
            "/api/job/readfile" => ok(self.job_readfile(body)),
            "/api/job/learn" => ok(self.job_learn(body)),
            "/api/job/bench" => ok(self.job_bench(body)),
            "/api/job/crawl" => ok(self.job_tools("crawl", &["crawl", "run"])),
            "/api/job/crawlstatus" => ok(self.job_tools("library status", &["crawl", "status"])),
            "/api/job/corpusbuild" => ok(self.job_tools(
                "build corpus",
                &["corpus", "build", "--lang", "all"],
            )),
            "/api/job/corpusstatus" => ok(self.job_tools("corpus status", &["corpus", "status"])),
            "/api/job/pmc" => ok(self.job_tools("PMC", &["pmc", "get", "--max-mb", "500"])),
            _ => text(404, "not found\n".into()),
        }
    }
}

/// Serves Specchio on 127.0.0.1 until the window is closed.
pub fn serve(s: &Specchio, port: u16, open: bool) -> Result<(), String> {
    let addr = format!("127.0.0.1:{port}");
    let server = tiny_http::Server::http(&addr).map_err(|e| {
        format!("cannot listen on {addr}: {e} (another program on this port? try --port 8089)")
    })?;
    let url = format!("http://{addr}/");
    println!("Specchio: {url}  (only on this computer; close this window or Ctrl+C to stop)");
    if open {
        open_browser(&url);
    }
    for mut request in server.incoming_requests() {
        let path = request.url().split('?').next().unwrap_or("/").to_string();
        let post = *request.method() == tiny_http::Method::Post;
        let header = |name: &'static str| {
            request
                .headers()
                .iter()
                .find(|h| h.field.equiv(name))
                .map(|h| h.value.as_str().to_string())
        };
        let marked = header("X-Monade").as_deref() == Some("1");
        let local = host_ok(header("Host").as_deref(), port);
        let r = if !local {
            text(403, "Specchio answers only to this computer\n".into())
        } else {
            let mut bytes = Vec::new();
            let _ = request.as_reader().take(MAX_BODY).read_to_end(&mut bytes);
            s.handle(&path, &String::from_utf8_lossy(&bytes), post && marked)
        };
        let header = tiny_http::Header::from_bytes(&b"Content-Type"[..], r.content_type.as_bytes())
            .map_err(|()| "bad header".to_string())?;
        let response = tiny_http::Response::from_string(r.body)
            .with_status_code(r.status)
            .with_header(header);
        if let Err(e) = request.respond(response) {
            eprintln!("specchio: {e}");
        }
    }
    Ok(())
}

/// Asks the system to open `url` in the default browser; failures are only reported.
fn open_browser(url: &str) {
    let result = if cfg!(target_os = "windows") {
        Command::new("cmd").args(["/C", "start", "", url]).status()
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg(url).status()
    } else {
        Command::new("xdg-open").arg(url).status()
    };
    if let Err(e) = result {
        eprintln!("open the browser at {url} ({e})");
    }
}

/// The page: rooms of panels; every button posts to `/api/...`; the job bar at the bottom.
const PAGE: &str = include_str!("specchio.html");

#[cfg(test)]
mod tests {
    use super::*;

    fn specchio(name: &str) -> Specchio {
        let base =
            std::env::temp_dir().join(format!("monade-specchio-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        Specchio::new(
            base.join("foundations"),
            base.join("runs"),
            base.join("mind"),
            base.join("corpus"),
        )
        .unwrap()
    }

    fn wait(s: &Specchio) -> String {
        for _ in 0..500 {
            let t = s.handle("/api/job", "", false).body;
            if !t.lines().next().unwrap_or("").ends_with("running") {
                return t;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        panic!("job did not end");
    }

    #[test]
    fn background_panic_finishes_job_and_allows_next_job() {
        let s = specchio("job-panic");
        s.spawn("first", |_| panic!("injected"));
        assert!(wait(&s).contains("job failed: worker panicked"));
        s.spawn("second", |_| "completed".into());
        assert!(wait(&s).contains("completed"));
    }

    #[test]
    fn page_and_read_predict_sleep() {
        let s = specchio("rps");
        let page = s.handle("/", "", false);
        assert_eq!(page.status, 200);
        assert!(page
            .body
            .contains(concat!("SPECCHIO · MONADE v", env!("CARGO_PKG_VERSION"))));
        let t = "il gatto e il cane e il gatto e il cane ";
        assert!(s
            .handle("/api/read", t, true)
            .body
            .contains("bits per character"));
        let p = s.handle("/api/predict", "5\nil ", true).body;
        assert!(
            p.contains("next unit") && p.contains("continuation of 5 units"),
            "{p}"
        );
        assert!(s.handle("/api/sleep", "", true).body.contains("deleted"));
        assert!(s
            .handle("/api/stats", "", false)
            .body
            .contains("sleeps    1"));
        assert!(mindstore::exists(&s.mind_dir));
        let _ = std::fs::remove_dir_all(s.mind_dir.parent().unwrap());
    }

    #[test]
    fn read_file_with_quotes_in_the_background() {
        let s = specchio("file");
        let f = s.mind_dir.parent().unwrap().join("a b.txt");
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, "la selva oscura").unwrap();
        let r = s.handle(
            "/api/job/readfile",
            &format!("  \"{}\"\n", f.display()),
            true,
        );
        assert!(r.body.contains("started"), "{}", r.body);
        assert!(wait(&s).contains("15 characters"));
        assert!(s
            .handle("/api/job/readfile", "nowhere.txt", true)
            .body
            .contains("no file"));
        let _ = std::fs::remove_dir_all(s.mind_dir.parent().unwrap());
    }

    /// The bench of Specchio measures the saved mind with the flags of `bench --mind`; the
    /// training flags go to Learn.
    #[test]
    fn the_bench_of_specchio_is_the_bench_of_the_command_line() {
        let m = std::path::Path::new("m");
        let s = crate::specchio_bench_settings("--held 2", m).unwrap();
        assert_eq!(s.mind.as_deref(), Some(m));
        assert_eq!(s.held, 2 << 20);
        assert!(crate::specchio_bench_settings("--exchange yes", m).is_err());
        assert!(crate::specchio_bench_settings("--mind x", m).is_err());
        let l = crate::specchio_learn_settings("--tune-mixer 16 --exchange yes", 2, m).unwrap();
        assert_eq!((l.tune, l.memory, l.measure), (16 << 10, 2 << 30, false));
        assert_eq!(l.levels, monade_core::mixer::Levels::Three);
        assert_eq!(l.logos, bench::Logos::Yes);
        assert!(l.exchange.is_some());
        assert!(crate::specchio_learn_settings("--held 2", 2, m).is_err());
    }

    #[test]
    fn guards() {
        let s = specchio("mark");
        assert_eq!(s.handle("/api/read", "x", false).status, 403);
        assert_eq!(s.handle("/api/check", "", false).status, 403);
        assert_eq!(s.handle("/nothing", "", true).status, 404);
        assert!(s
            .handle("/api/job/bench", "", true)
            .body
            .contains("no corpus"));
        assert!(s
            .handle("/api/job/learn", "", true)
            .body
            .contains("no corpus"));
        assert!(host_ok(Some("127.0.0.1:8088"), 8088));
        assert!(host_ok(Some("localhost:8088"), 8088));
        assert!(!host_ok(Some("evil.example:8088"), 8088));
        assert!(!host_ok(None, 8088));
        assert_eq!(
            clean_path(" 'C:\\a b\\c.txt' "),
            PathBuf::from("C:\\a b\\c.txt")
        );
    }

    #[test]
    fn json_for_the_page() {
        let s = specchio("json");
        let v = |r: Reply| -> serde_json::Value {
            assert_eq!(r.content_type, "application/json; charset=utf-8");
            serde_json::from_str(&r.body).unwrap()
        };
        let none = v(s.handle("/api/checks.json", "", false));
        assert!(none["run"].is_null() && none["checks"].as_array().unwrap().is_empty());
        let run = s.runs.join("20261218-000000");
        std::fs::create_dir_all(&run).unwrap();
        std::fs::write(run.join("run.json"), r#"{"name":"20261218-000000"}"#).unwrap();
        std::fs::write(
            run.join("results.jsonl"),
            "{\"id\":\"a\",\"passed\":true}\nnot json\n",
        )
        .unwrap();
        let last = v(s.handle("/api/checks.json", "", false));
        assert_eq!(last["run"]["name"], "20261218-000000");
        assert_eq!(last["checks"].as_array().unwrap().len(), 1);

        s.handle(
            "/api/read",
            "il gatto e il cane e il gatto e il cane ",
            true,
        );
        let st = v(s.handle("/api/stats.json", "", false));
        assert!(st["units"].as_u64().unwrap() > 0 && st["bands"].as_array().unwrap().len() == 6);
        assert_eq!(s.handle("/api/predict.json", "3\nil ", false).status, 403);
        let p = v(s.handle("/api/predict.json", "3\nil ", true));
        assert!(!p["candidates"].as_array().unwrap().is_empty());
        assert_eq!(p["continuation"].as_array().unwrap().len(), 3);
        let k = v(s.handle("/api/concepts.json", "", false));
        assert_eq!(k["counts"].as_array().unwrap().len(), 512);
        assert!(v(s.handle("/api/concept.json", "gatto", true))["index"].is_null());
        let _ = std::fs::remove_dir_all(s.mind_dir.parent().unwrap());
    }

    #[test]
    fn geometry_of_two_coordinates() {
        let g: serde_json::Value =
            serde_json::from_str(&geometry_json("01234567\n01734560\n11111111")).unwrap();
        // D2: 2 vs 7 (xor 5, 2 bits, diff 5); D7: 7 vs 0 (xor 7, 3 bits, diff 7).
        assert_eq!(g["axes_differ"], 2);
        assert_eq!(g["bits"], 5);
        assert_eq!(g["manhattan"], 12);
        assert_eq!(g["squared_euclidean"], 74);
        assert_eq!(g["xor"], serde_json::json!([0, 0, 5, 0, 0, 0, 0, 7]));
        assert_eq!(g["one_axis_neighbours"], 57);
        assert_eq!(g["bit_balls"], serde_json::json!([1, 25, 301, 2325]));
        assert_eq!(g["a_xor_twice"], true);
        assert_eq!(g["reversed_a"], serde_json::json!([7, 6, 5, 4, 3, 2, 1, 0]));
        // Only D0..D3 selected: D7 no longer counts.
        let h: serde_json::Value =
            serde_json::from_str(&geometry_json("01234567\n01734560\n11110000")).unwrap();
        assert_eq!(h["axes_differ"], 1);
        assert_eq!(h["one_axis_neighbours"], 29);
        assert!(geometry_json("0123456\n01234567").contains("error"));
        assert!(geometry_json("01234568\n01234567").contains("error"));
        assert_eq!(concept_index(0o765), 5 * 64 + 6 * 8 + 7);
    }
}
