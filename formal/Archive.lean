import Std

/-! R-P9-ARCHIVE. Pure same-tick semantics after role binding. -/
namespace Monade.Archive

abbrev Gate := Bool → Bool → Bool
abbrev Lane := Option Bool

def liftGate (op : Gate) : Lane → Lane → Lane
  | some a, some b => some (op a b)
  | _, _ => none

theorem strict (g : Gate) (a b : Lane) :
    (liftGate g a b = none) ↔ (a = none ∨ b = none) := by
  cases a <;> cases b <;> simp [liftGate]

/-- Equality at the internal exit suffices for every consumer. -/
theorem reuse (g h : Gate) (a b c d cached : Lane)
    (checked : cached = liftGate h (liftGate g a b) c) (k : Gate) :
    liftGate k cached d = liftGate k (liftGate h (liftGate g a b) c) d :=
  congrArg (fun x => liftGate k x d) checked

/-- Any two of the three known wrapper bits reveal the missing third. -/
theorem leakage (x d : Bool) :
    xor (x && d) (x || d) = xor x d ∧
    xor (x && d) (xor x d) = (x || d) ∧
    xor (x || d) (xor x d) = (x && d) := by
  cases x <;> cases d <;> decide

theorem consensus {H : Type} (survives : H → Prop) (vote : H → Bool)
    (target : H) (kept : survives target) (answer : Bool)
    (agreement : ∀ i, survives i → vote i = answer) : answer = vote target :=
  (agreement target kept).symm

/-- Exact rechecking eliminates dependence on the proposed subset. -/
theorem recheck {H : Type} (fits selected : H → Prop) (i : H)
    [Decidable (selected i)] :
    ((selected i ∧ fits i) ∨ (¬selected i ∧ fits i)) ↔ fits i := by
  constructor
  · intro h
    exact h.elim And.right And.right
  · intro h
    by_cases s : selected i
    · exact Or.inl ⟨s,h⟩
    · exact Or.inr ⟨s,h⟩

/-- info: 'Monade.Archive.strict' depends on axioms: [propext] -/
#guard_msgs in
#print axioms strict

/-- info: 'Monade.Archive.reuse' does not depend on any axioms -/
#guard_msgs in
#print axioms reuse

/-- info: 'Monade.Archive.leakage' does not depend on any axioms -/
#guard_msgs in
#print axioms leakage

/-- info: 'Monade.Archive.consensus' does not depend on any axioms -/
#guard_msgs in
#print axioms consensus

/-- info: 'Monade.Archive.recheck' does not depend on any axioms -/
#guard_msgs in
#print axioms recheck

end Monade.Archive
