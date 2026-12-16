#!/usr/bin/env bash
# Optional D34 conformance and proof audit. Requires the project's pinned Rust and Lean.
set -euo pipefail
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

lake build
lake env lean Audit.lean
lake env lean Readout.lean
lake env lean Temporal.lean
lake env lean WireGuard.lean
lake env lean Shortlist.lean
lake env lean Active.lean
lake env lean Context.lean
lake env lean Archive.lean
lake env lean Credit.lean
lake env lean Order.lean
lake env lean Academia.lean
(cd .. && cargo run --locked --quiet -p monade-core --example d34_vectors) > "$work/rows"
lake env lean --run Conformance.lean < "$work/rows"

# Fail closed when one expected wire value changes, even with a full-size corpus.
awk 'NR == 1 { $NF = "0" } { print }' "$work/rows" > "$work/mutated"
if lake env lean --run Conformance.lean < "$work/mutated" > "$work/log" 2>&1; then
    echo "mutated D34 byte stream accepted" >&2
    exit 1
fi
grep -Fxq 'invalid conformance row 1' "$work/log"

# The trusted input is fixed text. No generated row is evaluated as code.
if lake env lean --stdin > "$work/log" 2>&1 <<'LEAN'
import Monade.Differential
open Monade.Differential
example : restore (1#8) (delta (0#8) (42#8)) = 42#8 := by decide
LEAN
then
    echo "false rebasing claim accepted" >&2
    exit 1
fi
grep -Fq 'is false' "$work/log"
echo 'signature and axiom audit passed; both negative controls rejected'
