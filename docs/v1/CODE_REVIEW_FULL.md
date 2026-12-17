# Extended static review — 67 findings
Baseline review predates latest fixes; revalidate against current HEAD. Not compiled or benchmarked by reviewer. P0 correctness/scientific validity, P1 important, P2 optimization. Anchors are functions/files rather than stale line numbers.
## Rust
- R01 P0 learnable.rs join unwrap_or_default can shift candidate/gain zip after panic. Propagate error and preserve IDs; inject worker failure.
- R02 P1 learnable gains O(KN) i64 memory before shortlist 16; stream statistics or two-pass; measure RSS.
- R03 P1 ppm exclusions binary_search while unsorted; final sort may restore correctness; use marks and parity tests.
- R04 P0 mind predict/candidates/continue_with_orders use chain not mixed; common causal PredictionState for training, evaluation, codec and generation.
- R05 P1 candidates truncates links to 4*SLOTS and dictionary to 8; not exact argmax; exact oracle and best-first search.
- R06 P2 per-step allocation/sort/linear dedup; reuse scratch.
- R07 P1 address::Address physical vs vector::Address logical; distinct types.
- R08 P1 table packed singles use approximate fingerprints; false matches possible; exact epistemic identity, collision tests.
- R09 P1 table cap not total memory; governor.
- R10 P0 Table::read permits huge partition sizes before file validation; checked sizes and fallible allocations.
- R11 P2 signature::nearest linear Hamming scan; exact oracle vs approximate index.
- R12 P1 mindstore save_with file sync but directory durability platform-dependent; crash tests.
- R13 P1 no lock visible in save_with; verify caller locking and concurrent writes.
- R14 P2 full checkpoint cost; evaluate incremental pages.
- R15 P0 bench cold inherits Logos/lexicon after prequential; separate pure/structural; propagate set_logos errors.
- R16 P0 PPM join unwrap_or(0) reports false zero bits; propagate error.
- R17 P1 limit checked before whole work; overshoot and separate concept corpus; report actual bytes.
- R18 P1 timing excludes concept prep/save; phase and end-to-end times.
- R19 P1 PPM unbounded contexts/links; explicit resource limits/failure.
- R20 P2 sorted vector insertion/scanning O(n); profile alternatives.
- R21 P2 generation marks for exclusions with wrap handling and exact probability parity.
- R22 P2 learn_bulk buffer 1<<22 observations; measure size_of, adapt to budget.
- R23 P1 frozen independent works parallelizable subject to state audit; deterministic reduction; prequential sequential.
- R24 P2 chain_mixed/logos_keys reusable thread-local scratch.
- R25 P2 portable SIMD dispatch, scalar oracle and measured benefit.
## Neural
- N01 P1 independent candidate gains overlap; conditional marginal validation.
- N02 P1 distinguish statistical, associative, functional, metacognitive learning; MDL not neural proof.
- N03 P1 mixer Q16/Q8 local weights, no global credit assignment; separate controller.
- N04 P1 mixer planes hook empty in reviewed range; audit other plane paths.
- N05 P1 topology mostly fixed; compare plastic variants.
- N06 P1 Logos context-key output not typed composable cognitive function.
- N07 P1 evolutionary MDL search not reasoning evidence.
- N08 P1 Programs::apply gain/position dedup not marginal; re-score after acceptance: G(f|S)=L(S)-L(S union {f})-C(f).
- N09 P1 Exchange structural plasticity class bigram objective; test stability and utility.
- N10 P1 recursive VSA majority noise; cleanup each level, exact references.
- N11 P1 vector::Address::common prefix not independent-axis metric; Hamming/Manhattan/squared Euclidean controls.
- N12 P2 random indexing 512 counters per neighbor; profile aggregation/SIMD.
- N13 P1 sign loses intensity; confidence plane experiment.
- N14 P1 frequency-only Dictionary::top misses rare concepts.
- N15 P1 systematic ablation matrix.
- N16 P1 random/frozen/manual/transfer/removal/equal-budget program controls.
- N17 P1 learn_bulk bypasses mixer adaptation; historical small gains from full read, remeasure. Remeasured and fixed 2026-12-17: see PROGRESS, "The mixer learns in training".
- N18 P1 selective fast/adaptive/deep learning; random gating/replay controls.
- N19 P1 conditional plane activation with causal decoder equivalence.
## Scientific skeptic
- S01 P0 learnable one 256-unit validation block can yield zero variance; minimum independent blocks, correlation/multiple-testing correction.
- S02 P1 compression not intelligence; historical benchmark not replicated.
- S03 P1 path-hash split does not prevent near duplicates.
- S04 P1 distributional class/syntax not meaning; antonym controls.
- S05 P1 Exchange cost_bits=3*m.paid may omit identities unless deterministic reconstruction; audit accounting.
- S06 P1 Logos distinct targets over entire buffer may leak future cardinality; causal denominator.
- S07 P1 surrogate selection differs from real mixer; independent real-engine validation.
- S08 P1 BLAKE3 identities not innate semantics.
- S09 P1 save-after-prequential contamination reportedly fixed 0.9.11; regression.
- S10 P1 loaded mind overlap not visibly enforced; provenance/corpus hashes.
- S11 P1 frozen vs prequential distinct evaluation.
- S12 P1 mathematical correctness vs programmed vs learned capability.
- S13 P1 multilingual alignment external teaching signal; shuffled/held-out controls.
- S14 P1 octree not automatically log, bits not automatically fast; profile resources and accuracy per second.
## Semantics
- L01 P1 talk greedy continuation not QA; structured answer interface.
- L02 P1 max-order indicator not direct copying; compare output to corpus.
- L03 P1 semantic tests roles, negation, time, paraphrase, composition.
- L04 P1 Lexicon.exact one address per word; contextual senses.
- L05 P1 suffix donor inheritance uncertain; provisional confidence.
- L06 P1 hierarchy not relational semantics; typed relations.
- L07 P1 mind::group_vector unordered majority loses roles in that plane; role binding.
- L08 P1 exchange_concepts center refresh not explicit in reviewed path; verify set_concepts and transactional consistency.
- L09 P1 parallel.rs multilingual alignment experimental; no proof of understanding.
## Historical context
v0.9.9 reported 235 training works, 22,793,360 chars, 29s, 8 threads; validation 470 works, 18,118,801 chars, 7,006,012 units, 100,454 new; first choice 500 per mille, frozen 99s, prequential 131s, table 3117 MB. Not reproduced. Prioritize P0 then measure P1/P2. Each finding needs current-code evidence, test, disposition and blackboard task ID. Do not treat hypotheses as confirmed defects.
