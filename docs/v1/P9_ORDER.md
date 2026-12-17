# R-P9-ORDER

See the [study sequence](README.md) and [subsequent matched reuse control](P9_REUSE.md). The original measurements below retain their own protocol.

Context credit can change which programs are checked first without
discarding any fitting program. It increases work in this experiment.
The fastest warm baseline uses the row index directly and needs no
credit. No routing or production change follows from this result.

## Reproduce

```bash
cargo test --locked -p monade-core --example wire_eval --example active_eval
cargo build --locked --release -p monade-core --example active_eval
target/release/examples/active_eval --order
target/release/examples/active_eval --order-cost
bash scripts/check-recovery.sh
bash formal/check.sh
```

The recovery script pins the deterministic report only. The optional
Lean audit requires 4.19.0. The independent Python enumeration and its
32 comparisons are in the diagnostics archive. The programs, development
schedule, contexts, masks and A→B→A trial are those in P9_CREDIT.md.

## Exact elimination

The five-role Tensor8 audit supplies 81 complete 32-bit columns. One
128-bit mask per input row indexes the programs that predict true. Full
checks all 81 columns against the observed bits. The row baseline instead
intersects the masks consistent with the observations in ascending order,
stopping at the first empty set. These baselines need no archive.

The witness search starts with all programs pending. It checks the
lowest pending ID under the preferred prefix, then uses the lowest
remaining ID once that prefix is exhausted. Fixed order has no preferred
prefix. A complete fit moves into the retained set. A mismatch supplies
a witness, the lowest observed row contradicting that candidate. Intersect
the pending set with all IDs agreeing on that row. Every fit agrees there.
At exhaustion the retained IDs are exactly the full fits, even when none
exist. Votes use unanimity and abstain on empty or disagreeing sets.

Each witness removes its pivot and cannot recur. With S survivors and W
witnesses, the search does S+W column checks and W row intersections.
W cannot exceed the number of direct ascending row intersections. If that
baseline empties early, every program already has a contradiction among
the rows it visited. This bound depends on using the lowest mismatching
row. Column checks and row intersections are distinct kinds of work.

The census compares every survivor mask and every vote to Full. It also
compares the ordered pivots, priority and work of the credit arm on return
to A after verified dormancy, wake and credit replay. Matching final votes
alone would miss a broken ordering. In the previous world 22 failure,
prioritizing prefix five now visits 45 before 0 but keeps all four exact
IDs (0, 8, 45, 72). A separate test gives the same observations to a
majority source and an in-family source that disagree on 18 hidden bits.
Their traces match for every priority.

## Held work

| Arm | Primary checks | Primary witnesses | Stricter checks | Stricter witnesses |
| --- | ---: | ---: | ---: | ---: |
| Fixed | 902,196 | 546,120 | 252,396 | 178,524 |
| Credit | 908,687 | 552,611 | 254,336 | 180,464 |
| Swapped | 908,377 | 552,301 | 253,963 | 180,091 |
| Frequency | 909,689 | 553,613 | 254,779 | 180,907 |

The primary arm covers 124,416 cases. Credit saves checks on 5,394, ties
on 106,837 and loses on 12,185. The stricter arm covers 41,472 cases.
Both protocols cancel the credit vs swapped work difference exactly
when each context sees both masks. The CSV's opposite_cut column reports
the counterfactual mask assignment separately. Wins count fewer column
checks than fixed ordering. They say nothing about prediction quality.

Every order returns 2,367,180 correct, zero wrong and 618,804 abstained
primary bits. The stricter counts are 859,968, zero and 135,360.
The majority stressor retains Full's 69,192 errors, with 15,624 empty
candidate sets. Exact search cannot establish that the teacher belongs
to the grammar. Across the 128 held masks, all 256 possible reply vectors
and ten priorities, 327,680 additional comparisons preserve exact IDs.

## Resource boundary

The column payload is 324 bytes and the index adds 512 bytes from
2,592 candidate bits. Building the common reference graph and checking
all 243 inputs takes 29,160 Tensor8 calls. The experiment also builds the
four-role evidence table, the 36 archive and matched syntax pairs per
protocol, rechecks both image generations and runs two dormancy cycles
per bank. Each protocol uses 27,648 development records and replays
them from zero. Even the initial Full development fit alone accounts
for 2,239,488 column checks. This exceeds the 546,120 primary witnesses
that could theoretically be saved under fixed survivor counts. The
actual development verifier and paired alternatives add further work.
Direct intersection requires only the candidate columns and row index.

Three separate release runs measured the same warm primary workload.
Each uses one warmup, then 12 rotated samples with reversed order in the
second half. Every ID and vote buffer must match Full after each sample.
Ranges below are the smallest and largest of the three run medians.

| Method | Milliseconds per 124,416 queries |
| --- | ---: |
| Full column scan | 36.49–40.55 |
| Fixed witnesses | 11.47–13.97 |
| Credit witnesses | 13.67–16.85 |
| Direct row intersections | 4.01–5.00 |

The warm timer includes fitting and voting. Graph construction, credit
training, replay, validation and fixture preparation are outside it.
The combined primary audit and setup preceding each run took 0.89–1.02 s.
The rebuild test charges index construction inside each batch of the
first 4,096 observations while holding the verified columns constant.
Paired Full runs use the same chunking. At tested batch sizes 1, 2, 4
and 8 Full was faster. Results varied at 16. Direct row intersection
won in all three runs at 32, 64, 256, 1,024 and 4,096. This local result
does not determine a general threshold or an end-to-end speedup.
