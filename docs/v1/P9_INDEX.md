# R-P9-INDEX and marginal archive cost

See the [study sequence](README.md) and [subsequent matched reuse control](P9_REUSE.md). The original measurements below retain their own protocol.

Private WP5 / D controls on the recovery branch. No learned selector is in
use. The existing credit, majority and binding-shift failures still apply.

## Reproduce

From the repository root with the pinned Rust toolchain, run

```bash
cargo test --locked -p monade-core --example wire_eval --example active_eval
cargo build --locked --release -p monade-core --example active_eval
target/release/examples/active_eval --index
target/release/examples/active_eval --index-cost
target/release/examples/active_eval --index-marginal
bash scripts/check-recovery.sh
bash formal/check.sh
```

Lean 4.19.0 is optional. Only deterministic reports are pinned. The
timing CSV uses nanoseconds for each complete sample.

## Intervention and invariant

Keep the physical input writer fixed. A uses the original five-role
graph. B exchanges readers b and c. C keeps just prefixes 0 and 8.
D removes first-gate sharing. All four builders check every ternary
input against the gate oracle before constructing a lookup. Each visit
borrows a single immutable panel and constructs a fresh row index.
The old borrow ends at the boundary, even for an equivalent graph or a
return to A. No cache key, serialized index or generation counter is needed.

Start with the exact query support, a subset of the panel IDs. Intersect
with the positive or negative IDs for each observed row, stopping on
empty. Raw values are masked at observation time. Malformed observations
with a positive outside the known mask are rejected by both arms. Votes
refer to the current panel's columns and require nonempty unanimity.

Order.sparse proves equivalence for any list of observations assuming
an exact transpose on the support. Order.parity then applies to the
shared vote function. Rust still has to establish the representation,
fresh binding and correct bit operations. On support {27,45}, row 27 true
selects 45 then 27 then 45. On singleton 9 with no observations the ID
never changes but the vote on row 28 flips twice.

## Checks

Across A → B → A → C → A → D → A, each visit compares the exact ID mask
and both vote masks to a scan on all 256 possible replies to each of
128 cuts (4096 through 4223). All 229,376 comparisons passed. The first
three distinct panels match an independent scalar enumeration.

| Layout | Units | Empty | Single | Multiple | Known bits | Positive bits |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| A | 120 | 28,704 | 1,816 | 2,248 | 116,101 | 55,595 |
| B | 120 | 28,671 | 1,794 | 2,303 | 117,248 | 56,264 |
| C | 28 | 31,280 | 941 | 547 | 45,170 | 20,888 |
| D | 126 | 28,704 | 1,816 | 2,248 | 116,101 | 55,595 |

The ternary regression separately enumerates all 6,561 assignments of
unknown, false and true on eight selected rows across A, B and C for
four support masks each. It poisons the unobserved values and checks
that deleting evidence never removes a fit. These are finite checks
of lookup equivalence. They do not measure correct generalization.

## Paired timing

The fixture alternates outputs of IDs 80 and 0, with 0, 1, 8 or 32
observations. The same schedule runs on the panel, pair {0,80} and
singleton {80}. Full scans only the requested support and skips fitting
on empty evidence. Each sample has 1,792 queries and 1,792 / uses
visits. Each visit ends the previous borrow and builds a new index,
even at the A/A boundary between paths. Each arm writes every ID and
vote to an output buffer. Compare the entire buffer outside the timer.
Use a warmup then 12 paired samples with alternating order per run.

Three release runs on this Linux x86-64 machine (Rust 1.97.0) gave the
following ranges of run medians for eight observations and panel-wide
support. Times cover all 1,792 queries, in microseconds.

| Uses per visit | Panel preparation | Full | Rows | Faster row samples out of 36 |
| ---: | --- | ---: | ---: | ---: |
| 1 | verified | 399–658 | 6,602–9,309 | 0 |
| 8 | verified | 422–593 | 918–1,551 | 1 |
| 32 | verified | 435–538 | 209–280 | 34 |
| 256 | verified | 393–571 | 61–71 | 35 |
| 256 | rebuild | 14,023–18,018 | 13,328–16,981 | 20 |

The same ordering of medians held on verified panels with 1 or 32
observations. Full won every median on singleton and pair supports and
with no observations. Cold graph reconstruction narrows the difference.
With just 20 of 36 cold pairs favoring rows, leave the crossover open.
This workload cannot set a production threshold.

The common panel occupies 368 bytes on this target. Each row index has a
512-byte payload and occupies 528 bytes including reference and padding.
The experiment reserves one fixed stack slot for the active engine.
Transposition visits 2,592 bits per build even on C. Dropping the borrow
requires no scan or I/O. Fixture generation, reports and the retained
comparison buffers are outside the timer. Cold mode adds rebuilding and
verifying all seven graphs for both arms, 183,222 Tensor8 calls per arm.
It reconstructs derived state in memory and does not measure disk I/O.

## Archive contribution

The separate marginal control tests all 36 two-entry banks. A pair of
evidence traces per prefix determines the active support. Each bank
undergoes two verified sleep/wake cycles over A → B → A. Each visit
compares an evidence-selected graph to a transient graph with first-gate
sharing on the same 18 IDs. Both use either scanning or a fresh
row index. The test checks all local IDs and votes, then the union with
the 63 excluded candidates against Full. The common complement and final
vote are computed once and charged equally. Inputs cover all 81 original
teachers and nine majority sources on 128 masks per visit. Teacher
identity and hidden labels are unavailable to search.

All four arms matched on 1,244,160 observations. Local search alone
missed at least one valid ID on 1,074,799 of them. This is a count of
incomplete sets, not a count of wrong predictions. In B, 15 pairs retained
neither original prefix table, 18 retained one, and just three retained
both. All original A columns returned exactly after the second wake.

| Cost over 108 visits | Archive | Transient syntax |
| --- | ---: | ---: |
| Local graph Tensor8 calls | 734,832 | 728,271 |
| Additional bits visited if indexed | 279,936 | 279,936 |
| Complement column checks | 78,382,080 | 78,382,080 |
| Sum of serialized image lengths at visit entry | 14,220 B | 0 B |

The archive uses 28 units per bank. Syntax uses 27 on nine pairs and
28 elsewhere. Both incur the common full graph validation (3,149,280
calls). Two indexed arms are retained together only for this comparison.
The sum of image lengths is neither peak memory nor total bytes written.
One trial holds a 117-byte initial image, then a 139-byte image on each
return, plus the 32-byte expected digest for verification.

Additional archive work follows from the executed health checks.
Discovery starts with one expanded 81 × 81 source graph. The pair load
checks the live and prior banks, 101 + 91 units per row. A full cycle
checks adjacent states with 101, 105, 109, 105 and 101 units per row,
counting each interior state twice. Across 36 pairs and two cycles this
adds 36 × 81 × (192 + 2 × 840) = 5,458,752 calls after discovery.
Evidence fitting, hashing, allocation and image manipulation also cost
work. The graph-only lower bound already fails the cost gate on every
visit. No net archive gain, automatic admission or deployment follows.
