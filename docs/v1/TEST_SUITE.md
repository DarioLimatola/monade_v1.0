# Scientific validation and acceptance

## P9 regression checks

The [R-P9-ROBUST report](P9_ROBUST.md) is pinned by the recovery script.
The five targeted tests (`cargo test --locked -p monade-core --example active_eval robust`)
check slot permutations, layout novelty and symmetry, exhaustive adverse
preference parity, corrupted observations and paired acquisition costs.
A hidden layout must remain ambiguous when clean eligible rows cannot
distinguish it.

Run `cargo test --locked -p monade-core --example wire_eval --example active_eval`
and `bash scripts/check-recovery.sh`. The latter pins deterministic reports
and restarts six curve and twelve [Academia](P9_ACADEMIA.md) stages in
fresh processes. Each resumed report must match the uninterrupted suffix.
The wrong image for a trusted terminal digest must fail. Academia checks
all 243 targets, an explicit dissent witness, rejected growth evidence,
shift and return, and a 12-label source control. See
[P9_REUSE.md](P9_REUSE.md) for the controls on exact lookup, balanced
labels, distribution shift and unchanged frozen state. Passing these
checks does not close the generalization or independent transfer gates.

## Acceptance protocol

Run cargo check/test --workspace --locked, formatting and clippy; record pre-existing failures. Record commit, toolchain, hardware, OS, seeds, configs, corpus hashes, train/validation/test splits and checkpoint provenance. Near-duplicate detection across splits. No final-test tuning. Multiple seeds and independent blocks, confidence intervals, primary metrics declared before evaluation. Distinguish cold-pure (no learned state), cold-structural (explicit transferred structures), frozen (same state per work), prequential (causal updates). No zero-bit fallback on errors. Measure setup/training/evaluation/save separately and end-to-end. Report bpc, accuracy, CPU/wall time, peak RSS, allocations, operation count and calibration. Compare matched budgets.
## MCB: synthetic randomized symbols first, natural language later
| ID | Task | Acceptance evidence |
|---|---|---|
|01|Relational recall|Role reversal negatives and held-out queries|
|02|Transitive inference|Unseen chains and counterexamples|
|03|Function learning|Held-out truth tables, no target-specific solution|
|04|Geometry 3–8D|Axis permutation, independence, boundary cases|
|05|Compositional generalization|Unseen combinations of known primitives|
|06|Categories/synonyms|Held-out members and antonym negatives|
|07|Polysemy|Contextual disambiguation|
|08|Negation|Minimal pairs and unknown vs false|
|09|Time|Ordering and changed facts|
|10|Causality|Interventions vs correlation|
|11|Planning|Unseen bounded worlds, valid plan oracle|
|12|Analogy|Novel relational mappings|
|13|Plasticity|Adaptation curves vs fixed topology|
|14|Forgetting|Old-task retention after new learning|
|15|Uncertainty|Calibration, abstention and coverage|
|16|Epistemic provenance|Conflicting evidence and traceability|
|17|Continuity|Checkpoint/resume equivalence|
|18|Autonomous learning|No target-specific guidance|
|19|Transfer|Different task distribution, matched budget|
|20|QA|Structured answer and evidence oracle|
For every group: generator, independent seed sets, oracle, random/deterministic baseline, learned variant, ablations, sample count, metric and budget. Accuracy/exact match, evidence precision/recall, Brier/calibration, success rate, steps and memory as appropriate. Thresholds set before final test, not invented here. Distinguish mathematical correctness, programmed symbolic behavior, learned behavior, generalization, composition and transfer.
## Genesis
A discover unknown transformation; B generalize unseen vectors; C persist/recover; D select when useful; E compose learned functions; F transfer to different problem. Report each stage separately. Maturity 0 implemented, 1 learned, 2 generalized, 3 composed, 4 transferred.
## Regression gates
Codec roundtrip and deterministic probability parity; scalar/SIMD equivalence; serial/parallel frozen parity; malformed input; allocation bounds; worker failure propagation; checkpoint crash/recovery; legacy CLI/GUI and migration. Existing check.rs/oracle.rs golden tests retained. Performance changes require measured comparison; report negative results. Ablate mixer, concepts, Logos, Exchange, controller, replay, plasticity and dynamic planes individually and selected interactions. Compare random/frozen/manual controls and equal budgets. No intelligence claim from compression alone.
## Reporting
Per WP: actual commands, exit codes, test counts, failures, seeds, baseline vs candidate, resource costs, known limitations, commit and reproducibility instructions. Unrun tests explicitly marked NOT RUN. Coordinator records acceptance evidence in BLACKBOARD and PROGRESS. No merge to main before owner review.
