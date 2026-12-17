import Std

/-! The wire pilot bins aligned training examples by the pair of input bits.
A fixed Boolean gate gives one answer throughout each bin. Counting the pilot
errors as part of training requires distinct sampled row indices and unchanged
labels. Shuffling pilot labels does not justify this step. -/
namespace Monade.Shortlist

structure Bin where
  zeros : Nat
  ones : Nat
  prediction : Bool

def mistakes (b : Bin) : Nat :=
  if b.prediction then b.zeros else b.ones

theorem minorityBound (b : Bin) :
    min b.zeros b.ones ≤ mistakes b := by
  unfold mistakes
  split
  · exact Nat.min_le_left _ _
  · exact Nat.min_le_right _ _

def pilotLoss (bins : List Bin) : Nat :=
  (bins.map fun b => min b.zeros b.ones).sum

/-- Other training errors come from the rows outside the pilot. -/
theorem pilotBound (bins : List Bin) (other : Nat) :
    pilotLoss bins ≤ (bins.map mistakes).sum + other := by
  induction bins with
  | nil => exact Nat.zero_le _
  | cons b rest ih =>
    have h := minorityBound b
    unfold pilotLoss at *
    simp only [List.map_cons, List.sum_cons]
    omega

variable {Wire : Type} (keep : Wire → Bool) (loss : Wire → Nat)

def leader (w : Wire) : Prop :=
  keep w = true ∧ ∀ v, keep v = true → loss w ≤ loss v

def globalLeader (w : Wire) : Prop :=
  ∀ v, loss w ≤ loss v

/-- An included witness can be the best fit on the shortlist. Every
excluded wire must be strictly worse even at its lower bound. This certifies
all ties as well as a unique winner, without assuming teacher membership. -/
theorem sameLeaders (lower : Wire → Nat) (witness : Wire)
    (included : keep witness = true)
    (bound : ∀ v, lower v ≤ loss v)
    (strict : ∀ v, keep v = false → loss witness < lower v) :
    ∀ w, leader keep loss w ↔ globalLeader loss w := by
  have worse (v : Wire) (h : keep v = false) : loss witness < loss v :=
    Nat.lt_of_lt_of_le (strict v h) (bound v)
  intro w
  constructor
  · intro hw v
    cases hv : keep v with
    | true => exact hw.2 v hv
    | false =>
      exact Nat.le_trans (hw.2 witness included) (Nat.le_of_lt (worse v hv))
  · intro hw
    refine ⟨?_, fun v _ => hw v⟩
    cases h : keep w with
    | true => rfl
    | false => exact False.elim (Nat.not_lt_of_ge (hw witness) (worse w h))

-- A non-strict comparison would certify a missing tie. Both wires have
-- zero loss and tight lower bounds, but only the false wire is proposed.
example :
    let proposed : Bool → Bool := fun w => !w
    let errors : Bool → Nat := fun _ => 0
    let lower : Bool → Nat := fun _ => 0
    proposed false = true ∧
    (∀ v, lower v ≤ errors v) ∧
    (∀ v, proposed v = false → errors false ≤ lower v) ∧
    globalLeader errors true ∧ ¬leader proposed errors true := by
  simp [globalLeader, leader]

/-- info: 'Monade.Shortlist.minorityBound' depends on axioms: [propext] -/
#guard_msgs in
#print axioms minorityBound

/-- info: 'Monade.Shortlist.pilotBound' depends on axioms: [propext, Quot.sound] -/
#guard_msgs in
#print axioms pilotBound

/-- info: 'Monade.Shortlist.sameLeaders' does not depend on any axioms -/
#guard_msgs in
#print axioms sameLeaders

/-- A fixed error budget preserves all compatible configurations, even
when they are worse than the current best. The pilot is a subset of the
same labelled training rows. No teacher membership premise is needed. -/
theorem sameWithinBudget (bins : List Bin) (other budget : Nat) :
    (pilotLoss bins ≤ budget ∧ (bins.map mistakes).sum + other ≤ budget) ↔
    (bins.map mistakes).sum + other ≤ budget :=
  ⟨fun h => h.2, fun h => ⟨Nat.le_trans (pilotBound bins other) h, h⟩⟩

-- Excluding equality can discard a genuinely compatible candidate.
example :
    let bins := [Bin.mk 2 2 true]
    ¬ (pilotLoss bins < 2) ∧ (bins.map mistakes).sum ≤ 2 := by decide

/-- info: 'Monade.Shortlist.sameWithinBudget' depends on axioms: [propext, Quot.sound] -/
#guard_msgs in
#print axioms sameWithinBudget

end Monade.Shortlist
