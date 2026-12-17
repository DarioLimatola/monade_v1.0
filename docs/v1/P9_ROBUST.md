# R-P9-ROBUST · Hidden wiring and unreliable evidence

**Decision for WP5/D.** Keep Full search and the cost veto. Across 144
synthetic tasks one clean source pass saved 127 target questions. After
paying for 96 source labels, it saved **31 labels** across the two
layouts. With corrupted source labels the same strategy cost 15 extra.
On the crossed layout alone even clean calibration cost 33 extra.
These results do not justify installing a learned route.

## Reproduce

From the repository root with Rust 1.97.0, use PowerShell or a POSIX shell.

```sh
cargo test --locked -p monade-core --example wire_eval --example active_eval
cargo run --locked --release -p monade-core --example active_eval -- --robust
```

On Linux run `bash scripts/check-recovery.sh` to check the previous
reports, restart images and the SHA-256 of the 577-line robust report,
`ee8e416413c3935597392d33d224d6e55f157bd56a606fd9c5e1b5e216160062`.
Run `bash formal/check.sh` with Lean 4.19.0. The trial regenerates all
observations deterministically. It uses no saved mind or sealed corpus.

## What changed since Academia

The [earlier pilot](P9_ACADEMIA.md) provided the ordered pair of source
skills needed for a composed target. This [trial](../../crates/monade-core/examples/active_eval/academia/robust.rs)
withholds that pair and the wiring layout. Source slots A, B and C are
still named during training. A target combines BA, CA or CB through AND,
OR or XOR. Only the judge knows the requested combination. There is no
training feedback from a completed target.

The new seeds are 101, 127, 149, 173, 197, 223, 251 and 277. Use the
first three primitive IDs ordered by `mix64(16*seed+id)`. Each seed has
nine tasks in each of two layouts. Layout 0 uses the original six inputs.
Layout 1 swaps zero-based bits 1 and 4 before execution. Search sees a
library of 486 logical IDs, including both layouts. The second half of
the library permutes rows of the verified Tensor8 tables. A scalar
judge independently binds the six wires and checks every output.

Each layout contains 72 trials and 66 distinct IDs. The ordinary panel
overlaps the earlier pilot, including 21 trials matching an original or
replacement task. All 66 distinct crossed target functions differ from
every original function on at least one of the 64 rows. The layouts
are paired permutations. The new wiring is supplied as a possibility
in the library. Discovering an unknown architecture remains untested.

## Training and controls

Each round visits the odd rows 1, 3, 5 and 7 for each skill. Hold out
the four even rows. The source learner uses the same majority per row,
minimum Hamming loss and unanimity rule as Academia. There are four
conditions and six policies. Each starts from fresh state.

- **Clean** supplies all rows with correct labels.
- **Missing** drops the same row `1+2*((seed+slot)%4)` in every round.
  The four rows are omitted 3, 8, 5 and 8 times respectively across 24
  skills. All seeds are odd, so omission and slot are confounded.
- **Noisy** flips a source label when
  `mix64((seed<<16)+(round<<8)+(slot<<4)+row)%8 == 0` using zero-based
  slots and rounds. This flips 88 of 672 labels across seven rounds.
- **Both** applies omission and noise together, flipping 65 of 504 labels.

Cold has no preference. The privileged cal12 control always receives
12 clean labels per seed. First uses one round of the assigned condition.
Cum uses all seven rounds. Recent acquires all seven rounds and votes on
the latest three per row. Shuffle uses cumulative evidence with the
training cue XOR 6. Only clean target answers enter the search.

### Source reliability

ID counts require the correct singleton out of 24. The last three
columns count held source predictions out of 96.

| Condition | Policy | Exact IDs | Correct | Wrong | Abstain |
| --- | --- | ---: | ---: | ---: | ---: |
| Clean | First, cum or recent | 24 | 96 | 0 | 0 |
| Missing | First, cum or recent | 13 | 90 | 0 | 6 |
| Noisy | First | 16 | 87 | 1 | 8 |
| Noisy | Cum | 23 | 94 | 0 | 2 |
| Noisy | Recent | 20 | 92 | 4 | 0 |
| Both | First | 11 | 77 | 1 | 18 |
| Both | Cum | 13 | 88 | 0 | 8 |
| Both | Recent | 12 | 86 | 4 | 6 |

Repetition helped under stationary noise. Repeating the same incomplete
support left the missing-row result unchanged. In the previous change
and return trial, recent evidence adapted faster. Neither schedule
identifies a universally preferable update law.

A single remaining source ID can be misleading. Under noise, the first
pass was correct on 16 of 17 singletons and excluded the true primitive
from two fit sets. Cumulative evidence gave 23 correct singletons and
one ambiguity containing the teacher. Recent evidence gave 20 correct
and four wrong singletons. This is a reliability check on discrete
decisions. No probabilistic confidence model was fitted. The panels
read frozen preferences, so they cannot measure forgetting in a mutable
shared representation. The earlier change and return checks still run
as part of the recovery audit.

## What search may infer

Before each panel, take the union of all primitive pairs supported by
two distinct source slots in either order. Slot permutation leaves the
union unchanged. Every outer gate and layout gets the same priority for
a given pair. Only a queried contradiction removes a candidate. The
[shared search](../../crates/monade-core/examples/active_eval/academia/compose.rs)
uses the Academia score and the 16 rows where both inputs are odd.
A preference cannot overrule a dissenting fit.

The judge compares each final ID list with Full on all 16 eligible
rows. All policies agree. Across 144 trials, **90 IDs** and **98 layouts**
are uniquely determined. Across 6,912 held bits there are **5,736 correct,
zero wrong and 1,176 abstentions**. Count this common panel once. Clean
targets inside the library guarantee that unanimity is safe. The result
does not extend to an incorrect target oracle or an absent teacher.

The full library contains 483 distinct truth tables and 382 distinct
eligible signatures. The classes consist of 336 singletons, 33 pairs,
12 quartets and one group of 36. IDs 13 and 256 agree throughout the
eligible set and disagree on held row 2. A regression test forces a
preference for 13 and requires abstention. The exhaustive test over
486 teachers counts 2,824 abstentions on 23,328 held bits.

## Costs

Each row charges the source once for 18 targets per seed. Net saving
is 1,211 cold queries minus all three cost columns. Each source and
target label carries unit cost here. The last column counts seeds with
a strict net saving out of eight.

| Condition | Policy | Source | Ordinary | Crossed | Total | Net saving | Seeds |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| All | Cold | 0 | 608 | 603 | 1,211 | 0 | 0 |
| All | Cal12 | 96 | 544 | 540 | 1,180 | 31 | 5 |
| Clean | First | 96 | 544 | 540 | 1,180 | 31 | 5 |
| Missing | First | 72 | 552 | 547 | 1,171 | 40 | 6 |
| Noisy | First | 96 | 566 | 564 | 1,226 | −15 | 3 |
| Both | First | 72 | 577 | 578 | 1,227 | −16 | 2 |
| Clean | Cum or recent | 672 | 544 | 540 | 1,756 | −545 | 0 |
| Missing | Cum or recent | 504 | 552 | 547 | 1,603 | −392 | 0 |
| Noisy | Cum | 672 | 547 | 544 | 1,763 | −552 | 0 |
| Noisy | Recent | 672 | 573 | 565 | 1,810 | −599 | 0 |
| Both | Cum | 504 | 552 | 548 | 1,604 | −393 | 0 |
| Both | Recent | 504 | 569 | 562 | 1,635 | −424 | 0 |

The clean first pass won on 96 targets, tied on 39 and lost on nine
before source charges. The paired net savings by seed were 13, 21, 2,
−4, 4, 3, −7 and −1. When sourcing only for the crossed panel the
cost is 96 + 540 = 636 versus 603 cold. Missing rows reduce acquisition
cost while weakening identification. Seven rounds lose on total labels
for every seed. The shuffled clean arm used 1,187 target queries plus
672 source labels.

The clean first pass examined 2,014,281 candidate votes for question
selection and 133,296 for filtering. Cold examined 2,124,159 and
141,752 respectively. Setup includes 212,139 Tensor8 unit evaluations
and 31,104 scalar layout checks. Selection includes the terminal scan
when no split remains. A separate Python bitset oracle matched 384
per-seed panel records and 24 aggregate source records.

Three Linux release processes on a shared Xeon Platinum 8370C produced
the pinned report in 387–478 ms elapsed and 147–164 ms CPU. Linux
wait4 reported 6,784–6,808 KiB peak RSS including launcher overhead.
These measurements include all arms, validation and output. They cannot
establish a runtime advantage for one policy.

## Output fields

```text
library,logical_ids,eligible_rows,held_rows,Tensor8_setup_calls
source,seed,condition,policy,labels,flips,exact_ids,wrong_singletons,correct,wrong,abstain,excluded_teachers
panel,seed,condition,layout,policy,queries,scans,probes,unique_ids,abstain,wins,losses,unique_layouts
```

Excluded teachers count fit sets missing the true primitive, including
wrong singletons. Each source row covers three skills and precedes its
two panel rows. Each panel row covers nine targets. No adaptive state
crosses conditions or changes existing checkpoint formats.

## Next proposed experiment

**R-P9-BUDGET** stays within WP5/D. Freeze fresh seeds and disjoint
structural tests. Compare a bounded decision to request more source
evidence or fall back to cold search against fixed budgets. Balance
omissions across slots. Separate one-layout and repeated-use costs.
Preserve all fits, track wrong answers, abstentions, calibration and
retention, and include setup, verification, memory and replay. No
promotion or release is implied by passing the present regression tests.
