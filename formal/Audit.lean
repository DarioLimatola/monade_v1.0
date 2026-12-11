import Monade

/-! Pinned signatures and transitive axiom inventory for the seven named claims.
A changed conclusion (including a swapped conjunction) or a changed axiom report
requires reviewing the audited contract. -/

namespace Monade

example (r : BitVec 3) (f : BitVec 5) (axes : BitVec 24) (v : BitVec 32) :
    (wire r f axes v).extractLsb' 61 3 = r ∧
    (wire r f axes v).extractLsb' 56 5 = f ∧
    (wire r f axes v).extractLsb' 32 24 = axes ∧
    reverseBytes ((wire r f axes v).extractLsb' 0 32) = v := recoverFields r f axes v

example (a b c d e f g h : BitVec 3) :
    let v := coordinates a b c d e f g h
    v.extractLsb' 21 3 = a ∧ v.extractLsb' 18 3 = b ∧ v.extractLsb' 15 3 = c ∧
    v.extractLsb' 12 3 = d ∧ v.extractLsb' 9 3 = e ∧ v.extractLsb' 6 3 = f ∧
    v.extractLsb' 3 3 = g ∧ v.extractLsb' 0 3 = h := recoverAxes a b c d e f g h

example (payload role : BitVec 64) : (payload ^^^ role) ^^^ role = payload := unbind payload role

example (op : BitVec 3) (mode : BitVec 2) :
    (op ++ mode).extractLsb' 2 3 = op ∧ (op ++ mode).extractLsb' 0 2 = mode :=
  logosFields op mode

open Differential

example (base target : BitVec width) :
    restore base (delta base target) = target := restoreDelta base target

example (old new change : BitVec width) :
    restore new (rebase old new change) = restore old change := restoreRebased old new change

example (base : BitVec width) (path : List (BitVec width)) :
    replay base (changes base path) = path := replayChanges base path

/-- info: 'Monade.recoverFields' depends on axioms: [propext, Classical.choice, Lean.ofReduceBool, Quot.sound] -/
#guard_msgs in
#print axioms recoverFields

/-- info: 'Monade.recoverAxes' depends on axioms: [propext, Classical.choice, Lean.ofReduceBool, Quot.sound] -/
#guard_msgs in
#print axioms recoverAxes

/-- info: 'Monade.unbind' depends on axioms: [propext, Classical.choice, Lean.ofReduceBool, Quot.sound] -/
#guard_msgs in
#print axioms unbind

/-- info: 'Monade.logosFields' depends on axioms: [propext, Classical.choice, Lean.ofReduceBool, Quot.sound] -/
#guard_msgs in
#print axioms logosFields

/-- info: 'Monade.Differential.restoreDelta' depends on axioms: [propext, Quot.sound] -/
#guard_msgs in
#print axioms Differential.restoreDelta

/-- info: 'Monade.Differential.restoreRebased' depends on axioms: [propext, Quot.sound] -/
#guard_msgs in
#print axioms Differential.restoreRebased

/-- info: 'Monade.Differential.replayChanges' depends on axioms: [propext, Quot.sound] -/
#guard_msgs in
#print axioms Differential.replayChanges

end Monade
