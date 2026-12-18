# Monade

Monade is an experimental binary architecture with a recursive 1:8
structure. The Rust engine learns from text, predicts the next unit,
encodes and decodes losslessly, and saves a mind across sessions.
It uses integer arithmetic. The research examples run locally without
Tesseract or an external language model.

## Status: Monade 1.0, alpha

Version **1.0.0-alpha.1**, in development on `main`. The current research
milestone is checkpoint D, WP5, functional neurogenesis P9. Everything
built so far is in the [changelog](CHANGELOG.md) and in the
[development log](docs/v1/PROGRESS.md).

| What you can run | Scope |
| --- | --- |
| `learn`, `read`, `predict`, `sleep`, `stats` | Persistent text model: `learn` trains and saves the whole mind (contexts, octal mixer, concepts, Logos, optional network) |
| `bench`, `quick` | `bench`: frozen, prequential and lossless measures of a saved mind (only measures); `quick`: the daily paired measure |
| `specchio` | Local browser interface |
| `ask`, `reason` | Bounded evidence queries over a supplied document |
| `active_eval` | Isolated Tensor8 experiments on finite programs, including a restartable synthetic curriculum |

The [latest transfer experiment](docs/v1/P9_ROBUST.md) hides which
skills and wiring a task uses. Across 144 synthetic tasks, one clean
training pass brought total labels from 1,211 to 1,180. With noisy
training labels the total rose to 1,226. Exact search retained every
fitting program and abstained on 1,176 of 6,912 held bits.

The predictive mixer and the experimental controller have separate roles.
P9 experiments leave the production mind, codec and saved generations
unchanged. A million synthetic training episodes in an example do not
train a conversational model.

Start with the [documentation guide](docs/v1/README.md) and the
[roadmap](docs/v1/PLAN.md). Contributors should also read
[CONTEXT.md](CONTEXT.md) and [AGENTS.md](AGENTS.md).

## Run the P9 experiments

```powershell
cargo run --locked -p monade-run -- --help
cargo test --locked -p monade-core --example wire_eval --example active_eval
cargo run --locked --release -p monade-core --example active_eval -- --robust
```

The [robustness report](docs/v1/P9_ROBUST.md) explains the output,
training costs and limitations. Use `--academia` with the
[Academia report](docs/v1/P9_ACADEMIA.md) to interpret the rows
and resume any of the twelve saved stages. The [P9 reuse
study](docs/v1/P9_REUSE.md) covers `--reuse` and `--curve`.

## Text engine

Units are runs of up to eight letters or digits, or one other character.
Contexts of up to eight units, with escape and exclusion, live in a
bounded partitioned table whose large contexts branch into 1:8 trees.
An integer octal mixer joins the predictions (units, words, concepts,
Logos programs, optionally a network of whole numbers). The range coder
checks every code with a separate decoder. The saved mind keeps its
mixer, its programs, its network and its concepts.

## Benchmark modes

`bench` assigns each work by its path hash modulo ten. Buckets 0–1
are sealed test data reserved for the author. Bucket 2 is validation
and buckets 3–9 are training. Keep the corpus and training prefix fixed
for comparisons; compare two runs with `compare` on their `--per-work` files.

| Output | Conditions |
| --- | --- |
| `monade frozen-global` | Each held work starts from the same trained state. No updates during scoring. |
| `monade prequential` | Each unit is predicted before learning it. History continues across works. |
| `cold-pure` | Fresh encoder and decoder with no training-derived structures. Use for cold compressor comparisons. |
| `cold-structural` | Both endpoints can access the training lexicon and programs. Their transmission cost is excluded. The legacy `monade cold` row repeats this measure. |
| `plain PPM` | Counts-only baseline on the same units and contexts. |

The report includes gzip and can compare xz, zstd and PPMd when available.
The conditional rows subtract the compressed training size from the
compressed size of training plus held text and divide by held characters.
Invalid UTF-8 is replaced by U+FFFD and counted. Compare held fingerprints
and protocol settings before comparing numbers. On Windows, install
[7-Zip](https://www.7-zip.org) for PPMd and put xz and zstd on PATH.

## Commands (Windows PowerShell, in the repository folder)

Install Rust with [rustup](https://rustup.rs). The repository pins the version in
`rust-toolchain.toml`.

```powershell
cargo all --locked                                  # formatting, lints and tests in both profiles
cargo run -p monade-run -- check                    # the 18 checks, in words and numbers; saved in runs\
cargo run --release -p monade-run -- specchio       # the interface (or double click Specchio.cmd)
cargo run -p monade-run -- show                     # point 0 and the specifications
```

The reference corpus is `C:\monade-data\ref-0.9.6` (fixed in `prereg\v0.9.7.md`, so
numbers compare across versions). Keep outputs in `runs\`.

```powershell
[Console]::OutputEncoding = [Text.UTF8Encoding]::new()
cargo run --release -p monade-run -- quick --corpus C:\monade-data\ref-0.9.6   # seconds: the mixer with and without the network
cargo run --release -p monade-run -- learn --corpus C:\monade-data\ref-0.9.6 --mind C:\monade-data\mente-ref --memory 1 --limit 20 | Tee-Object runs\ref-1.0-learn.txt
cargo run --release -p monade-run -- bench --corpus C:\monade-data\ref-0.9.6 --mind C:\monade-data\mente-ref --memory 1 --held 2 | Tee-Object runs\ref-1.0.txt
```

Two modes: `learn` trains and saves (never reads validation or test), `bench` only
measures a saved mind (`--mind` is required; it never trains or saves). A new folder
given to `learn` gets the whole training (octal mixer, words, concepts, Logos) with the
same flags `bench` took before (`--concepts`, `--logos`, `--exchange`, `--net`, ...); a
folder that has a mind goes on reading the works not read yet. For an A/B experiment:
one `learn` per variant into its own folder, then `bench --mind ... --per-work` and
`compare`.

These commands use the saved mind in `mind\`.

```powershell
cargo run --release -p monade-run -- learn --limit 20             # a new mind: the whole training on 20 MB of <data>\corpus, saved
cargo run --release -p monade-run -- learn --limit 80             # the same mind reads 80 MB more (resumable)
cargo run --release -p monade-run -- learn --mind m2 --net on     # a new mind with the network and the thoughts (experimental)
cargo fast learn --mind m2 --net on       # `cargo fast` = the same command, built for this processor: faster, same results
cargo run --release -p monade-run -- bench --mind mind --held 2   # measures the saved mind
cargo run --release -p monade-run -- read libro.txt                # reads one file
cargo run --release -p monade-run -- predict "Nel mezzo del "      # the 8 best next units
cargo run --release -p monade-run -- predict "Nel mezzo del " --length 20
cargo run --release -p monade-run -- predict "Nel mezzo del " --mixer on   # for a mind made by learn --mixer on
cargo run --release -p monade-run -- sleep                         # one sleep
cargo run --release -p monade-run -- stats                         # what is in the mind
```

Keep older generations intact. If a reader rejects a checkpoint, preserve the
original and select a fresh directory for independent training.

Data stays outside the repository. Set `MONADE_DATA` or use the Windows
default `D:\monade-data`, falling back to `C:\monade-data` without a D drive.

```powershell
cargo run -p monade-run -- tools corpus build --lang all    # every work of the Wikisource dumps -> <data>\corpus
cargo run -p monade-run -- tools pmc get --max-mb 500       # PMC Open Access, commercial use allowed
cargo run -p monade-run -- tools doctor                     # the Python tools (needs uv)
```

The PowerShell override `$env:RUSTUP_TOOLCHAIN = "stable"` changes the toolchain.
Record the actual compiler version if you use it.

## Reproducing the benchmark word window

A saved mind contains the unit history and its concepts. Its transient word window is not saved. The following example restores the window from the training works recorded by `learn`; the numbers are then the same as a training measured in one run (tested). Use a fresh output directory and keep the corpus unchanged.

```bash
cargo build --release --locked -p monade-run
runner=target/release/monade-run
"$runner" learn --corpus corpus --memory-mb 64 --mind mind --concepts yes --groups yes > learn.log
window=$(awk '/^window +BLAKE3/ {print $3}' learn.log)
"$runner" bench --corpus corpus --memory-mb 64 --mind mind --replay-window "$window" --per-work replay.csv > replay.log
```

The optional replay reads the ordered training prefix recorded by `learn`. It checks the training digest and rebuilt window before scoring. The checkpoint remains unchanged. A missing ledger, a changed prefix or a different window prevents replay. Use the same concept settings as the saved run. The window digest covers only the training prefix and transient window. Check the per-work comparison separately, especially when using adaptive concept layouts. With ordinary `--mind`, the saved concepts are used; fitting a new lexicon and replaying the window each require an explicit option.

## Experimental evidence queries

From the repository root, query observations with a source, context and inclusive time interval:

```sh
cargo run --locked -p monade-run -- ask a left b --context room --at 2 --evidence observations.tsv
```

A minimal UTF-8 evidence document is shown below. Fields are separated by tabs. The first row declares the document version. Each following row contains source, basis, source confidence (1–255), context, predicate, subject, object, polarity, first tick and last tick.

```text
MONADE-EVIDENCE	1
observer	observed	210	room	left	a	b	+	1	6
peer	observed	96	room	left	a	b	-	3	4
```

This example returns `supported` at tick 2, `conflicting` at tick 4 and `unknown` at tick 7. JSON evidence rows identify each original observation. The confidence byte is the value reported by that source. Direct recall uses observations; the document also accepts the basis labels `inferred` and `hypothesis`. Source identifiers and entity names are supplied by the caller.

For a predicate with an explicitly declared transitive interpretation, use the bounded symbolic search:

```sh
cargo run --locked -p monade-run -- reason a left c --context room --at 2 --evidence observations.tsv --transitive left --fuel 4096
```

Include observations for both `a left b` and `b left c` at that tick to get a two-row proof. Omitting `--transitive` uses direct observations only. An exhausted budget yields `partial`; a completed search without applicable evidence yields `unknown`. Returned row numbers identify the proof in the supplied document. The confidence of a derived proof is its weakest source confidence.

## Layout

```
crates/monade-core   the engine: integers only, no unsafe, one dependency (blake3)
crates/monade-run    the command line: the only writer of point 0 and the specifications
crates/xtask         `cargo all`
fuzz/                fuzzing of the readers of point 0 and the specifications (nightly)
tools/               Python tools outside the mind (uv)
docs/design          structure v8, constitution, grammar, the parliament
docs/spec            the bit formats, golden vectors
docs/v1              roadmap, technical decisions, experiment reports and resume log
formal/              optional Lean proofs and D34 conformance checks
scripts/             reproducible recovery checks
docs/history         documents kept as written (the start document of 0.8.0)
prereg/              pre-registered experiments
```
