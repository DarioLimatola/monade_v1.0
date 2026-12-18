# Monade

Monade is an experimental binary architecture with a recursive 1:8
structure. The Rust engine learns from text, predicts the next unit,
encodes and decodes losslessly, and saves a mind across sessions.
It uses integer arithmetic. The research examples run locally without
Tesseract or an external language model.

## Current status

The workspace package version is **0.9.11**. The [changelog](CHANGELOG.md)
also tracks unreleased work. **Monade 1.0 is in development** on `main`
(the development, recovery and mixer-training branches were merged on
2026-12-17). The current research milestone is checkpoint D, WP5,
functional neurogenesis P9. There is no 1.0 release approval yet.

| What you can run | Scope |
| --- | --- |
| `learn`, `read`, `predict`, `sleep`, `stats` | Persistent text model, learned context counts and predictive mixing |
| `bench` | Frozen, prequential and lossless comparisons, including configurable word, concept, Logos and Exchange experiments |
| `specchio` | Local browser interface |
| `ask`, `reason` | Bounded evidence queries over a supplied document |
| `active_eval` | Isolated Tensor8 experiments on finite programs, including a restartable synthetic curriculum |

The [latest transfer experiment](docs/v1/P9_ROBUST.md) hides which
skills and wiring a task uses. Across 144 synthetic tasks, one clean
training pass brought total labels from 1,211 to 1,180. With noisy
training labels the total rose to 1,226. Exact search retained every
fitting program and abstained on 1,176 of 6,912 held bits.

The predictive mixer and experimental controller have separate roles.
P9 experiments leave the production mind, codec and saved generations
unchanged. A million synthetic training episodes in an example do not
train a conversational model.

Start with the [documentation guide](docs/v1/README.md), the
[development log](docs/v1/PROGRESS.md) and the [roadmap](docs/v1/PLAN.md).
Contributors should also read [CONTEXT.md](CONTEXT.md) and
[AGENTS.md](AGENTS.md).

## Run the latest checkpoint

From the repository root with Rust 1.97.0, use PowerShell or a POSIX shell.

```sh
cargo run --locked -p monade-run -- --help
cargo test --locked -p monade-core --example wire_eval --example active_eval
cargo run --locked --release -p monade-core --example active_eval -- --robust
```

The [robustness report](docs/v1/P9_ROBUST.md) explains the output,
training costs and limitations. Use `--academia` with the
[Academia report](docs/v1/P9_ACADEMIA.md) to interpret the rows
and resume any of the twelve saved stages. The earlier [P9 reuse
study](docs/v1/P9_REUSE.md) covers the separate `--reuse` and `--curve`
experiments.

## Text engine

The context model uses runs of up to eight letters or digits, or one
other character per unit. It backs off through contexts of up to eight
units with escape and exclusion. A bounded partitioned table stores
links and branches into 1:8 trees. Other components also use memory.
The benchmark can combine predictions with an integer mixer. The range
coder checks reconstruction with a separate decoder.

## Historical 0.9.7 measurements

The author's PC used held-out fingerprint `a850a0d8ed79813f` in the
[0.9.7 protocol](prereg/v0.9.7.md). Values are bits per character.
Lower values mean fewer bits.

| | 0.9.6 | 0.9.7 |
|---|---|---|
| monade after training | 1.941 | **1.831** |
| monade frozen | 2.104 | 1.997 |
| monade cold (decoded identical) | 2.134 | 2.030 |
| plain PPM | 2.063 | 2.063 |
| gzip -9 | 2.735 | 2.735 |
| xz -9e | 2.150 | 2.150 |
| zstd -19 | 2.181 | 2.181 |
| PPMd (7-Zip) | 1.877 | 1.877 |

These figures describe that historical run only. The table predates
the current split between cold benchmarks.

## Current benchmark modes

`bench` assigns each work by its path hash modulo ten. Buckets 0–1
are sealed test data reserved for the author. Bucket 2 is validation
and buckets 3–9 are training. Keep the corpus and training prefix fixed
for comparisons.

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

The historical reference command assumes the corpus at `C:\monade-data\ref-0.9.6`.
Running it on current code measures this revision.

```powershell
[Console]::OutputEncoding = [Text.UTF8Encoding]::new()
cargo run --release -p monade-run -- quick --corpus C:\monade-data\ref-0.9.6   # seconds: the mixer with and without the network
cargo run --release -p monade-run -- bench --corpus C:\monade-data\ref-0.9.6 --memory 1 --held 2 --limit 20 | Tee-Object runs\ref-0.9.7.txt
```

These commands use the saved mind in `mind\`.

```powershell
cargo run --release -p monade-run -- learn                         # reads the training works of <data>\corpus (resumable)
cargo run --release -p monade-run -- learn --mixer on            # the same, also teaching the octal mixer (measure it with bench --mind M --mixer on --words yes)
cargo run --release -p monade-run -- learn --mixer on --net on   # also the network and the thoughts (experimental, saved with the mind)
cargo fast learn --mixer on --net on      # `cargo fast` = the same command, built for this processor: faster, same results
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

A saved benchmark mind contains the unit history. Its transient word window and concept lexicon are external. The following example restores the window from the training works in a bench checkpoint. Use a fresh output directory and keep the corpus unchanged.

```bash
cargo build --release --locked -p monade-run
runner=target/release/monade-run
"$runner" bench --corpus corpus --memory-mb 64 --save mind --concepts yes --groups yes --per-work first.csv > first.log
window=$(awk '/^window +BLAKE3/ {print $3}' first.log)
"$runner" bench --corpus corpus --memory-mb 64 --mind mind --concepts yes --groups yes --replay-window "$window" --per-work replay.csv > replay.log
cmp first.csv replay.csv
```

The optional replay reads the ordered training prefix recorded by `bench --save`. It checks the training digest and rebuilt window before scoring. The checkpoint remains unchanged. A missing ledger, a changed prefix or a different window prevents replay. Use the same concept settings when refitting the external lexicon. The window digest covers only the training prefix and transient window. Check the per-work comparison separately, especially when using adaptive concept layouts. With ordinary `--mind`, fitting the lexicon and replaying the window each require an explicit option.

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
