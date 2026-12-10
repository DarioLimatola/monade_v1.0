import Monade.Layout
import Monade.Differential

namespace Monade

-- Both wire vectors appear in the independent Rust vector::tests::golden_words.
example : wire 1 (6#3 ++ 3#2) 0 255 = 0x3b000000ff000000 := by decide
example : wire 7 31 (coordinates 7 7 7 7 7 7 7 7) 0x04030201 = 0xffffffff01020304 := by decide

-- Counterexamples to confusing coordinate order or serializing the value MSB first.
example : coordinates 1 0 0 0 0 0 0 0 ≠ coordinates 0 0 0 0 0 0 0 1 := by decide
example : wire 1 0 0 1 ≠ 0x2000000000000001 := by decide

#print axioms recoverFields
#print axioms recoverAxes
#print axioms unbind
#print axioms logosFields
#print axioms Differential.restoreDelta
#print axioms Differential.restoreRebased
#print axioms Differential.replayChanges

end Monade
