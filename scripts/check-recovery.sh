#!/usr/bin/env bash
# Linux recovery audit. The comparison covers generated reports only.
# No source archive, production data or sealed observations are needed.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release -p monade-core --example wire_eval --example active_eval
bin="${CARGO_TARGET_DIR:-target}/release/examples"

check_report() {
    local expected="$1" actual
    shift
    actual=$("$@" | sha256sum)
    if [[ "${actual%% *}" != "$expected" ]]; then
        printf 'Mismatch for %s, expected %s, got %s\n' "$*" "$expected" "$actual" >&2
        exit 1
    fi
    printf 'Verified %s  %s\n' "$expected" "$*"
}

# Existing e25e6e7 wire modes and the independently saved active checkpoint.
check_report 80b8c0847403950e0b941c8447bf0c929e3438d4314294bae5019f4e6e6051ef "$bin/wire_eval"
check_report 83e07ff7a82df42214e4c4cc70d335282da88d917ee102e2da00bdb09ecc4ec9 "$bin/wire_eval" --guard
check_report a5b203969cfc18ecbd4225ea1d9137a6b412d19d02cf4c744bc685c26510c299 "$bin/wire_eval" --shortlist
check_report 8d5b7b13cb659d7832494f646f00570ef8fa71bd56dd6e61edd34a67a5012dc6 "$bin/wire_eval" --shortlist Exact
check_report d96fdb144135e17f9f140588a2e910b2eebeb5a432d596d3ced97300bf2a5290 "$bin/wire_eval" --joint
check_report 7f0cd31db0c8f8ba6cc0682d44ef05fa2b0b6fbf5001bac84601cc8aaf2dd5a5 "$bin/active_eval"
check_report 6a196ed3c8c3bb9a1396d6074e605cb59a5550ca48857008126039fe29e7aef7 "$bin/active_eval" --shift
"$bin/active_eval" --audit

# Historical evidence from 956c34b. No matching source bundle was available.
check_report 0f876a1a4bc7d8dfe7256ddf9dd73bad9519eec761a962f2f78dcc93e854e36c "$bin/active_eval" --context-design
check_report b7668828031cdec476fd142fda9073836f721009bec5cd8055b070cc69263db8 "$bin/active_eval" --context-resume
for policy in Full One Two; do
    trace=$("$bin/active_eval" --context-cost "$policy")
    if [[ "$trace" != fb946d35a8c32530c1c2404195056b5d8305a00d6daa55d903b9f6dbb333823f ]]; then
        echo "Logical vote trace differs for $policy" >&2
        exit 1
    fi
    echo "Verified logical vote trace for $policy"
done

# These three hashes refer to the reconstruction, not the unavailable files.
check_report d10d05dd651f5b38d2f3132fbb54bc956ed68fe45f3b238f30aacc9a57715c6f "$bin/active_eval" --context
check_report c58d870cf0863c101f7fd09cc88c59cfea3e63fed92e0578ecf264cc27c3b158 "$bin/wire_eval" --joint-guard
check_report 558c48963c7ba083274159e3d5fd1c3cdadd977797b7c8c80307cbed1016e8b2 "$bin/wire_eval" --joint-guard-audit

# Private P9 archive reports and a cold restart in a separate process.
check_report 76e29dd5c84d22544b889daac08ce093b33ea60628e70363c894c5654d13e43c "$bin/active_eval" --archive-health
check_report c4ad09593db1ad3bdf02de348ef03abe8632c91149e44c294ae9b98d343ba780 "$bin/active_eval" --archive
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
check_report 36942d26a08e26566f69c1de994b66d324edaad066b4e53668744455c46a24a8 "$bin/active_eval" --archive-demo "$scratch/archive"
digest=b94ec2afc015256e000d2011d2931e5db42fd8a0cd62f519d65aec38f914d384
check_report a481758b069c71cbfedffc2572f6d610b3c73714c67de6ad336ceb1e8d15ef14 "$bin/active_eval" --archive-resume "$scratch/archive" "$digest"
check_report 8b918acf7938788e2a4170f79ced3c1c0ed1aa21d646a660b0e5c8833a47b34d "$bin/active_eval" --archive-shadow

# P9 relevance and adaptive falsification use frozen synthetic sources.
check_report 592b3ecb013c97e8a8b0c81f29999573c196f7937601865b84134f1653baf317 "$bin/active_eval" --relevance
check_report a21b9098e09ec2a10fff5c34e85a710869f3fbb071df02fc33ced92222279585 "$bin/active_eval" --relevance-active

# Contextual utility, both holdout protocols, and the crossed null.
check_report 5df4605c53d9a35af9b14df59fced5208eff1573ce2426683987d7f49f8d0336 "$bin/active_eval" --credit

# Exact witness traces, held work counts and crossed context checks.
check_report 25e88d7acfc230784e3bf3b3aff33d63873686720c615f88e626265a1fc3efbd "$bin/active_eval" --order

# Rebinding, topology changes, sparse supports and A returns.
check_report b0e925fb1b8404e043a228ee38e9a3a5f611203984830ee0a0fae03c8b2694fa "$bin/active_eval" --index
check_report d574442391b02cbea50339a5f83934ee92aeae24f49addc7085bbad530037d4a "$bin/active_eval" --index-marginal

# Matched two-prefix reuse and Full-only comparison.
check_report d6af927d8f72cb3d93d79531ca593f847a141a141cf834570deed85f174c7f20 "$bin/active_eval" --reuse

# Save the six private stages. Only use digests from the pinned report.
curve_hash=4e8946e08f7cd541c2081196f4c887da0f75ed87198538615b477c28701980d4
check_report "$curve_hash" "$bin/active_eval" --curve
"$bin/active_eval" --curve-save "$scratch/curve" > "$scratch/curve.csv"
check_report "$curve_hash" cat "$scratch/curve.csv"
for step in 0 100 1000 10000 100000 1000000; do
    digest=$(awk -F, -v step="$step" '$1 == step && $2 == "context" {print $6}' "$scratch/curve.csv")
    awk -F, -v step="$step" 'NR == 1 || $1 >= step' "$scratch/curve.csv" > "$scratch/expected"
    "$bin/active_eval" --curve-resume "$scratch/curve/$step.ru" "$digest" > "$scratch/resumed"
    cmp "$scratch/expected" "$scratch/resumed"
    echo "Verified curve resume at $step"
done
# A different valid stage cannot be substituted for the terminal image.
if "$bin/active_eval" --curve-resume "$scratch/curve/0.ru" "$digest" > "$scratch/negative" 2>&1; then
    echo "Accepted a substituted curve image" >&2
    exit 1
fi
grep -Fq 'invalid curve image' "$scratch/negative"

# Academia. Replay the header and the full suffix from each training boundary.
pa_hash=c36980f4fc82287c1a3da3fb43c63739cf32d4a0a9763a503f0f4688fe484a4c
check_report "$pa_hash" "$bin/active_eval" --academia
"$bin/active_eval" --academia-save "$scratch/pilot" > "$scratch/pa.csv"
check_report "$pa_hash" cat "$scratch/pa.csv"
for step in 0 100 1000 10000 100000 100030 100300 550000 550030 550300 900000 1000000; do
    digest=$(awk -F, -v step="$step" '$1=="stage" && $2==step {print $3}' "$scratch/pa.csv")
    awk -F, -v step="$step" '$1=="stage" && $2==step {emit=1} NR==1 || emit' "$scratch/pa.csv" > "$scratch/expected"
    "$bin/active_eval" --academia-resume "$scratch/pilot/$step.pa" "$digest" > "$scratch/resumed"
    cmp "$scratch/expected" "$scratch/resumed"
    echo "Verified Academia resume at $step"
done
if "$bin/active_eval" --academia-resume "$scratch/pilot/0.pa" "$digest" > "$scratch/negative" 2>&1; then
    echo "Accepted a substituted Academia image" >&2
    exit 1
fi
grep -Fq 'invalid Academia image' "$scratch/negative"

# Hidden pairings, alternate layout and unreliable source observations.
check_report ee8e416413c3935597392d33d224d6e55f157bd56a606fd9c5e1b5e216160062 "$bin/active_eval" --robust
