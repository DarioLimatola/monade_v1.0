# R-P9-RELEVANCE

See the [study sequence](README.md) and [subsequent matched reuse control](P9_REUSE.md). The original measurements below retain their own protocol.

The private experiment tests two different questions. Can the available
labels identify a reusable prefix? Does persisting it save work over a
transient graph with the same support? The first answer depends on the
measurement policy. None of the 36 trial banks earns admission.

## Reproduce

```bash
cargo test --locked -p monade-core --example wire_eval --example active_eval
cargo build --locked --release -p monade-core --example active_eval
target/release/examples/active_eval --relevance
target/release/examples/active_eval --relevance-active
bash scripts/check-recovery.sh
bash formal/check.sh
```

The optional formal check uses Lean 4.19.0. See P9_ARCHIVE.md for the
private image format. No production checkpoint or codec fields change.

## Matched trials

Each input is a+2b+4c+8d+16e. The 81 programs are l(k(h(g(a,b),c),d),e)
with AND, OR and XOR coded 0,1,2. A program has ID 27g+9h+3k+l and
prefix 3g+h. Real Tensor8 panels on lanes 7,5,4,6,2 check all 243 ternary
inputs. The h, k, l exits must be known on 72, 48, 32 inputs respectively.
The scorer generates complete columns separately with bitwise operations.

Each archive uses two of nine prefixes. Discovery sees seeded AND and OR
source traces from four roles. Each pair is serialized and reloaded before
the trial. All 36 pairs see every task, including 28 pairs without its true
prefix. There is no supplied relevance flag. The selector receives a panel,
a mask of observed rows and only the positive bits under that mask.

For each cut i choose the eight rows r with the lowest mix64(32i+r).
Use i=0..255 for outer AND and 256..511 for outer OR or XOR. All nine
continuations remain eligible in both phases. Freeze the admission decision
before the second phase. The split holds out outer compositions. The same
27 intermediates recur and the sources are synthetic. A separate stress
source replaces the last two gates with majority(h,d,e) on i=512..767.

The unchecked route uses all exact survivors in the bank if precisely one
bank prefix fits. Otherwise it restores the full set by checking excluded
IDs. The experiment also checks the complement on every proposed shortcut
and requires the same survivors as Full. Empty sets abstain. A transient
syntax panel with the same two prefix IDs must agree with the archive on
every column and survivor. The report repeats routing diagnostics for
each arm. The score columns are specific to the indicated arm.

| Held outer OR and XOR, 497,664 trials | Correct | Wrong | Abstain |
| --- | ---: | ---: | ---: |
| Full and frozen policy | 8,633,700 | 0 | 3,310,236 |
| Unchecked local choice | 9,248,866 | 430,412 | 2,264,658 |

Of 182,338 local choices, 104,903 pick a foreign prefix. Only 26,408
preserve every exact fit. With m feasible prefixes there are m(9−m)
single-prefix banks and only 9−m that select the correct prefix for a
given in-family target. A sole local match can miss all 24 hidden bits.
The stress source yields 140,328 errors even for Full. The foreign count
is inapplicable to this source and left at zero.

## Costs and dormancy

The admission rule vetoes any lost correct bit or additional error on
development. The resource test requires fewer Tensor8 calls after a cold
replay and no larger topology plus image footprint. The proxy uses 60
bytes per hashed unit description and charges a 117-byte image and 32-byte
trusted digest. This is a conservative experimental rule. It has no
production ABI significance. Equal support makes lookup, survivor voting
and fallback identical. Even before extra discovery costs, no bank is
cheaper. Both entries sleep through separate verified changes. The final
139-byte images retain both evidence pairs. The held trial keeps the
unapproved proposal in shadow for paired comparisons.

* Full syntax costs 120 units per input. The two-prefix archive uses 28.
  Transient syntax needs 27 for nine pairs and 28 for the other 27.
* The four-role source table costs 6,561 calls once. Each generation-two
  trial takes 108 column comparisons for discovery, 216 on decode including
  adjacency, and 15,552 Tensor8 calls to check both live and prior graphs.
  All 36 replays total 559,872 calls. Both subsequent sleep replays cost
  another 1,224,720 calls together. All images are checked in memory.
* The 73 five-role graph audits take 516,861 calls. Cached columns serve
  all cuts. Full needs 60,466,176 candidate comparisons over the two
  in-family splits. The unchecked shortcut models 42,894,846 with reuse
  of local fits. Matched syntax has the same count. Exact rechecking
  returns to 81 comparisons per task and cut. Audit arms run separately.
  These are work counts, with no speed or resident memory claim.

## Adaptive measurements

The query planner starts from all 81 IDs. At each step it partitions the
survivors by each unused row and minimizes the absolute size difference,
breaking ties by row number. A reply removes incompatible programs.
A common fixed design needs 16 measurements for universal identification.
For each fixed c,d,e choose each successive gate to transmit its first
argument (AND if the other input is one, OR otherwise). Varying g then
forces a measurement at a=b=1 and a second one where a differs from b.
The 16 supports are disjoint and the test checks that mask 0xaaaaaaaa
suffices. This bound applies to a single nonadaptive design.

Adaptive identification takes six queries for 47 programs and seven for
34. The prefix is determined after five, six or seven replies on 36, 35
or 10 programs. All runs take eight queries to score 24 hidden rows. The
control pads with the lowest unused row. The challenge uses an unseen
combination of the inferred internal exit, d and e when possible. A later
contradiction erases the entire fit. All nine transcript prefixes replay
exactly. A bank may supply a vote only when all remaining IDs belong to
a single prefix it contains. The 648 such in-family matches agree with
Full. No query uses bank identity. Both arms achieve 1,944 correct held
bits and the same result is available without an archive.

| Outside the candidate family | Correct | Wrong | Abstain | Empty fits |
| --- | ---: | ---: | ---: | ---: |
| Lowest unused row | 16,952 | 6,928 | 29,472 | 1,228 |
| Challenge | 9,208 | 3,056 | 41,088 | 1,712 |

The stress census crosses nine prefixes with all 256 Boolean mappings
of (h,d,e), then excludes 81 in-family identities. The remaining 2,223
identities encode 2,095 distinct functions. The nine majority tasks form
a subset. Both policies still give 26 wrong answers on this subset.
The hidden rows can differ across policies. The table compares equal
query budgets. Individual held responses are not paired.
The board keeps automatic archive routing disabled.

### Paired regression

The separate paired test excludes every row queried by either policy.
On the remaining 52,011 external bits, padding gives 16,591 correct,
6,360 wrong and 29,060 abstentions. Challenging gives 8,855 correct,
2,972 wrong and 40,184 abstentions. The latter detects contradictions
in 568 additional cases but misses 84 previously detected cases. Neither
policy dominates. If correct decisions are worth one, abstention is free
and an error costs w, the challenge wins on this paired total only when
3,388w > 7,736. No such utility scale is adopted for production.
