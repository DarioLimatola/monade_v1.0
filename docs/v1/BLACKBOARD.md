# Parliament shared blackboard
Coordinator is sole writer of this index. Specialists submit concise structured reports through the available agent messaging mechanism or separate task artifacts; coordinator integrates them. A Git file is persistent shared state, not a real-time message bus. Never assume isolated agents see uncommitted changes. Pass the current board snapshot and relevant evidence when dispatching tasks.
## Protocol
1. Read AGENTS.md, decision register, progress and relevant board entries before dispatch.
2. Assign unique task ID, WP, owner, dependencies, scope, exclusive write paths, budget and acceptance criteria. No duplicate assignments or overlapping writes unless explicitly coordinated.
3. Specialists return task ID, base commit, finding, evidence (file/function/line or test command and actual result), proposal, risks, unresolved questions and changed paths. Distinguish observed, inferred and proposed. Reference existing findings instead of repeating analysis.
4. Skeptic and QA challenge high-risk changes independently; coordinator records objections, resolutions and dissent. No fabricated consensus or test results. Actual subagents only when supported; otherwise label simulated perspectives.
5. Coordinator integrates patches sequentially, checks conflicts, runs acceptance tests, updates board and PROGRESS.md, and records architectural decisions in DECISIONS.md only with appropriate approval.
6. On budget exhaustion, checkpoint current state, unfinished tasks, exact next command and blockers. Resume from latest verified commit; do not redo completed work. Prefer small scoped tasks and concise evidence over full transcript replication. Do not fetch or merge remote changes blindly over local work.
## Task states
OPEN / ASSIGNED / BLOCKED / REVIEW / VERIFIED / REJECTED. VERIFIED requires actual acceptance evidence.
## Active tasks
| ID | WP | Owner | State | Dependencies | Write scope | Acceptance |
|---|---|---|---|---|---|---|
| BOOT-01 | WP0 | Coordinator | OPEN | none | baseline reports | record actual build/test results and reconcile any existing Codex work |
## Findings and objections
No specialist reports imported yet. Existing static review is in REVIEW.md; consult extended review if present.
## Handoff
Original source baseline ba24313ddf46cd1c0bd04e352d65a30c62d646d1. Existing Codex session status unknown; reconcile rather than restart. No implementation status inferred from this board.

## Council handoff — 2026-12-10
O1–O10 and neural directions N1–N8 approved; see COUNCIL_RESOLUTIONS.md and NEURAL_LEARNING_COUNCIL.md. Documentation updates are not completion of implementation tasks. BOOT-01 remains the first reconciliation checkpoint unless actual Codex work establishes otherwise. Coordinator must recover existing task branches/patches and test evidence, reconcile latest develop docs, then assign unique dependent tasks and exclusive write paths for WP0–WP9/checkpoints A–H. Keep nine specialist roles in AGENTS.md; record dissent, evidence and remaining blockers. No blind restart.

## Recovery board at 94be005

The clean local develop branch was fast-forwarded from 58c6ee6 to the owner's 94be005. Only documentation changed. The previous run left baseline logs, an archived engine, a diagnostic corpus, and uncommitted prototype files in the instance's temporary directory. Recovered prototypes require review against the new specifications.

| ID | Owner | State | Dependency and exclusive scope | Budget and acceptance |
|---|---|---|---|---|
| BOOT-01 | Coordinator, architect | VERIFIED | clean checkout, branch history and previous test logs | match remote SHA and compare code trees before reusing baseline |
| RUST-01 | Independent Rust engineer | ASSIGNED | WP0, learnable, mind, table, mindstore | one compatibility-preserving patch series, targeted failure and recovery tests |
| SCI-01 | Independent skeptic | ASSIGNED | WP0–1, bench.rs and experimental runner in tools | exercise cold modes, error propagation, independent evaluation and provenance |
| PERF-01 | Independent performance engineer | ASSIGNED | WP2, ppm.rs | reuse old engine and corpus, require parity and measurements |
| QA-01 | Coordinator pending independent QA | ASSIGNED | WP0, CLI/Specchio argument boundaries and async jobs | reject overflow, fail visibly, test ordinary and injected failure paths |
| FM-01 | Independent formal specialist covering math review | ASSIGNED | optional formal directory | packing/XOR invariants with trust boundary and negative controls; no ABI edits |
| NR-01 | Independent neural specialist | ASSIGNED | isolated examples/rrl experiment | small bounded A–F comparison with independent seeds; no integration ahead of A |
| SM-01 | Independent semantic specialist | ASSIGNED | isolated examples/relational experiment | exact ordered relation truth under conflicting evidence, context and time |

The historical Ludus D register and the later review D register use overlapping numbers. O1 takes the historical 3+2 Logos interpretation forward. O6 adds communication as the seventh instinct. N1–N8 authorize experiments and are distinct from the neural test IDs. Constitution, codec, and saved word layouts remain the baseline for compatibility.

## Extended council handoff
X1–X8 ADG, B1–B9 Critica and P1–P12 recursive neural contracts approved. See XOR_DIFFERENTIAL_GEOMETRY.md, CRITICA.md, RECURSIVE_NEURAL_CONTRACTS.md and RESUME_HANDOFF.md. Coordinator reconciles actual prior work and resumes earliest unmet dependency; do not mark tasks VERIFIED from documentation. Register ADG-0 measurement and neural oracle/sidecar work only after checking existing task IDs and scopes. Maintain nine specialist roles and checkpoint after each accepted slice.

## Recovery board at 937578b (owner handoff 0566375)

SCI-01 and PERF-01 have local implementation commits 8c9653b and 90e955d. Regression evidence, separate from scientific acceptance, is being reconciled. The current bounded assignments depend on the recovered baseline.

| ID | Owner | Exclusive write scope | Current gate |
|---|---|---|---|
| A-STORE | Rust specialist | mindstore.rs, table.rs | resolve failed concurrent publication test, check malformed data and lengths |
| A-RANK | QA specialist | learnable.rs, mind.rs | recover pending changes, test error paths, prediction/codec parity |
| A-DELTA | Performance and geometry | tools ADG diagnostic only | measure real checkpoint data, exact reconstruction, explicitly identify inference limits |
| D-ORACLE | Neural specialist | examples/rrl.rs and atom oracle tests | reconcile existing experiment, exhaustive P1 gate checks, preserve mixer |
| B-EVID | Semantic specialist | examples/relational* | retain recovered prototype, source-duplication and contradictory evidence tests |
| C-PROOF | Formal specialist | formal/ | verify recovered Lean project, report axioms/negative controls and Rust refinement gap |
| A-CLI | Architect/coordinator | main.rs and specchio.rs | verify numeric conversions and job failure propagation |
| A-AUDIT | Independent skeptic, after a slot frees | review only | challenge measurements and partial-completion claims |

Each owner reports test command, outcome, scope and next dependency. Coordinator updates this board and PROGRESS. The ABI and final release are outside these assignments.

A-STORE partial verification at 5b342c8: concurrent writer and bounded table cases passed (9 store and 19 table tests); concurrent readers remain under review.

A-CLI VERIFIED c71f81f (2 overflow tests and 1 injected panic). A-RANK VERIFIED ed06061/acfe381 for worker identity and known-unit causal rankings. A-DELTA VERIFIED 11b0969 for spelling/SEE counters only. D-ORACLE VERIFIED f0897e5 for individual lanes; c73967b pilot needs matched comparisons. B-EVID VERIFIED efb77ba for the isolated source-grouped ledger. Skeptic A-AUDIT owns strict paired comparison, coordinator owns the train/validation content audit in tools. Evidence of path-split contamination: identical 5,400-byte copy-1.txt and copy-8.txt entered different buckets. Pending verification includes checkpoint provenance, independent corpora, source-block assignment and end-to-end gates.

A-STORE VERIFIED through 2cfbddc on Linux, A-AUDIT comparator and corpus gate VERIFIED fcabc33/3b0fb0f on diagnostics, C-PROOF VERIFIED a1a8bab for the pinned model only. G-AXES 77fc4e8 verified four geometry tests. A-CONCEPTS owns loaded-checkpoint evaluation options; A-FROZEN owns only worker scheduling and its numeric option. A-CAUSAL (coordinator, logos.rs) checks independence of prefix scores from suffix vocabulary; verify base probabilities, golden selection and codec regressions. C-LOGOS (Rust, new functions module only) and H-GENESIS (QA, new example only) are bounded independent typed-execution experiments pending release gates.

A-CAUSAL VERIFIED 73bc924 (15 release Logos tests). A-FROZEN VERIFIED on 7573d55, 24 held works, per-work byte parity. A-CONCEPTS VERIFIED on the same integrated revision. C-LOGOS a9b324a verified four typed registry tests; H-GENESIS fc1627f is an isolated narrow byte-transform pilot with two tests. D-TICK owns a bounded synchronous Tensor8 experiment; B-MEM owns promotion of the tested relational ledger. Both require backward-compatible integration and dedicated tests. No level of general cognition has been established.

C-LOGOS and H-GENESIS VERIFIED for the restricted finite-domain pilot at f8f0bad/ab10342 (5 registry and 2 Genesis tests). A-RUN VERIFIED at 9d14d52 for Linux diagnostic execution, including 3 driver tests and 2 real configurations. A-COMPRESS VERIFIED at 1e84fc3, 11 bench tests. Next interface slice: coordinator owns ask.rs and command dispatch; B-MEM supplies immutable external observations, ordered witness IDs and contradiction status. Production benchmark validation on independently identified sources remains open.

B-MEM VERIFIED f6d72d2 and ask command exercised through the real CLI on three queries. D-TICK 77a2225 provides an isolated synchronous Tensor8 substrate. Next E-REASON is limited to declared inference rules and bounded, traceable traversal; F-WORLD owns the independent sparse world/renderer experiment, pending source and safety gates. The diagnostic TSV is independent of the legacy mind checkpoint.

E-REASON VERIFIED 4854912, G-PERCEPTION VERIFIED 695f2b4 for synthetic four-class associations, C-REFINE VERIFIED f09a2b2 for finite D34 comparison, F-WORLD VERIFIED 4868120 for sparse parametric worlds. E-MODES is an isolated local-session controller experiment; analyst must report measured reward components and supplied primitives separately. No production adaptive topology, general grounded language or release approval follows from these checks.

## Recovery on develop at f872595

The fetched 0566375 is already an ancestor. No stash to apply. Retained the pending scars reader, modes.rs and its module export. CI on the archived 96d382b tree passed. A-ZSTD VERIFIED 184f221. A-BUDGET manifest VERIFIED 61a19ff. Subsequent coordinated scopes are as follows.

| ID | Owner | Scope and dependency | Budget and acceptance |
|---|---|---|---|
| A-SCARS | Coordinator | recovered mind.rs reader only | legacy and truncated streams in debug and release |
| A-RANKFAST | Coordinator | mind.rs, mixer.rs after f872595 | exact encoder Q32 parity, same six digests, repeated timings |
| E-SESSION | Neural specialist | recovered modes.rs only after C-LOGOS | one local goal, honest signals, source independence, feedback and rollback limits |
| E-CRITIC | Independent skeptic and QA | read-only assessment of E-SESSION | find falsifying examples and review judge and budget boundaries |
| ADG-1a | Storage and geometry specialist | standalone tools differential experiment after 11b0969 | single immutable temporal base, exact bytes and failure tests, compare full stored size on diagnostic data |
| A-RANKQA | Independent Rust performance specialist | read-only review of ranking and oracle | check exact pruning and causal edge cases for A-RANKFAST |

No production format change or learned scheduler is authorized by these experiments.

A-SCARS VERIFIED c4ea053, legacy round trip and four wrong-length or short-stream cases passed in both profiles. Global memory accounting still open.

ADG-1a VERIFIED 1548c3f for two counter arrays on a single transition. Dense input regressed. The compressed comparison also includes the base. Chain depth stays one, with no persisted ABI change.

E-SESSION VERIFIED 88efec7 for a private single-goal pilot. E-CRITIC identified possible rejection of corrections when the log fills, reuse of feedback sources and a masked overlap test. The regression suite exercises each fix. No causal claim about communication follows. H-SESSION assigned to independent QA, only crates/monade-core/examples/session_eval.rs, one deterministic bounded multi-seed test after 88efec7 with independently generated transformations, confounds, identity, withheld queries and no sealed feedback.

A-RANKFAST first pass VERIFIED fb12c97. A-RANKQA highlighted independent first-hit versus exclusion semantics, forced trie edges, lexical ties and the cost of copying large branch arrays. Next gate is Q32 parity for all three levels and exact top eight.

A-RANKFAST VERIFIED 33597a2 including all-leaf tests and six archived mixed codec comparisons. H-SESSION VERIFIED b76e496 as an experiment exposing failed generalization. E-QUESTION assigned to coordinator in functions/mod.rs, modes.rs and session_eval.rs. One supervised query before validation, identical data and fuel limits, independent new permutations, no access to final inputs or labels by the selector. Preserve existing baseline.

E-QUESTION VERIFIED 438778f on the public diagnostic, including the null result on XOR. A-PIN assigned to coordinator in mindstore.rs, bench.rs and the Python family comparator with its tests. Hash the exact streamed checkpoint manifest, report ledger limitations and observed held-out key overlaps, bind frozen file bytes to reports, reject swapped files even at equal aggregate cost. Preserve legacy readers.

A-PIN VERIFIED a2fcb69 with paired report/score swaps, ledger keys, saved-generation checks and real CLI reads. A-WINDOW assigned to coordinator in mind.rs, main.rs, bench.rs. Opt-in replay of training IDs only with a digest supplied by the prior report, no new arena. Verify frozen equality with words and concepts, reject wrong data and preserve the default no-training-access path.

A-WINDOW VERIFIED 809a1e8 on a fixed concept and group layout. The missing transient window explained the 3.191 versus 3.240 discrepancy. A-WINDOW-QA coordinator owns the bench regression with a synthetic corpus, per-work byte equality, negative control and unchanged saved generation.

A-WINDOW-QA VERIFIED 502bee3. A-FIXTURE assigned to coordinator in tools/src/monade_tools/diagnostic_fixture.py, no production data. Recreate only the 167 unsealed works from 58c6ee6 and verify the actual Rust training and validation digests. Source overlap makes this a regression fixture only.

A-FIXTURE VERIFIED 44d3864 including byte comparison and CLI remeasurement. Shallow checkouts may lack the pinned source commit. Default development reconstruction excludes the sealed split.

A-SPOOL assigned to coordinator in mindstore.rs, after A-PIN. Replace full manifest strings and per-page heap strings with a bounded per-arena spool. Verify legacy bytes exactly, force the temporary-file path, inject failure before publication, and report disk overhead and reader limitations.

A-SPOOL VERIFIED 05b60d4 in 15 storage tests and 64 monade-run tests per profile including integration. Cross-load and exact generation bytes verified under actual spill. Median save time unchanged in small runs. No global memory guarantee. A-INDEX OPEN for Rust specialist after 05b60d4, exclusive mindstore.rs, one bounded reader-index patch. Check a multi-arena aggregate limit before allocation, retain old readers, test atomic rejection and document measured scope. Coordinator owns integrated tests. D-SIDECAR remains a separate experimental task with no codec change.

Final checkpoint b5c1f4e VERIFIED for the integrated regression suite after A-SPOOL. 504 Rust tests per profile, 18 release example tests, 43 Python tests, 1807 D34 conformance vectors and two rejected negative controls. A-INDEX remains next. No release decision.

## Continuation from c95fa1d

Fetched develop 0566375 remains included. The initial storage filter passed 15 tests. The following assignments use separate write scopes and the pinned Rust toolchain. Each is a single experimental slice, with no change to legacy formats.

| ID | Owner | Dependency and exclusive scope | Gate |
|---|---|---|---|
| A-INDEX | Rust engineer | 05b60d4, mindstore.rs only | aggregate hash capacity before reservation, fallible growth, exact boundary, atomic failure, explicit override |
| A-INDEX-QA | QA | CLI process regression in tests/index_budget.rs only | observed low-limit refusal, same generation on failure, exact fit, invalid limits |
| D-SIDECAR | Coordinator | D-TICK, ticks.rs and ticks/adaptive.rs | sparse optional local signed readout, masked inference, single-use feedback, atomic exact combined resume |
| D-ORACLE2 | Mathematics | tests/readout_oracle.rs only | independent masked integer oracle and unknown controls |
| D-LEARN | Neural researcher | examples/readout_eval.rs only | fixed seeds, withheld byte inputs, logic vs threshold vs hybrid with blind controls, measured budget and no integration claim |
| D-PROOF | Formal verification | formal/Readout.lean only | check signed masked sum and update bounds independently, disclose trusted assumptions |
| D-CRITIC | Scientific skeptic | read-only | challenge learning experiment, provenance, leakage, counterexamples and exact resumption |
| A-MEASURE | Performance | read-only after A-INDEX | independently check aggregate memory limits and resource tradeoffs |
| D-SEM | Semantic expert | read-only after D-SIDECAR | review unknown, context, evidence and identity boundaries |

Recovery after interruption. All four dispatched agents (index13, indexqa13, readoutmath, neuro13) reported quota failures before returning patches. Only this board had changed. The coordinator takes the scopes directly. Additional specialist reviews in this continuation are simulated unless independent evidence is recorded. Automated oracles and Lean checks are separate from specialist review.

A-INDEX and A-INDEX-QA VERIFIED 621872e by coordinator, including refused publication and retry. A-MEASURE exercised the real 240672-byte boundary. No independent specialist review was available. D-SIDECAR proceeds outside Mind. Any change to a readout requires the caller's context, tick and unit identity. State restoration must preserve the single-use label guard.

### Resumed assignments after 20ef98e

Coordinator (architecture) integrates D-SIDECAR including tests/adaptive_resume.rs and implements D-LEARN. Fresh attempts after the quota window, 4–5 minutes each. D-ORACLE2 math14 and D-PROOF proof14 retain the exclusive file scopes above. D-RUST rust14 checks atomicity/compatibility, D-SEM sem14 checks context/absence, D-CRITIC skeptic14 checks confounds, D-NEURAL neural14 reviews comparisons, D-QA qa14 checks regression coverage, D-COST perf14 checks budgets. Reviewers read only, report objections with evidence. Pilot design uses 16 seeded byte permutations split 96/32/128, all 256 one-atom candidates vs 16 epochs of signed threshold on identity vs adjacent XOR bank, frozen and shuffled-label controls. Equal forward lane terms during training, separate accounting for updates and evaluation. No test tuning, no sealed data. Coordinator may wire D-PROOF into formal/check.sh and document the proof boundary.

D-SIDECAR / D-ORACLE2 VERIFIED 778f71a. Coordinator as architect with eight independent subagents after quota recovery. math14 supplied the finite oracle. rust14 and sem14 prompted precise cost, provenance and abstention documentation. qa14 prompted a corrupt second-record check and nested MTICK byte comparison. perf14 confirmed the partial cost model and per-manifest nature of A-INDEX. proof14 supplied D-PROOF VERIFIED b318916. Lean checks the mathematical model only. See PROGRESS for results.

D-LEARN design correction before execution from skeptic14 and neural14. Adjacent XOR identifies complementary byte inputs. Partition pairs as groups then independently permute each split. Odd majority and parity must score exactly half on frozen XOR features. Include a non-adjacent XOR and record validation curves without model selection. Coordinator extends scope to extract the existing GateReadout unchanged from examples/rrl.rs into examples/common/gate.rs for reuse. Budget 16 seeds × 4 tasks, 24576 forward terms per active fit. Repeated splits are dependent.

D-LEARN VERIFIED 07875ab. Independent pairing objection upheld by tests. PROGRESS records matched forward terms, true and shuffled accuracies, validation, costs and the parity failure. No RRL promotion.

D-DELAY, coordinator, exclusive examples/delay_eval.rs, depends on D-SIDECAR and D-LEARN. Development-only N3 test of overlapping delayed rewards on fresh seeded byte splits. Fixed lags 0/1/4/8, bounded history. Compare aligned action replay, decaying eligibility, newest attribution, blind replay and frozen control. Use identical input order and action counts, no targets in learner, test zero-lag equivalence and exact flush. Keep isolated from synchronous teach and production state. No sealed feedback.

D-DELAY VERIFIED 933c746. Reviews by skeptic14 and qa14 independently identified Q4 expiry and the information in binary feedback. Added exploratory Q8, counters for visits, effective due terms and clipping, and replay-selection regression. Independent Python calculations by skeptic14 agreed on Q4/Q8 trace totals at lags four and eight. Accurate FIFO replay has privileged correspondence. No general trace conclusion. PROGRESS holds all 8 rows, costs and integrated checks. Workspace and 25 release example tests green. No storage migration or codec promotion.

Next D-FORK (coordinator, exclusive new examples/gate_replay.rs), decision N3 and P4/P7 after D-LEARN. Cap at 2 Tensor8 units, 32 legal variants of one gate per intervention, 256 inputs for equivalence. First compare cached replay with clean graph rebuild, reject mismatched topology or context. Then match training-only intervention scoring to blind selection and a frozen reference, separate validation and held labels. Save exact counts and limitations before moving to temporal suffixes. Other A–H dependencies remain open.

D-FORK VERIFIED 4cc38b3. neural14 independently enumerated full-domain ceilings. Added the suggested single-bit control, tie accounting and check on unrelated outputs. 65536 finite replay cases agreed with rebuilt graphs. PROGRESS records grouped versus byte splits, nulls and majority failure. Release examples 28 passed. No new release or migration.

D-SUFFIX next, coordinator scope new example for bounded temporal replay, depends on D-FORK and D-TICK. Two units, one explicit Previous edge, one intervention tick, at most eight ticks per trial. Start with the D-FORK test command in PROGRESS. Compare whole trajectories, preserve topology checks and original branch, no fitting until equivalence passes. Separate the simulated intervention from production snapshot import. Broad WP0–9 work and owner release review remain outstanding.

D-SUFFIX VERIFIED 5bcec72. Coordinator implemented the isolated temporal example. All 131072 trajectories compared exactly with a separate full-episode oracle. This input substitution requires exclusive wiring to one identity gate. It establishes no general cross-topology migration and no learning. PROGRESS records scope, resource observation and controls. Final examples 31 passed.

D-CREDIT next, coordinator scope examples/temporal_replay.rs and optional sibling helper only. Keep the 2-unit 8-tick ceiling and 32 variants. Begin with the existing three temporal tests. Establish delayed outcomes and controls on development episodes, freeze train-only gate choice before evaluation, report masks, ties and ablations. Ongoing dependencies and approval gates unchanged.

### D-CREDIT assignments after c9176f0

Fetched develop includes no unseen commits. Baseline temporal_replay passed 3 tests. Coordinator handles architecture and Rust integration in examples/temporal_replay.rs and examples/temporal_replay/credit.rs, connects formal/check.sh and README. D-CREDIT follows D-SUFFIX, using two Tensor8 units, 8 ticks, 32 training alternatives, 16 development seeds. Independent targets on the next B6, with a second-tick negative control, masks, abstentions, scrambled labels, frozen and blind arms. Preserve no-argument audit. All tasks inside Monade. No production edits or test access.

| Task | Specialist | Scope and acceptance, 2–5 min each |
|---|---|---|
| DC-LEAN | leancons | formal/Temporal.lean only. Prove masked one-step influence boundary and coalescence for the specified graph, pin axioms. |
| DC-MATH | matcons | Read-only. Check observable equivalence of 32 gates and causal task ceilings. |
| DC-SKEPTIC | skeptic14 | Read-only. Review split and causal confound controls. |
| DC-NEURAL | neural14 | Read-only. Challenge reward attribution and matched baselines. |
| DC-SEM | sem14 | Read-only. Check missingness and outcome semantics. |
| DC-PERF | perf14 | Read-only. Check cost units and measurement protocol. |
| DC-RUST | rust14 | Read-only after implementation. Check replay and context boundaries. |
| DC-QA | qa14 | Read-only after implementation. Check falsification tests and held-data isolation. |

DC-LEAN VERIFIED 74d9d99. Independent proof by leancons and Rust checks by coordinator. DC-MATH and DC-NEURAL identified equivalent operators and majority shortcuts. DC-SKEPTIC recommended grouped shuffling, DC-SEM paired masks and a common denominator, DC-PERF separate tick and process accounting. All are independent reviews.

D-CREDIT protocol fixed before running. For each of 16 seeds, group by all eight assignments of a,b (A0 and A1 inputs) and c (one of A2–A7, including previous B0). Split 4/2/2. Pair both values of next A6 (d) and balance nuisance lanes. Targets are parity or majority of a,b,c combined with d by parity. Full observations and separate balanced occlusions. Select B6 at t+1 by total correct, abstention earns zero, original wins a tie then lowest code. Controls include scoring at t+2, permuting latent labels by training group before recombining with d, blind, frozen, direct projection, masked values zeroed and cutting the delayed value while preserving missingness. Evaluate locked choices aligned. Never count multiple views of a group as independent evidence.

D-CREDIT VERIFIED 3d24c76. DC-RUST found a context collision with audit-only worlds, now separated. DC-QA identified 200 collapsed held views per occluded task. Regressions pin that count, context invariance, mask and tie behavior, score reduction and validation independence. Eight independent specialists plus coordinating architect contributed. Decisions remain experimental. See PROGRESS for null and positive results.

DC-CENSUS next, coordinator scope examples/temporal_replay.rs and temporal_replay/credit*. Reuse the verified scorer, fully known data only. Enumerate 70 training subsets of size four by six signal positions by two tasks. Score the unchanged tie rule, projection and identity on the complement, separately report sensitivity over tied choices. Cache each group's 32 replay results, check an uncached fit. Public finite diagnostic only, never choose from held scores.

DC-CENSUS VERIFIED 7ee613a. All 70 four-group subsets evaluated per task and lane, no promotion. The 21 and 37 training-tie counts independently predicted by the council held for each signal position. See PROGRESS.

D-WIRE, coordinator, exclusive new examples/wire_eval.rs. P8 isolated connection search after D-CREDIT. Two Tensor8 units, 16 legal current or delayed single-lane proposals, fixed output XOR, no topology migration. Task supplied current bit zero combined with an unknown source lane 1–7 at current or previous tick. Disjoint 96/32/128 byte sets grouped by complement. Compare varied histories, indistinguishable histories, and one supplied disambiguating training pair at equal fit size. Lock before validation. Check performance with independent and reversed histories. Include greedy, abstain on ambiguity, fixed or restricted and blind controls. Log uncertainty, cost, nulls and no architectural claim. D-WIRE-REVIEW neural14 and skeptic14 read-only design challenges, 2 minutes each.

D-WIRE-REVIEW before implementation. Use one whole complementary pair (two rows of 96) in the contrast, preserving both marginals. Test one and two corrupted contrast labels. Balance every evaluation x with h and !h, plus the separate h=!x stress condition. Same episodes across all 14 teacher sources. Compare exact ID recovery, hard abstention and agreement per query as well as forced and restricted choices. Blind and fixed baselines ignore the shared table. No adaptive question generation or ranking claim.

D-WIRE VERIFIED df943ad. Stable true selection on varied training histories and sensitivity to the two contrast labels are both real in this controlled family. Held outcomes share episodes. D-GUARD next, coordinator scope wire_eval.rs and a test helper only. Preserve the existing CSV as the baseline. Add a separate bounded-error diagnostic. Treat up to two training label flips as an explicit experimental assumption. Keep every wire within that absolute error budget and require unanimous predictions. Compare zero, one, two and three swapped pairs, enumerate all corruption patterns through two flips, verify safety and coverage and show failure outside the assumptions. No production trust rule. DC-GUARD-MATH matcons and DC-GUARD-QA qa14 read-only review, two minutes.

D-GUARD VERIFIED 4c191f0. DC-GUARD-MATH and DC-GUARD-QA independently obtained ambiguity counts 4657/192/6/0 and minimum unrelated distance 28. No errors among answers within the specified model. An outside-bound targeted corruption reverses the inferred source. DC-GUARD-LEAN assigned to leancons, exclusive formal/WireGuard.lean, 3 minutes. Prove unique recovery from separation above twice the declared error budget and safety of unanimity conditional on teacher inclusion. Coordinator wires the formal audit and records trust limits.

A-EXAMPLES coordinator scope crates/xtask/src/main.rs. Found cargo all in CI compiles example targets for Clippy but omits their tests. Add explicit debug and release example tests alongside normal tests, keeping doctests and all existing checks. Forward the optional --locked request to nested check commands. Acceptance requires the complete integrated run with the new temporal and wiring tests.

DC-GUARD-LEAN VERIFIED a4c877f. Independent Lean specialist proof, coordinator integrated into formal/check.sh and reran all formal checks. Assumptions recorded in formal/README.md. No architectural approval or training efficacy implied.

A-EXAMPLES VERIFIED a05a981. Final cargo all --locked passed 512 ordinary/doc plus 47 example tests per profile. Python, CLI self-check, optional Lean and legacy development benchmark confirmed in PROGRESS. Work remains local to develop.

D-SHORTLIST next, coordinator scope examples/wire_eval.rs and a sibling helper. P8 after D-WIRE and D-GUARD. First rerun the seven wire tests. Compare learned relevance and blind shortlists of four connections against exhaustive search with proposal costs and identical supervision explicitly measured. Keep training, validation and evaluation distinct. Preserve both baseline CSVs. Continue other open dependencies from PROGRESS, no release authorization.

### D-SHORTLIST session after 8e9b8de

Clean develop, fetched 0566375 already included. Baseline seven wire_eval tests passed. Coordinator (architecture) owns examples/wire_eval.rs, examples/wire_eval/shortlist.rs and its tests, both logs and all commits. D-WIRE and D-GUARD stay byte-compatible. Compare single-task searches without the earlier cross-task table reuse. Fit on 96 training pairs. Rank all 16 raw candidate signals by label agreement within the four bins of (current low bit, candidate value) on eight seeded training rows. No true wire ID in proposal or fit. Randomized deterministic tie order. Evaluate four executable proposals versus four blind, matched-cost blind and shuffled-pilot controls plus exhaustive 16. Freeze the leading set before any validation or held feedback. Measure retention separately from performance under interference. No sealed data or production edits.

Independent D-SHORTLIST reviews, read-only, 2–3 minutes each. DS-NEURAL neural reviewer checks the ranking and nulls. DS-CRITIC scientific skeptic checks identifiability and retention. DS-MATH mathematics checks the scoring bound and uncertainty. DS-PERF performance reviewer checks counts and timing methodology. DS-SEM semantics checks task identity and abstention. DS-LEAN verification reviewer checks the scope of any formal claims. DS-RUST and DS-QA inspect the implementation when available. Budget for each proposal arm is four networks times 96 training episodes, plus explicitly reported ranking work. Compare all original history modes, balanced and reversed histories.

Pre-run review additions DS-MATH/NEURAL/CRITIC/SEM/PERF. Use eight distinct training indices, independent tie order shared by all sources. Test ordinary and timing-paired proposals against matched blind choices. Aliasing may turn a global tie into an apparent singleton when the rival is dropped. Distinguish exact recovery, inclusions, pilot diagnostic rows, coverage and wrong answers. Revisit A after replacing its choice with B, compare to explicit two-slot storage. Count replay costs apart from fitting. Report original seeds 0–15 separately from fresh seeds 16–31. DS-LEAN proposes a sufficient certificate that every excluded wire's pilot loss exceeds the best full training error among proposals. Strict inequality is necessary to exclude ties. Only aligned pilot labels support the certificate. No claim that a certified exhaustive optimum recovers the true source.

DS-PROOF lean16, exclusive formal/Shortlist.lean, 5 minutes. Prove the sufficient condition for candidate optima, including ties. Coordinator integrates formal/check.sh and formal/README.md. DS-CHECK coordinator, independently compare matched CSVs to Full after fitting and verify every reported certificate. DS-PROOF and DC-GUARD-LEAN are distinct trust boundaries.

DS-PROOF VERIFIED 92c8825 by lean16 and coordinator. Formal audit green. DS-RUST and DS-QA flagged contextual IDs, diagnostic row exposure and nonpilot leakage tests for the implementation under review. All eight specialists independent alongside the coordinator. Keep cheap blind costs distinct from the cost-matched blind ranking.

D-SHORTLIST VERIFIED 695d608. DS-CHECK confirmed all 15680 rows, original full leader sets, matched blind and cheap blind equivalence and certificate validity. DS-QA's seed 4 failure and unsampled-label tests are locked in Rust. DS-RUST observations addressed through distinct dataset contexts, task-independent evaluation contexts and replay checks. D-SHORTLIST does not promote a topology or alter a codec.

DS-COMPLETE coordinator only in wire_eval/shortlist.rs and shortlist_tests.rs. Preserve the existing seven-arm CSV. Start with Ranked, then evaluate each excluded candidate whose aligned lower bound can still match or beat the included optimum. Keep every tie. At most 16 distinct executions per input. Check exact equality with exhaustive search for every task, record work and costs separately from fixed-width proposals. No source recovery claim.

DS-COMPLETE VERIFIED 1f0b645. Exact reached the same scores, leader sets and query results as Full for 2240/2240 tasks after 993120 training network episodes. See PROGRESS for timings and limitations.

D-JOINT coordinator exclusive wire_eval.rs and wire_eval/joint.rs plus minimal shared helper extraction. Dependencies DS-COMPLETE, D-WIRE and D-FORK. The fixed XOR hypothesis cannot express all four native functions. Joint search permits exactly the four legal Logic choices at one gate and sixteen candidate wires in a fresh two-unit graph. Compare fixed XOR, fixed second input, four ranked or blind wires × four gates, bounded exact expansion and the 64-choice reference. Balanced and reversed histories. Check every winner including ties. Preserve prior reports and no production edits. DJ-CRITIC critic16 and DJ-MATH math16 read-only independent test design reviews, 2 minutes each.

D-JOINT VERIFIED 45b1f7e. DJ-MATH identified the sole self-AND/self-OR alias and a compact 32-witness discriminator. DJ-CRITIC identified the one-informative-row AND/OR failure. Tests pin both findings. Absolute correctness of the teacher is outside the certificate. No promotion to the engine. Integrated verification ongoing.

Integrated after 45b1f7e on develop. All 571 Rust checks per profile, 43 Python tests, CLI 18/18, optional Lean and development codec regression passed. PROGRESS holds the run conditions. No production adoption.

DJ-GUARD next, coordinator scope wire_eval.rs and its helpers. Reuse D-GUARD and DS-PROOF with D-JOINT but preserve the entire set within a declared error budget instead of only minimizing loss. Cap at 64 candidates, same split and ablations. First rerun the 19 wire tests. Check empty-set abstention and an outside-family failure before any P9 reuse. No ABI or constitution change.

## PR9-ACTIVE recovery and review

The replacement workspace had only work at ba24313. Recovered e25e6e7 from origin/develop. The earlier 956c34b Git bundle and 4f1dc82 local review checkpoint are absent here. Keep this continuation on task/pr9-active for integration after recovery. No change to develop, no recreation of earlier checkpoints. Independent example only. Coordinator owns active_eval.rs and its modules, tests and these logs.

Preserved review from the nine independent specialists. ACT-ARCH requires single-row callbacks with no target ID in selection. ACT-RUST requires strict tie handling, atomic marginal checks and bounded replay. ACT-MATH derives the challenge score by multiplying dissenters in one compatible set by the other set's size. ACT-LOGIC notes that a unanimous marginal vote is equivalent to unanimity of all pairs only if the other set is nonempty. ACT-NEURAL requests comparisons on common held rows and refuses a learned routing claim. ACT-SEM warns every stable ID admits a substitution even on 32 rows. ACT-SKEPTIC switches by e instead of b. ACT-PERF requests separate build, selection, context switch, storage and replay accounting. ACT-QA predicts 6384 detections by step 13, with (31,34) and (58,34) requiring the last observation.

Use the same finite fork and real Tensor8 predictions. Test Fixed (certified mask), Low (balanced joint splits then ascending), Challenge (balanced splits then most dissenting pairs), and Blocked (independent balanced splits, false then true, stop at functional unanimity, pad from unused true rows). Use ascending ties. Continue updating both marginal sets after joint rejection. Require 14 observed labels, held-only scoring, checked replay, 96 silent substitutions, a switched-role falsifier, and an independent exhaustive check. No learned selector, no persistence change or promotion.

ACT-FORK and ACT-SELECT implemented on the task branch. Fixed derives its certificate from network outputs. Challenge and Low continue marginal filtering after a rejection. Blocked splits one marginal at a time until that context's outputs are unanimous, then fills the budget using the lowest remaining true-context rows. Count padding separately. Next ACT-CENSUS, ACT-REPLAY, ACT-COST and ACT-SHIFT, same isolated scope.

ACT-CENSUS, ACT-REPLAY and ACT-SHIFT verified 7f2a8ae. Blocked covers both functions with 10–13 informative observations and one switch, within this finite model. ACT-SEM and ACT-SKEPTIC confirmed. Do not equate complete predictions with provenance. The wrong-axis control invalidates both voting assumptions. ACT-LOGIC next in formal/Active.lean only. Prove nonempty marginal voting equivalence, truth under context stability, and the requirement that answers depend on the assigned context. ACT-COST uses all 24 permutations of four policies. Keep archive regression pending until the original later history is available.

ACT-COST and ACT-LOGIC VERIFIED after dcae069 and fe059a3. All 96 timing digests independently matched. Fixed fastest. Blocked trades additional computation for complete held coverage in the assigned-context experiment. Four Lean implications audit the marginal representation. Wrong assignment still falsifies both votes. No promotion.

Task branch ready for recovery, not a substitute for the original develop history. Prior PR #1 already merged e25e6e7 into main e18b104, identical trees. Neither remote branch includes 956c34b or 4f1dc82. First run `cargo test --locked -p monade-core --example active_eval`. ACT-RECONCILE depends on the missing source bundle. Keep earlier retention, preservation and replay gates pending. No new merge or push.

## Recovery after PR9-ACTIVE, missing bundle

Owner has no copy. Remote direct SHA fetch refused 956c34b, git fsck, reflogs, other branches, workspace bundles and chat attachments yielded no source history for the missing revisions. Preserve 660b2c0. Reconstruct from the actual e25e6e7 contract and independent evidence, never present the result as the missing commits. Coordinator writes wire_eval and its private helpers, verification and evidence logs only. No change to production or architecture.

R-DJ depends on D-JOINT, DS-PROOF and D-GUARD. Nine independent read-only reviews within two minutes each. R-ARCH interface compatibility, R-RUST selection and abstention, R-NEURAL scope and bias, R-SEM alias semantics, R-MATH combinatorics, R-SKEPTIC negative cases, R-PERF work accounting, R-LOGIC bound proof and R-QA independent counts. Compare aligned pilot minority at most two with all 64 choices. Preserve non-winners, six ablations, known-bit scores and earlier modes. Require radius, empty set, shifted and off-family controls. No claims of original file recovery.

R-DJ protocol after nine independent reviews. R-ARCH and R-RUST keep --joint optima separate and guard zero votes before replay. R-SEM retains configuration IDs despite self-AND/self-OR alias. R-LOGIC checks the inclusive threshold pointwise. R-QA predicts 2240 nonwinner sets, 23671680 Exact versus 27525120 Full training episodes on seeds 32..47. R-MATH predicts 4438784 ambiguous masks across 25036032 corruptions on zero to five swaps. R-SKEPTIC expects three flips to cause either empty or wrong consensus, depending on position. Test a teacher with an extra operand. R-PERF and R-NEURAL reviews cover cost and claim boundaries. Require exact old report hashes, independent full versus screened masks, aligned samples, and no new gate in production. R-DJ-LOGIC extends formal/Shortlist.lean. Coordinator owns all edits.

R-DJ-SELECT verified. Both complete policies match the nine reviewers' predicted counts. Earlier bytes unavailable, so use the new report as a separately identified reconstruction. R-DJ-RADIUS next under the same ownership. Reuse 96-bit signatures and exhaust the 4657 patterns per clean target, 0..5 paired swaps, 16 seeds, 56 teachers. Verify every screened compatible set against Full. Keep actual network work distinct from compressed enumeration. R-DJ-REGRESS compares old CLI modes and reruns the integrated checks.

R-DJ-RADIUS verified. All 25036032 masks matched the exact threshold filter, including the AND/OR distance-four equality boundary. Next R-CTX-DESIGN in the private active_eval experiment. Restore the earlier three fixed schedules from the documented row order. Require the exact historical 19683-row SHA256 and guard against losing IDs on inconsistent joint observations. R-CTX-TRACE may extend this to the 972 changing-context episodes if the archived signatures can be reproduced. Unknown inputs must remain masked. No restoration claim for unseen archive bytes.

R-DJ-REGRESS and R-CTX-DESIGN verified. Exact historical design CSV digest obtained through active_eval. R-CTX-TRACE and R-CTX-RESUME next. Coordinator owns active_eval and its private helpers only. Use actual Tensor8 subgraphs selected by logical masks. Enforce strict known bits, prefix-only filtering and context-scoped sharing. Reproduce earlier online and cut reports against recorded hashes. Verify all 81×243 masked evaluations against a direct oracle. No dependence on externally supplied archives and no claim of archive retention.

## Recovery checkpoint after 0a295fb and 31ccc0c

R-CTX-TRACE reproduces the joint decision digest and the independently recomputed counts. The online report file differs from its historical hash. R-CTX-RESUME and R-CTX-DESIGN reproduce the historical CSVs byte for byte. `bash scripts/check-recovery.sh` passed including the five old wire modes, active controls, both original CSV anchors and all three joint decision traces. The rebuilt DJ-GUARD and online CSV hashes are new baselines. No automatic promotion.

Work continues on recovery/pr9-active. First command `cargo test --locked -p monade-core --example wire_eval --example active_eval`. The user does not have the 956c34b bundle. Do not block on it. If a copy later appears, verify its history and reconcile without replacing this branch. Next missing dependency R-P9-ARCHIVE. Reconstruct the verified subgraph lifecycle and its evidence from P9, with bounded candidate admission, strict masked behavior, metadata cost, held transfer, A→B→A retention, dormancy, fallback, rollback, corruption and replay checks. Restore additional transfer, corroboration and shadow controls incrementally. The original 65 commits, archive images, and the complete old macro_eval suite are still unavailable. No claim of full recovery, release or change to main or develop.

## R-P9-ARCHIVE from 5ce519b

Coordinator owns private examples/active_eval/archive modules, its CLI, tests, logs and optional formal checks. Nine independent read-only reviews within two minutes each. PA-ARCH contract and fallback, PA-RUST bounded parsing and transactions, PA-NEURAL admission and credit, PA-SEM transfer leakage, PA-MATH equivalence and counts, PA-SKEPTIC shift controls, PA-PERF work and storage, PA-LOGIC refinement boundary, PA-QA independent oracle. Return falsifiable predictions and objections before integration. Dependencies are the recovered wire guard, active graph audit and WP5 P9. No ABI migration.

Proposed reconstruction. Use the four-role grammar k(h(g(a,b),c),d) over AND/OR/XOR, known rows a+2b+4c+8d. Fit two distinct training truth tables per prefix by exhaustive network enumeration, never by supplied IDs. Mine a shared two-unit prefix only after both fits are unique and verified. Test all 81 ternary rows with three consumers. Compare expanded and syntax-shared references to archive-restricted and unrestricted transfer under a remapped wiring. Compare all eight-of-sixteen cuts after archive freeze, include a wrong-prefix control and account for the implicit third-wrapper cue. Two bounded entries, no pruning, one sleep change at a time including dormancy and wake, exact seeded evidence, health-checked reload and rollback, versioned private records with checksums. No production changes.

### PA independent returns and integration

Nine real read-only specialist reviews. ARCH requires distinct execution and search fallback, canonical roles and visible internal exits when d is absent. RUST proposes fixed capacity two, canonical ordering, 163 banks and 459 valid transitions for fixed evidence, staged reload and a trusted prior identity against stale files. NEURAL rejects credit for replayed traces or gains over expanded alone. SEM finds XOR of the two source columns reveals the missing third without any archive. Include repeated targets with a fixed pair. MATH identifies all 27 signatures by recursively inspecting low/high halves. SKEPTIC finds cut 0x8787 for target 0x07f8 leaves a unique foreign fit wrong on every held row. PERF predicts 81/77/73 expanded/one/two versus 39 syntax, and 5 vs 5 on equal restricted support. LOGIC requires strict lifted operations, pointwise replacement and explicit target membership for unanimity. QA independently predicts 2,287,468 full and 2,732,976 restricted correct decisions over 347,490 cuts, with 81,847 wrong for the cyclic foreign prior. Treat as predictions until Rust reproduction. The coordinator accepts the objections. Test evidence and transfer separately and keep the archive private.

### PA persistence boundary

A fresh single-writer directory, checked generation and canonical entries. Decode and replay before same-directory rename. A digest retained separately is needed to recognize stale valid images. Unkeyed hashes do not authenticate a writer. No concurrent writer, power-loss or production recovery guarantee. Failure reports the restore error after checking expanded execution. Dormant entries retain evidence and stop sharing. Rollback restores the prior bank with increasing generation. Next integrate the cut census with the validated bank and keep the target out of selection.

### PA transfer decision

Replicated the independent counts including the foreign singleton and off-family failures. Archive-selected search stays in shadow. Correctness requires a retained teacher. An exact complement scan restores the full in-family result at full candidate cost. Keep domain shift and missing-wrapper leakage as explicit blockers to an efficacy claim. No automatic activation in production. Formal results apply to the pure model only. Pin the four new recovery reports separately from earlier evidence.

### PA-SHADOW follow-up to a09108e

Coordinator scope limited to active_eval transfer controls, recovery checks and documentation. PA-SKEPTIC and PA-SEM identified silent logical rewiring. The 41,031 Full errors justify a bounded second interpretation of the same observations. Predeclare two bindings, original and b/c exchanged. Run the restricted proposal in shadow, compare full unanimity across all surviving (program, binding) pairs, and measure lost coverage on the original tasks. Keep both identities even when truth columns coincide. Test the six prior shifted tasks and all exchanged tasks. Include a held-out swap outside the two-binding assumption. No production routing. Cross-check with a separate truth-table enumeration.

### PA-SHADOW decision

Exchanging b/c within the declared alternatives is covered. The separate c/d exchange is a counterexample to extrapolation. Extra local veto discards 512,812 correct joint answers on the six shifted tasks. Do not select automatic activation. The archive is an isolated tested lifecycle. No learned relevance, reliable out-of-family routing or marginal gain over syntax is established.

## Resume at R-P9-RELEVANCE

Current executable scope through bef226a. Start with `cargo test --locked -p monade-core --example wire_eval --example active_eval`. PA-SHADOW and the private two-slot lifecycle are reproducible. Next test whether any candidate earns admission under a matched syntax baseline once discovery, lookup, metadata, recovery and abstentions are charged. Require selection from observed evidence without a supplied relevant prefix, a matched no-archive control, wrong contexts, novel wrappers without a missing-wrapper cue and an independent withheld source. Keep earlier production and WP gates. A null result is acceptable. No automatic promotion, no ABI change, no attribution of this reconstruction to the missing archive.

## R-P9-RELEVANCE at 1c2bc20

Coordinator alone edits active_eval private modules, formal and recovery checks, docs. Nine read-only specialist reviews within two minutes each before integration. REL-ARCH safety and routing, REL-RUST bounded replay, REL-MATH identities, REL-NEURAL admission utility, REL-SEM leakage, REL-SKEPTIC off-family controls, REL-PERF work, REL-LOGIC refinement boundary, REL-QA independent oracle.

Freeze 36 two-entry banks before evaluation, one per unordered pair of prefixes, each discovered from the previous complete AND and OR wrapper traces. Cross each bank with all 81 possible five-role teachers l(k(h(g(a,b),c),d),e), g,h,k,l ordered AND/OR/XOR, prefix 3g+h, row a+2b+4c+8d+16e. No target-dependent bank. Every target has a new outer wrapper. Fit all nine continuations per active prefix on eight observed rows only. Select the sole bank prefix with any exact fit or fall back to Full on zero or two. Compare unrestricted syntax, exact full-prefix identification, unchecked restricted route, matched transient syntax and full validation of excluded candidates. Score only the other 24 rows by unanimity, empty abstains. Split outer AND development from held OR/XOR, with independent cuts and teacher, plus unmodeled shifts. Charge setup, reload, metadata and fallback. Require no lost correct answers or additional errors and strict net savings for admission. No production changes.

### REL protocols before integration

Use eight smallest mix64(32*i+r) for row r. Development outer AND i=0..255, outer OR/XOR i=256..511. All tasks crossed with the same banks and split withheld from selection. Repeated intermediates invalidate independent source claims. Add nine separate majority(prefix,d,e) teachers outside the grammar, i=512..767. Fit no held labels. Freeze admission on development, no cross-teacher state. REL-MATH points out that choosing measurements can overcome ambiguity. Add a matched active control using all survivors and their most balanced row, ties lowest row, eight distinct queries with deterministic padding. A separate integer enumeration predicts 47 depth-six and 34 depth-seven leaves. This is a comparator for the archive. Keep costs and votes separate.

### REL independent findings and decision

Nine read-only reviews integrated. ARCH and RUST require exact survivor parity after remapping, four-role replay and explicit five-role masked checks. MATH counts m(9−m) sole bank routes per observation with m compatible prefixes. Only 9−m choose the true prefix. NEURAL rejects credit for mere recurrence and supplies a 24/24 wrong witness. SEM notes recurring intermediate columns and a balanced mask with 20 errors. SKEPTIC finds an unmodeled d/e shift with 20 errors even after full verification. PERF charges 117 bytes per image plus identity and 15,552 Tensor8 calls for replay. LOGIC requires an observed contradiction for every excluded candidate or exhaustive rechecking. QA independently reproduces all 746,496 in-family trials with a separate integer Python implementation. No activation on these results. Next test adaptive selection without prior bank identity and replay decisions at every cut.

### REL challenge follow-up

Majority stressors exposed false certainty after early identification. Keep the existing lowest-row padding control. Spend remaining budget on previously unseen (inferred prefix output,d,e) cells with deterministic lowest-row tie breaking, use full checks on every reply and abstain if contradicted. Freeze this rule before the next test. Evaluate all 256 Boolean continuations of three bits for all nine actual source prefixes, separate in-language functions, keep identities and count overlap. The extra source is synthetic. No external empirical corroboration claim.

### REL challenge decision

Keep both query policies in the experiment. Confirmation after a singleton matters, but a novel cell is insufficient and trades coverage for errors. Pure membership preservation and exact restriction are Lean-checked. Stable teacher membership is a hypothesis, not a result of a singleton. Follow-up should compare budgets and explicit costs of abstention against the same hidden support. Never count the larger stress census as independent external evidence.

## Resume at R-P9-CREDIT

R-P9-RELEVANCE through 86428f9 plus the paired regression is a negative admission result and a positive finite active-identification control. Start with `cargo test --locked -p monade-core --example wire_eval --example active_eval`. Next design under checkpoint D and WP5. Compare development-only utility credit for distinct verified episodes with a context-permuted control and transient syntax. Require A→B→A retention, matched budgets, paired hidden rows and independently generated held contexts. Keep the 36-bank negative control. No recurrent activation from a confidence score alone, changes to the mixer or archive promotion. The challenge threshold is experimental. Preserve the earlier WP gates.

## R-P9-CREDIT at 9bbe3de

Coordinator alone edits the private active_eval archive experiment, recovery checks, Lean and documentation. Nine independent reviews under two minutes each. PC-ARCH isolation and retention, PC-RUST replay integrity, PC-NEURAL counterfactual credit, PC-SEM leakage, PC-MATH distribution, PC-SKEPTIC negative controls, PC-PERF accounting, PC-LOGIC refinement boundary, PC-QA independent oracle. Read-only apart from QA's /tmp/pc-qa.py.

Predeclare a bounded contextual credit experiment on the existing 81 five-role programs (id=9p+3k+l). For each unordered pair a<b and 64 worlds w=0..63, context A favors a, B favors b, reversing if w odd. For each context, development has six distinct verified targets. For preferred p and rival q use IDs 9p+[0,1,3,4], 9q+6, 9z+1 where z is the smallest prefix outside the pair for A and second smallest for B. One eight-row cut per target using the relevance cut function with index 1024+12w+6c+j for context c=0,1 and episode j=0..5. Give each candidate prefix credit equal to its held correct minus four times wrong minus the Full utility on those same 24 rows. Route through a prefix by restricting exact fits to that prefix, falling back to Full if none. Empty abstains. After development choose a unique positive maximum per context, else Full. Never expose target, split, scores or seed to the fitter. Freeze before any held scoring.

Held outer XOR only, independently enumerate all 27 programs with l=2 in both contexts. Cut index 4096+2w+c shared across targets and banks. Compare learned choice, context-swapped choice, Full and matched transient syntax on the same hidden rows. Report preferred, rival, outside and uniform aggregate separately. No repetition counts as new evidence. Include an independent off-family source and A→B→A after dormancy and replay. No production activation. Require zero lost correct and extra errors plus strict savings for promotion.

### PC controls before integration

Restrict the selector to the two restored entries. Retain all 81 IDs as Full. Cross both held masks over both contexts for every uniform target, checking exact swap cancellation. Freeze the majority stressor from R-P9-RELEVANCE on the same held masks. Compare a development-frequency baseline. Prior protocol repeats bank intermediates. Add a separate stress protocol with globally withheld k=2, l=2. Development offsets for p are 0,1,3, for q 4, for z 1,3. Keep the two protocols separate since their mixtures also differ. A→B→A includes real sleep and wake cycles per physical bank shared over worlds. Canonical fixed development records, digest and independent expected schedule are checked on replay. A repeated episode has no new credit.

### PC independent reviews

Nine specialist returns integrated. ARCH requested distinct live and credit state, exact decisions across replay and explicit dormancy. RUST required a fixed validated schedule with duplicate and substitution rejection. NEURAL and MATH identified cut imbalance and the exact crossed null. SEM flagged intermediate leakage, prompting the second k=2 holdout. SKEPTIC provided a 20-error singleton in world 22 and challenged frequency confounding. PERF estimated 7,991,424 candidate comparisons before development and replay. LOGIC specified unanimous preservation and the utility threshold. QA initially tested nine possible winners, then repeated the independent Python oracle with only the two admissible entries. Rust and the restricted oracle agree on 90,923 additional primary errors. One conflicting specialist summary said 91,923. Independent enumeration, raw subgroup counts and the Rust census settle the discrepancy.

### PC verified outcome

Retain the negative admission result at e95b5c8 with additional replay and Lean tests. The 140-byte journal is a private in-memory development fixture bound to a known schedule. Loading recomputes credit from zero. It does not authenticate a third party. Lean checks the pure voting and accounting implications. The Rust experiment checks fit masks, decisions and byte replay separately. Same-cut context swapping provides no aggregate advantage in either protocol.

## Resume at R-P9-ORDER

R-P9-CREDIT through e7b4552 is verified and remains experimental. Start with `cargo test --locked -p monade-core --example wire_eval --example active_eval`. The next proposed control uses frozen context credit only to order checks. Never discard a fit on the basis of credit. Compare observed contradiction witnesses with fixed and frequency orders and require identical survivor IDs, votes and abstentions including the majority source. Charge all setup, verification and replay work. Keep the earlier negative controls, A→B→A, WP and production gates. Abstention utility remains a trial parameter.

## R-P9-ORDER at 7318aca

Coordinator alone edits the private active_eval archive experiment, recovery checks, Lean and docs. Nine independent read-only reviews within two minutes. PO-ARCH execution and retention, PO-RUST bounded masks, PO-NEURAL comparison and credit, PO-SEM leakage, PO-MATH invariants, PO-SKEPTIC falsification, PO-PERF work, PO-LOGIC refinement boundary, PO-QA independent oracle (may write /tmp/po-qa.py).

Freeze both PC-CREDIT schedules, logs and masks. Full is exact agreement on all eight observed labels over 81 logical columns. Construct an index of 32 u128 positive row masks from the actual Tensor8 table. For each policy start with all 81 IDs pending. Test lowest pending ID in the preferred prefix first if any, otherwise lowest pending ID. A complete fit is retained and removed from pending. On mismatch use its lowest numbered conflicting observed row to eliminate every pending ID disagreeing there. Iterate to exhaustion. Compare fixed ascending (no priority), frozen positive credit, swapped credit, verified frequency, and a direct row intersection comparator applying observed rows ascending until empty. No fallback shortcut, no discard from score. Require exact survivor and vote parity on every case including shifted majority, real A→B→A, crossed context null and empty sets. Count individual column checks, distinct witnesses and row intersections, charge setup and replay. No production changes.

### PO reviews and integration

Nine real independent returns. ARCH requires order-sensitive retention in addition to parity. RUST pinned ID 80, row 31 and a same-count changed trace. NEURAL showed even perfect relevance is not the witness objective. SEM matched indistinguishable observations from different sources with 18 held disagreements. MATH bounded distinct witnesses by ascending intersections and derived checks as survivors plus witnesses. SKEPTIC recommended exhaustive arbitrary replies and predicted 905,164 primary credit checks. QA independently predicted 908,687 using the canonical two-key credit rule. Rust and the separately executable QA enumeration agree across all 32 rows at 908,687. The lower prediction is unconfirmed. Both reject an order benefit. PERF requires warm measurements and separate setup charges. LOGIC proposed preservation of retained or pending fits under each move. No admission.

### PO cost boundary

The direct intersection comparator is faster in the first warm measurements. Its 512-byte row index has a setup cost. Add a paired rebuilding benchmark on identical queries using the same verified columns. Report sampled batch sizes without adopting a universal threshold. No production changes.

## Resume at R-P9-INDEX

R-P9-ORDER through 4eed915 and the paired rebuild experiment preserve every survivor and vote. Credit adds work. No admission. Start with `cargo test --locked -p monade-core --example wire_eval --example active_eval`. The next proposed control tests whether a bounded row index remains worthwhile under changing panel identity, unknown labels, sparse supports and cold replay. Invalidate or rebuild on a real binding or topology change, compare per-query IDs and votes against the original Full scan, and charge construction, storage and invalidation. Retain all earlier negative controls. Do not select a production threshold from the local medians.

## PI assignments at 28e2181 (R-P9-INDEX)

Dependency PO. Coordinator owns integration, private active_eval, scripts and docs. Nine independent reviews in waves, read-only, two minutes each. PI-ARCH identity/lifetime, PI-RUST mask safety, PI-NEURAL admission controls, PI-SEM unknowns and evidence, PI-MATH invariant, PI-LOGIC refinement boundary, PI-PERF paired costs, PI-SKEPTIC falsification, PI-QA independent oracle. Require concrete checks or counterexamples. One transient index over exact verified panels. Test genuine binding and topology changes, A→B→A, sparse IDs and observations, arbitrary unknowns, cold reconstruction. Require exact per-query Full parity and charge all index work before judging any benefit. No production changes.

### PI review and frozen protocol

Nine real independent reviews. PI-ARCH and PI-RUST require one borrowed index per visit and fixed external lanes, swapping only readers b/c. PI-MATH proposes support {27,45} at row 27 with a count-preserving ID change. PI-SEM contrasts unknown with explicit false for {0,80}. PI-LOGIC notes that ID 9 changes votes without changing the singleton ID when no labels are known. PI-SKEPTIC expects churn losses on singleton queries and reconciles the earlier PO discrepancy (no-local-fit utility handling). PI-PERF requires sparse Full and a separate cold timer. PI-NEURAL rejects any archive inference from index savings. PI-QA independently enumerated the A/B/C counts in Python before Rust measurement.

Visit A (full), B (b/c exchange), A, C (prefixes 0 and 8), A, D (no syntax sharing), A. Reject malformed observations after the raw-label boundary. Compare 128 held masks × 256 replies per visit. Also check empty, singleton, sparse and panel-wide support, 0/1/8/32 observed rows, paired switch costs at 1/8/32/256 uses and cold graph reconstruction. One index per visit even on return. No adaptive threshold.

### PI exact controls

Passed scalar census and row-filter proof. The external writer is held fixed during b/c exchange. Swapping the reader changes survivor 45 to 27 on row 27. Unsharing changes 120 units to 126 without changing any column. Each visit constructs a fresh index, including repeated A at a replay boundary. Private experiment only. Cost and recovery gates pending.

### PI marginal control after 424d391

Coordinator only, private switching module. Follow PI-NEURAL's proposed 2×2 comparison. Freeze all 36 evidence pairs and A→B→A with real Trial cycles. Compare archive and transient syntax at the same two-prefix support with and without a row index. Rebuild every visit. Validate every selected column against the current Full panel and check the excluded IDs under all four arms. The b/c remap is an intervention, not new evidence. Report how many original prefix tables survive. Freeze the cost veto before looking at outcomes. If even the archive graph alone costs as many Tensor8 calls as syntax and needs extra image bytes, reject regardless of timing. Include discovery and lifecycle in the cost account, no admission claim for cases outside this grammar.

### PI marginal verdict

Only three of 36 pairs preserve both original prefix tables through b/c exchange. All A returns match. On all 108 visits archive graph work ties or exceeds syntax and carries extra image bytes. Indexing provides no separate evidence of archive utility. Keep the 63-ID complement. Next timing command is target/release/examples/active_eval --index-cost.

## Resume at R-P9-REUSE

R-P9-INDEX verified in 424d391 and the marginal veto in 0c6704a. See
[P9_INDEX.md](P9_INDEX.md) for the controls and measurements. Three release
runs favor a transpose only in some conditions. Do not select a threshold
from these fixtures. No archive admission and no change to the protected core.

Start with `cargo test --locked -p monade-core --example wire_eval --example active_eval`.
Next proposed P9 question is whether any repeated verified computation
can pay for itself across episodes under a matched cache budget. Use a
syntax cache with the same capacity and eviction/rebuild schedule. Include
a no-cache control, binding changes and cold A→B→A, and count actual reuse
before any new search. Keep the candidate and fallback sets identical.
Precompute the best possible saving after evidence, image, digest, replay
and verification costs. Reject structurally dominated proposals before
training. Require independent transfer and retention before any promotion.

## RU assignments after d49dfb9

WP5 D. Coordinator owns active_eval, scripts, records and documentation. Nine independent read-only reviews in waves, two minutes each. RU-ARCH scope and docs, RU-RUST restart safety, RU-MATH cost bound, RU-LOGIC refinement, RU-PERF accounting, RU-SEM meaning, RU-NEURAL learning, RU-QA independent counts, RU-SKEPTIC negative controls. Report concrete counterexamples or checks.

Freeze two separate controls. Reuse all 36 two-prefix banks over A→B→A, 32 requests per visit. A known two-prefix workload, syntax rebuilding every time, one matched syntax cache and one archive cache of identical logical capacity. Cold flush at every visit. Validate local and complement against Full. Reject dominated candidates before training. Separately test a cumulative context predictor in shadow only, at 0/100/1k/10k/100k/1M verified synthetic episodes. Teach two four-role wrappers, test five-role outer XOR, include global and wrong-context controls, ties abstain, no candidate exclusion. Require deterministic restart and unchanged held evaluation.

### RU independent reviews and frozen fixtures

Nine real reviews. ARCH found stale README version and cold baseline descriptions. RUST requires trusted restart digests, exact cursor/cell checks and continuation parity. MATH and PERF predict 108 misses, 3,348 hits and 5,471,874 extra archive calls vs cached syntax. PERF includes Full-only. LOGIC proposes an axiom-free matched-miss bound. SEM notes XOR is derivable from AND and OR. Score the context guess before any observation and add a balanced null. NEURAL and SKEPTIC expect stationary saturation and loss on shifted labels. QA independently enumerated the counters in Python before the Rust run.

Freeze h=mix64(i), c=h&255, preferred=mix64(0x10000000+c)%9. If bits 8 and 9 of h are zero offset by 1+((h>>10)%8) modulo 9. Two training wrappers selected by bit 13. Held uses 1,024 i, c=i%256 and h=mix64(0x30000000+i). Add c XOR 128, global, rotated-label and balanced controls. Count episodes rather than independent tasks. No held targets enter updates.

### RU matched cost verdict

The measured build schedule and graph counts match the independent bound. No archive admission. Full-only remains a cheaper control in this finite workload. The curve tests a separate statistical prediction of prefix preference. It cannot change the active candidates or grant admission.

### RU longitudinal evidence

All six 9,228-byte stages and all 30 score rows agree with a separate
Python enumeration. At 10k episodes the learner has recovered all 256
context modes. At 1M its decisions have not improved. Under a one-prefix
target rotation only 32/1,024 are correct. Keep this table as a negative
control for future claims of transfer. No evidence of neural growth.

### RU integration

Verified a71b279 and 92364c0. Rust checks passed in both profiles. Lean,
independent image checks and all six new-process restarts passed. The
archive remains experimental. Checkpoint D stays open.

## Resume at R-P9-TRANSFER

Start with `cargo test --locked -p monade-core --example wire_eval --example active_eval`.
Proposed next experiment for WP5/D is transfer to unseen contexts. Freeze
independent teacher seeds, context splits and label budgets before fitting.
Use observable shared structure and a matched shuffled-feature control.
A context-ID table should abstain on keys never trained. Compare fresh,
frequency-only and experience-based candidates on the number of examples
needed for a new task. Check retained A performance after learning B.
Charge verification, replay and memory, preserve Full fallback and do not
promote a learned route on the basis of the synthetic curve. See
[P9_REUSE.md](P9_REUSE.md) and [the documentation map](README.md).

## PA assignments at bd9ca14, WP5/D

Integrated private active_eval Academia pilot. Coordinator owns driver, controls, persistence, docs and scripts. Nine independent roles in waves. Exclusive new paths under crates/monade-core/examples/active_eval/academia. PA-ARCH owns stimuli.rs for deterministic world, raster, sequence, intervention and relation observations. PA-RUST owns programs.rs for Tensor8 composition table. PA-NEURAL owns adaptive.rs for the cumulative and recent evidence models. PA-LOGIC owns formal/Academia.lean only. PA-MATH, PA-QA, PA-PERF, PA-SEM and PA-SKEPTIC independent read-only checks. Eight minutes per implementation, three per review. No commits by specialists. Require bounded integer code, independent evidence and explicit negative controls. Follow the previous handoff and preserve the codec.

Freeze before measurement. Four teacher seeds, each with a million single-label episodes. A 100, then B 900, C 9,000, then mixed up to 100k, change A through 550k, restore A to 1M. Train on rows 1/3/5/7, hold 0/2/4/6, separate context IDs. No held update. Compare fresh, identity, global frequency, shuffled features, cumulative and recent evidence. Mark supplies and cue extraction as designed. Compose learned primitives on six bits across AB/AC/BC with train and unseen rows, compare to cold search including all 243 programs. Keep Full fallback, no answer from unsupported guesses. Require parity against a scalar judge. Mine repeated verified subgraphs with a matched syntax cost veto. No release or production change.

### PA integration protocol after workspace restart

All three Rust modules and Academia.lean survived locally. PA-ARCH supplied fixed cue extractions, PA-RUST split the 267-unit graph into three legal shards, PA-NEURAL supplied evidence counters. PA-SEM and PA-SKEPTIC independently found 210 odd×odd classes, 193 singleton, and a decisive 13/40 ambiguity. PA-LOGIC supplied the complement veto. After quota interruptions PA-MATH confirmed distance one and indistinguishable held outputs, PA-PERF requires a 12-label syntax comparator, PA-QA independently enumerated the following query policy. No promotion by consensus.

Seeds 11, 29, 47, 83. Sort 0..8 by mix64(16*seed+id) for A B C and replacement A. For each of AB, AC, BC and three outer operators, query unseen odd×odd rows maximizing (y*N+n*Y,Y*N,-row) for y,n preferred and Y,N all survivor counts. Without priority maximize (Y*N,-row). Stop only when no split remains. Never discard an ID on preference. Evaluate all other rows and report ambiguity separately. Compare reversed roles and a four-label per skill syntax control. Use distinct verified singleton tasks only to mine shared subgraphs. Compare against identical ordered computation with syntax sharing before admission.

### PA stage 1 verification

All nine roles supplied concrete work or review. Some original sessions were interrupted by quota. The coordinator tested the recovered architecture and Rust modules and resumed QA, mathematics and performance independently. The independent Python census predicts 279 cold, 212 correct-prior and 277 reversed-role queries for the 36 seeded tasks. Only 31 have unique IDs. Full must abstain on 98 of 1,728 held bits.

### PA composition and growth verification after b8d404a

Rust reproduced PA-QA's scalar census on all 243 targets and the seeded
36 tasks. The 13 release cases include the dissent witness and duplicate,
ambiguous and out-of-split growth evidence. PA-PERF's calibration matched
the long run. At 100,030 episodes two worlds with perfect held outputs
had the wrong singleton A. Keep PA-MATH's separate identity score.
The graph cost veto applies before any discovery or persistence costs.
No mutation of the production mind. Next compare saved and uninterrupted
reports for every stage and check all existing experiment hashes.

### PA integration decision after 7e41bfc

Coordinator verified all six linked pilot steps. Full debug and release
checks passed with 632 tests each. The 12 Academia replay suffixes match
and a substituted file fails. A separate reconstruction matched 864 skill
rows. See [the report](P9_ACADEMIA.md) for evidence and control costs.
Preserve the disagreement veto. Keep the 12-label comparator and separate
source labels, queries and actual verification work. No route or graph
enters the mind. No change to WP0–2, Tensor8, the codec or shared storage.

Next proposed assignment R-P9-ROBUST depends on the frozen PA report.
Start with `cargo test --locked -p monade-core --example wire_eval --example active_eval`.
Before any measurement assign independent design, oracle and cost
reviews. Hide the supplied slot pairing, hold out new structures, vary
source noise and missing rows, and keep clean query labels for Full
parity. Separate transient errors from abstentions and latent identity.
Checkpoint D remains open. E through H still require their own gates.

## RB assignments at db5c202, R-P9-ROBUST in WP5/D

Nine independent reviews in waves before measurements. Each gets three
minutes. Coordinator alone edits the repository and integrates. RB-ARCH
reviews isolation, RB-RUST reviews integer search changes, RB-NEURAL
reviews corruption and missing rows, RB-SEM reviews leakage, RB-MATH
checks the topology split, RB-SKEPTIC reviews claims, RB-PERF specifies
cost accounting, RB-LOGIC reviews exactness, RB-QA writes an independent
Python oracle only in ../scratch/rob-oracle.py. Others read only.

Freeze before testing. Seeds 101,127,149,173,197,223,251,277. Same source
assignment as Academia. For each of clean, missing, noisy, both, repeat
the odd rows in order for seven rounds per slot. Missing drops row
1+2*((seed+slot)%4). Noise flips when mix64((seed<<16)+(round<<8)
+(slot<<4)+row)%8 == 0, zero based. Assess first round, seven cumulative,
seven recent and cumulative shuffled (training cue XOR 6). Include fresh
cold and the 12 clean label calibration. Each preference is a union of
all six ordered pairs of distinct slot masks. No pairing or routing bit
reaches search. Same score as PA. Search 486 IDs, ordinary and crossed
(swap input bits 1 and 4). Targets BA, CA, CB with all three outer gates
in both layouts. Clean target answers only on the same 16 odd by odd rows.
Use the complete survivor set and verify held votes. Require zero false
assertions, exact Full parity, unchanged PA hashes. Report identities,
abstentions, source and target labels, scans and probes. Compare query
counts by layout and seed and charge acquisition before any efficiency
claim. No production change. Next run the selected Rust examples.

### RB reviews before the Rust run

All nine reviews returned. RB-ARCH and RB-RUST require layout-independent
preference lookup and preservation of old reports. RB-MATH predicts 483
full tables, 382 eligible signatures and 336 singletons. RB-LOGIC supplied
the no-split argument with explicit teacher membership. RB-SEM found
overlap with earlier ordinary tasks. RB-NEURAL identified a slot imbalance
in omitted rows. Keep the frozen schedule and disclose it. RB-QA produced
independent scalar counts including 608 and 603 cold queries. RB-PERF and
RB-SKEPTIC require charging sources once across both panels and also
reporting the cost of the crossed panel alone. Only the crossed panel
tests functions absent from the previous grammar. Both layouts are known
to the new search. No new learned architecture is implied.

### RB implementation after a09fa47

Checked the program table against a scalar wire permutation. The first
clean pass saves 31 labels across both layouts after charging the source
once. The crossed layout by itself costs 636 versus 603 cold. Every
seven-round arm loses on total labels in each seed. Exact search returns
90 singleton IDs across 144 tasks. It abstains on 1,176 of 6,912 held
bits and gives no incorrect composed answer. Preserve Full. The proposed
next question is whether bounded evidence acquisition can earn its cost.

### RB handoff after 6b633e0

R-P9-ROBUST passed the frozen exactness checks. All 637 tests in each
profile, the recovery script, Lean and Python checks passed. The gain
depends on reuse and clean evidence. No automatic route, graph admission,
persistent state change or checkpoint D completion.

Next proposal R-P9-BUDGET. First run
`cargo test --locked -p monade-core --example wire_eval --example active_eval`.
Read [the robustness study](P9_ROBUST.md). Assign the nine roles before
measurement. Reserve independent structures and seeds, balance missing
rows, freeze costs, compare bounded requests for evidence with fixed
and random acquisition and the zero-source baseline. Report both single
use and repeated use, retain the exact search fallback and veto, and keep
judging separate from search. Cost, calibration and shared-state retention
remain decision gates.
