import Std

/-! Independent, nonempty candidate sets for two contexts. In every
statement the queried context is written first. Swap the arguments
for the other context. No source continuity is inferred from agreement. -/
namespace Monade.Active

variable {H : Type}

def Answers {I : Type} (s : I → Prop) (vote : I → Bool) (y : Bool) : Prop :=
  (∃ i, s i) ∧ ∀ i, s i → vote i = y

def pairs (s t : H → Prop) (p : H × H) : Prop := s p.1 ∧ t p.2

/-- Both sides of the rectangle must be inhabited. The decision itself
only uses the votes of the queried side. -/
theorem marginal (s t : H → Prop) (v : H → Bool) (y : Bool) :
    Answers (pairs s t) (fun p => v p.1) y ↔ Answers s v y ∧ ∃ j, t j := by
  constructor
  · rintro ⟨⟨⟨i,j⟩, hi, hj⟩, agree⟩
    exact ⟨⟨⟨i,hi⟩, fun k hk => agree (k,j) ⟨hk,hj⟩⟩, j,hj⟩
  · rintro ⟨⟨⟨i,hi⟩, agree⟩, j,hj⟩
    exact ⟨⟨(i,j),hi,hj⟩, fun p hp => agree p.1 hp.1⟩

theorem correct (s t : H → Prop) (v : H → Bool) (y : Bool)
    (i j : H) (hi : s i) (hj : t j)
    (answer : Answers (pairs s t) (fun p => v p.1) y) : y = v i :=
  (answer.2 (i,j) ⟨hi,hj⟩).symm

theorem diagonal (s t : H → Prop) (v : H → Bool) (y : Bool)
    (nonempty : ∃ i, s i ∧ t i)
    (answer : Answers (pairs s t) (fun p => v p.1) y) :
    Answers (fun i => s i ∧ t i) v y :=
  ⟨nonempty, fun i h => answer.2 (i,i) h⟩

/-- With a supplied row assignment, a single observation filters
only the queried side. This equality is pointwise. -/
theorem filterPair (s t : H → Prop) (v : H → Bool) (y : Bool) (p : H × H) :
    (pairs s t p ∧ v p.1 = y) ↔ pairs (fun i => s i ∧ v i = y) t p :=
  ⟨fun h => ⟨⟨h.1.1,h.2⟩,h.1.2⟩, fun h => ⟨⟨h.1.1,h.2⟩,h.1.2⟩⟩

-- The two responders in the rectangle can predict opposite bits.
-- A correct vote for the first side can be wrong for the second.
example :
    Answers (pairs (fun i => i = false) (fun j => j = true)) Prod.fst false ∧
    Answers (pairs (fun i => i = false) (fun j => j = true)) Prod.snd true :=
  ⟨⟨⟨(false,true),rfl,rfl⟩, fun _ h => h.1⟩,
   ⟨⟨(false,true),rfl,rfl⟩, fun _ h => h.2⟩⟩

/-- info: 'Monade.Active.marginal' does not depend on any axioms -/
#guard_msgs in
#print axioms marginal

/-- info: 'Monade.Active.correct' does not depend on any axioms -/
#guard_msgs in
#print axioms correct

/-- info: 'Monade.Active.diagonal' does not depend on any axioms -/
#guard_msgs in
#print axioms diagonal

/-- info: 'Monade.Active.filterPair' does not depend on any axioms -/
#guard_msgs in
#print axioms filterPair

end Monade.Active
