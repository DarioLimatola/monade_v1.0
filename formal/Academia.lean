import Std

/-! Academia. Fix an observed training set and one query row.
    The preferred compositions can be chosen by any learner. -/
namespace Monade.Academia

variable {H : Type}

def Answers (fits : H → Prop) (vote : H → Bool) (b : Bool) : Prop :=
  (∃ h, fits h) ∧ ∀ h, fits h → vote h = b

/-- Once a preferred group has a unanimous answer, exactly the
    unpreferred fits can still veto it. An empty complement is safe. -/
theorem veto (fits preferred : H → Prop) [DecidablePred preferred]
    (vote : H → Bool) (b : Bool)
    (proposal : Answers (fun h => fits h ∧ preferred h) vote b) :
    Answers fits vote b ↔ ∀ h, fits h → ¬preferred h → vote h = b := by
  constructor
  · exact fun full h ok _ => full.2 h ok
  · intro checked
    obtain ⟨w, hw, _⟩ := proposal.1
    refine ⟨⟨w, hw⟩, ?_⟩
    intro h ok
    by_cases p : preferred h
    · exact proposal.2 h ⟨ok, p⟩
    · exact checked h ok p

/-- Two compositions fit the observations but disagree on this row.
    Preferring just one would turn abstention into a definite answer. -/
theorem dissent :
    Answers (fun h : Bool => h = true) id true ∧
    ∀ b, ¬Answers (fun _ : Bool => True) id b := by
  refine ⟨⟨⟨true, rfl⟩, fun _ h => h⟩, ?_⟩
  intro b full
  have wrong : false = true :=
    (full.2 false True.intro).trans (full.2 true True.intro).symm
  cases wrong

/-- info: 'Monade.Academia.veto' does not depend on any axioms -/
#guard_msgs in
#print axioms veto

/-- info: 'Monade.Academia.dissent' does not depend on any axioms -/
#guard_msgs in
#print axioms dissent

end Monade.Academia
