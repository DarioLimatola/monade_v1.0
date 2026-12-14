import Std

/-! Masked temporal replay in the two-unit graph of temporal_replay.rs.
A7 reads the previous B0. All other A lanes read external input, except
for one transient replacement of A0. Theorems concern this graph alone.
They assume unchanged future inputs and masks. -/

namespace Monade.Temporal

abbrev Lane := Option Bool
abbrev Word := Fin 8 → Lane

structure State where
  a : Word
  b : Word

def maskedXor (x y : Lane) : Lane :=
  match x, y with
  | some p, some q => some (p != q)
  | _, _ => none

/-- Addition in Fin 8 wraps the final ring edge from lane seven to zero. -/
def step (delay : Lane) (input : Word) : State :=
  let a : Word := fun i => if i = 7 then delay else input i
  ⟨a, fun i => maskedXor (a i) (a (i + 1))⟩

/-- Model the result of any replacement gate at t, including abstention. -/
def intervene (delay : Lane) (input : Word) (replacement : Lane) : State :=
  step delay (fun i => if i = 0 then replacement else input i)

/-- The only recurrent connection carries B0 from t into A7 at t+1. -/
def successor (delay : Lane) (input next : Word) (replacement : Lane) : State :=
  step ((intervene delay input replacement).b 0) next

theorem nextBoundary (delay : Lane) (input next : Word) (u v : Lane) :
    let left := successor delay input next u
    let right := successor delay input next v
    (∀ i, i ≠ 7 → left.a i = right.a i) ∧
    (∀ i, i ≠ 6 → i ≠ 7 → left.b i = right.b i) := by
  constructor
  · intro i hi
    simp only [successor, step, if_neg hi]
  · intro i h6 h7
    have adjacent : ∀ j : Fin 8, j ≠ 6 → j + 1 ≠ 7 := by decide
    simp only [successor, step, if_neg h7, if_neg (adjacent i h6)]

/-- Return every pair of complete unit outputs in a finite suffix. -/
def trajectory (delay : Lane) : List Word → List State
  | [] => []
  | x :: xs =>
    let s := step delay x
    s :: trajectory (s.b 0) xs

/-- The suffix starts at t+2 and can have any finite length. -/
theorem coalescence (delay : Lane) (input next : Word) (u v : Lane) (suffix : List Word) :
    trajectory ((successor delay input next u).b 0) suffix =
    trajectory ((successor delay input next v).b 0) suffix := by
  have stable := (nextBoundary delay input next u v).2 0 (by decide) (by decide)
  rw [stable]

-- The boundary is attainable. A changed A0 can flip both B6 and B7
-- one tick later. An unknown A0 also propagates through the delayed bit.
example :
    let zeros : Word := fun _ => some false
    let s := successor none zeros zeros
    (s (some false)).b 6 = some false ∧ (s (some true)).b 6 = some true ∧
    (s (some false)).b 7 = some false ∧ (s (some true)).b 7 = some true ∧
    (s none).b 6 = none ∧ (s none).b 7 = none := by decide

/-- info: 'Monade.Temporal.nextBoundary' depends on axioms: [propext] -/
#guard_msgs in
#print axioms nextBoundary

/-- info: 'Monade.Temporal.coalescence' depends on axioms: [propext] -/
#guard_msgs in
#print axioms coalescence

end Monade.Temporal
