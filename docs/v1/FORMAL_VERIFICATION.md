# Lean 4 formal verification
Author requirement (2026-12-10): provide the possibility of verification in Lean. The optional [Lean project](../../formal/README.md)
checks concrete algebra, replay, search and cost statements. Run
`bash formal/check.sh` with Lean 4.19.0. The proposed runtime proof
service below remains outside the production engine. The [matched cache
bound](P9_REUSE.md) assumes equal misses and counts Tensor8 calls only.
[Academia](P9_ACADEMIA.md) adds two axiom-free statements about a
unanimous preferred subset and dissent among other fits. The Rust search,
training procedure and teacher assumptions need separate checks.

[Order.noSplit](../../formal/Order.lean) adds the fit-set argument for
[hidden wiring](P9_ROBUST.md). It requires a teacher consistent with
all eligible labels and agreement on those rows among all survivors.

Lean is an external independent verifier, not the cognitive engine. Ludus discovers candidate relations and Logos procedures; Reflectio requests verification under a separate budget; Somnium may consolidate according to evidence status and constitutional policy. Never confuse simulated, observed, inferred and formally proved claims.
## Scope
Start with fixed-width binary algebra, address packing/unpacking (preserve constitutional layout), role binding/permutations, typed Logos semantics, composition and bounded execution, spatial/temporal invariants, isolation of hypothetical worlds and lossless codec invariants. A proof concerns a formal statement under explicit assumptions; neither empirical world truth nor language grounding nor arbitrary Rust implementation correctness follows automatically. Prove refinement/equivalence separately or report it unproved.
## Proposed interface
Rust emits a typed canonical AST plus statement, hypotheses, scope, semantics version, program digest and resource limit. A trusted translator generates Lean definitions and theorem obligations (not arbitrary learned Lean code). Separate trusted definitions and candidate proofs. Invoke pinned Lean/Lake externally in an isolated offline worker with read-only trusted project, no arbitrary imports/IO, bounded CPU/RAM/time. Results: proven (with assumptions/trust policy), refuted (validated counterexample), unknown, timeout, unsupported, error. A failed proof is not refutation. Persist statement/program hashes, toolchain, dependencies, proof artifact, axiom report and verifier result; invalidate on semantic changes. No automatic knowledge promotion from subprocess exit code alone.
## Assurance tiers
Empirical tests; exhaustive bounded checks; formal proof under approved axioms. Reject sorry/sorryAx and unapproved axioms, audit transitive dependencies via #print axioms and independently check expected theorem statement. Lean BitVec and bv_decide useful for fixed widths; native computation may enlarge trusted base (see official validating proofs and Bitvectors documentation); distinguish this tier from kernel-only checking, use kernel-checkable proofs where required. No claim for all dimensions from a finite-width theorem.
## Milestones
1. Pin toolchain; establish standalone proofs and negative controls, theorem/axiom allowlist.
2. Formal specification of core algebra and address encoding, test Rust against model.
3. Typed Logos AST semantics and canonical translation; prove equivalence of candidate operations and resource bounds where possible.
4. Ludus integration with counterexamples, provenance and replay; test false claims, timeout, stale hashes, forbidden assumptions and world isolation.
5. Spatial/temporal formal models; semantic and empirical claims keep independent validation.
Suggested paths formal/ (Lean project), optional Rust verifier adapter and CI formal job; no mandatory Lean dependency for ordinary compression or cognition. Consult docs/design/constitution.md and original Ludus v2 before implementation; do not silently renumber decisions.
References: https://lean-lang.org/doc/reference/latest/ValidatingProofs/ ; https://lean-lang.org/doc/reference/latest/Basic-Types/Bitvectors/
