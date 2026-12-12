import Std

/-! Bounded label corruption in the wire selection experiment.
Each candidate predicts one Boolean per training row. The same teacher
must produce the clean training signature and the correct query answer.
This model assumes membership and a label error bound. It does not certify
the Rust representation, the observed distances or the teacher model. -/
namespace Monade.WireGuard

abbrev Signature (n : Nat) := Fin n → Bool

variable {n : Nat}

private def mismatch (x y : Bool) : Nat := if x = y then 0 else 1

private def errors (x y : Signature n) : List (Fin n) → Nat
  | [] => 0
  | i :: rest => mismatch (x i) (y i) + errors x y rest

def hamming (x y : Signature n) : Nat := errors x y (List.finRange n)

theorem triangle (x y z : Signature n) :
    hamming x z ≤ hamming x y + hamming y z := by
  unfold hamming
  induction List.finRange n with
  | nil => simp [errors]
  | cons i rest ih =>
    have localBound : ∀ a b c, mismatch a c ≤ mismatch a b + mismatch b c := by decide
    have := localBound (x i) (y i) (z i)
    simp only [errors]
    omega

private theorem symmetry (x y : Signature n) : hamming x y = hamming y x := by
  unfold hamming
  induction List.finRange n with
  | nil => rfl
  | cons i rest ih =>
    have symm : ∀ a b, mismatch a b = mismatch b a := by decide
    simp only [errors, ih, symm (x i) (y i)]

variable {Wire : Type} (predict : Wire → Signature n)
  (observed : Signature n) (budget : Nat)

def retained (w : Wire) : Prop := hamming (predict w) observed ≤ budget

/-- The teacher is a member of Wire. Every competing wire must differ
from it on strictly more than twice the declared error budget. -/
theorem uniqueRecovery [DecidableEq Wire] (teacher : Wire)
    (bound : hamming (predict teacher) observed ≤ budget)
    (separated : ∀ w, w ≠ teacher → 2 * budget < hamming (predict teacher) (predict w)) :
    ∀ w, retained predict observed budget w ↔ w = teacher := by
  intro w
  constructor
  · intro hw
    by_cases h : w = teacher
    · exact h
    · have far := separated w h
      have near := triangle (predict teacher) observed (predict w)
      rw [symmetry observed (predict w)] at near
      unfold retained at hw
      omega
  · intro h
    subst w
    exact bound

/-- Empty sets and conflicting votes cannot authorize an answer. -/
def unanimous (keep : Wire → Prop) (vote : Wire → Bool) (answer : Bool) : Prop :=
  (∃ w, keep w) ∧ ∀ w, keep w → vote w = answer

/-- Separation is unnecessary for correctness of an answer when
the true teacher survives filtering. There is no coverage guarantee. -/
theorem unanimousSafe (teacher : Wire) (vote : Wire → Bool) (answer : Bool)
    (included : retained predict observed budget teacher)
    (agreed : unanimous (retained predict observed budget) vote answer) :
    answer = vote teacher :=
  (agreed.2 teacher included).symm

-- At exactly twice the budget, both candidates can survive.
example :
    let obs : Signature 4 := fun i => decide (i.val < 2)
    let candidate : Bool → Signature 4 := fun b _ => b
    hamming (candidate false) (candidate true) = 2 * 2 ∧
    retained candidate obs 2 false ∧ retained candidate obs 2 true := by
  dsimp only [retained]
  decide

/-- info: 'Monade.WireGuard.triangle' depends on axioms: [propext, Quot.sound] -/
#guard_msgs in
#print axioms triangle

/-- info: 'Monade.WireGuard.uniqueRecovery' depends on axioms: [propext, Quot.sound] -/
#guard_msgs in
#print axioms uniqueRecovery

/-- info: 'Monade.WireGuard.unanimousSafe' does not depend on any axioms -/
#guard_msgs in
#print axioms unanimousSafe

end Monade.WireGuard
