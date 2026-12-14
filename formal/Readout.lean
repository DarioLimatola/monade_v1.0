import Std

/-! Arithmetic model for the experimental supervised readout. A lane is either
unknown or a known Boolean. The bounds apply to every prefix of up to eight
lanes, including the case where a minimum signed weight is negated. This is
independent of Rust evaluation, feedback scheduling and snapshot decoding. -/
namespace Monade.Readout

structure Lane where
  weight : Int
  valid : -32768 ≤ weight ∧ weight ≤ 32767
  value : Option Bool

def contribution (lane : Lane) : Int :=
  match lane.value with
  | none => 0
  | some false => -lane.weight
  | some true => lane.weight

theorem laneBounds (lane : Lane) :
    -32768 ≤ contribution lane ∧ contribution lane ≤ 32768 := by
  have h := lane.valid
  unfold contribution
  split <;> omega

private theorem sumBounds (lanes : List Lane) (bias : Int) :
    bias - 32768 * lanes.length ≤ lanes.foldl (fun s l => s + contribution l) bias ∧
    lanes.foldl (fun s l => s + contribution l) bias ≤ bias + 32768 * lanes.length := by
  induction lanes generalizing bias with
  | nil => simp
  | cons l ls ih =>
    have h := laneBounds l
    specialize ih (bias + contribution l)
    simp only [List.foldl_cons, List.length_cons]
    omega

theorem accumulatorFits (lanes : List Lane) (bias : Int)
    (hlen : lanes.length ≤ 8) (hb : -2147483648 ≤ bias ∧ bias ≤ 2147483647) :
    let s := lanes.foldl (fun acc l => acc + contribution l) bias
    (-9223372036854775808 : Int) ≤ s ∧ s ≤ 9223372036854775807 := by
  have h := sumBounds lanes bias
  dsimp
  omega

/-- Only called on a mistake with known target. An unknown lane is unchanged. -/
def updateWeight (lane : Lane) (target : Bool) : Int :=
  match lane.value with
  | none => lane.weight
  | some bit =>
    max (-32768) (min 32767 (lane.weight + if bit = target then 1 else -1))

def updateBias (bias : Int) (target : Bool) : Int :=
  max (-2147483648) (min 2147483647 (bias + if target then 1 else -1))

theorem updateBounds (lane : Lane) (bias : Int) (target : Bool) :
    (-32768 ≤ updateWeight lane target ∧ updateWeight lane target ≤ 32767) ∧
    (-2147483648 ≤ updateBias bias target ∧ updateBias bias target ≤ 2147483647) := by
  have h := lane.valid
  unfold updateWeight updateBias
  split <;> omega

theorem unknownLane (lane : Lane) (target : Bool) (h : lane.value = none) :
    contribution lane = 0 ∧ updateWeight lane target = lane.weight := by
  simp [contribution, updateWeight, h]

-- Negative controls for an i16 negation and an i32 accumulator.
example : contribution ⟨-32768, by decide, some false⟩ > 32767 := by decide
example : (2147483647 : Int) + contribution ⟨1, by decide, some true⟩ > 2147483647 := by decide

/-- info: 'Monade.Readout.laneBounds' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms laneBounds

/-- info: 'Monade.Readout.accumulatorFits' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms accumulatorFits

/-- info: 'Monade.Readout.updateBounds' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms updateBounds

/-- info: 'Monade.Readout.unknownLane' depends on axioms: [propext] -/
#guard_msgs in
#print axioms unknownLane

end Monade.Readout
