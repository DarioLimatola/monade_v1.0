# R-P9-REUSE and the first longitudinal pilot

**Decision for WP5/D.** Keep Full search. The two-prefix archive saves
work compared with rebuilding a graph on every request. A syntax cache
gets the same hits for less work. Separately, a frequency learner improves
at predicting recurring preferences in a fixed synthetic environment.
It reaches the same score at 10,000, 100,000 and 1,000,000 episodes.
Neither experiment changes the production mind or enables routing.

The [next study](P9_ACADEMIA.md) changes the unit of training to one
label per episode and measures how learned rules guide new questions.

## Reproduce

From the repository root with Rust 1.97.0, use PowerShell or a POSIX shell.

```sh
cargo test --locked -p monade-core --example wire_eval --example active_eval
cargo build --locked --release -p monade-core --example active_eval
cargo run --locked --release -p monade-core --example active_eval -- --reuse
cargo run --locked --release -p monade-core --example active_eval -- --curve
```

To save and continue in PowerShell, choose a new directory outside the
repository. Keep the report separately from the images.

```powershell
$bin = ".\target\release\examples\active_eval.exe"
$dir = Join-Path $env:TEMP ("monade-curve-" + [guid]::NewGuid())
$report = & $bin --curve-save $dir
if ($LASTEXITCODE -ne 0) { throw "Curve save failed" }
$rows = $report | ConvertFrom-Csv
$rows | Where-Object arm -eq context | Format-Table episodes,correct,wrong,abstain
$digest = ($rows | Where-Object { $_.episodes -eq "1000" -and $_.arm -eq "context" }).image_blake3
& $bin --curve-resume (Join-Path $dir "1000.ru") $digest
```

On Linux run `bash scripts/check-recovery.sh` for the deterministic reports,
fresh-process restarts and a substituted-image negative control.
Run `bash formal/check.sh` with Lean 4.19.0 for the optional proofs.

## Reuse of verified panels

The [reuse driver](../../crates/monade-core/examples/active_eval/archive/relevance/reuse.rs)
uses the same 36 unordered prefix pairs and real archive sleep/wake cycles
as [the marginal control](P9_INDEX.md). A visit specifies two requested
prefixes, never a winning candidate. Its 32 eight-label queries use
cuts 4096 to 4127. The first nine sources use majority, the rest use
teacher (17i mod 81), with zero-based request index i. The same questions
return after exchanging input readers b and c and again after restoring A.

Each cache holds one 18-ID panel for two prefixes. The key includes the
prefix mask and binding. We count a hit before performing any search.
Each A → B → A transition starts cold, including when a prefix happens
to keep its truth table. Both caches must miss together on every first
request and hit together thereafter. A single-request control has zero
hits. Changing the key in one slot must also invalidate the old graph.

| Method | Local builds | Hits | Local Tensor8 calls | Additional archive setup calls |
| --- | ---: | ---: | ---: | ---: |
| Rebuild syntax | 3,456 | 0 | 23,304,672 | 0 |
| Cache syntax | 108 | 3,348 | 728,271 | 0 |
| Cache archive | 108 | 3,348 | 734,832 | 5,465,313 |
| Full only | 0 | 0 | 0 | 0 |

All arms have access to the same verified Full panel, charged 3,149,280
calls. Full alone scans 279,936 columns. Each local method scans 62,208
local columns plus 217,728 outside. The driver shares the outside scan.
Local search alone omitted at least one valid candidate on 2,796 of
3,456 requests. After checking the complement all IDs, votes and
abstentions agree. This checks equivalence to Full, which can still be
wrong outside its grammar.

The setup count is modeled from the executed lifecycle. The expanded
four-role discovery graph costs 6,561 calls, and all live and prior image
health checks add 5,458,752 as detailed in [P9_INDEX.md](P9_INDEX.md).
The 324 verified images total 44,244 serialized bytes, with another
10,368 bytes of expected digests by count. These totals describe
in-memory verification traffic. They exclude hashing time, allocator
overhead, physical file I/O and peak memory. A cache holds one Panel
(368 bytes on the measured Linux x86-64 target) plus key and bookkeeping.
The archive also retains evidence and the previous generation.

The matched archive costs **5,471,874 extra Tensor8 calls** before any
charge for extra bytes. There are 27 misses where the two prefixes share
a first gate. Syntax saves 243 calls at each of those misses and ties on
the other 81. More identical hits cannot change the difference.
[Archive.matched](../../formal/Archive.lean) proves the conditional bound.
The Rust experiment checks its premises. No wall-clock speedup follows.
The archive failed this test before any attempt to train a selector for it.

## What changes during training

The [learner](../../crates/monade-core/examples/active_eval/archive/relevance/curve.rs)
starts with 256 rows of nine zero integer counters. Each episode supplies
one context byte and one complete four-role truth table. It compares all
27 Tensor8 columns and accepts only a unique match ending in AND or OR.
It increments the identified prefix count in that context. No program ID,
seed, preferred prefix or held label goes into the update. This is a
supervised frequency estimate. There are 18 possible training tables,
repeated across episodes. The pilot does not modify Tensor8 gates,
the text mixer or the archive.

For training episode i starting at zero, h = mix64(i) and the context c
is its low byte. The generator assigns preferred prefix
mix64(0x10000000 + c) mod 9. When bits 8 and 9 of h are both zero, add
one plus bits 10–12 modulo nine. Bit 13 selects the training wrapper.
These generator parameters are fixed for the entire curve.

At every milestone, freeze the unique maximum in each context before
constructing any held labels. Abstain on ties or no data. Score one
**prefix guess**, with no target observations. On 1,024 held draws,
c = i mod 256 and h = mix64(0x30000000 + i). The judge constructs
the five-role program with the sampled prefix, inner gate i mod 3 and
outer XOR, then checks its unique identity against the Tensor8 panel.
Held draws never update the learner.

| Training episodes | Correct | Wrong | Abstained | Correct with swapped context | Correct with global counts | Correct after label shift |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 0 | 0 | 1,024 | 0 | 0 | 0 |
| 100 | 185 | 143 | 696 | 32 | 149 | 14 |
| 1,000 | 624 | 248 | 152 | 89 | 143 | 28 |
| 10,000 | 772 | 252 | 0 | 102 | 143 | 32 |
| 100,000 | 772 | 252 | 0 | 102 | 143 | 32 |
| 1,000,000 | 772 | 252 | 0 | 102 | 143 | 32 |

The swapped arm uses c XOR 128. The shift rotates the held prefix by one.
A balanced control tests all 27 outer-XOR tasks per context. Every
non-abstaining guess scores exactly 3 out of 27. At 10,000 episodes all
256 context modes match the generator preferences. That gives 768 correct
out of 6,912 on the balanced control. The model learns the skew. Under
the [earlier credit penalty](P9_CREDIT.md), 772 − 4 × 252 gives −236
points. Even a high hit count can be costly for a forced routing choice.

These are reused contexts and a single deterministic schedule. The same
held draws recur at every milestone. AND and OR traces can reveal XOR,
and some five-role outputs share subexpressions with training. The test
cannot establish new function discovery, transfer to unseen contexts,
resistance to interference or a general benefit from longer training.

## Restart boundary

The [private image](../../crates/monade-core/examples/active_eval/archive/relevance/curve/checkpoint.rs)
is 9,228 bytes. Eight bytes identify P9CURVE version 1 and its schedule.
A little-endian 32-bit cursor precedes 256 × 9 little-endian 32-bit counts.
A separate trusted BLAKE3 digest is required. The loader bounds reads,
checks exact size, version, cursor and total count, and rejects substitution.
A digest stored alongside untrusted data cannot authenticate its origin.

The driver compares an uninterrupted trajectory with one reconstructed
at each stage. The two trajectories have the same training inputs and
their work is counted once in the episode column. Counters, all choices
and frozen reports must match. The recovery script additionally starts a
new process from each saved image and compares the complete remaining CSV
including the resumed stage. This is reproducibility on a fixed sequence.
The production checkpoint format remains unchanged.
