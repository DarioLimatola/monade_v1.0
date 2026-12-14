import Monade.Layout

/-! Read decimal fields emitted by the Rust vector constructor. Generated data is parsed
as bounded numbers and never interpreted as Lean source. The r=0 atom reading is outside
this vector-only constructor contract. -/

private def checkRow (line : String) : Bool := Id.run do
  let fields := line.trim.splitOn " "
  let [r, f, a, b, c, d, e, g, h, i, v, expected] := fields | return false
  let some [r, f, a, b, c, d, e, g, h, i, v] :=
    [r, f, a, b, c, d, e, g, h, i, v].mapM String.toNat? | return false
  let lanes := [a, b, c, d, e, g, h, i]
  if r > 255 || f > 255 || lanes.any (· > 255) || v >= 2^32 then return false
  if r == 0 || r >= 8 || f >= 32 || lanes.any (· >= 8) then return expected == "invalid"
  let axes := Monade.coordinates a b c d e g h i
  let word := Monade.wire r f axes v
  return expected == toString word.toNat

def main : IO UInt32 := do
  let input ← IO.getStdin
  let mut count := 0
  repeat
    let row ← input.getLine
    if row.isEmpty then break
    if count >= 1807 || row.length > 128 || !checkRow row then
      IO.eprintln s!"invalid conformance row {count + 1}"
      return 1
    count := count + 1
  if count != 1807 then
    IO.eprintln s!"expected 1807 rows, received {count}"
    return 1
  IO.println s!"matched {count} Rust D34 vectors and invalid constructor inputs"
  return 0
