import Std

/-! Reconstruction of the PR9-CONTEXT obligations. The supplied votes are
pre-label observations. No persistent loader is modeled by this file. -/
namespace Monade.ContextTrace

variable {I : Type}

abbrev Event (I : Type) := (I → Option Bool) × Option Bool

def advance (ids : List I) (obs : Event I) : List I :=
  match obs.2 with
  | none => ids
  | some y => ids.filter (fun i => obs.1 i == some y)

def walk (ids : List I) : List (Event I) → List (List (I × Option Bool))
  | [] => []
  | obs :: rest => ids.map (fun i => (i, obs.1 i)) :: walk (advance ids obs) rest

/-- Replaying the prefix filters suffices to resume all ordered pre-label votes. -/
theorem resume (ids : List I) (front back : List (Event I)) :
    walk ids (front ++ back) = walk ids front ++ walk (front.foldl advance ids) back := by
  induction front generalizing ids with
  | nil => rfl
  | cons o r ih =>
    change _ :: walk (advance ids o) (r ++ back) =
      _ :: (walk (advance ids o) r ++ walk (r.foldl advance (advance ids o)) back)
    rw [ih]

theorem missing (ids : List I) (tail : List (Event I)) :
    walk ids (((fun _ => none), none) :: tail) =
      ids.map (fun i => (i, none)) :: walk ids tail := by rfl

/-- Each disjoint disagreement support requires its own observed row. -/
theorem lower {R : Type} [DecidableEq R] (ss : List (R → Prop)) (rows : List R)
    (apart : ss.Pairwise (fun a b => ∀ x, a x → b x → False))
    (hits : ∀ s ∈ ss, ∃ r ∈ rows, s r) : ss.length ≤ rows.length := by
  induction ss generalizing rows with
  | nil => exact Nat.zero_le _
  | cons s rest ih =>
    obtain ⟨avoid, pairs⟩ := List.pairwise_cons.mp apart
    obtain ⟨r, hr, good⟩ := hits s (List.Mem.head _)
    have shorter : rest.length ≤ (rows.erase r).length := by
      apply ih (rows.erase r) pairs
      intro t ht
      obtain ⟨x, hx, valid⟩ := hits t (List.Mem.tail _ ht)
      have ne : x ≠ r := by
        intro eq
        subst x
        exact avoid t ht r good valid
      exact ⟨x, (List.mem_erase_of_ne ne).mpr hx, valid⟩
    have step := Nat.succ_le_succ shorter
    rw [List.length_erase_of_mem hr, Nat.succ_eq_add_one (rows.length - 1),
        Nat.sub_add_cancel (List.length_pos_of_mem hr)] at step
    exact step

-- Gate digits in base three use AND, OR and XOR in that order.
def p64 (a b c d e : Bool) := ((a ^^ b) || c) || (d && e)
def p40 (a b c d e : Bool) := ((a || b) || c) || (d || e)
def p37 (a b c d e : Bool) := ((a || b) || c) || (d && e)

/-- Switching responders by context can imitate a third, distinct function. -/
theorem substitution :
    (∀ a b c d e, (if b then p40 a b c d e else p64 a b c d e) = p37 a b c d e) ∧
    p64 true true false false false ≠ p37 true true false false false ∧
    p40 false false false true false ≠ p37 false false false true false ∧
    p64 true true false false false ≠ p40 true true false false false := by
  constructor
  · intro a b c d e
    cases a <;> cases b <;> rfl
  · decide

/-- info: 'Monade.ContextTrace.resume' does not depend on any axioms -/
#guard_msgs in
#print axioms resume

/-- info: 'Monade.ContextTrace.missing' does not depend on any axioms -/
#guard_msgs in
#print axioms missing

/-- info: 'Monade.ContextTrace.lower' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms lower

/-- info: 'Monade.ContextTrace.substitution' does not depend on any axioms -/
#guard_msgs in
#print axioms substitution

end Monade.ContextTrace
