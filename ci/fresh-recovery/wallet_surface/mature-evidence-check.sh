#!/usr/bin/env bash
# The mature visible-wallet drill's evidence check (design/FIX_rw_daybreak_heir_payment.md section 4).
# Exits 0 when the journey log holds exactly two EVIDENCE lines, one `spending` and one `heir`, and no line that
# starts `FAIL visible-wallet `; otherwise prints `FAIL visible wallet mature evidence` and exits 1.
# usage: mature-evidence-check.sh <journey log>
set -u
log=${1:?usage: mature-evidence-check.sh <journey log>}
evidence='^EVIDENCE visible-wallet-mature (spending|heir) txid=[0-9a-f]{64} locktime=[0-9]+ witness-items=[0-9]+ testmempoolaccept-allowed=true broadcast=none$'
fail() { echo 'FAIL visible wallet mature evidence'; exit 1; }
[[ -r $log ]] || fail
roles=$(grep -E -- "$evidence" "$log" | cut -d' ' -f3 | sort | tr '\n' ' ')
[[ $roles == 'heir spending ' ]] || fail
if grep -q -- '^FAIL visible-wallet ' "$log"; then fail; fi
exit 0
