import Std

/-! R-P9-CREDIT. Pure predicates for exact votes and signed utility. -/
namespace Monade.Credit

def answers {H : Type} (fits : H → Prop) (vote : H → Bool) (b : Bool) : Prop :=
  (∃ h, fits h) ∧ ∀ h, fits h → vote h = b

/-- A nonempty restriction preserves every unanimous vote. If it is
empty the fallback is the original set. No source membership is needed. -/
theorem preserve {H : Type} (full allowed : H → Prop) (vote : H → Bool)
    (b : Bool) (baseline : answers full vote b) :
    answers (fun i => full i ∧ (allowed i ∨ ¬∃ j, full j ∧ allowed j)) vote b := by
  constructor
  · by_cases localFit : ∃ j, full j ∧ allowed j
    · obtain ⟨j, fits, member⟩ := localFit
      exact ⟨j, fits, Or.inl member⟩
    · obtain ⟨j, fits⟩ := baseline.1
      exact ⟨j, fits, Or.inr localFit⟩
  · exact fun i hi => baseline.2 i hi.1

def utility (correct wrong : Int) : Int := correct - 4 * wrong

theorem gain (c w extra errors : Int) :
    utility c w < utility (c + extra) (w + errors) ↔ 4 * errors < extra := by
  unfold utility
  omega

/-- The choices must be frozen before scoring, and both must see the
same measurements. Permuting them over both contexts cancels exactly. -/
theorem crossed {P : Type} (a b : P → Int) (p q : P) :
    a p + a q + (b p + b q) = a q + a p + (b q + b p) := by omega

/-- info: 'Monade.Credit.preserve' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms preserve

/-- info: 'Monade.Credit.gain' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms gain

/-- info: 'Monade.Credit.crossed' depends on axioms: [propext, Quot.sound] -/
#guard_msgs in
#print axioms crossed

end Monade.Credit
