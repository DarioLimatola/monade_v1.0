# Resume handoff — Monade 1.0

## Entry point

`main` holds everything: the development baseline, the recovery work after
`e25e6e7` (formerly `recovery/pr9-active`) and the mixer training (all
merged 2026-12-17; the old branches no longer exist). A later historical
sequence was unavailable and the recovery work is documented separately.
Work on task branches from `main`.

Start with [the guide](README.md), then follow the protocol below and the
latest [progress](PROGRESS.md) and [board](BLACKBOARD.md) entries.
Current scope is WP5/D. Read [P9 reuse](P9_REUSE.md) and the
[Academia pilot](P9_ACADEMIA.md). The six linked experiments retain
Full search and reject graph promotion on cost. The subsequent
[R-P9-ROBUST report](P9_ROBUST.md) covers hidden pairings and two
layouts with incomplete or noisy source observations. The clean saving
depends on reuse across layouts. Leave Full in place.

Next proposed study **R-P9-BUDGET**. Freeze independent structures,
balanced omissions, label budgets and separate per-layout comparisons
before measuring selective source acquisition. Keep the target judge
independent. WP5/D and subsequent checkpoints remain open.

```sh
cargo test --locked -p monade-core --example wire_eval --example active_eval
```

Use `bash scripts/check-recovery.sh` for the deterministic Linux audit.
Continue from `main`. Do not replay old handoff instructions
over later commits.

## Original protocol

Updated 2026-12-10 after owner-approved O1–O10, N1–N8, X1–X8 (ADG), B1–B9 (Critica), P1–P12 (recursive neural contracts). This is an execution handoff, not evidence that any Rust work is complete. Monade only. One integrated release, incremental verified checkpoints. No main merge or release without owner approval.
## Recover before modifying
Inspect git status, current branch, local commits, prior task/PR patches, remote develop and worktree changes. Fetch if available, reconcile latest docs safely, preserve all previous work, avoid destructive reset/force-push/duplicate changes. If remote access or prior session data is unavailable, state the precise blocker, preserve accessible work, and proceed on independent tasks using available specifications; do not pretend synchronization happened. Do not assume PROGRESS historical entries reflect actual current status. Use actual commit and test evidence. Run missing cargo test --workspace --locked and cargo check --workspace --locked; record environment, command, status and any blocker. Inspect recent fixes before implementing old review recommendations.
## Reading order and authority
AGENTS.md, docs/design/constitution.md, docs/spec/bits-v1.md, historical structure-v8.md/grammar.md, docs/v1/DECISIONS.md, COUNCIL_RESOLUTIONS.md, PLAN.md, RECURSIVE_NEURAL_CONTRACTS.md, NEURAL_LEARNING_COUNCIL.md, NEURAL_ENGINE.md, XOR_DIFFERENTIAL_GEOMETRY.md, CRITICA.md, COGNITIVE_ARCHITECTURE_ADDENDUM.md, LUDUS_SPEC_V2_ORIGINAL.txt, ARCHITECTURE.md, LOGOS_V2.md, COGNITIVE_MEMORY.md, RELATIONAL_MEMORY.md, PERCEPTION.md, FORMAL_VERIFICATION.md, SCALING_EXPERIMENT.md, RESEARCH_FRONTIERS.md, REVIEW.md, CODE_REVIEW_FULL.md, TEST_SUITE.md, BLACKBOARD.md, PROGRESS.md. Read relevant historical design sources too. Reconcile by content: historical D namespace differs from review D; O/N/X/B/P directions approved but exact numerical rules/ABI parameters remain experimental. D34 F polymorphic, Logos 3+2 opcode/mode; no new global family ABI. Author-only constitution unchanged; no Tesseract prerequisite.
## Execution order (not a replacement for PLAN)
A: recover and verify baseline; WP0 correctness and persistence/codec, WP1 independent harness, WP2 measured optimizations. ADG-0 measure actual delta distributions before selecting adaptive encoding. Independent algebra/oracle work may proceed when dependencies satisfied.
B: distinct physical/logical/associative/world geometry, exact identity and typed relational/event/context memory; exact search oracle, adaptive delta experiments.
C: typed bounded Logos composition and optional independent Lean verification, preservation of legacy predictive Logos.
D: preserve Atom/Tensor8/Score and mixer; exhaustive gate oracle, optional versioned adaptive sidecar, discrete logic/threshold/hybrid readout, supervised integer baseline, bounded operator search, small typed compositions and synchronous recurrence, temporal credit, matched counterfactual and surrogate-gradient controls, connectivity then abstraction. RRL integrates validated mechanisms only. Do not hardwire a winner.
E: shared cognitive modes Studium/Ludus/Somnium/Reflectio, seven instincts including communication; Critica cross-cutting, hidden judge and rollback, typed events, bounded exploration, independent evidence.
F: spacetime, hybrid procedural 3D worlds, immutable shared snapshots, isolation and temporal events.
G: vision and bidirectional grounded language, structured answers, abstention, evidence; no external LLM engine. Audio after vision.
H: Academia procedural curriculum with hidden independent oracle; Genesis, Logos Dialogue, Perception, Scaling and integration. Build generator/harness incrementally earlier when needed. No claim of ability from supplied primitives, templates or oracle leakage.
## Scientific and engineering gates
Preserve compression/decompression, CLI/GUI, old readers or explicitly approved tested migration, causal deterministic codec, exact identities, protected evidence, bounded allocations and versioned persistence. Signed weights distinct from lifecycle scores; unknown distinct from false. Avoid zero-delay cycles, preserve reproducible RNG and latent/optimizer state. Full storage/RSS and decode/update costs for ADG; exact reconstruction and recall controls. Critica includes calibration, source independence, counterevidence, confounding and communication utility not agreement. Lean proves formal statements under assumptions; separate Rust refinement and empirical evidence. Report actual tests, null results and failures, matched budgets, held-out structural generalization and retention.
## Parliament and session budget
Nine specialist roles in AGENTS.md. Actual subagents where supported, otherwise label simulated. Coordinator owns BLACKBOARD, assigns unique scoped tasks, records dissent, integrates sequentially and independently tests. Avoid dispatching all WPs simultaneously. Prioritize a small executable vertical slice over a large untested scaffolding. At each accepted task, commit on working branch and update PROGRESS/BLACKBOARD with commit, actual command/result, incomplete work, blockers, next exact command. Do not wait until limits to checkpoint. Escalate only constitutional/ABI/destructive ambiguity; continue independent work. No routine confirmations. Never claim finished because documentation exists.
## Research comparators (not adopted dependencies)
Petersen et al. Deep Differentiable Logic Gate Networks (NeurIPS 2022), https://arxiv.org/abs/2210.08277 ; Convolutional Differentiable Logic Gate Networks (NeurIPS 2024), https://arxiv.org/abs/2411.04732 ; their continuous relaxation is a comparator, not evidence that Monade's integer counterfactual training works. DreamCoder https://arxiv.org/abs/2006.08381 and e-prop https://doi.org/10.1038/s41467-020-17236-y support research directions, not integrated architecture validation.
## Remaining engineering specifications
Not frozen: exact sidecar/record schemas, scales/rounding and thresholds, learning signals/credit horizons, optimizer and scheduler, typed event wire format, dataset schema, formal refinement and CI, resource budget and quantitative acceptance thresholds. Resolve with scoped experiments and documented contracts; constitutional changes require owner. Architectural direction is sufficiently specified to resume incremental implementation, not a fully determined learning algorithm or release-ready system.
