import Init.Data.BitVec.Lemmas

/-! Algebra of equal-width canonical payloads. References, identity, permissions,
checksums, and choice of a valid base are responsibilities of the storage layer. -/
namespace Monade.Differential

def delta (base target : BitVec width) := base ^^^ target

def restore (base change : BitVec width) := base ^^^ change

theorem restoreDelta (base target : BitVec width) : restore base (delta base target) = target := by
  simp [restore, delta, ← BitVec.xor_assoc]

/-- Re-express a delta relative to a different base while preserving its target. -/
def rebase (oldBase newBase change : BitVec width) : BitVec width :=
  delta newBase (restore oldBase change)

theorem restoreRebased (oldBase newBase change : BitVec width) :
    restore newBase (rebase oldBase newBase change) = restore oldBase change :=
  restoreDelta _ _

/-- Canonical deltas in parent-to-child traversal order. -/
def changes (base : BitVec width) : List (BitVec width) → List (BitVec width)
  | [] => []
  | next :: rest => delta base next :: changes next rest

/-- Reconstruct every payload, including intermediate nodes. -/
def replay (base : BitVec width) : List (BitVec width) → List (BitVec width)
  | [] => []
  | change :: rest =>
    let next := restore base change
    next :: replay next rest

theorem replayChanges (base : BitVec width) (path : List (BitVec width)) :
    replay base (changes base path) = path := by
  induction path generalizing base with
  | nil => rfl
  | cons next rest ih => simp [changes, replay, restoreDelta, ih]

-- A delta decoded against a different base without rebasing can change its target.
example : restore (1#8) (delta (0#8) (42#8)) ≠ 42#8 := by decide

end Monade.Differential
