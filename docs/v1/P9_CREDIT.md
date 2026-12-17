# R-P9-CREDIT

See the [study sequence](README.md) and [subsequent matched reuse control](P9_REUSE.md). The original measurements below retain their own protocol.

The experiment asks whether past utility identifies a useful stored prefix
when the next task arrives. It rejects automatic admission. In the primary
holdout, routing by credit adds 106,883 correct answers and 90,923 errors
on rows where unrestricted search abstains. The predeclared error penalty
makes that a loss of 256,809 points. This private experiment has no effect
on the production mixer, codec, knowledge store or checkpoint format.

## Reproduce

```bash
cargo test --locked -p monade-core --example wire_eval --example active_eval
cargo run --locked --release -p monade-core --example active_eval -- --credit
bash scripts/check-recovery.sh
bash formal/check.sh
```

The report goes to stdout and selection and replay counts go to stderr.
The formal audit uses Lean 4.19.0. The independent Python enumerations in
the diagnostics archive check 40 rows of the report and the two crossed
controls. Repeated masks and synthetic variants are not independent samples.

## What earns credit

Use the five-role panels and row order in P9_RELEVANCE.md. For each of
36 two-prefix banks and 64 worlds, create two contexts. The first context
favors the lower prefix on even worlds and the upper prefix on odd worlds.
The second reverses that preference. Each trial starts from zero credit.

Each context observes six distinct development tables. With p preferred,
q rival and z the first or second outside prefix according to context,
the primary program offsets from 9p are 0, 1, 3 and 4. The remaining
programs are 9q+6 and 9z+1. The stricter trial uses offsets 0, 1, 3 for p,
4 for q and 1, 3 for z. The two trials have different mixtures. They are
separate controls. Development cut i is 1024+12w+6c+j for world w, context
c and slot j. The eight rows have the lowest mix64(32i+r) values.

For each alternative, fit only those eight observations. The Full search
retains all exact candidates. A restricted search tries the nine programs
under one prefix and checks the remaining 72 when no local candidate fits.
Every output requires unanimity, with empty sets abstaining. Only then does
the judge evaluate the other 24 rows. The program table is checked against
the Tensor8 network. A candidate earns its utility minus Full utility,
with one point per correct bit, a four-point penalty per wrong bit and zero
for abstention. This scale is experimental. Only a unique positive maximum
selects a prefix. Ties and nonpositive maxima select Full. The frequency
baseline counts full development identities. Both options are frozen
before any held feedback.

The 140-byte journal contains a private version, ordered pair, world,
protocol, twelve mask/response records and BLAKE3 checksum. Replay checks
the external expected schedule and reconstructs scores from zero. The
journal is an in-memory synthetic fixture. It does not authenticate a
source. The live archive sleeps and wakes each entry separately through
the verified image loader. The physical cycle is shared over 64 worlds
per bank. After A→B→A the audit checks the exact A survivor IDs, choice
of local or Full execution, known bits and votes. It counts no extra
utility for replay. A rejected cycle leaves the initial image intact.

## Held tasks and controls

The primary holdout uses all 27 outer XOR tasks. The stricter holdout
uses nine tasks with both final gates XOR. Its development records never
use either final XOR gate. Shared earlier operations and the same finite
grammar still limit the interpretation. A scalar generator supplies the
held labels independently of network execution. Each context gets mask
4096+2w+c. Context swaps preserve the target and observed rows. The
majority source uses the same masks and lies outside this family.

| Uniform holdout | Correct | Wrong | Abstained | Utility |
| --- | ---: | ---: | ---: | ---: |
| Primary Full | 2,367,180 | 0 | 618,804 | 2,367,180 |
| Primary credit | 2,474,063 | 90,923 | 420,998 | 2,110,371 |
| Primary swapped | 2,477,157 | 92,266 | 416,561 | 2,108,093 |
| Primary frequency | 2,485,112 | 100,603 | 400,269 | 2,082,700 |
| Stricter Full | 859,968 | 0 | 135,360 | 859,968 |
| Stricter credit | 871,867 | 15,353 | 108,108 | 810,455 |
| Stricter swapped | 871,312 | 14,796 | 109,220 | 812,128 |
| Stricter frequency | 873,933 | 19,071 | 102,324 | 797,649 |

The primary choices were 3,889 preferred, 257 rival, 442 nonpositive
and 20 tied. Credit gains 43,104 over Full on preferred cases, loses
33,445 on rival cases and loses 266,468 on outside cases. The primary
2,278-point advantage over swapping disappears exactly when both masks
are crossed with both contexts. The same cancellation holds in the
stricter trial. The crossed score is a symmetry check, not a second
evaluation population.

As a sensitivity check, reweight preferred, rival and outside rows by
28, 7 and 1 to reproduce the primary development proportions. The
weighted credit gain over Full becomes 706,329 but frequency gains
892,075 on the same weights. These are hypothetical weighted totals.
They cannot establish contextual learning or justify accepting errors.

## Work and admission

The primary credit arm makes 28,976 local hits, 82,966 fallbacks and
12,474 Full choices. At 9 comparisons for a hit and 81 otherwise, this
costs 7,991,424 candidate comparisons versus 10,077,696 for Full.
Even one unrestricted development fit per record adds 2,239,488,
exceeding the gross savings before feedback verification, additional
counterfactual fits, graph audit, image replay or storage. The CSV counts
held fit work per arm. The instrumented census executes extra controls.

Transient syntax at identical support reproduces every decision. The
two-prefix graph uses 28 units versus 27 or 28 with transient sharing.
The initial generation costs 117 bytes per bank plus its digest. Two-slot
sleep/wake generations take 139 bytes plus the digest. The lack of strict
savings and the additional errors each fail the gate. Retain the complete
search and keep learning in shadow.
