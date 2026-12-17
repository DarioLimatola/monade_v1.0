import Std

/-! R-P9-ORDER. Pure search over arbitrary observations. Order is unrestricted.
    Only the final no-split result requires a fitting teacher. -/
namespace Monade.Order

variable {H R : Type}

def Fits (observed : R → Prop) (predict : H → R → Bool)
    (label : R → Bool) (i : H) : Prop :=
  ∀ r, observed r → predict i r = label r

def Valid (fits kept pending : H → Prop) : Prop :=
  ∀ i, (kept i ∨ (pending i ∧ fits i)) ↔ fits i

theorem start (fits : H → Prop) :
    Valid fits (fun _ => False) (fun _ => True) := by
  intro i
  exact ⟨fun h => h.elim False.elim And.right, fun h => Or.inr ⟨True.intro, h⟩⟩

/-- Move a verified fit to the retained set. -/
theorem keep [DecidableEq H] {fits kept pending : H → Prop}
    (valid : Valid fits kept pending) (k : H) (checked : fits k) :
    Valid fits (fun i => kept i ∨ i = k) (fun i => pending i ∧ i ≠ k) := by
  intro i
  constructor
  · rintro ((old | eq) | ⟨_, ok⟩)
    · exact (valid i).mp (Or.inl old)
    · exact eq.symm ▸ checked
    · exact ok
  · intro ok
    by_cases eq : i = k
    · exact Or.inl (Or.inr eq)
    · rcases (valid i).mpr ok with old | ⟨waiting, _⟩
      · exact Or.inl (Or.inl old)
      · exact Or.inr ⟨⟨waiting, eq⟩, ok⟩

/-- A conflicting observed row removes the pivot. Every fit agrees on
    that row, so intersecting pending with agreement preserves validity. -/
theorem witness {observed : R → Prop} {predict : H → R → Bool}
    {label : R → Bool} {kept pending : H → Prop}
    (valid : Valid (Fits observed predict label) kept pending)
    (k : H) (r : R) (seen : observed r) (diff : predict k r ≠ label r) :
    Valid (Fits observed predict label) kept
      (fun i => pending i ∧ predict i r = label r) ∧
    ¬(pending k ∧ predict k r = label r) := by
  refine ⟨?_, fun h => diff h.2⟩
  intro i
  constructor
  · rintro (old | ⟨_, ok⟩)
    · exact (valid i).mp (Or.inl old)
    · exact ok
  · intro ok
    rcases (valid i).mpr ok with old | ⟨waiting, _⟩
    · exact Or.inl old
    · exact Or.inr ⟨⟨waiting, ok r seen⟩, ok⟩

theorem finish {fits kept pending : H → Prop}
    (valid : Valid fits kept pending) (done : ∀ i, ¬pending i) :
    ∀ i, kept i ↔ fits i := by
  intro i
  constructor
  · exact fun old => (valid i).mp (Or.inl old)
  · intro ok
    rcases (valid i).mpr ok with old | ⟨waiting, _⟩
    · exact old
    · exact (done i waiting).elim

def Answer (ids : H → Prop) (vote : H → Bool) (value : Bool) : Prop :=
  (∃ i, ids i) ∧ ∀ i, ids i → vote i = value

theorem parity {a b : H → Prop} (same : ∀ i, a i ↔ b i)
    (vote : H → Bool) (value : Bool) :
    Answer a vote value ↔ Answer b vote value := by
  constructor
  · rintro ⟨⟨i, hi⟩, all⟩
    exact ⟨⟨i, (same i).mp hi⟩, fun j h => all j ((same j).mpr h)⟩
  · rintro ⟨⟨i, hi⟩, all⟩
    exact ⟨⟨i, (same i).mpr hi⟩, fun j h => all j ((same j).mp h)⟩

/-- info: 'Monade.Order.start' does not depend on any axioms -/
#guard_msgs in
#print axioms start

/-- info: 'Monade.Order.keep' does not depend on any axioms -/
#guard_msgs in
#print axioms keep

/-- info: 'Monade.Order.witness' does not depend on any axioms -/
#guard_msgs in
#print axioms witness

/-- info: 'Monade.Order.finish' does not depend on any axioms -/
#guard_msgs in
#print axioms finish

/-- info: 'Monade.Order.parity' does not depend on any axioms -/
#guard_msgs in
#print axioms parity

/-- A row filter starts at support and reads only the observed rows.
    The transpose need only be exact on the current support. -/
def filterRows (rows : List R) (index : R → H → Bool) (label : R → Bool)
    (support : H → Prop) : H → Prop :=
  match rows with
  | [] => support
  | r :: rs => filterRows rs index label (fun i => support i ∧ index r i = label r)

theorem sparse (rows : List R) (index : R → H → Bool) (label : R → Bool)
    (predict : H → R → Bool) (support : H → Prop)
    (fresh : ∀ i, support i → ∀ r, index r i = predict i r) :
    ∀ i, filterRows rows index label support i ↔
      support i ∧ Fits (fun r => r ∈ rows) predict label i := by
  induction rows generalizing support with
  | nil =>
    intro i
    exact ⟨fun h => ⟨h, fun r hr => by cases hr⟩, And.left⟩
  | cons r rs ih =>
    intro i
    have step := ih (fun j => support j ∧ index r j = label r)
      (fun j h => fresh j h.1) i
    constructor
    · intro h
      obtain ⟨⟨hs, eq⟩, rest⟩ := step.mp h
      refine ⟨hs, ?_⟩
      intro t ht
      cases ht with
      | head =>
        exact (fresh i hs r).symm.trans eq
      | tail _ tail => exact rest t tail
    · rintro ⟨hs, fits⟩
      apply step.mpr
      exact ⟨⟨hs, (fresh i hs r).trans (fits r (List.Mem.head _))⟩,
        fun t ht => fits t (List.Mem.tail _ ht)⟩

/-- info: 'Monade.Order.sparse' does not depend on any axioms -/
#guard_msgs in
#print axioms sparse

/-- A clean teacher fits all eligible rows. Once no remaining hypotheses
    differ there, even a misleading query preference leaves exactly Full. -/
theorem noSplit {seen allowed : R → Prop} {p : H → R → Bool} {y : R → Bool}
    (sub : ∀ r, seen r → allowed r) (t : H) (teacher : Fits allowed p y t)
    (agree : ∀ i j, Fits seen p y i → Fits seen p y j →
      ∀ r, allowed r → p i r = p j r) :
    ∀ i, Fits seen p y i ↔ Fits allowed p y i := by
  have restrict : ∀ i, Fits allowed p y i → Fits seen p y i :=
    fun _ h r hr => h r (sub r hr)
  intro i
  constructor
  · intro h r hr
    exact (agree i t h (restrict t teacher) r hr).trans (teacher r hr)
  · exact restrict i

/-- info: 'Monade.Order.noSplit' does not depend on any axioms -/
#guard_msgs in
#print axioms noSplit

end Monade.Order
