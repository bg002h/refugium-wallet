#!/usr/bin/env bash
# Rows E1-E13 for ci/fresh-recovery/wallet_surface/mature-evidence-check.sh (the rw-7 FIX document,
# section 5). Each row writes a canned log with printf, runs the check on it, and compares its output and exit code.
# Run by hand (no CI job runs it). Exits nonzero, naming the row, on any failure.
# usage: bash ci/fresh-recovery/wallet_surface/test-mature-evidence-check.sh   (from the repository root)
set -uo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
check=$here/mature-evidence-check.sh
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
L=$work/log
T=abababababababababababababababababababababababababababababababab
SP="EVIDENCE visible-wallet-mature spending txid=$T locktime=1260000 witness-items=2 testmempoolaccept-allowed=true broadcast=none"
HE="EVIDENCE visible-wallet-mature heir txid=$T locktime=1260000 witness-items=4 testmempoolaccept-allowed=true broadcast=none"
fails=0
# row NAME EXPECTED_OUTPUT EXPECTED_RC: the log $L is already written.
row() {
    local name=$1 want_out=$2 want_rc=$3 out rc
    out=$(bash "$check" "$L" 2>&1); rc=$?
    if [[ $out == "$want_out" && $rc == "$want_rc" ]]; then
        echo "PASS $name"
    else
        fails=$((fails + 1))
        echo "FAIL $name: rc=$rc (want $want_rc) output=[$out] (want [$want_out])" >&2
    fi
}
printf '%s\n%s\n%s\n' "$SP" "$HE" 'FAIL visible-wallet heir review-fee-range' > "$L"
row E1 'FAIL visible wallet mature evidence' 1
printf '%s\n%s\n' "$SP" "$HE" > "$L"
row E2 '' 0
printf '%s\n' "$SP" > "$L"
row E3 'FAIL visible wallet mature evidence' 1
printf '%s\n' "$HE" > "$L"
row E4 'FAIL visible wallet mature evidence' 1
printf '%s\n' "$SP" "$HE" "$SP" > "$L"
row E5 'FAIL visible wallet mature evidence' 1
printf '%s\n' "$HE" "$SP" "$HE" > "$L"
row E6 'FAIL visible wallet mature evidence' 1
printf '%s\n' "${SP/1260000/33000}" "$HE" > "$L"
row E7 'FAIL visible wallet mature evidence' 1
printf '%s\n' "$SP" "${HE/1260000/33000}" > "$L"
row E8 'FAIL visible wallet mature evidence' 1
printf '%s\n' "${SP/items=2/items=4}" "$HE" > "$L"
row E9 'FAIL visible wallet mature evidence' 1
printf '%s\n' "$SP" "${HE/items=4/items=2}" > "$L"
row E10 'FAIL visible wallet mature evidence' 1
printf '%s\n' "$SP" "${HE/txid=a/txid=b}" > "$L"
row E11 'FAIL visible wallet mature evidence' 1
printf '%s\n' "$HE" "$SP" "EVIDENCE visible-wallet-mature broken" > "$L"
row E12 'FAIL visible wallet mature evidence' 1
printf '%s\n' "$HE" "$SP" > "$L"
row E13 '' 0
echo "test-mature-evidence-check: $fails failed"
((fails == 0))
