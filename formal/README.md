# Independent Lean checks

Run `lake build` from this directory with the toolchain pinned in `lean-toolchain`. The project has no package dependencies. Run `lake env lean Monade.lean` to print the transitive axiom report even when Lake uses cached builds.

`Monade.Layout` defines the serialized 64-bit D34 word, including its little-endian value field. The theorems recover the header fields and individual axes, unpack a Logos opcode and mode, and invert role binding on a 64-bit lane. Two examples check the same wire vectors as Rust's `vector::tests::golden_words`.

`Monade.Differential` models a finite path of equal-width payloads. Its three theorems reconstruct a target, preserve that target across a change of immutable base, and recover every intermediate payload of the path. The model assumes correct base selection and equal schemas. Storage layout, permissions, persistence atomicity, and the behavior of the Rust implementation require independent tests or a refinement proof.

## Trust boundary

On Lean 4.19.0 the three differential proofs report only `propext` and `Quot.sound`. The four fixed-width layout proofs use `bv_decide`, which also reports `Classical.choice` and `Lean.ofReduceBool`. The latter trusts compiled reduction of the certificate checker. The project keeps this distinction explicit so a verifier restricted to ordinary kernel reduction can exclude those results. No result automatically promotes an empirical claim or verifies an arbitrary learned program.

The negative controls distinguish opposite coordinate orders and endianness and demonstrate failure to rebase a delta. For example, applying the change from byte 0 to byte 42 to base 1 yields 43. The development check also submits this deliberately false equality independently:

```sh
printf '%s\n' 'import Monade.Differential' 'open Monade.Differential' \
  'example : restore (1#8) (delta (0#8) (42#8)) = 42#8 := by decide' | lake env lean --stdin
```

Lean should exit with an error reporting that the proposition is false.

## Executable conformance check

Run `bash formal/check.sh` from the repository root with the pinned Rust and Lean tools available on PATH. The script checks the seven named theorem signatures and their exact transitive axiom lists. Its executable comparison calls the actual Rust `Address::from_digits`, `Vector::new`, `to_bytes`, and `from_bytes` and passes decimal data to a fixed Lean program. The finite corpus covers 1,792 generated legal vectors (all 224 legal headers), two published wire examples, and 13 invalid recursion, family and coordinate inputs. The checker rejects malformed records, incorrect counts and mismatching values. It includes a corrupted-row control and a deliberately false theorem. The byte comparison exercises seeded examples; a general Rust-to-Lean refinement proof and the separate atom reader semantics remain open.

## Masked signed readout

The same script runs `lake env lean Readout.lean`. Its independent integer model bounds every signed contribution and the accumulator for any prefix of at most eight lanes, including a signed 32-bit bias. It checks the clamped unit update and invariance of an unknown lane. Two examples show why narrow intermediate negation and accumulation are unsafe. The four named results pin their transitive axioms via `#guard_msgs`. Three use `propext`, `Classical.choice` and `Quot.sound`. The unknown-lane result uses only `propext`. These arithmetic claims leave the Rust correspondence, all-missing abstention, feedback scheduling, persistence and empirical learning to separate checks.

## Temporal replay

`lake env lean Temporal.lean` checks the two-unit graph in the temporal replay example, including unknown lanes. A transient replacement of A0 at tick t can change only A7, B6 and B7 on the following tick. With identical subsequent inputs and known masks the trajectories coincide from t+2 for any finite suffix. Both theorems use only `propext` under Lean 4.19.0. The premise is a single delayed edge from B0 to A7 with fixed future wiring. Other graphs, Rust refinement and learning efficacy remain outside this result.

## Bounded label errors in wire selection

`lake env lean WireGuard.lean` checks the Hamming triangle inequality on finite Boolean signatures. If the true wire belongs to the candidate family, its observed labels have at most E errors, and every other wire differs from its clean signature in more than 2E positions, exactly the true wire survives. An example at distance 2E shows why strict separation matters. When the true wire survives, every unanimous answer is correct even without separation. Coverage may be zero.

Lean 4.19.0 reports `propext` and `Quot.sound` for the triangle and recovery claims and no axioms for the unanimity implication. The theorems assume a fixed teacher and externally justified error bound. They do not establish the bound, the empirical Rust signature distances or any reliability result outside that model.

## Shortlisting candidate connections

`lake env lean Shortlist.lean` checks a sufficient condition for keeping every training optimum. Group a pilot sample by both input bits. For each bin a deterministic Boolean gate makes at least as many errors as the smaller label count. Sum these minima over the bins. Provided each sampled training row occurs once and retains its original label, this lower bound applies to the full training loss. If every excluded candidate has a lower bound strictly greater than the loss of an included candidate, the global and restricted sets of minimizers coincide. An example demonstrates the missing tie if equality is allowed.

Under Lean 4.19.0 the minority bound uses `propext`, the sum also uses `Quot.sound`, and the set equality implication uses no axioms. The Rust sampling and counting implementations require independent checks. The guarantee concerns training minima only. It does not imply true-source identification, held accuracy, or a bound for shuffled labels.

## Adaptive queries across two known contexts

`lake env lean Active.lean` checks four axiom-free results. A labelled
observation on one side filters only that marginal of a Cartesian product.
A unanimous vote across compatible pairs is equivalent to unanimity in
the queried context when the other context has at least one survivor.
If the true pair survives, the answer agrees with its queried component.
When the diagonal is nonempty it gives the same answer on these rows.
The converse can fail because the diagonal excludes mixed sources.

An example shows why choosing the wrong component can give the opposite
answer. The assignment of rows to contexts remains an assumption. No
result proves Rust refinement, the measured query count or speaker identity.

## Recovery obligations

`Shortlist.lean` checks that an aligned pilot bounded by the total training
loss never drops a candidate within the declared budget. The implication
uses `propext` and `Quot.sound`. Excluding equality can lose a valid fit.
Correct predictions additionally require that the true teacher survives.

`Context.lean` reconstructs the ordered replay implication, preservation
when feedback is missing and a concrete substitution of two responders
for a third, all axiom-free. The general disjoint-support counting lemma
uses `propext`, `Classical.choice` and `Quot.sound`. Rust separately checks
the finite design and the execution graphs. These proofs do not establish
Rust refinement or transcript authenticity.

`Archive.lean` checks strict masking (using `propext`), substitution at a
verified exit, the missing-wrapper XOR shortcut, consensus conditional on
retaining the target and exact rechecking of excluded programs. The last
four proofs are axiom-free. The model assumes pure same-tick evaluation and
consistent role binding. It does not certify the Rust loader, evidence
provenance, archive admission or discovery of a relevant context.

For R-P9-RELEVANCE the same file also checks `restriction` and `retain`.
Restricting to a prefix preserves the complete set of fits precisely when
no excluded program fits. A truthful additional observation preserves a
fitting teacher for any queried row. Both results are axiom-free. The
finite 16-row fixed lower bound and adaptive depths are separate Rust
checks. The proofs do not assume that a fitting teacher always exists.

`Credit.lean` checks that restriction with empty fallback preserves
unanimous answers, the positive gain threshold for the chosen utility
and cancellation under a crossed context swap. The first two proofs use
`propext`, `Classical.choice` and `Quot.sound`. The last uses `propext`
and `Quot.sound`. The pure statements give no guarantee of teacher
membership, context relevance, Rust refinement or archive efficacy.

`Order.lean` checks the initial state, retention of a verified fit,
elimination by an observed contradiction, exact survivors at exhaustion
and equivalence of unanimous answers. The sixth statement, `Order.sparse`,
covers filtering on a subset given an exact transpose for that support.
The seventh statement, `Order.noSplit`, assumes a fitting teacher on
the eligible rows and agreement there among all fits to a subset. It
proves that the two fit sets coincide. The [robustness trial](../docs/v1/P9_ROBUST.md)
checks these hypotheses separately. All seven statements are axiom-free.
The model permits arbitrary pivot order. It assumes accurate observations
of the supplied labels and does not prove that the labels are true.
Rust separately checks mask construction, progress and finite replay.

## Academia

Run `bash formal/check.sh` from the repository root. In
[Academia.lean](Academia.lean), `Monade.Academia.veto` assumes that
a nonempty preferred subset of fits is unanimous. Full unanimity then
holds exactly when all remaining fits agree. `Monade.Academia.dissent`
exhibits two votes for which a preference hides disagreement. Both
statements are axiom-free. The [experiment](../docs/v1/P9_ACADEMIA.md)
separately tests the Rust survivor sets and held answers.

## Matched panel reuse

`Archive.matched` bounds graph work for equal miss schedules. A syntax
miss costs either 27 or 28 units and an archive miss costs 28. Both
execute 243 ternary inputs. Nonnegative replay work cannot overturn the
ordering. Lean checks the inequality without axioms. The [Rust experiment](../docs/v1/P9_REUSE.md)
must establish the actual counts and matching cache traces. The theorem
does not cover runtime, memory consumption or efficacy of learning.
