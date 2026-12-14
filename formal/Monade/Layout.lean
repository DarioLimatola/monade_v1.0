import Std.Tactic.BVDecide

/-! Model of the D34 wire header and payload. The high byte of a BitVec 64
is the first serialized byte, independent of host integer endianness. -/
namespace Monade

/-- Concatenation, with the most significant (first) coordinate on the left. -/
def coordinates (a b c d e f g h : BitVec 3) : BitVec 24 :=
  a ++ b ++ c ++ d ++ e ++ f ++ g ++ h

/-- The header considered as data. A vector interpretation requires r ≠ 0. -/
def header (r : BitVec 3) (family : BitVec 5) (axes : BitVec 24) : BitVec 32 :=
  r ++ family ++ axes

def reverseBytes (v : BitVec 32) : BitVec 32 :=
  v.extractLsb' 0 8 ++ v.extractLsb' 8 8 ++ v.extractLsb' 16 8 ++ v.extractLsb' 24 8

def wire (r : BitVec 3) (family : BitVec 5) (axes : BitVec 24) (value : BitVec 32) : BitVec 64 :=
  header r family axes ++ reverseBytes value

theorem recoverFields (r : BitVec 3) (family : BitVec 5) (axes : BitVec 24) (v : BitVec 32) :
    (wire r family axes v).extractLsb' 61 3 = r ∧
    (wire r family axes v).extractLsb' 56 5 = family ∧
    (wire r family axes v).extractLsb' 32 24 = axes ∧
    reverseBytes ((wire r family axes v).extractLsb' 0 32) = v := by
  unfold wire header reverseBytes
  bv_decide

theorem recoverAxes (a b c d e f g h : BitVec 3) :
    let v := coordinates a b c d e f g h
    v.extractLsb' 21 3 = a ∧ v.extractLsb' 18 3 = b ∧ v.extractLsb' 15 3 = c ∧
    v.extractLsb' 12 3 = d ∧ v.extractLsb' 9 3 = e ∧ v.extractLsb' 6 3 = f ∧
    v.extractLsb' 3 3 = g ∧ v.extractLsb' 0 3 = h := by
  unfold coordinates
  bv_decide

/-- XOR unbinding on a single 64-bit lane of a 512-bit block. -/
theorem unbind (payload role : BitVec 64) : (payload ^^^ role) ^^^ role = payload := by
  bv_decide

/-- Opcode and local mode share the five function bits in the Logos interpretation. -/
theorem logosFields (opcode : BitVec 3) (mode : BitVec 2) :
    (opcode ++ mode).extractLsb' 2 3 = opcode ∧
    (opcode ++ mode).extractLsb' 0 2 = mode := by bv_decide

end Monade
