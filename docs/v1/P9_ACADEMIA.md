# P9 transfer, adaptation and composition in Academia

**WP5, checkpoint D.** In 36 synthetic tasks, a learner used its earlier
observations to choose which questions to ask. It needed **212 target
labels instead of 279** with cold search. Both searches retained exactly
the same answers and uncertainties. A small control with 12 clean source
labels per seed also needed 212. Training longer showed no further gain
on this task. The graph proposals failed the cost comparison.

This is an early curriculum in [active_eval](../../crates/monade-core/examples/active_eval/academia.rs).
It integrates six experiments in a private driver. The production mind,
mixer, lossless codec, stored generations and application CLI are unchanged.
Full search remains the reference. WP5 and the later Academia gate at H
remain open.

## Reproduce

From the repository root with Rust 1.97.0, use PowerShell or a POSIX shell.
Give the save command a new directory. The last command starts another
process at the boundary before the first rule change. The digest below
belongs to that stage of the pinned run.

```sh
cargo test --locked -p monade-core --example wire_eval --example active_eval
cargo run --locked --release -p monade-core --example active_eval -- --academia
cargo run --locked --release -p monade-core --example active_eval -- --academia-save pilot
cargo run --locked --release -p monade-core --example active_eval -- --academia-resume pilot/100000.pa 32c3abcefc7257273156cf0c4d6fa8292da49c5f0eb2905ad74b5d5fd2798cbd
```

On Linux, `bash scripts/check-recovery.sh` checks the plain and saved
reports against SHA-256
`c36980f4fc82287c1a3da3fb43c63739cf32d4a0a9763a503f0f4688fe484a4c`.
It compares every resumed header and suffix byte for byte and tests a
substituted image. With Lean 4.19.0, run `bash formal/check.sh`.

## What is supplied and what changes

Three named skills A, B and C each implement one unknown Boolean rule
`h(g(a,b),c)`. Both gates come from AND, OR and XOR. The learner receives a
skill slot, a three-bit cue and one label per training episode. It has
access to nine candidate programs. It learns which programs best match
the evidence. The gates, slot names and feature extractors are supplied.

For seeds 11, 29, 47 and 83, sort IDs 0 through 8 by `mix64(16*seed+id)`.
The first four entries are A, B, C and a replacement for A. Each seed
has its own world. Episode indices are zero-based. The first 100 labels
train A, the next 900 train B, the next 9,000 train C. Mixed training
continues to one million. A changes for indices 100,000 through 549,999
and returns at 550,000. Evaluation reads frozen state after each block.
The learner receives no change signal or teacher ID.

The six input encodings use logic lanes, parity changes in a sequence,
directed edges, coordinate comparisons in 3 to 8 dimensions, paired
intervention outcomes and domino orientations in an 8 by 8 raster.
Each encodes the same three bits. A different rendering adds no independent
semantic evidence. These tests cover the supplied encodings. They cannot
establish learned vision, geometry, language or causal reasoning.

### Transfer and retention

Train only on rows 1, 3, 5 and 7. Evaluate rows 0, 2, 4 and 6 in separate
contexts. Each of four worlds has 24 held outputs per skill. A strict
majority per row supplies one observation to the fit calculation. Ties
and unseen rows contribute none. Keep every program at minimum Hamming
distance and answer only on unanimous predictions. Even an untrained
model knows that row 0 yields false in this family.

The recent model uses up to three latest observations per row. Its
correct outputs across all three skills rise from 72/288 at zero episodes
to 144, 216 and 288 at 100, 1,000 and 10,000 episodes. All remaining
outputs at these stages are abstentions. Inactive A is unchanged during
B training, and A and B are unchanged during C training. The driver
checks this directly. Separate storage by skill limits the retention
claim. Interference in a shared learned representation remains untested.

| Frozen control at one million per seed | Correct | Wrong | Abstain |
| --- | ---: | ---: | ---: |
| Fresh family | 72 | 0 | 216 |
| Exact context lookup | 0 | 0 | 288 |
| Global label majority per skill | 168 | 120 | 0 |
| Recent with training cue XOR 6 | 180 | 96 | 12 |
| Cumulative per row | 288 | 0 | 0 |
| Recent per row | 288 | 0 | 0 |

### Adaptation

All nine training signatures are distinct, with minimum distance one.
Only five distinct signatures occur on held rows. The table therefore
counts both correct singleton IDs out of four and correct held outputs
out of 96 for A. At the stages shown neither learner abstained on A.

| Episodes per seed | Recent IDs | Recent outputs | Cumulative IDs | Cumulative outputs |
| ---: | ---: | ---: | ---: | ---: |
| 100,000 | 4 | 96 | 4 | 96 |
| 100,030 | 2 | 96 | 0 | 54 |
| 100,300 | 4 | 96 | 0 | 54 |
| 550,000 | 4 | 96 | 4 | 96 |
| 550,030 | 3 | 84 | 0 | 54 |
| 550,300 | 4 | 96 | 0 | 54 |
| 900,000 | 4 | 96 | 0 | 54 |
| 1,000,000 | 4 | 96 | 4 | 96 |

At 100,030 seeds 29 and 47 each selected the wrong singleton and still
answered all held rows correctly. At 550,030 the recent model made 12
errors. By the 300-episode checks it had recovered every ID in both
directions. These are sampled boundaries, not exact recovery times.
Tests cover a single outlier, persistent reversal, return and an incorrect
intermediate singleton. The schedule itself uses clean labels.

### Composition

Combine an ordered pair AB, AC or BC using one of three outer gates.
The pair of slots is supplied. The search begins with all 243 IDs
`27*left + 3*right + outer` on six-bit rows `left_input + 8*right_input`.
The engine evaluates three 97-unit Tensor8 graphs to respect the limit
of 256 units per graph. It checks all 729 ternary rows in each graph
against a scalar judge. This costs 212,139 unit evaluations before search.

A query can use only the 16 rows where both inputs are odd. A preferred
ID matches both source fit masks. Let Y and N count remaining yes and no
votes on a row and y and n count the preferred subset. Among unseen
splits maximize `(y*N+n*Y, Y*N, -row)` lexicographically. Cold search has
no preferred IDs. Only a contradiction with an observed answer can remove
an ID. Stop when no split remains. The judge checks the survivor list
against all 16 answers and checks unanimous outputs on the other 48 rows.

| Stage | Cold | Recent | Reversed slots | 12 clean labels | Cumulative | Shuffled cues |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 10,000 | 279 | 212 | 277 | 212 | 212 | 259 |
| 100,030 | 283 | 231 | 288 | 215 | 258 | 268 |
| 550,000 | 283 | 215 | 289 | 215 | 215 | 267 |
| 550,030 | 279 | 221 | 277 | 212 | 250 | 259 |
| 1,000,000 | 279 | 212 | 277 | 212 | 212 | 259 |

At the last stage recent won on 35 tasks and tied on one. It examined
230,668 candidate votes to choose questions and 15,025 to filter answers.
Cold used 261,555 and 17,396 respectively. Both identified 31 unique
targets, answered 1,630 held bits correctly and abstained on 98. During
the replacement there were 27 unique targets and 148 abstentions. No
wrong composed answer occurred. The same tasks recur across stages.

The small control refreshes all four odd rows per skill at each evaluation.
Counting its 48 source labels across four worlds gives 260 total labels
for one panel. The long run uses four million source observations plus
the target queries. The 24% decrease concerns target labels alone.
It gives no end-to-end speed or sample efficiency guarantee.

A separate exhaustive diagnostic supplies the correct pair of program
IDs to the preference policy. Over 243 targets it costs 1,508 queries
against 1,910 cold and 1,875 with reversed preferences. There are 210
classes on eligible rows, with 193 singleton classes, 16 pairs and one
class of 18. Across 11,664 held bits, 792 require abstention. IDs 13 and
40 agree on every eligible row but disagree on row 4. The
[Lean statements](../../formal/Academia.lean) explain why a preferred
subset alone cannot authorize an answer.

### Growth and integration

Only distinct singleton tasks enter the graph trial. Replay the observed
row and reply masks and require exactly the claimed fit. A repeated
primitive on the same input side needs at least two different callers.
Build three real graphs for each world and verify each output on all
729 ternary inputs. The syntax control shares both identical primitives
and their common first gates.

| Panel across four seeds | Unique exits | Repeated bindings | Expanded units | Proposed units | Syntax units | Packed evidence bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Original or restored A | 31 | 16 | 155 | 63 | 62 | 527 |
| Replacement A | 27 | 14 | 135 | 55 | 54 | 459 |

No proposed graph beat syntax sharing in any of the 20 comparisons.
The comparison already fails before charging discovery and storage.
Packed evidence counts one byte for the ID and two eight-byte masks per
exit. It excludes vector capacity, graph storage and allocator overhead.
The driver discards trial graphs after verification. No shortcut is
installed or persisted.

Each private image has 2,892 bytes, including a version and stage,
four sets of six 72-byte evidence models and three 96-byte context
tables per world. The expected BLAKE3 digest comes from a trusted report.
A digest supplied alongside an untrusted file cannot authenticate it.
On restart the driver rebuilds the program tables and reruns the frozen
checks from the saved stage. Only training state crosses stages.

## Reading the report

```text
programs,units,program_count,unit_evaluations
stage,completed_episodes_per_seed,image_blake3
skill,seed,stage,slot,policy,fit_mask,exact_singleton,correct,wrong,abstain
compose,seed,stage,policy,queries,wins_vs_cold,losses_vs_cold,scans,probes,unique,abstain
growth,seed,stage,unique,bindings,expanded,proposed,syntax,packed_bytes,strict_unit_saving
```

Slots 0, 1 and 2 mean A, B and C. Frequency and identity have no program
mask. Composition identity and abstention totals are shared across
policies after the survivor check. Count them once per seed and stage.

## Next experiment

Proposed **R-P9-ROBUST** stays in WP5/D. Hide the slot pairing, reserve
new structures and seeds, and vary missing or noisy source observations.
Keep target labels clean for the exact search comparison. Freeze splits
and budgets before evaluation. Retain the small control and compare
identity, coverage, errors, calibration, retention, total labels and
full costs. Any production path still needs independent validation,
rollback and the constitutional integration checks.
