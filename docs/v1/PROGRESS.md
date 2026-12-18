# Progress

## Recovery overview

**WP5 · checkpoint D · experimental P9** on `recovery/pr9-active`.
Start with the [resume protocol](RESUME_HANDOFF.md), the last entry in
this log and the last assignment on the [blackboard](BLACKBOARD.md).
The [roadmap](PLAN.md) tracks dependencies across WP0–WP9. Entries below
are chronological. The original baseline is retained for provenance.

| Experiment | Evidence and remaining limit |
| --- | --- |
| [Archive](P9_ARCHIVE.md) | Verified two-slot lifecycle. No advantage over syntax sharing. |
| [Relevance](P9_RELEVANCE.md) | Active queries identify the finite family. Shifted sources still cause errors. |
| [Credit](P9_CREDIT.md) | Restricting search by learned credit lost valid candidates. |
| [Order](P9_ORDER.md) | Exact fits preserved. Credit increased search work. |
| [Index and marginal cost](P9_INDEX.md) | Binding changes and replay verified. Speed depends on reuse. Archive admission rejected in this trial. |
| [Reuse and learning curve](P9_REUSE.md) | Matched cache veto. Synthetic context preference saturates by 10,000 episodes on this schedule. |
| [Academia](P9_ACADEMIA.md) | 212 versus 279 target labels. The small control tied the long run. Syntax sharing still wins on cost. |
| [Robustness](P9_ROBUST.md) | Hidden pairing and layout. The clean first pass saves 31 labels across both layouts. Noise reverses the gain. |

## Original handoff baseline

- Source baseline pinned: ba24313ddf46cd1c0bd04e352d65a30c62d646d1 (logos_fix).
- Original main and new main verified identical before handoff.
- WP0–WP9: not started; no builds or tests executed by handoff author.
- Next: inspect latest fixes, existing design docs and decision records; run baseline; implement WP0.
- Record each task, commit, test command, result, unresolved issue, and next step here.

## Documentation checkpoint — 2026-12-10
Owner-approved O1–O10 and N1–N8 recorded; communication/information exchange included as seventh instinct. Original Ludus v2 restored, architecture addendum and Lean/perception/relational/scaling specifications present. No Rust changes or tests by documentation author. Previous Codex session status remains unknown here; the earlier WP status is historical, not a verified current assessment. Resume by inspecting actual branch/worktree and previous session evidence, integrating these docs, running missing baseline checks, and continuing first unmet dependency. Update this log with actual commits and test results.

## Recovered baseline on develop (94be005)

The difference from 58c6ee6 through 94be005 is documentation only. The previous build and check of the locked workspace succeeded. The recovered debug test log records 193 core tests, 45 CLI tests, one xtask test and 203 doctests passed. No implementation had been committed before interruption. The diagnostic release benchmark on the previous engine reported 3.240 frozen, 2.225 prequential, 3.441 cold and 3.682 plain PPM bits/character on fingerprint e13427fdba42e79e. Cold decoding reproduced the input. This 203-work repository-text fixture and 64 MiB training table support regression comparisons; they do not establish independent corpus performance. No release or cognitive learning milestone follows from these numbers.

## Extended documentation checkpoint — 2026-12-10
ADG X1–X8, Critica B1–B9, recursive neural contracts P1–P12 approved and recorded; resume instructions in RESUME_HANDOFF.md. No source modifications or tests by documentation author. Codex interrupted again per owner; actual unpushed session state unknown. Reconcile branch/worktree, recover validated patches and test evidence, update this log and BLACKBOARD from actual evidence, resume first unmet dependency. Do not infer completion from approvals or restart completed work.

## Source recovery at 0566375

Merge 937578b preserves the local PPM and cold-mode commits. Pending engine and experimental files were present and assigned for verification. A-STORE 5b342c8 passed nine mindstore and nineteen table tests, including the recovered concurrent-publication regression. The earlier failed assertion compared volatile caches as well as serialized state. Next verify pending mind.rs integration and concurrent-reader behavior.

## Integrated recovery checks

The retained locked workspace run on Linux/Rust 1.97.0 passed 197 core tests, 2 tensor oracle tests, 53 CLI tests, 1 xtask test and 203 doctests. A-CLI c71f81f passed three targeted regressions for unit conversion and background job failure. A-RANK ed06061 and acfe381 restore candidate/score identity and causal known-unit rankings. Exact ranking scans the dictionary; large-vocabulary latency is unmeasured.

ADG-0 11b0969 measured two real CLI checkpoint generations after reading README and CHANGELOG. Among 66,049 first-order spelling counters, 1,433 temporal delta bits changed versus 2,353 under a seeded shuffle. Two diagnostic tests passed including corruption detection. These are counter densities; physical tree occupancy and net storage savings require separate evidence. B-EVID 642d859 and efb77ba exercise source-grouped conflicting claims and role/context controls in an isolated example. D-ORACLE f0897e5 exhausts legal single-lane mappings; c73967b is a pilot with unequal learning signals and compute, not a basis for selecting RRL. Next A gate: pin resume provenance and detect train/validation copies before using paired comparisons.

## Recovery through 2cfbddc

- Checkpoint concurrency: 27b0ec7 reads the trained model and learned-work ledger from one pinned generation. ab7306b compares the loaded revision under the writer lock before publication; stale writers get a reload error. The CLI suite passed 54 tests. 2cfbddc documents and checks an explicit table-only load budget for large legacy checkpoints. Physical power-loss durability and Windows execution remain unmeasured.
- Development corpus: 3b0fb0f adds a sealed-content-preserving split audit. Two tests passed, including the reproduced copy-1/copy-8 leakage. On the 203-work diagnostic it scanned 143 training and 24 validation works, skipped 36 sealed files, and flagged zero exact groups or prefix-sketch pairs. Sharing an underlying source can escape these checks. fcabc33 checks paired per-work membership, exact sign tests by origin block and Holm adjustment; 3 tests passed and the self-comparison produced 24 ties and zero BPC difference.
- Optional Lean: a1a8bab built with 4.19.0. Seven named theorems check D34 layout and finite XOR reconstruction; Lean rejected the deliberately wrong-base example. The four layout theorems use Classical.choice and Lean.ofReduceBool in addition to propext and Quot.sound. Rust refinement is open.
- ADG: 2f7c3fb measures 9,466 changed bits across 64 depth-2 prefix centres versus 15,612 under the rotated-parent control on CHANGELOG.md. These are learned concept centres. Complete encoding cost and transfer to other corpora remain open.
- Neural pilot: e21d7e1 bounded and reported forward operations on eight new seeds. Native gate selection reached 1,024/1,024 on each task whose rule was in the primitive family. Learners received different supervision; no mechanism was promoted to RRL.

## Causal evaluation and frozen controls

A-CAUSAL 73bc924 eliminates a future-vocabulary count from the Logos search surrogate. An escape represents an unseen target; its literal cost is common to the compared models. Fifteen release Logos tests passed, including suffix-independence and existing search goldens. A-CONCEPTS 7573d55 verified that benchmarking a saved mind skips training files unless an external lexicon fit is explicitly requested (10 bench tests passed). The legacy checkpoint stores mixer weights/levels and Logos, but does not store a concept lexicon or every runtime toggle.

A-FROZEN 6281626 + 7573d55 opt in to 1–8 frozen workers. On the 203-work fixture, five serial and five four-worker runs produced the same per-work bytes. Median frozen elapsed time dropped from 94 to 50 ms; whole-process CPU rose from 1.246 to 1.366 s and peak RSS from 157264 to 157444 KiB. Prequential learning remains ordered.

## Typed function and benchmark checkpoints

- 1e84fc3 isolates external compressor artifacts for each invocation, counts output without buffering an entire compressed stream, and distinguishes missing tools from failed measurements. All 11 targeted benchmark tests passed. A-RUN 9d14d52 captured paired Linux release runs with the same 24 validation works, 18,706 characters and full held digest. Three runner tests passed. The repository-text fixture does not establish source independence.
- C-LOGOS a9b324a/f8f0bad implements a separate bounded byte/Boolean registry, stable content identities, type-checked acyclic calls and checksummed reload. Five isolated tests passed including discovery of a composition and evaluation after reload on 192 unseen bytes. H-GENESIS ab10342 selected call graphs from demonstrations. Across 32 synthetic seeds, composed functions solved 5,120/5,120 held-out bytes and 8,192/8,192 downstream routing cases. The uncomposed control solved 122/5,120 and identity routing 191/8,192. The supplied routing adapter and restricted primitive family define the transfer boundary.

## Scoped relation queries

B-MEM f6d72d2 promotes a single bounded relation graph to core. Three core tests and five example tests passed. A query returns its support and counterevidence grouped by declared origin; exact handles are graph-local and references are world-scoped. The CLI now accepts `ask SUBJECT PREDICATE OBJECT --context NAME --at TICK --evidence FILE` and emits JSON. On a two-observer document the built CLI returned supported at tick 2 (row 1), conflicting at tick 4 (rows 1 and 2), and unknown at tick 7 (empty evidence). A regression also checks reversal of ordered roles. This is direct recall with supplied symbols and reported source confidence. General language understanding, calibrated confidence and independent-source certification remain open.

## Bounded reasoning, optional proofs, and visual grounding

E-REASON 6ada153/1de3b6c exhaustively matched an independent three-node transitive-closure oracle in 4,608 decisions. The integrated CLI 4854912 passed its process-level regression for explicit transitivity, row IDs, weakest source confidence, time scope, unknown, and partial results. The relation rule comes from the caller. C-REFINE f09a2b2 checked 1,807 Rust-generated D34 cases in Lean 4.19.0; malformed fields and deliberately false expectations were rejected. This is finite conformance plus the earlier algebraic proofs, not a proof of all Rust executions.

F-WORLD 4868120 passed four tests for bounded private scene edits, immutable parents and an integer renderer. G-PERCEPTION 695f2b4 passed two tests. Both trained prototype methods got 1,536/1,536 forward and reverse retrievals on the same 192 held-out synthetic stimuli under eight label remappings. The weighted shuffled-pair control abstained throughout; the equal-weight shuffled control got 344 forward and 352 reverse. Supplied segmentation and silhouette features restrict what these measurements establish. Learned weighting did not improve accuracy over equal weights.

One earlier integrated release CI run caught a changed diagnostic for a missing arena. A-BUDGET 61a19ff corrected the diagnostic in the streaming manifest reader; verify the full CI on the integrated revision.

## Recovery on 2026-12-12

Fetched origin/develop 0566375, already included. The archived 96d382b run passed cargo check --workspace --locked, cargo all --locked (289 unit/integration and 203 doc tests per profile) and 15 release example tests. This includes A-BUDGET 61a19ff and A-ZSTD 184f221. The latter checks concatenated and skippable frames and rejects truncated or corrupt compressed input in the benchmark and audit. The manifest reader now streams, while the writer still materializes its manifest.

Recovered A-SCARS c4ea053. The scars reader grows only as words arrive and rejects unequal/truncated filter lengths without replacing the prior filters. Both debug and release cargo test --locked -p monade-core --lib scars_stream passed. The Python suite passed 38 tests. A real large stream can still consume large memory. Next use cargo run --release --locked --example rank_cost (f872595) to compare exact rankings and cost before and after sharing work across candidates. Review the recovered local session controller independently.

## ADG-1a counter experiment

1548c3f adds an isolated temporal snapshot for spelling and SEE. Run tools/.venv/bin/python -m monade_tools.adg_delta MIND/gen-000001 MIND/gen-000002. The earlier README → CHANGELOG diagnostic (manifest prefixes fbce9e and d135d0) reproduced the target byte for byte. Including base and headers, 539802 raw bytes became 274039 (4138 dependent bytes). Compressing each artifact independently with Zstandard 1.5.7 level 3 yielded 6042 versus 5248 bytes. One Linux run took 16.73 ms to encode and 0.70 ms to restore and verify, excluding compression. The seed-42 dense control cost 1087 extra uncompressed bytes. Four test_adg*.py tests passed. No change to production readers. Next measure independent transitions, full arena costs, bounded rebasing, RSS and random access before considering adoption.

## Single-goal cognitive session

88efec7 runs Studium, Ludus, Somnium and Reflectio in one bounded byte-transform session. The existing Library selects among 521 supplied primitive candidates and checks a disjoint validation set. One admission split compares against identity. A failed gate leads to abstention. Delayed reports can revert the private registry. The scheduler, comparison rule and resource ceilings are supplied. Signal counters are task proxies. The trace retains all origins even though the library entry names only the first training origin. Different source IDs do not prove independence.

cargo test --locked -p monade-core --lib modes:: passed 5 tests in debug and release, including a confounded addition vs XOR case, rollback at capacity, and paired recipient outcomes. After independent review the implementation now records feedback origins and reserves correction space before replying. This is a local session on fresh inputs. Repeated revisions to one observation, persistent resumption, negotiated communication and a learned scheduler remain open. Next run independent procedural controls with a hidden evaluation split.

## Ranking cost, first pass

fb12c97 shares votes and reuses a trace. cargo test --locked -p monade-core --lib passed the shared_vote and generated_ranking filters. A test compares each Q32 value with individual probes including contexts above 256 units where exclusion is skipped. Nine interleaved release runs of rank_cost versus f872595 retained all six digests. Median total microseconds for eight prompts with 4096 generated words dropped from 8196 to 6521 for the vote and from 49080 to 45199 for the mixer. This is an artificial generator benchmark. Next share mixer prefixes and verify every leaf against the encoder, including sparse paths and lexicographic ties.

## Exact prefix ranking and falsification

33597a2 shares the mixer flag, digit probabilities and forced edges between traversal and coding. The pending stack stores only active branches, at most one sibling per tag bit. Pruning keeps all ties. Compared with f872595, nine interleaved release runs of rank_cost produced the same six digests. Median total microseconds per eight mixed queries changed from 919 to 137 (128 words), 10544 to 1182 (1024) and 47898 to 3967 (4096). Vote medians were 229 to 159, 1725 to 1335 and 7683 to 6520. These synthetic timings do not predict corpus throughput. cargo test --locked -p monade-core --lib mind::tests --release passed 39 tests, including all-leaf Q32 and top-eight checks. Workspace clippy passed. A separate local rustc harness linked the archived 96d382b and current release libraries. Both decoded README.md plus CHANGELOG.md exactly across three levels with words enabled and skip redundant on/off. Length-prefixed streams matched byte for byte (combined SHA256 7d7e70ea7607171dfeff0735b5aff930c523e09defcc9bffb63f8d0f427821fa).

H-SESSION b76e496, cargo run --locked --release --example session_eval, two tests passed. Seven offsets times five permutations and 64 withheld queries per run. Balanced addition hit 2240/2240, identity baseline 0. When every admission input hid the difference between addition and XOR, 35/35 proposals were accepted and 0/2240 answers correct. A disconfirming judge rejected 35/35 and delayed challenges rolled back 35/35. Both then abstained on all queries, as did shuffled and identity-tie sessions. Identity baseline was perfect on the identity arm. This is a public synthetic diagnostic. Next compare one selected training question with a blind query from the same authorized pool before admission.

## Active training question

438778f adds one optional training-only question before validation. Every fitting supplied byte primitive votes on the offered inputs. The deterministic policy chooses maximum pair disagreement. Its blind control computes the same scores then takes the first input in a seeded permutation. Every offered input is barred from subsequent splits. The teacher provides one observation, with a new declared source. cargo test --locked -p monade-core --lib passed the modes:: (6) and functions:: (5) filters, and cargo test --locked -p monade-core --example session_eval passed 3 tests. Clippy passed.

cargo run --locked --release --example session_eval, permutations 105–139, 16 acquisition inputs and 64 withheld queries per seed. Addition scored 2240/2240 with disagreement and 1152/2240 with blind selection. On XOR both policies scored 2240/2240. All answered all queries and each arm reserved 900270 evaluation units. The policy and primitive grammar are supplied. These are repeated permutations of seven single-bit offsets with a deliberately informative acquisition pool. Gains outside that setting remain untested.

Integrated smoke checks passed on 438778f. The CLI passed 18/18 self-tests and Specchio served the local page, stats and job state. With the 203-work fixture frozen CSV matched the prior file and was identical for one and four workers. Frozen 3.240, prequential 2.225, cold pure 3.473, cold structural 3.441, plain PPM 3.682 BPC. Cold round trips passed. Peak RSS reported 154 MB for four workers. Concurrent CI invalidates speed comparisons. The Python suite passed 40 tests and formal/check.sh verified 1807 vectors plus two negative controls. Next pin benchmark checkpoint and score file identity to the report.

## Provenance and reload diagnosis

A-PIN a2fcb69 hashes the exact manifest while parsing it, the learned ledger (including legacy external lists) and the frozen CSV bytes. The paired comparator checks the file hash when present and reports missing provenance for old reports. Shared keys are based on Wikidata IDs or file stems. Training content remains unverified even with zero matches. cargo all --locked on the preceding 438778f source passed 298 unit/integration and 203 doc tests per profile plus 18 release example tests in a separate run. After A-PIN, cargo check, fmt and clippy passed, cargo test --locked -p monade-run passed 61 tests in each profile, and Python discovery passed 41 tests. Direct file hashing matched the emitted manifest and ledger on a saved generation. The CLI correctly refused --limit with --mind. Retried without the training limit.

On the same 24 diagnostic works, training with default concepts gave 3.240 frozen BPC. Loading that mind with the default external lexicon disabled gave 2.419. Explicitly refitting concepts and groups on training data gave 3.191. Disabling words, concepts, groups and Logos for both save and reload reproduced the entire per-work file (2.421). The existing format omits the word window. Next isolate that effect with opt-in, digest-checked reconstruction from the original training prefix. Preserve ordinary --mind behavior and the stored format.

## Restoring the benchmark word window

809a1e8 provides opt-in bench --mind M --replay-window HASH. Use the training report's window BLAKE3 and original concept and word options (README). Only a matching ordered training prefix is replayed. The hash covers IDs, decoded text and window state. This does not certify every model setting or persist external concepts. No stored bytes changed. The 143-work training prefix and explicit --concepts yes --groups yes recovered 3.240 frozen and 2.225 prequential BPC after reload. cmp confirmed identical 24-work CSVs with BLAKE3 fe9efca197d24b7face3f422be007528e9754f329b5b679da97566f5a8b012a9. An incompatible words-only attempt failed without emitting a CSV. cargo check --workspace --locked, clippy, the targeted debug replay test and 62 release monade-run tests passed. Next retain this comparison in regression coverage.

## Replay regression

502bee3 adds a 64-work synthetic CLI-settings regression. cargo test --locked -p monade-run replay_with_explicit and workspace clippy passed. The test checks the actual CSV, unchanged current generation and no score output on a bad digest. Next make the previous ephemeral fixture reproducible from its source commit for future comparisons.

## Reproducible diagnostic corpus

44d3864 rebuilds the development fixture from 58c6ee6d9bb5921fd65e1034cc3dd9c3f314f002. From repository root run `tools/.venv/bin/python -m monade_tools.diagnostic_fixture NEW_DIR` then `target/release/monade-run bench --corpus NEW_DIR --held 1 --memory-mb 64 --limit 1 --per-work scores.csv`. The two fixture tests passed in a 43-test Python run. All 167 emitted files matched the previous development files. The 36 test entries are omitted. Rust reproduced the original training and validation digests and frozen CSV. There are 143 training works and 24 validation works. They share source documents and cannot support an independent scaling claim. Next reconcile integrated results and establish a bounded allocation test for the next checkpoint.

## Integrated checkpoint on develop, 2026-12-12

The last verified owner revision is 0566375, already an ancestor. No change to main, release status, legacy ABI or constitution. Linux, pinned Rust 1.97.0. Source 502bee3 passed cargo check --workspace --locked and cargo all --locked (format, clippy, integer rule, 300 unit/integration tests and 203 doctests in each profile). cargo test --workspace --examples --locked --release passed 18. Python discovery passed 43 through 44d3864. The last Rust change 05b60d4 affects only monade-run. After it, workspace check, format and clippy passed, cargo test --locked -p monade-run passed 63 unit and one integration test in debug and release. Final integrated rerun at b5c1f4e included the writer. cargo all --locked passed 301 unit/integration and 203 doc tests per profile (504 debug, 504 release) with format, clippy and no-float checks. cargo test --workspace --locked --examples --release passed 18. Python unittest discovery passed 43. The optional Lean 4.19.0 formal/check.sh audit again passed 1807 Rust vectors and rejected both negative controls.

A-SPOOL 05b60d4 writes the original manifest grammar incrementally, buffering up to 256 KiB of page rows for one arena before spilling to temporary storage in the unpublished generation. The bound excludes fixed buffers, allocator overhead and OS file caching. Added partial-write, empty, final-page and forced-spill tests plus an injected interruption before manifest publication. Across three paired 128 MiB diagnostic runs, every one of 11 files matched by size and BLAKE3. Median save time was 84 ms in both versions. Median Linux wait4 peak RSS was 223412 versus 223220 KiB, process CPU 1.509 versus 1.439 s and wall 1.412 versus 1.325 s. These small runs stayed below the spill threshold and do not establish a speedup.

A first random stress corpus generated only 87150 bytes of context hash rows, below the intended spill threshold. Repeating each training work three times produced 475160 bytes of context hash rows. The 31303796-byte generation and frozen CSV matched the prior writer exactly by size and BLAKE3, and both release binaries loaded each other's generation. The spill costs additional transient disk space. Real power loss, Windows and storage exhaustion still require tests.

### Remaining dependencies

- A, WP0–2. The reader retains the per-page index and work ledger in memory. An explicit table budget alone cannot govern peak RSS. The legacy ledger gives names only. Window replay requires the original training prefix and external settings. Source-independent corpora, matched scaling and ablation runs remain open.
- B–C, WP3–4 and WP6. Geometry, relation evidence and typed functions have finite oracles. Contextual attention, retrieval cost, generative recursive memory, larger compositions and Rust proof refinement remain open.
- D–E, WP5 and WP7. No RRL winner. The integer learning pilot, synchronous network and deterministic local session remain distinct. Next neural slice is a versioned optional signed readout keyed by UnitId and topology with known masks and exact resume. No implicit modification to Tensor8, scores or mixer.
- F–H, WP7–9. World and vision pilots, structured evidence CLI and procedural byte tasks remain restricted. Grounded compositional dialogue, repeated revision, longitudinal retention, independent Academia suites and integrated validation remain incomplete. Audio is deferred.

Next implement A-INDEX in crates/monade-run/src/mindstore.rs. Start with `cargo test --locked -p monade-run mindstore::tests`. Add a bounded manifest-index allowance shared across arenas before reserving hash storage, test an exact fit and a one-page excess distributed across arenas, preserve legacy compatibility, and rerun `cargo all --locked`. Keep the overall RAM governor separate from this narrow guard.

## Reader index allowance

Resumed develop at c95fa1d. Fetched 0566375 remains included. Rust 1.97.0 baseline passed 15 storage tests. All four attempted specialist assignments failed on quota, so the coordinator implemented and tested these changes. Additional review perspectives are simulated. Commit 621872e limits the total number of 32-byte hashes across arenas, rounding each arena up to a 4 KiB page boundary. MONADE_INDEX_LOAD_BYTES sets a positive byte allowance, default 256 MiB. This engineering default allows up to 32 GiB of full arena pages. Increase it explicitly for larger trusted checkpoints. The charge covers indexed hashes only, excluding allocator overhead, ledger contents, table and other runtime state. Loading and publication check the same allowance. Errors leave the current generation unchanged.

cargo test --locked -p monade-run mindstore::tests passed 16 tests, and --test index_budget passed the process-level test. cargo test --locked --release -p monade-run passed 66 tests. On the saved synthetic spill generation the debug CLI accepted 240672 bytes and rejected 240671 at the learned arena. Format and package clippy passed. Next add the isolated D-SIDECAR with a masked signed readout and exact tick-bound supervision.

## D-SIDECAR and D-PROOF

Resumed 20ef98e. Fetch found no remote-only commits. Eight new independent specialist assignments succeeded alongside the coordinator after the earlier quota failures. Commit 778f71a adds an optional masked signed readout to selected units in ticks, with unit-rate mistake updates on known lanes, distinct signed bias, and one known label per completed tick. Missing targets leave feedback open. Abstentions consume a supplied label without training. MREAD v1 contains sorted records, the intact MTICK snapshot and a digest. A one-unit one-head image occupies 161 bytes including both digests. Topology is supplied externally. This experimental format is separate from the engine memory. Checksums do not authenticate data. The caller must track task and fork provenance. Legacy Tensor8, Score and the codec are unchanged.

Rust 1.97.0 passed 6 ticks unit tests, 5 adaptive_resume tests, 1 readout_oracle test and core Clippy with warnings denied. The independent oracle covered all byte/mask pairs at six parameter sets (393216 decisions, 1179648 label cases). A 256-tick run reproduced snapshots across repeated mid-feedback restores. Malformed second records failed atomically. Commit b318916 adds four named Lean arithmetic results with pinned axioms. Lean 4.19.0 bash formal/check.sh passed including 1807 D34 rows and two negative controls. The model establishes widened accumulation and saturation bounds. Rust refinement, generalization, training-data provenance and learning efficacy remain separate questions.

Next run D-LEARN using the existing native gate search with polarity, signed raw threshold and a fixed adjacent XOR feature bank. Group complements before splitting to prevent feature overlap. Keep comparison external to Mind.

## D-LEARN, grouped development pilot

07875ab. Reproduce with `cargo run --locked --release -p monade-core --example readout_eval`. The two new example tests and five existing RRL tests passed, including separation by byte AND by XOR feature identity. Clippy passed. Five release runs emitted identical 512-row CSV data, SHA256 3fc06023f02fcccbf63f6ba17131deb4bd0575e999e36b81580c323c98ea8256. During concurrent workspace tests, median elapsed 167626 µs, user 59291 µs, system 0 µs, maximum child RSS 1200 KiB (Linux wait4, compiled launcher). These are whole-process observations including CSV output. No CPU ranking.

Sixteen deterministic rotations/polarities, 96 fit, 32 validation, 128 held out per trial. Each split keeps complement pairs together and shuffles within partitions. The 2048 evaluations per cell reuse a finite byte domain. They are dependent. Labels come from a separate bit count. The validation columns record accuracy during training without changing selection. Reported cells give total correct with real / shuffled training labels. Frozen zero weights predict true everywhere.

| Task | Native gate with sign | Threshold | Hybrid | Frozen | True threshold validation at epochs 1/4/16 of 512 | True hybrid validation |
|---|---:|---:|---:|---:|---:|---:|
| Adjacent XOR | 2048 / 1060 | 1047 / 1031 | 2046 / 1138 | 1040 | 246/239/246 | 512/512/512 |
| Separated XOR | 2048 / 938 | 993 / 996 | 960 / 1004 | 994 | 261/262/267 | 258/244/240 |
| Majority of three | 1490 / 1003 | 2029 / 1126 | 1024 / 1024 | 1024 | 502/509/509 | 256/256/256 |
| Parity of three | 908 / 1023 | 944 / 1034 | 1024 / 1024 | 1024 | 246/259/265 | 256/256/256 |

The native route selects among 256 supplied atom/lane combinations and their signs. The hybrid learns weights on a supplied adjacent-XOR ring. Neither demonstrates discovery of XOR. Complementary inputs have identical ring features and opposite majority/parity labels, forcing exactly half correct on these paired sets. Even perfect validation on adjacent XOR missed two held examples. Threshold succeeded on majority. No route solved three-bit parity. No RRL winner or codec promotion.

Per active fit the search spends 3072 Tensor8 calls, the two supervised routes spend 1536 calls plus eight products per call. Both total 24576 forward terms. Excludes comparison, wiring, allocation, updates, evaluation and unequal label exposures. True threshold updates across the 16 fits by table row were 13333, 13622, 188, 12016. Hybrid updates were 97, 12086, 13532, 14026. Each mistake attempts nine coefficient writes. Validation and evaluation cost 1280 terms for logic and 3584 for either adaptive route. The next comparison tests delayed feedback during intervening actions against exact replay, before assigning any temporal credit mechanism to the engine.

## D-DELAY and integrated validation

933c746 adds a development-only comparison for neural decision N2, test N3. Reproduce with `cargo run --locked --release -p monade-core --example delay_eval`. The output is 768 rows including validation, held accuracy, penalties, visits, nonzero credits to the due action and weight clipping. Five byte-identical release runs produced SHA256 6720adb4deb10d51175e13dd1d6070165ea633dc987785c7dc1328216dd6e1ae. Linux wait4 measured median elapsed 10293 µs, user 10224 µs, system 0 µs, peak RSS up to 1092 KiB. An uncontended repeat of D-LEARN also preserved its digest (five runs, median elapsed 33716 µs, user 32333 µs, system 0 µs, peak up to 1228 KiB).

The teacher chooses a rotated bit or a three-bit majority and polarity. Sixteen fresh seeded byte permutations per task, each 96 fit / 32 validation / 128 held, repeated finite domain. Four passes give 384 greedy actions per fit. Feedback for an earlier decision arrives **after** the current action. At most nine unresolved actions. The learner receives a penalty for a wrong decision, zero otherwise. The binary outcome plus the action reveals the entire target. Aligned replay has the advantage of knowing the FIFO correspondence. The other routes update using the newest action, one pseudorandom pending action or a sum over unresolved actions with independently halved contributions. Frozen stays at zero. This tests attribution given fixed delays, without a value estimator, exploration or learned timing.

| Task | Lag | Aligned | Trace Q4 | Trace Q8 | Newest | Blind | Frozen |
|---|---:|---:|---:|---:|---:|---:|---:|
| Single | 0 | 2048 | 2048 | 2048 | 2048 | 2048 | 993 |
| Single | 1 | 2046 | 1737 | 1737 | 1137 | 2046 | 993 |
| Single | 4 | 2046 | 992 | 992 | 1122 | 1561 | 993 |
| Single | 8 | 2046 | 1017 | 941 | 1030 | 1413 | 993 |
| Majority | 0 | 2042 | 2042 | 2042 | 2042 | 2042 | 1013 |
| Majority | 1 | 2037 | 1325 | 1325 | 1134 | 1954 | 1013 |
| Majority | 4 | 2043 | 1076 | 1076 | 1087 | 1314 | 1013 |
| Majority | 8 | 2040 | 1039 | 1147 | 1146 | 1353 | 1013 |

Correct out of 2048 dependent evaluations per cell. Q4 uses 16 shifted right by age, so the due term vanishes after four ticks. The exploratory Q8 control suggested during review uses 256. At lag eight it retains the due term but gives it 1/256 of the current action's magnitude. No weight clipping occurred. The higher precision helped majority and hurt single. Neither trace warrants integration. Equal action counts leave unequal update cost. At lag eight on majority, Q4 visited 27572 actions including zero contributions and credited zero due actions. Q8 visited 27183 and included all 3051 due actions with nonzero weight. Aligned made 301 visits. Rebuilding these traces uses a queue. The pilot has no persistent in-flight resume or production state.

### Integrated checks on develop

- Rust 1.97.0 `cargo check --workspace --locked` and `cargo all --locked` passed including integer-only scan, formatting, Clippy, 309 tests and 203 doctests in each of debug and release. D-DELAY was added during the suite. After its last edit, workspace format, check and all-feature all-target Clippy passed again. Five D-DELAY tests passed debug and release, and `cargo test --locked --release --workspace --examples` passed all 25 example tests.
- `tools/.venv/bin/python -m unittest discover -s tools/tests` passed 43 tests. Optional Lean audit and D34 conformance passed as recorded above. Release CLI check passed 18/18.
- Rebuilt release CLI, repeated diagnostic bench with 64 MiB table, held 1, limit 1, four frozen workers on the retained 143/24 shared-source development fixture. Fingerprint e13427fdba42e79e. Per-work CSV matched the prior baseline byte for byte. Frozen 3.240, prequential 2.225, cold-pure 3.473, cold-structural 3.441, plain PPM 3.682 bits per character. Cold decode identical. Peak RSS 153 MB, 935 ms end to end. PPMd unavailable. No additional compression gain or independent corpus claim. No sealed access.

Open items from Remaining dependencies still apply. The readout and fixed-lag pilots are partial D evidence only. Next implement a bounded counterfactual gate comparison using a fixed two-unit DAG in a new example. First exhaustively check that replacing a single legal atom and replaying its descendants agrees with a clean rebuild for all 256 bytes. Compare a frozen proposal and a blind proposal at the same replay budget on fresh development partitions. Never alter production weights or promote from this pilot alone.

## D-FORK — finite counterfactual replay

Commit 4cc38b3. Run `cargo run --locked --release -p monade-core --example gate_replay`. An identity Tensor8 feeds an adjacent XOR ring through current-tick edges. A proposal actually replaces one first-layer atom, preserves unrelated lanes, then recomputes the descendant tensor. Input, original tensors, slot and context are bound to a local cache. Evaluating a choice builds a fresh Network. The original wins tied fits if eligible, then lowest byte wins. The operator library, intervention slot, readout lane, two relevant positions and downstream XOR stage are supplied. Only the operator and its neighbor are selected.

The three debug example tests passed. All 8 slots × 32 candidates × 256 known inputs matched both layers of a clean graph, including unaffected downstream lanes. Mismatched context, slot and gates were rejected. Full-domain best scores were 256/256 parity, 192/256 majority. A single projected bit can also reach 192/256 majority. This correspondence is limited to this graph family and fully known inputs.

Each task and split uses 16 seeded trials, 96 fit / 32 validation / 128 held examples. The grouped split partitions the eight relevant three-bit assignments into 3/1/4 groups. Labels use bit counts. Per table, cache construction uses 96 × 8 gate terms. Each of 32 interventions uses 96 × 9 terms, totaling 28416 including cache creation. Blind and frozen choices ignore the shared real-label scores. Shuffled labels use a second table. The separate projection baseline scores eight individual input lanes. These are replay budgets, without a CPU equivalence claim.

| Task and split | Selected | Shuffled | Blind | Frozen | Projection | Unique best fits of 16 | Selected validation of 512 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Parity, byte | 2048 | 976 | 1024 | 1014 | 975 | 16 | 512 |
| Parity, grouped | 1664 | 992 | 992 | 1088 | 736 | 4 | 384 |
| Majority, byte | 1489 | 987 | 1088 | 1026 | 1491 | 16 | 371 |
| Majority, grouped | 1056 | 1104 | 1152 | 1088 | 1248 | 9 | 288 |

Correct out of 2048 dependent evaluations. Withheld byte identity overstates generalization to unseen assignments. On grouped parity 12 trials had tied leaders, 11 achieved perfect held scores. On grouped majority selection trailed even the blind control. The supplied XOR scaffold changes the hypothesis space relative to D-LEARN. There is no evidence here of autonomous discovery of an architecture, transfer or an overall winner.

Five release runs produced the same 320 CSV rows, SHA256 3d72e074a04ba16c66dbc61108108788c7abd5add0ca8f9557362b98931debc2. Linux wait4 median elapsed 11942 µs, user 7842 µs, system 4166 µs, peak RSS up to 1212 KiB. After D-FORK, workspace check, format, all-feature all-target Clippy and all 28 release example tests passed. No change to production behavior after the integrated suite.

### Resume point after 4cc38b3

Keep A–H dependencies listed above open. Next D-SUFFIX starts with `cargo test --locked -p monade-core --example gate_replay`. In an isolated example, add one Previous edge to the two-unit graph. Compare full replay from episode start under a fixed one-tick intervention against replay from the immediately preceding checkpoint. Preserve state at the intervention boundary explicitly because the topology digest changes with an atom. Reject raw cross-topology restore. Check unknown masks, context, bounded replay length, unchanged pre-intervention outputs, divergent delayed effects, and rollback of the untouched original. Establish exact trajectory equivalence before scoring a training intervention. No change to MTICK, MREAD, the mixer or the constitution.

## D-SUFFIX — temporal replay gate

Commit 5bcec72. Baseline gate_replay 3/3 passed. The new `cargo run --locked --release -p monade-core --example temporal_replay` checks eight-tick two-unit episodes. Previous B0 supplies A7 and A feeds the current adjacent XOR ring B. A single tick replaces gate A0. The independent full trajectory uses explicit optional Boolean values. For the restored suffix, the transient gate output is supplied at the input of the isolated identity lane A0. This substitution works because no other gate reads external lane zero. It cannot be assumed valid in a general graph. No cross-topology state conversion or format change.

For 256 seeds × 8 intervention positions × 32 atoms, both layers and masks matched from the pre-intervention snapshot onward in all 65536 known-input and 65536 masked trajectories. In 22144 and 10607 cases respectively the next B output differed from the unmodified branch, including differences of known masks. Final-tick interventions have no successor. The live snapshot stayed unchanged during every set of forks. Different contexts and raw topology changes failed restore atomically. One release run measured 105765 µs elapsed, 105634 µs user, 0 µs system and 1172 KiB peak process RSS. These are replay checks with no learning signal.

Three temporal tests passed debug and release. Workspace format, locked check, all-target all-feature Clippy with denied warnings and 31 release example tests passed. The last fetch found no remote-only changes. Current work is on local develop. No main merge or release.

Next D-CREDIT. Start with `cargo test --locked -p monade-core --example temporal_replay`. Reuse the proven suffix mechanism for training-only candidate scoring against an independently generated next-tick outcome on fresh seeded episodes. Split by causal input assignments, keep a separate observed-mask control, count abstentions and ties, and compare aligned versus shifted reward, blind, frozen and shuffled controls at identical replay budgets. Lock choices before validation. Keep the existing audit mode intact. No promotion without replication, retention and resource evidence. See Remaining dependencies for open A–H work.

## D-CREDIT prerequisite — temporal influence boundary

Recovered c9176f0 on develop, clean working tree, fetch showed zero remote-only commits. Baseline temporal_replay passed 3/3. Commit 74d9d99 adds the independent DC-LEAN proof and extends the Rust audit. With identical future inputs and masks, the transient A0 change can affect only A7 and B6/B7 one step later. The entire finite suffix agrees from two steps later. Lean 4.19.0 pins only propext for both claims. bash formal/check.sh passed including 1807 D34 rows and both negative controls. The 3 Rust tests passed again and the release audit matched 65536 full + 65536 masked trajectories with 22144 + 10607 changed next B outputs. Neither a Rust refinement proof nor a learning claim follows. Next implement training-only scoring inside the existing example.

## D-CREDIT — delayed supervised gate selection

Commit 3d24c76. Run `cargo run --locked --release -p monade-core --example temporal_replay -- --credit` or append one arm name. Rust 1.97.0 baseline cargo check and cargo test --workspace --locked passed 309 tests and 203 doctests. A CSV formatting error and a nested test module path error were fixed before measurement. The 10 temporal tests passed debug and release, targeted Clippy passed, and the original no-argument audit reproduced all counts.

The first four of eight shuffled assignments to a, b and c train the gate. Two are validation and two held. Here a,b are the two low bits at t, c rotates over A2–A7, including previous B0. Both values of d (next A6) appear with identical masks. The target is parity or majority of a,b,c combined with d by parity. Training uses the most hits out of 160 observations. A tie favors identity then lowest atom byte. One gate is fixed before scoring validation and held groups, with 80 views each. Sixteen seeded splits per task. The total 1280 held views per cell represent only 32 held group occurrences, with repetitions of the same eight assignments. Sealed data were never used.

| Arm | Parity full | Majority full | Parity occlusion | Majority occlusion | wall / CPU µs | KiB |
|---|---:|---:|---:|---:|---:|---:|
| Aligned | 1160 | 680 | 648/776 | 440/896 | 214942 / 214064 | 1336 |
| Shifted | 520 | 680 | 364/896 | 476/896 | 218076 / 217842 | 1332 |
| Shuffled | 560 | 560 | 380/880 | 416/888 | 216899 / 216754 | 1316 |
| Blind | 720 | 640 | 464/824 | 412/824 | 211811 / 211629 | 1336 |
| Frozen | 520 | 680 | 364/896 | 476/896 | 240039 / 239935 | 1328 |
| Projection | 560 | 880 | 392/896 | 616/896 | 210454 / 210362 | 1328 |
| Masks | 640 | 640 | 512/1024 | 512/1024 | 238972 / 238881 | 1208 |
| Cut | 640 | 560 | 512/1024 | 448/1024 | 214212 / 214110 | 1332 |

Full columns are correct out of 1280. Occlusion columns give correct / answered, with the same primary denominator of 1280 including abstentions. Ten views comprise one intact, eight single-lane occlusions at intervention and one hidden d. Aligned validation correct (full parity, majority, occluded parity, majority) was 1240, 760, 696, 444. Best-score ties occurred in 3, 9, 4, 6 of 16 fits. In 200 of 1280 occluded views the observable A inputs and d also occurred in training. On the other 1080 views aligned parity scored 648 correct, 768 answered, majority 408 correct, 836 answered. The observations-only check is separate from the latent group split. Mask-only predictions were at chance among answers. Distinct worlds and opaque episode IDs keep experimental snapshots apart. A regression changes context identifiers and checks the same predictions.

At t+2 every candidate ties by construction, yielding identity. The Cut control clamps the feedback value at t+1 while preserving knownness. Shuffling happens at group level before applying d. Three parity and four majority shuffles preserved all four latent labels. The parity gain is consistent with selecting supplied XOR. With full observations d cancels exactly, and tests matched a direct single-step reduction for all 32 candidates and all six signal lanes. No evidence of learned timing. Majority failed to beat identity and trailed a projection. No production change.

Two complete CSV runs matched SHA256 283044a96630585d9e3a21c5e28c0606dcd1c785e07fbb7e12235776a2afd85d. Each of five interleaved release runs per arm reproduced its 64 corresponding rows. Linux wait4 median elapsed and user+system, maximum whole-process RSS above. One row uses 960 prefix ticks, 5280 restores and 15840 suffix ticks. Frozen and blind controls also pay for the candidate table. These are padded protocol costs. Full fitting has 5120 known comparisons, occluded fitting 3312 except shifted 5120. Next check sensitivity over all 70 four-group training subsets without tuning the selection rule.

## DC-CENSUS — sensitivity to assignment choice

7ee613a. Run `cargo run --locked --release -p monade-core --example temporal_replay -- --credit-census`. Cache all fully observed group scores from actual replays, combine each four-group fitting subset, lock the original tie rule, and diagnose the whole four-group complement. No validation tuning. Across the six signal positions the distribution is identical. In each set of 70 splits, parity gives 52 perfect, 13 half and 5 zero scores, averaging 83.57% versus 50% identity and projection. All 21 tied leaders produce different complement scores among the tied alternatives. Majority gives 21 three-quarter, 35 half, 8 quarter and 6 zero scores, averaging 50.36% versus 50% identity and 75% projection. Among the 37 tied fits, 28 allow distinct complement scores. The min/max columns are post-selection sensitivity diagnostics only. This accounts for subset and tie dependence in the first 16-seed comparison. Repeated views and lane rotations are not independent replications.

12 temporal tests passed debug and release including cache equivalence, full-domain winners and independently derived tie counts. All 40 release example tests passed. Original credit CSV unchanged. Five runs of 840 rows matched SHA256 5127ddd4f80a4dda9dd839568e9b4726531a3f01034989c45ddc526f3351126e. Median wall 82900 µs, CPU 82569 µs, peak RSS 1200 KiB. Next isolate one typed connection proposal with fixed gates and an ambiguity control before any joint gate and wiring search.

## D-WIRE — isolated learned choice of a typed connection

df943ad. `cargo run --locked --release -p monade-core --example wire_eval`. The two-unit graph fixes XOR and its first operand. The 16 possible second inputs are actual Current/Previous edges from an identity sensor. Independent arithmetic supplies labels for 14 teacher sources excluding lane zero. Each episode resets the network and runs two ticks. Sixteen partitions keep complement pairs and both history and current bytes inside their 96/32/128 splits. Fit and policies are fixed before evaluating any validation or held pair. All teacher tasks share the same executable prediction table, 16 candidates × 928 episodes × 16 seeds, or 237568 two-tick executions. One fit per task, history condition and seed. Reported counts share inputs and are dependent.

| Training history | Exact greedy wire / 224 | Correct on balanced / 57344 | Correct on reversed / 28672 | Top score gap / 96 |
|---|---:|---:|---:|---:|
| Varied | 224 | 57344 | 28672 | 30–46 |
| Identical to current | 112 | 43008 | 14336 | 0 |
| Swap one complementary pair | 224 | 57344 | 28672 | 2 |
| Same swap, one label flipped | 112 | 43008 | 14336 | 0 |
| Same swap, both labels flipped | 0 | 28672 | 0 | 2 |

When histories were identical, first-code tie breaking selected current for every target. It identified 112/112 current sources and 0/112 delayed ones. Consensus among tied leaders answered 28672/57344 balanced queries correctly with no errors and abstained on all reversed queries. Requiring a unique source abstained everywhere. With both contrast labels wrong, all policies relying on the unique best fit picked the wrong time. Two labels can reverse the result with identical apparent training quality. Varied histories gave 15/224 exact blind, 16/224 frozen and 112/224 current-only. The swap is supplied and the hypothesis class contains every teacher. This measures supervised selection of one connection, with no autonomous sampling, new operator discovery or persistent graph edits.

Four D-WIRE tests passed debug and release, 44 release example tests passed. Workspace check, format and all-target all-feature Clippy passed. cargo all --locked passed after DC-CENSUS with 309 tests and 203 doctests per profile. Five release D-WIRE runs emitted identical 6720-row CSV SHA256 80b8c0847403950e0b941c8447bf0c929e3438d4314294bae5019f4e6e6051ef. Linux wait4 median wall 43625 µs, CPU 43401 µs, maximum RSS 1220 KiB. Next stress a declared label-error bound and determine how many independent contrasts the small wire family actually requires.

## D-GUARD — robustness under an explicit label-error bound

Commit 4c191f0. Run `cargo run --locked --release -p monade-core --example wire_eval -- --guard`. Each of 16 seeds and 14 fixed teaching wires uses 96 rows. Swap the history of the first 0, 1, 2 or 3 complementary pairs. Keep all 16 candidate wires whose observed error count is at most two. Answer only when the retained set is nonempty and unanimous. This is a declared corruption model, with the teacher known to belong to the family. No estimate that two errors is realistic.

| Swapped pairs | Ambiguous with 0 flips of 1 | With 1 of 96 | With 2 of 4560 | Total of 4657 |
|---|---:|---:|---:|---:|
| 0 | 1 | 96 | 4560 | 4657 |
| 1 | 1 | 2 | 189 | 192 |
| 2 | 0 | 0 | 6 | 6 |
| 3 | 0 | 0 | 0 | 0 |

Counts identical for each teacher and seed. All 4172672 fits were checked via the aggregated CSV, including teacher membership and correctness at each reported coverage. This enumerates repeated corruptions, not independent trials or probabilities. With two compatible sources the rule answered 32/64 validation, 128/256 balanced and 0/128 reversed queries. With one it answered every query correctly. The opposite-time wire differs on exactly twice the swapped pair count. Two independent enumerations found the nearest unrelated wire at distance 28 or higher. At three swaps six differing rows exceed twice the error bound. Outside it, three targeted flips can empty the set. Four can force the wrong source and 0/128 on reversed queries. Data alone do not certify the error bound.

Seven wire tests passed debug and release. Baseline wire CSV unchanged. Five runs of 3360 aggregate rows matched SHA256 83e07ff7a82df42214e4c4cc70d335282da88d917ee102e2da00bdb09ecc4ec9. Median elapsed 267315 µs, CPU 267042 µs and maximum RSS 1228 KiB. Workspace format, locked check, all-target all-feature Clippy and 47 release example tests passed. Next prove the separation argument with explicit premises in optional Lean.

## DC-GUARD-LEAN

Commit a4c877f. The optional Lean 4.19.0 audit passed with three additional named statements. The Hamming triangle inequality and unique recovery depend on propext and Quot.sound. Unanimity given inclusion of the true hypothesis uses no axioms. Recovery requires clean signature distance strictly above twice the declared error count against every competing wire. A formal counterexample admits two hypotheses at equality. These are mathematical implications. They do not prove the assumptions about the teacher, the label budget, or the Rust implementation. D34 comparison again passed 1807 cases and both negative controls were rejected.

An independent one-off Python Boolean-count oracle agreed with all 840 DC-CENSUS rows, including held extrema over tied alternatives. It used the three relevant bits and a marginal nuisance bit, independently of the replay and sampling code. Next finish A-EXAMPLES and confirm debug and release example totals through cargo all.

## Integrated checkpoint after A-EXAMPLES

a05a981 makes the existing cargo all runner execute examples as well as ordinary tests and doctests, in both profiles. The alias passes --locked to xtask, now forwarded to its Cargo Clippy and test subprocesses. Final `cargo all --locked` on Linux, Rust 1.97.0, passed formatting, warnings-denied workspace Clippy, integer scan and **559 tests per profile** (309 unit/integration, 203 doc, 47 example). No Windows run here. Python tools discovery passed 43 tests. CLI check passed 18/18. The 64 MiB retained diagnostic with 143/24 works, limit 1, held 1, four frozen workers matched the earlier per-work CSV byte for byte. Fingerprint e13427fdba42e79e, frozen 3.240, prequential 2.225, cold-pure 3.473, cold-structural 3.441 and PPM 3.682 bits per character. Peak RSS 154 MB, 1275 ms end to end. Earlier shared-source caveat stands. No compression improvement claimed.

D-CREDIT and D-WIRE are isolated development examples. No production mixer, codec, UI, constitution, memory format, dependency or main-branch change. No sealed data. Latest fetch had no remote-only changes. The partial A–H and WP0–9 work described under Remaining dependencies stays open, including generalization, provenance, resource governance and the wider cognitive components. No release approval inferred.

Next D-SHORTLIST under P8. Start with `cargo test --locked -p monade-core --example wire_eval`. Keep both existing command outputs intact. Compare four candidate connections proposed by a training-only ranking with four selected blindly, before attempting joint operator and connection changes. Charge the ranking for every signal and label it uses. Do not rank using the full executable score table for free. Compare to the existing exhaustive 16-wire reference, reporting misses of the true source, ambiguous answers, retention on earlier assignments, CPU and peak RSS. No promotion without independent replication.

## D-SHORTLIST prerequisite — preserving ties

Resumed 8e9b8de on develop with no local edits or remote-only commits after fetch. Rust 1.97.0 `cargo check --locked --workspace` and the seven wire_eval tests passed. Rebuilt baseline and --guard release outputs matched the retained CSVs byte for byte. Commit 92c8825 adds the independent optional Lean proof. `bash formal/check.sh` on Lean 4.19.0 passed including three new named results, 1807 D34 rows and both negative controls. Minority count in a two-bit input bin lower-bounds the loss of a fixed Boolean gate. Distinct pilot rows with unchanged labels give a bound for full training. If every excluded candidate has a lower bound strictly greater than the loss of some common included candidate, all minimizers survive. Equality can drop a tie. The final implication has no axioms, the arithmetic uses propext and Quot.sound. Rust correspondence and teacher correctness are separate. Next finish the executable reduced-search comparison and cross-check every certificate against the exhaustive table.

## D-SHORTLIST — P8 connection proposals

Commit 695d608. Run `cargo run --locked --release -p monade-core --example wire_eval -- --shortlist` for the diagnostic, optionally followed by an arm name. The original CLI and --guard CSVs matched the prior checkpoint byte for byte. Twelve wire tests passed in debug and release, plus targeted Clippy. Two runs of the seven-arm report matched SHA256 a5b203969cfc18ecbd4225ea1d9137a6b412d19d02cf4c744bc685c26510c299. Independent CSV checks matched all 1120 original Full tasks to the prior consensus reference, verified episode counts and compared every certified fit with the full table after selection.

Each fit has its own 96 training episodes, no truth table shared between teachers. Full executes all 16 wires. Blind executes four. Ranked reads eight distinct training rows, bins each of 16 signals by both input bits and counts minority labels. Lowest losses win, with seeded tie order independent of the teacher. Paired reserves both temporal versions of the two best represented lanes. Charged pays for ranking but retains Blind's choices. BlindPairs similarly chooses pairs without using scores. Shuffled permutes the eight pilot labels only. All reduced arms execute just four networks. Full costs 1536 two-tick training executions, reduced 384, each with a label comparison. Ranking also requires sampling, eight reused labels, 128 bin updates, 64 reductions and ordering. Blind skips those costs. Equal widths do not imply equal CPU. All choices lock before validation. Only selected leaders vote, abstaining on disagreement.

| Arm | True source proposed | Identical leader set | Local singleton hiding a global tie | Certified identical | Median wall / CPU µs |
|---|---:|---:|---:|---:|---:|
| Full | 1120 / 1120 | 1120 / 1120 | 0 / 0 | – | 508722 / 508558 |
| Blind | 270 / 285 | 178 / 199 | 362 / 346 | – | 130390 / 129753 |
| Charged | 270 / 285 | 178 / 199 | 362 / 346 | – | 137012 / 136861 |
| Shuffled | 276 / 311 | 221 / 264 | 203 / 195 | – | 130446 / 130345 |
| Ranked | 1064 / 1090 | 1069 / 1094 | 31 / 13 | 981 / 989 | 137855 / 137689 |
| Paired | 1076 / 1087 | 1076 / 1087 | 0 / 0 | 945 / 959 | 135685 / 135545 |
| BlindPairs | 260 / 310 | 260 / 310 | 0 / 0 | – | 140873 / 140704 |

Count pairs are seeds 0–15 / fresh 16–31, each of 1120 dependent fits across 14 assignments and five D-WIRE history conditions. Timing is for both cohorts together via `--shortlist-fit ARM`, Linux wait4 five interleaved release runs per arm, peak RSS up to 1236 KiB. No held execution or CSV in these timings. Of 32 pilot samples, 24 missed both contrast rows, eight saw one and none saw both. Seed 4, Aliased, source 3 drops the true wire, leaves 11 unique and fails all 128 reversed queries. Keeping timing pairs prevents that type of false uniqueness but can drop both sources. Certification compares optimization outcomes only. In BothWrong the correct training optimum is systematically the wrong temporal source.

Fresh-seed balanced hits / answered out of 286720 queries were 200296 / 230912 for Ranked, 161011 / 262132 for Blind and 200704 / 229376 for Full. The divergent tasks share inputs and have different coverage. Overwriting with the opposite timing task gave 172180 / 230912 for Ranked. Explicit two-slot lookup (two u16 masks, four payload bytes excluding routing and metadata) reproduced original predictions exactly. This is a storage control, not learned continual retention. Each retained wire costs 448 validation and held episodes plus 256 per revisit. Next complete the uncertified leader sets by executing any excluded wire still capable of matching the best training score.

## DS-COMPLETE — conditional exact expansion

1f0b645. `cargo run --locked --release -p monade-core --example wire_eval -- --shortlist Exact` starts with Ranked. If the certificate fails, execute the next lowest group of excluded bounds up to and including the incumbent error count. Recheck after each expansion. Each wire is executed at most once per fit. Worst case all 16. The proposal column is the final executed mask. The computation can preserve training optima even for a teacher outside the family. It cannot certify truth or held accuracy.

All 2240 comparisons (32 seeds × 14 sources × 5 histories) exactly matched Full on the training loss, complete winner set, validation, balanced, reversed and overwrite metrics. All fits certified. Earlier seeds executed 496704 training episodes and fresh seeds 496416, versus 1720320 per cohort for Full. Overall 993120 versus 3440640, a 71.14% reduction in training network executions plus the pilot overhead. Mean 4.618 wires, 1970 cases stayed at four and 68 required all sixteen. Five newly interleaved release runs of `--shortlist-fit ARM` yielded median wall / CPU µs Full 407261 / 406956, Exact 129019 / 128807, Ranked 119683 / 119595, peak RSS up to 1236 KiB. Timing is local to this synthetic fit-only process. The codec and mixer do not use it.

Original wire, guard and seven-arm CSVs unchanged. Exact repeated identically with SHA256 8d5b7b13cb659d7832494f646f00570ef8fa71bd56dd6e61edd34a67a5012dc6. All 15 wire tests passed debug and release, targeted Clippy passed. Additional regressions cover a recovered missing tie, arbitrary corrupted labels and an uninformative sample requiring all candidates. Next compare the isolated edge and gate proposals against joint search because the current wire-only experiment supplies XOR in advance.

## D-JOINT — choosing one wire and one gate together

45b1f7e. Run `cargo run --locked --release -p monade-core --example wire_eval -- --joint` or append a route name. One operand remains fixed at current bit zero. The other input may be any of 16 temporal sources. Four supplied native operators give 64 executable hypotheses. Each bit of the leader mask is indexed by 16 × logic code + wire. AND and OR on current bit zero paired with itself implement the same function. The DS-PROOF bound still applies to every operator on the same pair of inputs. Full searches all 64. Exact starts with four wires, evaluates all four gates per wire, then preserves ties by the same strict bound as DS-COMPLETE. Ranked and Blind execute four wires times four gates under matched ranking work. WireOnly fixes XOR. GateOnly fixes current wire 1. Expert recommendations DJ-MATH and DJ-CRITIC were applied before running.

Sixteen fresh seeds 32–47 × 14 sources × 4 gates × 5 training conditions give 4480 dependent tasks per route. Evaluation uses the same held inputs across teacher assignments, with 256 balanced and 128 reversed probes per task. The constant control chooses the majority training label, with false on a tie. Every leader set was frozen before validation. Bit disagreements cause abstention. The 96 training inputs, 32 validation and 128 held byte identities stay disjoint, including their histories.

| Route | Same leaders as Full | Unique true configuration | Balanced correct / answered | Training episodes | Median wall / CPU µs | Peak KiB |
|---|---:|---:|---:|---:|---:|---:|
| Full | 4480 | 2016 | 903168 / 1003520 | 27525120 | 3218055 / 3217817 | 1224 |
| Exact | 4480 | 2016 | 903168 / 1003520 | 10920192 | 1282100 / 1268174 | 1224 |
| Ranked | 3953 | 1913 | 894289 / 1012810 | 6881280 | 801920 / 801633 | 1280 |
| Blind | 856 | 988 | 767414 / 1073366 | 6881280 | 835819 / 832547 | 1264 |
| WireOnly | 1120 | 448 | 521910 / 706793 | 6881280 | 836506 / 835262 | 1252 |
| GateOnly | 224 | 320 | 698942 / 1061124 | 1720320 | 207664 / 207385 | 1256 |

Each row has 1146880 balanced probes. Constant scored 710904 correct. Computation times are medians over three interleaved release runs of `--joint-fit ROUTE` with Linux wait4. Exact avoided 60.33% of full fit network executions, before charging the pilot overhead separately. In 3175 fits it stopped after four wires and in 690 it needed all 16. Ranked alone hid 141 ties. All 4480 Exact fits matched Full on the training loss, all leaders, and the complete validation and held counts. The equivalence concerns the supplied grammar.

Full and Exact identified the true configuration uniquely for 896/896 varied histories and 896/896 clean contrast tasks. All 896 aliased tasks tied. Under aliasing, consensus answers 192/256 balanced probes for AND and OR and 128/256 for XOR and NOT. With one corrupted label the temporal alternatives tie for XOR and NOT. AND and OR have just one informative contrast row, so one error selected a unique wrong source in 224/448 combined cases. With both labels wrong the opposite-time wire won all 896 tasks. This rules out treating a unique optimum as reliable evidence without additional premises.

Nineteen wire tests passed debug and release including all 63 function signatures, gate-dependent ambiguity, controlled corruption, actual candidate execution counts and restricted references. Main, guard, seven-arm and Exact CSVs unchanged. Two 26880-row joint reports matched SHA256 d96fdb144135e17f9f140588a2e910b2eebeb5a432d596d3ced97300bf2a5290. A post-run Python checker initially compared derived columns before adding them to the new row. Restricting comparison to emitted fields corrected that checker. All row-count, work, certificate and ambiguity checks passed.

## Integrated checkpoint after 45b1f7e

Local develop, Linux, pinned Rust 1.97.0. Latest fetch confirmed no remote-only changes. `cargo check --workspace --locked` and `cargo all --locked` passed including format, Clippy, integer rule, 309 ordinary tests, 203 doctests and 59 example tests (571 per profile in debug and release). Python tools discovery passed 43. The optional Lean 4.19.0 audit passed with Shortlist, 1807 D34 rows and both negative controls. No Windows run in this environment.

Release CLI check passed 18/18. Repeated the retained 143/24 shared-source development fixture with 64 MiB table, held 1, limit 1 and four frozen workers. Per-work CSV identical to the earlier checkpoint, fingerprint e13427fdba42e79e. Frozen 3.240, prequential 2.225, cold-pure 3.473, cold-structural 3.441 and PPM 3.682 bits per character. Peak RSS 153 MB, 2035 ms elapsed with concurrent tests. No compression improvement claimed. No main merge, publication, sealed access or production changes. The proof and experiments establish limited results for a fixed gate library, with explicit storage and no autonomous discovery of logic primitives.

Next DJ-GUARD. Start with `cargo test --locked -p monade-core --example wire_eval` (19 tests). Keep all existing report modes byte-stable. For the 64 joint hypotheses, compare the exhaustive set with training loss at most two to the set from executing only candidates whose aligned pilot minority bound is at most two. Preserve all compatible alternatives, including non-winners, before unanimity. Verify that ambiguity yields abstention, measure lost coverage, include a teacher outside the library and more than two corruptions as falsifiers. This gate must be kept separate from DS-COMPLETE's guarantee about argmin sets. Before any P9 reuse, measure functional equivalence under unknown inputs and full metadata plus replay cost. Existing A–H dependencies and owner approval remain open.

## PR9-ACTIVE independent continuation

Replacement Cloud workspace. Clean work at ba24313, no stash or previous bundle. Explicit fetch after proxy retry restored develop e25e6e7. This is the last available common ancestor. GitHub has no 956c34b object. The evidence and review from PR9-CONTEXT remain in the conversation. The local-only commits up to 4f1dc82 still require their original backup. Keep changes separate for integration. The first wire test attempt lacked Cargo. Restore the pinned toolchain and rerun `cargo test --locked -p monade-core --example wire_eval` before testing active_eval.

Restored Rust 1.97.0. Wire baseline 19/19 passed. Workspace check passed after retrying dependency downloads outside the sandbox proxy. First five active tests passed using rustc --test against the locally built workspace libraries while Cargo held the build lock. They cover all 2592 output bits, aliases, last rejection, malformed prefixes and local class depths. Next run the complete paired census and the wrong-axis control.

## PR9-ACTIVE census, 76be159 and 7f2a8ae

`cargo test --locked -p monade-core --example active_eval` passed 7 tests in debug and release on Rust 1.97.0. `cargo build --locked --release -p monade-core --example active_eval` then `target/release/examples/active_eval` produced 26244 rows, SHA256 7f0cd31db0c8f8ba6cc0682d44ef05fa2b0b6fbf5001bac84601cc8aaf2dd5a5. The 81 logical outputs of l(h(g(a,b),c),k(d,e)) share 15 upstream units. Ordered gates AND, OR and XOR. Each run builds one unrestricted graph and executes 96 Tensor8 units on each of 32 rows, 3072 calls. Checked against a separate direct Boolean specification. Input labels are obtained only after a row has been chosen. Selection uses the network predictions and two survivor masks. Cost per arm is 91854 observed labels and 118098 held positions across 6561 ordered pairs. Separate counts for stable sources and the 6480 off-diagonal pairs below.

| Policy, different sources | empty joint | joint answers | wrong joint | local answers | wrong local | context switches | candidate scores |
|---|---:|---:|---:|---:|---:|---:|---:|
| Fixed | 5733 | 13446 | 2616 | 75600 | 0 | 6480 | 0 |
| Low | 738 | 103356 | 40601 | 23329 | 0 | 16620 | 1216536 |
| Challenge | 6384 | 1728 | 0 | 40762 | 0 | 22438 | 1457926 |
| Blocked | 6384 | 1728 | 0 | 116640 | 0 | 6480 | 1754000 |

Fixed constructs the previous minimum mask 0xa0aab0ba from pairwise XOR, including the 3240 comparisons outside per-step scores. Low and Challenge maximize the smaller joint partition until one survivor. Low spends the remainder in ascending order. Challenge first maximizes the number of compatible pairs in disagreement. After rejection both take the lowest unused row. Blocked splits one context at a time until no disagreement remains, then pads at b=true. Across 81 stable IDs, all joint policies answer 1458 correctly. Stable local answers 945, 297, 1458 and 1458 respectively, all correct. Challenge and Blocked leave 96 switches indistinguishable on all inputs. Nonempty joint means a compatible single program exists, never that the true speaker stayed the same.

For Blocked, 147, 2350, 3040 and 1024 pairs finish with 10, 11, 12 and 13 informative labels respectively. One context switch. Under independent stable responders the 40 and 79 restricted functions give a worst-case lower bound of 6 + 7 binary questions to determine both complete functions. Each question probes one side alone. An adversary can independently keep the larger half on that side. The two measured maximum depths attain the bound. This is a finite decision procedure assuming supplied contexts and grammar. No evidence of learned routing.

Shared unseen rows after schedules freeze, different sources. Of 79450 probes common to Fixed and Blocked, local votes answered 62860 and 79450 respectively. Of 78286 common to Fixed and Challenge, local votes answered 46375 and 29454. No errors. Fixed joint had 1731 errors on this latter intersection. Challenge joint answered only 1165. Gains depend on whether the objective is testing one identity or recovering both functions.

`--audit` verified 393660 in-memory prefix cuts across four policies and 15 cuts per pair. Recompute the question before every replayed bit, compare the whole resulting episode with uninterrupted execution. The table occupies 512 bytes, state 48, plan 16, history 28 and episode 80 including history and state on this build. No serialized ABI or crash recovery. Archive retention against the absent PR9-CONTEXT checkout remains untested.

`--shift` gave 13682 valid rows, SHA256 6a196ed3c8c3bb9a1396d6074e605cb59a5550ca48857008126039fe29e7aef7. With the source switching by e while the selector assumes b, Fixed, Low, Challenge and Blocked excluded 4574, 5406, 1820 and 762 inconsistent marginal transcripts before scoring. Blocked made 34901 wrong local predictions on 102924 held responses in 5718 completed off-diagonal cases. For Challenge, (0,3) leaves ID 0 and both votes fail on unseen row 27. The diagnostic Python oracle independently enumerated explicit ordered pairs, both scenarios, invalid cases, every selected row, mask, score count and vote.

## PR9-ACTIVE integrated task branch after dcae069 and fe059a3

Remote verification on resume. The existing GitHub PR #1 merge e18b104 has parents ba24313 and e25e6e7. Both origin/main and origin/develop have the same tree 785e547cc0a19c338c101413a5f0f69460703006. Neither includes the later local P9 checkpoints. No branch was pushed or merged during this work.

The original antichain subset predicate triggered Clippy manual_contains. Rephrased as the equivalent empty bit difference and rechecked both CSVs byte for byte. `cargo check --workspace --locked`, `cargo test --workspace --locked` and `cargo all --locked` passed on the recovered base plus active_eval. Formatting, warnings-denied Clippy, integer rule and 578 tests in each profile (512 ordinary and doc, 66 examples with 19 wire and 7 active). Earlier macro_eval tests are absent on this branch. `uv run --frozen --project tools python -m unittest discover -s tools/tests` passed 43 tests. Release `monade-run check` passed 18/18. Reconstructed only the development fixture with `tools/.venv/bin/python -m monade_tools.diagnostic_fixture /tmp/act-corpus`. Release bench with held 1, limit 1, 64 MiB and four frozen workers reproduced fingerprint e13427fdba42e79e, frozen BLAKE3 fe9efca197d24b7face3f422be007528e9754f329b5b679da97566f5a8b012a9 and per-work CSV SHA256 54db0321380eaf03c85e306e66e9ab63fdf861c300e6748ec5a2e923f2bebd9c. Cold decode identical. Shared sources, no sealed data. No production mixer, codec, archive, persistence or ABI changes.

Lean 4.19.0 `bash formal/check.sh` passed, 1807 Rust D34 vectors, invalid inputs, signature and axiom checks and both negative controls. Four axiom-free results in Active.lean for Cartesian filtering, marginal unanimity, correctness when the true pair survives, and restriction to a nonempty diagonal. No Rust refinement, speaker authentication or proof of the observed depths.

Linux release `--cost POLICY` measurements across all 24 permutations of four separate processes. Median wall and CPU in microseconds, Fixed 9373 and 8849.5, Low 23147.5 and 22399, Challenge 26645 and 26309, Blocked 33267 and 32755. Median wait4 peak 11264 KiB for all including launcher. Includes network construction and validation, any policy setup, 6561 episodes with 14 questions, final votes and hashing. Excludes CSV, replay and held scoring. The independently checked CSV reproduced all 96 BLAKE3 digests. Blocked has higher coverage but costs about 3.55 times as much wall time as Fixed on this workload. No speedup claim. No Windows, PPMd or power-failure tests.

Resume on the task branch with `cargo test --locked -p monade-core --example active_eval`. To integrate, first recover the missing local develop history from the original bundle, verify ancestry and inspect the actual tree. Preserve both histories and reconcile the logs additively. Rerun macro_eval, archive replay and retention checks on the combined tree. No approval of a release or production integration.

## Alternate recovery from 660b2c0

The owner has no old bundle. Complete checks for original Git objects failed. The remote reported “not our ref” for 956c34b4150e26adf81b6473604a282aa04d05d7. Only main, develop and pull/1/head are advertised. Neither the reflogs nor unreachable objects nor the available bundles or attachments contain those revisions. Verified e25e6e7 ancestor. `cargo test --locked -p monade-core --example wire_eval` 19 passed, active_eval 7 passed. Creating a separate reconstruction of the earliest missing guard from the last shared handoff. Preserve the active branch unchanged.

With explicit owner authorization the previously verified 660b2c0 base was pushed to a new GitHub branch recovery/pr9-active. Verified SHA via ls-remote. No changes to main or develop. Earlier local-only hashes remain absent. R-DJ-LOGIC applies the proven pilot lower bound pointwise to every fixed gate and wire independently of teacher membership. `cd formal && lake env lean Shortlist.lean` passed including the equality boundary and pinned axioms.

## Reconstructed DJ-GUARD after 5fda34e

The new standalone `wire_eval --joint-guard` report has 26880 rows, SHA256 c58d870cf0863c101f7fd09cc88c59cfea3e63fed92e0578ecf264cc27c3b158. This is a reconstruction with its own CSV schema. The old diagnostic hash 53c8c66343c93cd50f07406186913c0be82a7297329b9565433f78843055d3eb is different. No claim of byte recovery. `cargo test --locked -p monade-core --example wire_eval` passed 23 tests. The first attempted rotation of a varied pilot failed to expose misalignment. Replaced that test fixture with eight distinct rows where a two-position shift gives lower bound four for a perfect fit. Targeted Clippy passed. Independent Python reproduced every field using raw byte tables and exhaustive free Boolean functions for the pilot.

For seeds 32–47 and all 4480 D-JOINT tasks, Full and Exact agreed on every compatible set including 2240 sets with non-winners. Full used 27525120 training episodes versus Exact 23671680 (14.00% fewer before charging 573440 pilot bin updates and 286720 minima). 3084 exact masks kept all wires. Both used 3612672 replay episodes. Two ticks and four Tensor8 calls per episode. Both answered 802816 of 1146880 balanced queries and 229376 of 573440 reversed with zero errors. Compared to the original Full argmin baseline (903168 correct of 1003520 answered balanced), the guard trades coverage for conditional reliability. Ranked, Blind, WireOnly and GateOnly respectively had 319, 2656, 3360 and 3904 empty sets, with 17728, 67584, 0 and 24576 wrong balanced answers. Rejecting empty sets is essential. Coverage on the restricted family is not evidence of learned logic.

Three misplaced flips can produce zero survivors or a wrong singleton on the same training inputs. An additional dependency invisible in aliased training makes all 64 unanimous reversed answers wrong. The guarantee requires a fixed in-family teacher within the assumed budget. No promotion or change to the deployed mixer.

## R-DJ-RADIUS

`target/release/examples/wire_eval --joint-guard-audit` covers 16 seeds, six contrast counts (zero to five complementary pairs), 56 teachers and all 4657 perturbations up to radius two. 5376 CSV rows, SHA256 558c48963c7ba083274159e3d5fd1c3cdadd977797b7c8c80307cbed1016e8b2. All 25036032 complete sets matched their filtered sets. Ambiguous by zero, one and two flips respectively 2240, 132160 and 4304384. The independent combinatorial count agreed for every row. The temporal twin differs on d = swaps rows for AND and OR or twice that many for XOR and NOT. With f flips, k of them on differences, include the twin exactly when d+f−2k ≤ 2. The audit used 589824 network episodes, reusing 64 signatures over each training set, keyed pilot observations and bitset distances. Do not equate reported perturbations to network calls.

## R-DJ regression and R-CTX-DESIGN

The default, --guard, --shortlist, --shortlist Exact and --joint CSVs matched the saved 660b2c0 binary byte for byte. --joint-fit Exact and --shortlist-fit Exact remained silent. Repeated --joint-guard identical. Lean conformance passed 1807 vectors, both negative controls and axiom checks. All 23 wire tests passed.

`cargo run --locked --release -p monade-core --example active_eval -- --context-design` reproduced the 19683-row PR9-CONTEXT design CSV exactly. SHA256 0f876a1a4bc7d8dfe7256ddf9dd73bad9519eec761a962f2f78dcc93e854e36c as originally recorded. New implementation uses the two separate conversational marginals. Recovered behavioral evidence only. The 96 silent shifts still include six false identifications of a third function. Eight active tests passed.

## R-CTX-TRACE and R-CTX-RESUME, 0a295fb and 31ccc0c

The recovered graph compiler keeps one vote for each logical ID. It discovers left-exit classes on all nine masked inputs at b=false. The full graph uses 96 units and the folded graph uses 55. Verified 81 outputs on all 243 ternary input rows with strict unknowns, plus folded equivalence on all 81 rows with known b=false. A folded graph rejects other contexts. Replayed 972 schedules including all six permutations and two orders, 48 events each. All three joint plans answered 24168 of 31104 known events correctly before feedback. The 15552 unknown events per plan abstained without filtering. Frozen answered 972, Separate 18216. Full performed 944736 Tensor8 calls, One and Two 856227 each outside setup. These counts do not imply a speedup.

`active_eval --context-cost Full`, `One` and `Two` reproduce the original BLAKE3 fb946d35a8c32530c1c2404195056b5d8305a00d6daa55d903b9f6dbb333823f over all pre-label decisions. The new `--context` report has SHA256 d10d05dd651f5b38d2f3132fbb54bc956ed68fe45f3b238f30aacc9a57715c6f. It differs from the original a818f37d0688c6fefa24f8a810d448c10ea4c588a2eaad98f5abb0875bfcd607. The cause cannot be established from the old digest alone. An independent Python truth-table and resident-graph calculation reproduced all 4860 new rows. No claim about identical historical CSV bytes for this mode.

`active_eval --context-resume` now matches the complete original SHA256 b7668828031cdec476fd142fda9073836f721009bec5cd8055b070cc69263db8 after restoring the original column names. 47628 prefix cuts, 1143072 suffix events per policy. Reconstruct only from typed observations in a fresh session. Reject inconsistencies, duplicate or reordered positions and bad label availability. A coherent substitution can still replace task 27 by 54. Reconstructed Context.lean proves four obligations with pinned axioms. The Lean 4.19.0 audit matched all 1807 vectors and rejected both negative controls.

Post-reconstruction verification on Linux, Rust 1.97.0. Formatting, warnings-denied workspace Clippy, and all 73 example tests in both debug and release passed. This includes 23 wire and 10 active tests. Production code did not change. The earlier full workspace suite remains recorded at 660b2c0. No claim of rerunning ordinary and doc tests for this reconstruction. The active census and role-mismatch CSVs matched 660b2c0 byte for byte and 393660 active prefix cuts passed again. No change to production code, constitution or persistence.

Recovery gate `bash scripts/check-recovery.sh` passed. Keep the historical hashes and the reconstructed baselines separate. Next run `cargo test --locked -p monade-core --example wire_eval --example active_eval` on recovery/pr9-active. R-P9-ARCHIVE remains open, including bounded lifecycle, transfer, retention, recovery of corrupt evidence and the remaining historical macro_eval controls. Do not wait for a missing bundle to run independent work. Preserve the current branch if a historical copy becomes available.

## R-P9-ARCHIVE baseline

Clean recovery/pr9-active 5ce519b confirmed locally and on GitHub, with e25e6e7 in history. Remote develop e25e6e7, main e18b104. No stash. `cargo test --locked -p monade-core --example wire_eval --example active_eval` passed 23 and 10 tests. Proceed with a bounded new archive under active_eval. No assertion that this is the missing historical format.

### R-P9-ARCHIVE graph and discovery

Added active_eval --archive-health. Two archive tests passed in debug. Real Network outputs on both 0123 and 7546 role layouts agree over 81 strict ternary rows with internal exit checks. Each of the 27 source pairs identifies its shared prefix. Rejected duplicates, non-unique or failed fits, unrelated prefixes and malformed bindings. Measured expanded/syntax/one/two units 81/39/77/73, and 45 for an uncapped all-prefix ceiling. No incremental execution benefit over syntax sharing. Next bounded storage and transfer controls.

### R-P9-ARCHIVE two-slot lifecycle

Workspace baseline cargo check and cargo test --locked --workspace passed (512 tests including docs). Verified e25e6e7 ancestry again after reconnect and preserved graph checkpoint 267c83d on GitHub recovery/pr9-active. Five archive tests passed. Fixed source evidence yields 163 reachable banks, 4,401 attempted changes and 153 admissions, 153 sleeps and 153 wakes. Round-tripped and undid all 459 valid transitions. A→B→A demo retained both evidence pairs through a further sleep and rollback. Image size 50/73/95/117/139 bytes including prior bank when present, version, generation and checksum. Stale and oversized files blocked publication after staging. Recomputed checksums could not bypass structural and evidence tests. Private experimental format only.

### R-P9-ARCHIVE transfer after lifecycle 96183a6

The 27 remapped tasks × 12,870 overlapping eight-label cuts reproduce the independent predictions. Fixed AND and OR source wrappers per context, all three targets eligible. Full gives 2,287,468 correct and 492,452 abstentions. Correct context gives 2,732,976 correct and 46,944 abstentions. No wrong votes in either. The 445,508 extra votes depend on the supplied prior. All eight foreign contexts pooled give 606,877 wrong votes. Cyclic misassignment gives 81,847 wrong even with empty-only fallback. Rechecking all excluded candidates recovers full counts. Exchange of two logical roles in the six off-family XOR tasks gives 41,031 wrong even for Full. No evidence of safe autonomous transfer. The fixed source pair leaks the novel wrapper by XOR, checked for all 27 missing-wrapper choices.

Corrected a fold return type during the role-swap control, a Clippy integer divisibility finding, and a Lean strictness proof that tried to decide over functions. cargo fmt --all -- --check and cargo clippy --locked -p monade-core --tests --examples -- -D warnings passed. cargo test --locked --workspace --all-features --examples passed 80 tests each in debug and release. bash formal/check.sh passed including Archive.lean, 1,807 D34 vectors, invalid inputs and both negative controls.

Recovery script passed through a09108e with every historical and reconstructed digest, including all 393,660 active replay cuts, the new private archive, and a fresh process loading generation seven. Next PA-SHADOW follows the measured role-exchange failure. Independent integer truth-table enumeration predicts 523,816 correct and 93,944 abstentions on the six shifted tasks for verification over both specified bindings.

### PA-SHADOW after d9d9441

GitHub confirmed d9d9441 on recovery/pr9-active. Added active_eval --archive-shadow. Joint unanimity over 54 (program, binding) hypotheses for the original and b/c-swapped bindings gives 2,089,323 correct, 690,597 abstentions and zero wrong over either complete in-family census. This costs 198,145 additional abstentions on the original tasks. On the six shifted XOR tasks, 523,816 correct, 93,944 abstentions, zero wrong. A further archive veto reduces correct votes to 11,004. On all 27 teachers after the unmodeled c/d swap, 148,927 joint errors and 40,213 guarded errors remain. Separate Python enumeration confirmed joint counts. The two interpretations reuse the same data. They are not independent corroboration.

After correcting the row-exchange fold, cargo fmt --all -- --check, cargo clippy --locked --workspace --all-targets --all-features -- -D warnings and 81 example tests in each profile passed. Reproduced the archive census bytes unchanged. Separate release CLI rejected a stale identity and an existing demo directory and retained the exact original bytes. See P9_ARCHIVE.md for costs, evidence and limits.

## Recovery handoff after PA-SHADOW bef226a

Linux x86_64, Rust/Cargo 1.97.0, Lean 4.19.0. cargo test --locked --workspace --all-features --release passed 512 ordinary and documentation tests. The debug workspace baseline passed 512. The 81 example tests in each profile are additional. Final bash scripts/check-recovery.sh passed, including every prior report, 25,036,032 joint perturbations and all five archive reports. Five independent process runs per archive, archive-health and archive-shadow reproduced each report byte for byte. Timings were collected under concurrent workspace load and are unsuitable for speed claims. Git diff against e25e6e7 shows changes confined to examples, documentation, formal checks and the recovery script. The main merge e18b104 and develop e25e6e7 still have identical trees.

Next command on recovery/pr9-active is `cargo test --locked -p monade-core --example wire_eval --example active_eval`. Continue WP5 checkpoint D with the admission and relevance controls on BLACKBOARD. Keep the prior 65 local commits marked unavailable and the new experiments separate from that history. No main merge or release.

## R-P9-RELEVANCE baseline

Clean recovery/pr9-active 1c2bc20 with e25e6e7 ancestor. No stash. cargo test --locked -p monade-core --example wire_eval --example active_eval passed 23 and 18 tests. Use the private P9 lifecycle to test selection without a supplied relevant prefix.

### R-P9-RELEVANCE fixed-cut trial

Latest remote checkpoint 1c2bc20 confirmed, develop and main unchanged. Added five-role remapped Tensor8 panels, 243 ternary inputs, 36 bounded archive trials and actual byte reload through the existing digest/health checks. cargo test --locked -p monade-core --example active_eval relevance passed three tests. Targeted Clippy passed. Full vs restricted on held outer OR/XOR gives 8,633,700 correct and zero wrong vs 9,248,866 correct and 430,412 wrong. 104,903 of 182,338 sole prefix choices were foreign. Verified per-case equality with matched syntax and after exact exclusion rechecking. All development pairs rejected. Two distinct sleep changes per bank retain evidence and restore unrestricted held results. A separate majority source outside the grammar still defeats Full. No archive-specific benefit established. Next active query control.

### REL active control after e804f1b

Six relevance tests passed. Balanced queries resolve all 81 in-family programs, 47 after six and 34 after seven queries. At the eight-query budget 1,944/1,944 held bits are correct, with exact replay from 729 transcript prefixes. Nine majority teachers outside the family yield 26 wrong with no abstention. The query policy uses the whole candidate table. It needs no bank. A fixed nonadaptive design for the entire family needs 16 observations by 16 disjoint disagreement supports, with 0xaaaaaaaa sufficient.

### REL adaptive challenge from 2b51443

Verified GitHub recovery/pr9-active at 2b51443. Implemented the unseen-cell challenge with internal exit bits read from the network. The first compilation exposed a fold returning unit, corrected before measurements. Pinned Rust 1.97.0 formatting, workspace Clippy with warnings denied and 87 example tests each in debug and release passed. bash formal/check.sh passed under Lean 4.19.0 with two additional axiom-free restriction/retention theorems, 1,807 D34 vectors and both negative controls.

Over all 2,223 external continuation identities, the challenge detects 1,712 contradictions vs 1,228 for padding. Wrong held answers fall from 6,928 to 3,056, correct answers from 16,952 to 9,208 and abstentions increase from 29,472 to 41,088. Both policies still err on 26 of the 216 majority bits. Independent Python counts agree. Replay checks all nine transcript lengths with no duplicated measurement. No reliable shift detector or production improvement established.

## R-P9-RELEVANCE recovery handoff after 86428f9

Added a paired regression scoring the same 52,011 hidden bits. Challenge prevents 3,388 errors but loses 7,736 correct responses. The paired counts match independent Python. Final cargo fmt --all -- --check, cargo clippy --locked --workspace --all-targets --all-features -- -D warnings and cargo test --locked --workspace --all-features --examples in debug and release passed with 88 example tests per profile. bash scripts/check-recovery.sh passed with all earlier and both new report digests. The additional paired regression changes test code only. No production changes. The 512 ordinary workspace tests per profile are from the preceding checkpoint and were not repeated here.

See P9_RELEVANCE.md. Next run cargo test --locked -p monade-core --example wire_eval --example active_eval on recovery/pr9-active. Continue R-P9-CREDIT only in the experimental scope. The historical 65 commits are still unavailable. No claim of production admission or release.

## R-P9-CREDIT baseline

Verified clean 9bbe3de locally and on recovery/pr9-active with e25e6e7 in history. Remote main e18b104 and develop e25e6e7 unchanged. No stash. cargo test --locked -p monade-core --example wire_eval --example active_eval passed 23 and 25 tests. Freeze development and withheld controls before implementing credit.

### PC paired credit and retention

From a933812. Added the private active_eval --credit trial, deterministic development journal, canonical positive selection and full fallback, matched transient syntax, majority and frequency controls. Release census passed 40 paired Python comparisons including independent totals by target group. Primary selection preferred 3,889, rival 257, nonpositive 442, tied positive 20. Aggregate development gain 87,344 at the chosen error cost of four, held loss 256,809 relative to Full. Novel gain 60,680 on development, held loss 49,513. Uniform crossed context swaps cancel exactly per world. Restored 82,944 and 41,472 A decisions respectively. Reject activation and keep production unchanged. Next add adversarial replay and selection regressions and formal checks.

### PC recovery after e95b5c8

After reconnect confirmed 9bbe3de still on GitHub and all local commits preserved. Rechecked e25e6e7 ancestry. The completed logs show 512 workspace tests including docs in debug and 93 additional example tests in each profile. cargo fmt --all -- --check, cargo check --workspace --locked and cargo clippy --locked --workspace --all-targets --all-features -- -D warnings passed. bash formal/check.sh passed with the three new Credit.lean statements, 1,807 D34 vectors, invalid inputs and both negative controls. bash scripts/check-recovery.sh verified all reports through --credit. Five credit regressions include the world 22 failure, signed ties, duplicate and rechecksummed evidence, rejected dormancy and crossed-context replay.

## R-P9-CREDIT handoff through e7b4552

After reconnect the targeted command passed 30 active and 23 wire tests. The release --credit report reproduced SHA-256 5df4605c53d9a35af9b14df59fced5208eff1573ce2426683987d7f49f8d0336 byte for byte. Rechecked 40 rows and both crossed controls against independent enumerations. See P9_CREDIT.md. Keep the two admission failures explicit. Extra errors and the absence of net savings over matched syntax independently block activation. Neither reweighting nor recurring synthetic development episodes establish independent transfer.

Next command on recovery/pr9-active is cargo test --locked -p monade-core --example wire_eval --example active_eval. Continue WP5 checkpoint D with the order-only control on BLACKBOARD. The unavailable historical commits remain separate. No main merge or release.

## R-P9-ORDER baseline

Clean 7318aca with e25e6e7 in history. No stash. cargo test --locked -p monade-core --example wire_eval --example active_eval passed 23 and 30 tests. Freeze order-only comparisons before integration.

### PO exact witness fitter from 970d84b

Remote recovery/pr9-active verified at 7318aca before integration. Three targeted order tests passed including all 128 held masks × 256 possible replies × 10 priorities. Of 32,768 observations, 28,704 have no fit, 1,816 have one and 2,248 have multiple fits. The release --order report passed 32 independent comparisons. Full survivor, vote, abstention and replay parity held. Primary credit 908,687 column checks vs fixed 902,196. Stricter credit 254,336 vs fixed 252,396. Same-cut context swapping cancels. Next compare measured costs with the direct row and full scan baselines, audit the Lean invariants and run recovery gates.

### PO warm timing and formal checks at c75ad3d

Release --order-cost reuses the 124,416 primary observations. All six paths returned identical ID and vote buffers across one warmup and 12 rotated samples. The initial local medians in milliseconds were 37.61 Full, 12.67 fixed witnesses, 13.74 credit and 4.73 row intersections. These totals exclude construction. Measure rebuilding the row index per batch separately before interpreting speed. cargo check --locked --workspace, formatting and warnings-denied Clippy passed. All 96 example tests passed per profile. bash formal/check.sh passed including five axiom-free Order.lean proofs, 1,807 D34 vectors, invalid inputs and both negative controls.

## R-P9-ORDER handoff through 4eed915

The extended --order-cost benchmark ran three times in release. Including fresh row-index construction, Full won at every tested batch size through eight, results varied at 16, and the index won from 32 through 4,096 on this machine. See P9_ORDER.md for matched scopes and medians. Warm measurements do not charge graph and credit setup. No production threshold chosen.

bash scripts/check-recovery.sh passed including --order SHA-256 25e88d7acfc230784e3bf3b3aff33d63873686720c615f88e626265a1fc3efbd. After the timing extension the deterministic report matched byte for byte. Formatting and workspace Clippy passed. Final cargo test --locked --workspace --all-features --examples passed 96 tests in each profile. The 512 ordinary workspace tests were last run at PC. The changed Rust files are isolated to the active_eval example. No change to production, constitution or compatibility.

Next command on recovery/pr9-active is cargo test --locked -p monade-core --example wire_eval --example active_eval. WP5 checkpoint D remains experimental. Keep the missing historical work separate, no main merge or release.

## R-P9-INDEX baseline

Rust 1.97.0. Clean recovery/pr9-active at 28e2181 with e25e6e7 in history. Remote heads confirmed via git fetch and ls-remote after a sandbox proxy connection failure. No remote changes. cargo test --locked -p monade-core --example wire_eval --example active_eval passed 23 and 33 tests. Next run the panel change and cold replay controls on the private example.

### PI exact switching after 497eba9

The private example now exposes --index and --index-cost. All five switching tests passed in debug including 78,732 ternary support cases, malformed inputs, cold graph reconstruction and two independent stale-binding witnesses. The release --index report matched the independent A/B/C counts across 229,376 comparisons including repeated visits. Its SHA-256 is b0e925fb1b8404e043a228ee38e9a3a5f611203984830ee0a0fae03c8b2694fa. Lean 4.19.0 accepted Order.sparse without axioms after replacing list lemmas that introduced propext with direct constructors. Clippy initially flagged the large variant. The fixed inline slot is intentional to charge bounded storage without adding a heap allocation per rebuild. An explicit lint expectation documents that choice. Workspace all-target all-feature Clippy with warnings denied passed. Next run bash scripts/check-recovery.sh and measure target/release/examples/active_eval --index-cost after other jobs finish.

### PI marginal after 424d391

cargo check --workspace --locked and cargo test --workspace --locked passed on the resumed baseline (512 tests including doctests). bash formal/check.sh passed including both negative controls and 1,807 D34 vectors. The new marginal regression passed in debug. cargo clippy --locked --workspace --all-targets --all-features -- -D warnings passed. The release --index-marginal run matched all four local arms and exact fallback across 1,244,160 comparisons. Local selection alone omitted at least one survivor in 1,074,799 cases. Graph work was 734,832 Tensor8 calls for archive and 728,271 for syntax before archive replay. No admission. Next check the deterministic reports and measure the paired timing sweep.

### R-P9-INDEX results through 0c6704a

Pushed 497eba9, 424d391 and 0c6704a to recovery/pr9-active. Added a
recovery overview above the historical baseline. The [index report](P9_INDEX.md)
records the comparison, resource boundaries and the marginal veto.
cargo fmt --all -- --check passed. cargo test --locked --workspace --all-features --examples
passed all 102 tests in debug and again with --release. Three separate
release --index-cost runs passed all 49 paired settings each. On the full
panel schedule with 8 labels, 32 and 256 uses per verified panel favored
rows, 1 and 8 favored Full. Across all tested singleton and pair supports
Full had the lower median. Including cold graph builds, rows won only 20
of 36 individual pairs. The private control does not set a policy.

Final bash scripts/check-recovery.sh passed with both new hashes. A separate
scalar Python enumeration reproduced all four panel counts and 1,074,799
incomplete local sets. No changes to the production kernel, codec, mixer,
ABI or persisted state. D remains open. Next proposed control R-P9-REUSE
is on BLACKBOARD. Begin with `cargo test --locked -p monade-core --example wire_eval --example active_eval`.

## R-P9-REUSE baseline

Rust 1.97.0. Clean d49dfb9 with e25e6e7 in history. Remote recovery/pr9-active matched, develop unchanged after retrying the sandbox proxy failure. cargo test --locked -p monade-core --example wire_eval --example active_eval passed 23 and 39 tests. The previous ordinary workspace and formal checks are recorded above. Next compare matched cache work before measuring the separate longitudinal pilot.

### RU matched cache after 7bb252c

cargo check --locked --workspace and cargo test --locked --workspace --release passed (512 tests). Fixed initial integer inference in the modeled health count. Both debug reuse tests and Lean 4.19.0 Archive.matched passed. cargo run --locked --release -p monade-core --example active_eval -- --reuse completed 3,456 requests with identical hit traces, survivors and votes. Each cache had 108 misses and 3,348 hits. Archive graph calls plus modeled setup exceeded matched syntax by 5,471,874. Full-only needed no extra panels. Next verify the shadow curve independently of archive admission.

### RU longitudinal pilot after a71b279

The isolated active_eval --curve driver learns prefix frequencies from
0 to 1,000,000 verified synthetic episodes. At 100, 1,000 and 10,000
episodes it chooses 185, 624 and 772 correct prefixes out of 1,024.
The last two stages tie the 10k result. Label shift yields 32/1,024.
No routing or learned-composition claim. The independent Python check
matches all six private images and 30 score rows. The --curve report
SHA-256 is 4e8946e08f7cd541c2081196f4c887da0f75ed87198538615b477c28701980d4.
bash scripts/check-recovery.sh passed including separate-process replay
from every stage and a substituted image. Existing-directory refusal
preserved all six file hashes. An invalid digest was also rejected.
See [P9_REUSE.md](P9_REUSE.md) for reproduction and limits.

### R-P9-REUSE integrated handoff through 92364c0

On Linux x86-64, cargo all --locked passed 512 ordinary and 107 example
tests in each profile, including the new debug and release curve tests.
Formatting and workspace all-target all-feature Clippy with warnings
denied were also rerun after wiring the curve. bash formal/check.sh
passed under Lean 4.19.0 with the matched cost theorem, 1,807 D34
vectors and both negative controls. The 43 Python tool tests passed
offline after retrying the read-only uv cache lock outside the sandbox.

Updated README, CONTEXT, CHANGELOG, the handoff, plan, test and architecture
notes, formal documentation, scaling protocol and P9 report links.
The guide indexes every file in docs/v1. Checked all relative Markdown
links across 34 documents and ran cargo run --locked -p monade-run -- --help.
Historical results, approved contracts, constitution, Cargo versions,
production code and mind formats remain intact. No sealed data used.
The Windows command examples were reviewed on Linux.

Next proposed step is R-P9-TRANSFER under WP5/D. Run
`cargo test --locked -p monade-core --example wire_eval --example active_eval`
and read the last BLACKBOARD entry before freezing a new experiment.

## Integrated P9 and Academia baseline

Rust 1.97.0. Clean bd9ca14, e25e6e7 in history. Remote recovery/pr9-active matched after sandbox proxy retry. develop and main unchanged. cargo test --locked -p monade-core --example wire_eval --example active_eval passed 23 and 44 tests. Next run the bounded transfer, retention, adaptation and composition controls before allowing any growth proposal.

### PA skills and replay after 62cf46e

cargo check --locked --workspace passed. The ordinary debug suite completed all 512 tests. A workspace interruption left three private Rust modules and two formal statements intact. cargo test --locked -p monade-core --example active_eval academia passed nine tests, warnings-denied Clippy passed on the example and the first release --academia pilot ran all four schedules. Next integrate the composition query policy and independent scalar census.

### PA composition and candidate growth after b8d404a

Release tests for active_eval academia passed all 13 cases. The final
report also records the packed evidence size and compares actual unit
counts. Warnings-denied workspace Clippy passed. The driver produced all
12 images. Recent evidence cost 212 target queries compared with 279 cold
at 10,000 and one million episodes per seed. The 12-label control tied it.
The proposed graph used 63 units across four worlds compared with 62 using
syntax sharing. No promotion. Lean 4.19.0 passed formal/check.sh including
Academia and the existing 1,807-vector audit. Next verify all fresh-process
restarts with bash scripts/check-recovery.sh and finish cargo all --locked.

### R-P9-ACADEMIA verification and handoff after 7e41bfc

Read the [full experiment](P9_ACADEMIA.md) for reproduction, CSV fields,
schedules, counts and limitations. The private driver connects TRANSFER,
RETENTION, ADAPT, COMPOSE, GROWTH and INTEGRATION under WP5/D. The first
two commits were 62cf46e for the trial plan and b8d404a for the source
models, encoders, Tensor8 tables, replay and Lean statements. Commit
7e41bfc added the composition and growth trials.

- Linux, Rust 1.97.0. `cargo all --locked` ended with all checks passed.
  Debug and release each passed 512 ordinary and 120 example tests.
  Both profiles included all 57 active_eval and 23 wire_eval tests.
  Formatting and workspace Clippy with warnings denied were repeated
  after the final graph reporting change.
- `bash scripts/check-recovery.sh` passed the old report checks, six
  curve restarts and twelve Academia restarts in separate processes.
  Both substituted images were rejected. Twelve private images measure
  2,892 bytes each. The complete Linux report SHA-256 is
  `c36980f4fc82287c1a3da3fb43c63739cf32d4a0a9763a503f0f4688fe484a4c`.
- `bash formal/check.sh` passed on Lean 4.19.0. The Python tools suite
  passed 43 tests. An independent Python reconstruction checked all
  four million source observations and matched all 864 skill rows.
  The diagnostics include the scalar census and reconstruction scripts.
- Recent evidence recovered all A identities at both checks 300 mixed
  episodes after a change. The 12-label control tied the terminal
  target count. All 20 growth comparisons failed the strict unit saving
  test. No production changes, sealed inputs or release decision.

Updated README, the guide, plan, handoff, engineering and formal notes,
test and scaling protocols, progress, board, context and changelog.
The next proposed study R-P9-ROBUST stays in D. First run
`cargo test --locked -p monade-core --example wire_eval --example active_eval`
and consult the last board entry.

## R-P9-ROBUST baseline

Clean db5c202 on recovery/pr9-active. Verified e25e6e7 ancestry and
fetched the three remote branches after retrying outside the local
proxy. No new upstream changes. Baseline wire_eval and active_eval passed
23 and 57 cases. See RB assignments before source and search integration.

### RB search preparation

Workspace check passed. The private query kernel now accepts a finite
column slice and an independent membership predicate. All three original
composition tests passed, including exhaustive ID and probe counts.
Added a no-split lemma in Order.lean. Next check the two layouts against
the separate scalar oracle and run the complete replay audit.

### R-P9-ROBUST results after a09fa47

The release driver matched the independent Python oracle on all 384
seeded panels and 24 source aggregates. Five new Rust tests passed,
including an adverse prior over all 486 targets. Workspace Clippy passed
with warnings denied. Lean 4.19.0 verified Order.noSplit without axioms
and formal/check.sh passed. The paired clean comparison used 96 source
labels and 1,084 target queries versus 1,211 cold. Under source noise,
seven rounds improved exact IDs from 16 to 23 of 24 at higher total cost.
Next verify cargo all --locked and bash scripts/check-recovery.sh.

### R-P9-ROBUST checkpoint after 6b633e0

Closed the bounded study in [P9_ROBUST.md](P9_ROBUST.md). The query
policy has no teacher ID, slot pairing or layout hint. Every survivor
list matched Full. The clean first round saved 31 labels when reused
across both panels and cost 33 extra for the crossed panel alone.
Repetition under noise improves identity at a cost. Shared-storage
retention and probabilistic calibration remain open.

Verified on Linux x86-64, Rust 1.97.0. All listed commands returned zero.

- `cargo check --workspace --locked` and `cargo all --locked` passed.
  Both profiles ran 512 ordinary and 125 example tests, including
  62 active_eval and 23 wire_eval. The full run began during baseline
  preparation. Both example passes included all five new tests.
  Repeated formatting and warnings-denied workspace Clippy on the final code.
- `bash scripts/check-recovery.sh` verified the prior reports, six curve
  and twelve Academia restarts, substitution controls and the new robust
  digest. Three additional release runs produced the same bytes.
- `bash formal/check.sh` passed on Lean 4.19.0, including the axiom
  checks, 1,807 D34 vectors and both negative controls.
- `tools/.venv/bin/python -m unittest discover -s tools/tests` passed
  43 tests. Independent QA and cost scripts are included in the diagnostics.
  No Windows execution, sealed corpus run, production training or release.

Updated the user guide, context, changelog, documentation index, roadmap,
handoff, architecture, scaling, neural, testing and formal notes. Next
proposed R-P9-BUDGET starts from the last board entry and
`cargo test --locked -p monade-core --example wire_eval --example active_eval`.

## The mixer learns in training (2026-12-17, branch feature/mixer-training)

Base `2ed2f1b`. Closes review note N17. Bulk learning does not teach the mixer and
`--tune-mixer` was 0 by default, so every mind trained in bulk was measured frozen with the
weights it was born with.

Corpus: 521 English technical documents from this machine, 372 training works, 10.4 million
characters, 39 validation works, table 256 MB. It is not the reference corpus. One run each.
Bits per character:

| Setting | Frozen | Prequential | Training |
|---|---|---|---|
| `--tune-mixer 0` (old default) | 3.341 | 1.558 | 31 s |
| default, 1 KB of each work | 1.990 | 1.551 | 33 s |

On 6 MB of the same texts: 1 KB 2.036, 16 KB 2.054, 64 KB 2.105 frozen. More text teaches the
mixer less well. On the repository fixture (203 works): 3.240 before, 2.186 after.

Minds made by `learn` (table 1 GB, 10 MB of training), measured with `bench --mind`:

| Mind | Frozen | Prequential |
|---|---|---|
| `learn`, measured with the vote | 2.285 | 1.758 |
| `learn`, measured with the mixer | 2.183 | 1.595 |
| `learn --mixer on`, measured with the mixer and words | 1.991 | 1.553 |

With the mixer taught, two and three levels are not distinguishable here (0.000 bpc,
interval -0.001 to 0.001, 39 works): the default stays three.

`tune_mixer` built the dictionary trie at every call. It now keeps the one the mixer already
follows during bulk learning; a test checks costs against building it again.

Checks: 515 tests in release on Linux, formatting, Clippy with warnings as errors. Not run:
Windows, Lean, the Python tools, the reference corpus. Reviews for this change are the
author's own, not independent. Open: repeat on `ref-0.9.6`; let `predict` and `talk` use the
mixer when the mind was made for it (the setting is not saved with the mind today).

## Answers with the mixer (2026-12-17, branch feature/mixer-training)

`read`, `predict` and `specchio` take `--mixer on|off`, default off. On, they use the octal
mixer and the contexts over words, which `learn --mixer on` puts in the mind; the setting is
not saved with the mind. In Specchio, `learn` then teaches the mixer too.

## A network of whole numbers and eight thoughts beside the contexts (2026-12-17)

`monade_core::net`, off by default, turned on by `Mind::set_net` and `bench --net on`. 64
numbers for each word and for each decision on the path of a tag; inputs: the last 8 words,
the last sign, 8 thoughts (rare words kept in mind, with a force that fades). The error of every
decision goes down to the vectors of the words read. The thoughts also give the mixer a direct
input: how much of their force lies on each side of a decision. Integers only, rounding by
chance from a counter. A last small mixer joins network and contexts, so that without the
network nothing changes: per-work costs of the bench are the same bytes as before this change.

New `quick` command: paired arms on the same text, 9 s for 1 MB, 34 s for 6 MB (2 cores).
English technical documents, 2 levels, first 8,192 characters of 40 validation works, one run.
Bits per character:

| Arm | 1 MB frozen | 1 MB learning | 6 MB frozen | 6 MB learning |
|---|---|---|---|---|
| mixer | 2.777 | 1.918 | 2.089 | 1.653 |
| control: network that reads nothing | 2.779 | 1.918 | 2.093 | 1.654 |
| network, last words | 2.756 | 1.859 | 2.080 | 1.606 |
| network, last words and thoughts | 2.700 | 1.833 | 2.033 | 1.580 |

At 6 MB the thoughts give -0.046 frozen (95 % interval -0.059 to -0.036, 40 of 40 works) and
-0.026 learning. With the full mind of the bench (3 levels, concepts, 3 MB): frozen 2.220 to
2.176, prequential 1.660 to 1.608, cold 2.013 to 2.000 with a decoded round trip.

What did not work, or cost something:

- Thoughts only as inputs of the network: no gain (0.001 frozen, 0.000 learning). The gain
  came when their force reached the mixer directly.
- Letting the network learn while the mixer learned how to mix a frozen mind made it trusted
  too much: 0.013 worse frozen at 6 MB. It now stands still there.
- 128 numbers instead of 64: 0.008 better learning, 0.007 worse frozen (1 MB).
- 32 thoughts instead of 8, at 1 MB: 0.022 better frozen, 0.019 learning; 64 no better than 32.
- Bulk training takes about twice the time (6 MB: 7.5 to 15 s). 34 MB of memory.

Not there yet: the network is not saved with the mind (a new arena, so a format decision), so
only `bench` and `quick` use it, not `predict`. No hidden layers, attention or address tree.

Checks: 521 tests in release on Linux, formatting, Clippy with warnings as errors. Not run:
Windows, Lean, the Python tools, the reference corpus. No independent review.

## The network saved with the mind, 32 thoughts (2026-12-17)

`learn --mixer on --net on` teaches the network and saves it in the optional arena `net`
(version 1, 34 MB). The owner approved the new arena. A mind without the network writes the same
files as before (compared with a build of `a525b54`). The new code reads old minds. The old
code refuses a mind with the arena (`unknown arena`) and changes nothing on disk. A damaged
arena is refused; one of another version is left out with a note.

Thoughts, `quick` on 6 MB, bits per character frozen and learning: 8 thoughts 2.033 and 1.580,
16 thoughts 2.018 and 1.571, 32 thoughts 2.010 and 1.565. Now 32. The thoughts no longer enter
the network, which gained nothing from them, and a decision foreseen to 16 parts of 4096
teaches nothing: 2.009 and 1.564, teaching time from 17.4 to 12.5 s (7.2 s without network).

A mind saved by `learn` (4 MB, table 1 GB), measured with `bench --mind M --mixer on --words
yes --held 1`, 53 works:

| Mind | Frozen | Prequential | Learning time |
|---|---|---|---|
| `--mixer on` | 2.186 | 1.699 | 4 s |
| `--mixer on --net on` | 2.099 | 1.600 | 8 s |

Paired difference frozen -0.086, 95 % interval -0.097 to -0.076, better in 53 of 53 works.

Checks: 522 tests in release on Linux, formatting, Clippy with warnings as errors. Not run:
Windows, Lean, the Python tools, the reference corpus. No independent review. Next: attention
over the words before the network, one piece at a time; then the cost of teaching.

## Attention among the words (2026-12-17)

`--net attention`: the last word and the last unit ask with a vector of their own, each of the
last 8 words answers with a key (its own plus that of its place), 8 heads of 8 numbers share
out their voice (an exponential from a table, whole numbers) and bring 64 more numbers to the
decisions. The error goes down exactly to values, keys and questions. On a made task, where
the last sign says which of two words to read, the network without attention is wrong 991 times
in 4,000 and with it never (test `the_attention_answers_the_question_asked`).

`quick`, 6 MB of English technical documents, 40 works, bits per character:

| Arm | Frozen | Learning | Teaching |
|---|---|---|---|
| network and thoughts | 2.009 | 1.564 | 13.2 s |
| and attention | 2.004 | 1.547 | 20.8 s |

Paired: frozen -0.005 (-0.007 to -0.004, 33 of 40 works), learning -0.017 (-0.019 to -0.015, 40
of 40). On the small repository fixture (108 KB) nothing: 0.000.

A mind saved by `learn` (4 MB, table 1 GB), `bench --mind M --mixer on --words yes --held 1`, 53
works: frozen 2.099 to 2.092 (paired -0.007, -0.008 to -0.005, 51 of 53), prequential 1.600 to
1.579, learning time 9 to 15 s.

Tried in a throwaway copy, 2 MB unless said, one run each, so differences of 0.002 mean little:

- Heads that do not learn whom to listen to (same size): frozen 2.283, learning 1.703, against
  2.276 and 1.690 when they learn and 2.285 and 1.707 without heads. At 6 MB 2.006 and 1.560
  against 2.004 and 1.550. So most of the gain while learning is choice.
- A window of 16 or 32 words, or the 32 thoughts among the words to choose from: no better
  (learning 1.689, 1.692, 1.691), up to 2.5 times the time.
- Values added to the sum of the words instead of kept apart: worse than no attention.
- Teaching the same text two or three times: worse (learning 1.710, 1.714 against 1.707).
- Teaching from the error of the whole mixer alone: worse (1.736). Half and half: 0.002 to
  0.004 better. Steps that slow down with experience: 0.004 better frozen at 2 MB, 0.002 at 6.
  Neither is in the engine.

Checks: 524 tests in release on Linux, formatting, Clippy with warnings as errors. Not run:
Windows, Lean, the Python tools, the reference corpus. No independent review.

## Does a larger network pay with more text? (2026-12-17, throwaway copies, one run each)

English technical documents, `quick`, bits per character, frozen | learning, with attention and
thoughts. 55,281 units in the dictionary after 10 MB.

| Network | 1 MB | 10 MB |
|---|---|---|
| 16,384 places, 64 numbers | 2.674, 1.800 | 1.923, 1.517 |
| 131,072 places, 64 numbers (the engine) | 2.672, 1.797 | 1.919, 1.511 |
| 1,048,576 places, 64 numbers | 2.673, 1.797 | 1.919, 1.509 |
| 131,072 places, 128 numbers | 2.674, 1.790 | 1.916, 1.503 |
| 1,048,576 places, 128 numbers | 2.672, 1.789 | 1.917, 1.501 |

- Places: with 3.4 units for each place the loss is 0.004 to 0.008, so crowding is no limit yet.
  Today's places serve some 400,000 units at that rate.
- Numbers: twice as many give 0.003 to 0.008 at 10 MB for 1.6 times the time. Not adopted.
- Two sets of decision vectors, one learning 4 or 8 times slower (3 MB): 0.001 to 0.002 frozen
  at best, up to 0.005 learning. Not adopted.
- Tensor neurons above the attention (groups of 8 cells, the 2 strongest speak, 64 or 128 cells;
  3 MB): frozen 2.182 to 2.186 against 2.185, learning 1.632 to 1.636 against 1.636. Cells that
  never learn do as well (1.635). Not adopted.

Text does far more than any of these: the mixer alone goes from 2.777 at 1 MB to 2.014 at 10 MB
frozen. The network with attention and thoughts gives 3.8 % frozen and 6.3 % learning at 1 MB,
4.7 % and 6.8 % at 10 MB. Next: speed of teaching and a larger corpus. These results hold up to
10 MB of one kind of text, not beyond. `quick` now gives the minds a table that grows with
the text (256 MB up to 8 MB of training, at most 2 GB).

## Faster teaching: eight copies (2026-12-17)

In bulk the network now learns by eight copies at the same time, each on an eighth of 512 KB of
text; then every row moves by the mean of the moves of the copies that moved it. Eight is fixed,
so the number of cores changes the time and not the result. A copy holds only the rows it
changed. The network is taught after up to 512 KB of works, no more after each; `learn` always
teaches what is left before a save. `cargo fast` builds for the processor of the machine
(AVX2 and the like); results are the same to the last bit.

`learn --mixer on --net attention`, 9 MB, table 1 GB, 2 cores, one run each:

| | Time |
|---|---|
| before | 32 s |
| eight copies, `cargo fast` | 17 s |
| without the network | 8 s |

So the part of the network went from 24 to 9 s. Not measured on more cores. Peak memory 1.3 GB.

Quality with attention, `quick`, 10 MB, frozen | learning: one copy 1.916, 1.517; eight 1.905,
1.513. At 3 MB 2.184, 1.635 and 2.185, 1.638. Adding
the moves instead of their mean was much worse (3 MB: 2.220, 1.702), divided by the square
root of the copies too (2.243, 1.651). The `quick` numbers at 10 MB differ a little from the
earlier entries because the table is larger now.

Checks: 527 tests in release on Linux, formatting, Clippy with warnings as errors. Not run:
Windows, Lean, the Python tools, the reference corpus. No independent review.

## The tree of addresses (2026-12-18)

`--net tree`: every word of the text read so far is filed under itself and under the first 4
and 2 octal digits of its address, 8 digits that are the signs of the first 24 numbers of its
learned vector; each place is the head of a chain back through the words filed there. After
every word the tree brings back up to 8 words that followed the same word, then the words filed
nearest to it, the most recent first, at most 32 steps back on a level. `--net tree-control`
does the same on addresses drawn from the id. Integers only, no change to the saved network.

How the words found should speak was measured first (`quick`, 3 MB of English technical
documents, one run each):

- As 8 more places of the attention, with keys, values and places of their own: no gain
  (frozen 1.993 against 1.993, learning 1.489 against 1.488), 1.3 times the teaching time.
- With the deepest level 8 digits instead of the word itself: the learned addresses put
  different words together there, and the tree did worse than the drawn one.
- As thoughts, stronger the nearer they were found (128, 64, 64, 32 ...): the gain below. This
  is the engine.

`quick`, 6.5 MB (407 training works, 40 validation works), bits per character:

| Arm | Frozen | Learning | Teaching |
|---|---|---|---|
| attention among the words | 1.581 | 1.227 | 14.9 s |
| and the tree of addresses | 1.553 | 1.220 | 17.7 s |
| and the tree, drawn addresses | 1.552 | 1.220 | 13.1 s |

Paired: tree against attention frozen -0.028 (-0.035 to -0.021, 38 of 40 works), learning -0.006
(-0.008 to -0.005, 35 of 40). Learned against drawn addresses: 0.000 frozen and learning. At
3 MB the same: -0.036 and -0.013, learned against drawn -0.000.

So the gain comes from the word itself: what followed it earlier in the text (a recall, as a
copy). The neighbours in the learned addresses add nothing measurable over neighbours drawn at
random, on these texts of 8,192 characters. The semantic part of the tree is not shown to work.
The teaching times differ by the two arms run at once on 4 cores, not by the tree, which only
reads.

Checks: 529 tests in release on Linux, `cargo all`. Not run: Windows, Lean, the Python tools,
the reference corpus. No independent review.

## Logos reads the addresses of the network (2026-12-18)

`LOAD` modes 0 and 1 with `D4 = 4 … 7` read the first 1, 2, 4 or 8 digits of a word's address
in the network (`Window::addresses`, the same signs of the learned vector as the tree; drawn
from the id with `--net tree-control`). The family of the search adds these for every set of 1
or 2 words, with and without the tail: 288 candidates, after the old ones so their salts stay.

`bench --corpus /tmp/corpus --limit 3 --held 1 --mixer on --levels 2 --memory-mb 768` (English
technical documents, 157 training works, 55 whole validation works, one run each):

| Run | Frozen | Prequential | Accepted |
|---|---|---|---|
| main, `--net attention --logos no` | 2.426 | 1.727 | |
| main, `--net attention --logos yes` | 2.447 | 1.720 | 4: words 1; 1,2; 1,3; 1,4 back + tail |
| `--net tree --logos no` | 2.337 | 1.679 | |
| `--net tree-control --logos no` | 2.337 | 1.679 | |
| `--net tree --logos yes` | 2.358 | 1.678 | 3: addresses at 8 digits 1; 1,2; 1,3 back + tail |
| `--net tree-control --logos yes` | 2.356 | 1.676 | 3: words 1; 1,2; 1,3 back + tail |

Paired over the 55 works, frozen:

- The tree against attention (no Logos): -0.089 (-0.136 to -0.039), better in 55 of 55. On whole
  works the recall gives far more than on the first 8,192 characters of `quick` (-0.028 here,
  -0.010 on the owner's corpus).
- Logos, learned addresses: +0.021 (0.012 to 0.031), better in 3 of 55. Logos on main: +0.021
  (0.009 to 0.034), better in 6 of 55. Prequential improves by 0.001 to 0.007.
- Learned against drawn addresses, both with Logos: +0.001 (-0.001 to 0.006), 23 of 55.

So Logos takes the addresses of the network when it can, at 8 digits, where they nearly name
the word; the same search on drawn addresses takes the words themselves and does as well.
What the network learned does not yet reach Logos as meaning, and the programs Logos accepts
at this size still make the untouched mind worse, as before this change. A search costs about
6 s instead of 3.

Checks: `cargo all` on Linux. Not run: Windows, Lean, the Python tools, the reference corpus.
No independent review.
