# P9 experimental archive and shadow checks

See the [study sequence](README.md) and [subsequent matched reuse control](P9_REUSE.md). The original measurements below retain their own protocol.

This private reconstruction lives in the monade-core example active_eval.
It makes no changes to the learner, mixer, codec, production persistence,
Tensor8 or constitution. It does not import historical macro_eval images.

## Reproduction

Run from the repository root with the pinned Rust toolchain on Linux.

```bash
cargo test --locked -p monade-core --example wire_eval --example active_eval
cargo build --locked --release -p monade-core --example active_eval
bin=target/release/examples/active_eval
"$bin" --archive-health
"$bin" --archive
"$bin" --archive-shadow
work=$(mktemp -d)
"$bin" --archive-demo "$work/archive"
"$bin" --archive-resume "$work/archive" b94ec2afc015256e000d2011d2931e5db42fd8a0cd62f519d65aec38f914d384
bash scripts/check-recovery.sh
bash formal/check.sh
```

The digest is specific to the deterministic demo. The last command requires
Lean 4.19.0. The recovery script compares report bytes, tests the cold loader
in a new process and also runs the earlier recovery checks.

## What was measured

The finite language is k(h(g(a,b),c),d) with ordered AND, OR and XOR.
Program IDs are 9g+3h+k. Row addresses are a+2b+4c+8d. The source layout
uses lanes 0,1,2,3. The second layout binds the same roles to 7,5,4,6.
Every graph build derives fresh physical IDs. An audit executes 81 separate
ternary rows with a fresh episode per row. An internal prefix is known on
24 rows and its consumers on 16. The direct Boolean oracle checks execution
and generates fixtures. All candidate columns come from Network.

Discovery consumes two complete 16-bit response traces, ordered by explicit
seeds. It requires unique fits of different programs with a common prefix.
Repeated copies do not count as recurrence. The two-slot trial requires a
fan-out saving over expanded execution. This is a deliberately weak test
of experimental eligibility. It does not justify deployment.

| Programs requested together | Expanded | Syntax sharing | Archive |
| --- | ---: | ---: | ---: |
| 27, one active prefix | 81 | 39 | 77 |
| 27, two active prefixes | 81 | 39 | 73 |
| 3, one common prefix | 9 | 5 | 5 |

Values are Tensor8 calls per input. The uncapped all-prefix diagnostic
takes 45. An inactive entry leaves the original programs expanded. There
is no saving over syntax sharing at equal support. A single program still
requires three gates. No gain from sequential single-consumer use is assumed.

The transfer census builds 137 networks. Two reference graphs cost
81 × (81 + 39) calls. Each of 27 independent one-entry trials checks
a local shared and expanded graph, a full archive graph and a second
shared vs syntax pair, costing 81 × (5 + 9 + 77 + 5 + 5) calls. The total
is 230,607 calls before fitting the cuts. Cached columns serve all cuts.
Fitting compares three columns per restricted search or 27 per full search.
Complement verification adds 24 comparisons after a restricted search.
These totals exclude file I/O, sorting, construction, voting and memory
allocation. No end-to-end speedup is inferred.

## Transfer and failure controls

Each of 27 tasks has 12,870 eight-label cuts. The other eight rows are
scored only after exact fitting and unanimity. Empty sets abstain. Cuts
overlap and do not provide independent statistical trials. A fixed source
pair (AND and OR wrappers) permits both repeats and the third wrapper.
All three possible source pairs must induce identical support. If novelty
were promised, XOR of the source columns alone would solve 27/27 missing
tasks and 432/432 bits. No learned transfer follows from that split.

| Search | Correct | Wrong | Abstained |
| --- | ---: | ---: | ---: |
| All programs | 2,287,468 | 0 | 492,452 |
| Supplied correct prefix | 2,732,976 | 0 | 46,944 |
| Cyclic foreign prefix | 205,474 | 81,847 | 2,492,599 |
| Retry full on empty only | 2,317,091 | 81,847 | 380,982 |
| Recheck excluded programs | 2,287,468 | 0 | 492,452 |

For target 0x07f8, observing mask 0x8787 lets prefix zero uniquely select
0x7f80. All eight held bits are wrong. This defeats empty-only retry.
The foreign_all line pools eight wrong prefixes separately per target.

The shadow experiment keeps both original and b/c-swapped bindings as
distinct hypotheses. It reindexes cached columns and fits all 54 identities
to the same observations. It does not acquire a second independent source.
The guard emits only when a local archive vote agrees with joint unanimity.
The first three counts always describe the joint survivor set. Duplicate
functions keep their identities. An empty binding contributes no votes.

| Binding test | Correct | Wrong | Abstained |
| --- | ---: | ---: | ---: |
| Original, joint | 2,089,323 | 0 | 690,597 |
| Six shifted XOR tasks, original only | 47,337 | 41,031 | 529,392 |
| Same six, joint | 523,816 | 0 | 93,944 |
| Same six, guarded local proposal | 11,004 | 0 | 606,756 |
| c/d exchange, joint | 967,918 | 148,927 | 1,663,075 |
| c/d exchange, guarded local proposal | 825,075 | 40,213 | 1,914,632 |

The six tasks have g different from h. Joint search protects only the
declared alternatives. The extra local veto costs coverage and still fails
outside the assumed family. Keep automatic routing disabled.

## Lifecycle and storage

The demo creates a fresh single-writer directory. Generation zero is empty.
It admits A, sleeps A, admits B, sleeps B, wakes A, sleeps A and rolls back
that final sleep. Both original traces per entry must survive. No pruning.
An image holds an eight-byte magic/version, u64 generation, history flag,
a counted live bank and optionally one counted prior bank. Entries carry
a prefix and status byte plus two seed/reply pairs of u64 and u16. Integers
use little endian. A 32-byte BLAKE3 checksum closes the image. Total disk
sizes run from 50 to 139 bytes per image. A temporary candidate can coexist
with the old file. These are serialized sizes only.

Loading checks a separately retained digest, bounded size, version, order,
evidence, generation and adjacency. Live and prior programs undergo replay.
Publication writes and syncs a new file, checks it by reading back, verifies
the expected old file and renames inside the directory before changing live
state. Restore failure reports an error after checking expanded execution.
A consumed rollback cannot be repeated. A corrupt file alone cannot supply
a trusted prior. Keep an independent backup. Unkeyed hashes do not authenticate
the author. Concurrent writers, hostile directory changes and durable recovery
across power loss are outside this experiment.
