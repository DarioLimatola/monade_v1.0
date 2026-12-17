# Monade 1.0 implementation plan

For current execution evidence see the [checkpoint map](README.md) and
[progress log](PROGRESS.md). WP5/D includes a [matched reuse study and a
longitudinal context pilot](P9_REUSE.md). The archive remains ineligible
for automatic routing. The learner is isolated from prediction and coding.
The [Academia pilot](P9_ACADEMIA.md) connects transfer, retention,
adaptation, composition, graph trials and replay inside the example.
The [robustness trial](P9_ROBUST.md) hides pairings and compares
unreliable source observations. Next measure selective evidence
acquisition with matched total budgets under WP5/D.
The remaining work packages and release gates still apply.

Single integrated release, incremental development. All experiments inside Monade. Six logical layers: kernel, geometry, memory, Logos, controller, interface. Five logical memories: working, statistical, semantic, episodic, epistemic. Keep current mixer separate from cognitive controller and function discovery. 32-bit logical address: 3 recursion bits, 5 function-family bits, eight independent 3-bit axes; distinguish physical Morton tree and 512-bit associative signatures. Function family allocation is provisional, not a fixed opcode ABI.
## WP0 correctness
Inspect recent fixes first. Propagate worker panics and candidate IDs; reject failed PPM measurements; validate table allocations against file size and budget; audit checkpoint atomicity, concurrency, provenance and semantic consistency. Unify prediction state across coding, measurement and generation while preserving causal decoder equivalence. Tests: fault injection, malformed files, roundtrip, deterministic prediction, checkpoint recovery.
## WP1 scientific harness
Separate cold-pure, cold-structural, frozen and prequential. Record corpus hashes, near duplicates, split, checkpoint provenance, seed, config, timings, peak memory and commit. Independent holdout; multiple blocks/seeds; report uncertainty and multiple comparisons. Ablate mixer, concepts, Logos, Exchange, controller and random controls. Establish baseline before optimization.
## WP2 performance
Parallelize independent frozen works only, deterministic reduction; optimize PPM exclusion with generation marks and wrap tests; reusable scratch and adaptive buffers; global memory governor; scalar oracle and portable SIMD dispatch; benchmark associative index against exact scan; incremental checkpoint experiment. Require output equivalence where applicable and measured improvement, not assumed speedup.
## WP3 geometry
Separate physical, logical and associative types; axis-wise metrics, projection, transformations, role binding and recursive cleanup. Test 3–8 dimensions, permutation, independent axes, noise and exact recall. Compare prefix similarity with actual axis metrics.
## WP4 Logos
Typed inputs/outputs, persistent FunctionId, verified bounded program, preconditions, provenance, cost and stats; composition and bounded calls; deterministic interpreter; search/mutation with marginal gain conditional on accepted functions; independent validation using real engine. Retain legacy prediction programs. Test unseen truth tables and composed transformations.
## WP5 controller
Compare deterministic selector, integer local-learning network, binary recurrent network and plastic growth/pruning variant. State includes goal, context, uncertainty, budget and memory; action mask, bounded operations; log episodes and delayed outcomes. Selective learning versus random and replay controls; dynamic planes must be decoder-reproducible when used for coding. Reward correctness, information and cost; generalization measured on independent holdout, never used as leaked training signal. No fixed neuron count without evidence.
## WP6 memory
Exact epistemic identity, evidence source, observation/inference/hypothesis status, confidence and contradiction handling; transactional semantic updates; contextual senses, typed relations, role binding, negation, time; episodic action/outcome records; working state. Preserve approximate statistical memory separately. Cross-lingual alignment with held-out and shuffled controls.
## WP7 cognition
Bounded goal-driven loop: interpret, retrieve, select, execute, verify, retry or stop, output, record experience. Explicit termination, unknown/partial result, cycle detection, resource limits. Compare learned selection with deterministic search. Do not equate programmed inference with learned inference.
## WP8 output
Structured answer with evidence IDs, confidence/status and trace before text rendering; synthetic query grammar first, then natural language. Preserve talk command. Proposed ask/reason/neural inspect/logos discover CLI; avoid breaking existing flags. Test correct answers, abstention and unsupported claims.
## WP9 integration
Genesis: discover, generalize, persist, select, compose, transfer functions; separate train/test generators and seeds. Cognitive benchmark groups: relational recall, transitivity, function learning, 3–8D geometry, composition, categories, polysemy, negation, time, causality, planning, analogy, plasticity, forgetting, uncertainty, provenance, continuity, autonomous learning, transfer, QA. Report levels 0 implemented, 1 learned, 2 generalized, 3 composed, 4 transferred. Release only after regression tests and owner review; failed research hypotheses remain labeled experimental.

## December 10 cognitive extensions and reconciliation
Read COGNITIVE_ARCHITECTURE_ADDENDUM.md for WP mapping, required direction, proposed dependencies and open design decisions. Restore Ludus/Studium/Somnium/Reflectio in WP5/7 design; WP3/6 include world contexts, events and time; WP3/7 include sparse internal 3D and procedural worlds; WP8 includes bidirectional grounding and visual-language integration; WP1/9 include structured experience generator with hidden oracle, Scaling, Perception and Logos Dialogue; WP4/7/9 include optional independent Lean verification. These mappings are not permission to silently enlarge release scope or change ABI. Resolve open architecture questions with owner; retain current WP0–WP2 gates and experimental controls. Audio later. No Tesseract dependency. Historical original is LUDUS_SPEC_V2_ORIGINAL.txt.

## Approved council direction
COUNCIL_RESOLUTIONS.md records O1–O10 approval, including communication and information exchange as cognitive instinct in WP5/7/8. Integrate Academia, four cognitive modes, hybrid 3D/time, grounded language and optional Lean via WP dependencies and checkpoints A–H. Preserve experimental gates; neural algorithm remains to be selected. No automatic ABI migration.

## Approved neural experimental work
N1–N8 in NEURAL_LEARNING_COUNCIL.md are approved for incremental experimental implementation. WP5 implements matched-budget baselines and RRL candidates; WP4/6 support typed Logos and relational features; WP7 implements bounded Studium/Ludus/Somnium/Reflectio and communication; WP8 handles grounded bidirectional language; WP9 validates generalization, temporal credit, perception and transfer. Keep WP0–2 regression gates. Reconcile current work before assignment; do not restart completed tasks or declare a candidate successful without evidence.

## Approved ADG research work
See XOR_DIFFERENTIAL_GEOMETRY.md, owner-approved X1–X8. Begin ADG-0 measurement on real distributions (WP1/2), then bounded adaptive delta storage (WP2/6), exact 24-bit coordinate search and derived Gray/octal indices (WP3), learned contextual metrics/layout (WP5/6), immutable world forks (WP7), typed transformations (WP4), comparative tests and optional Lean (WP9). Preserve current codec/ABI, require full cost measurement and exact reconstruction; experimental gates until validated.

## Critica approved cross-cutting work
See CRITICA.md B1–B9. Add confounding and calibration controls WP1/9, diverse ADG retrieval WP3/6, adaptive neural bias and monitoring WP5, competing evidence and falsification WP6/7, truth-oriented communication WP8. No new mandatory cognitive mode; preserve independent judge and resource gates.

## Approved recursive neural contracts
P1–P12 in RECURSIVE_NEURAL_CONTRACTS.md refine WP5 and interfaces WP3/4/6/7/9. After baseline reconciliation, audit existing Atom/Tensor8 and Score, add exhaustive oracle and versioned sidecar, compare logic/threshold/hybrid single-unit learners, then typed composition, recurrence, credit assignment, operator/edge proposals and functional abstraction. Integrate ADG and Critica without ABI changes. Gate each step by actual tests, matched budgets, deterministic resume and independent validation. No need to wait for all neural research before shipping independent verified internal checkpoints.
