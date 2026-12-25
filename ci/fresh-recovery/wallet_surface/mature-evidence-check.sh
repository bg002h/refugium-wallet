#!/usr/bin/env bash
# The mature visible-wallet drill's evidence check (the rw-7 FIX document, section 4).
# Exits 0 when the journey log holds exactly two EVIDENCE lines, one `spending` and one `heir`, and no line that
# starts `FAIL visible-wallet `; otherwise prints `FAIL visible wallet mature evidence` and exits 1.
# usage: mature-evidence-check.sh <journey log>
set -u
log=${1:?usage: mature-evidence-check.sh <journey log>}
# Both native P2WSH spends sign one unsigned payment at the fixture's heir deadline.
fail() { echo 'FAIL visible wallet mature evidence'; exit 1; }
[[ -f $log && -r $log ]] || fail
LC_ALL=C awk '
    /^FAIL visible-wallet / { bad=1 }
    /^EVIDENCE visible-wallet-mature([[:space:]]|$)/ {
        if ($0 !~ /^EVIDENCE visible-wallet-mature (spending|heir) txid=[0-9a-f]{64} locktime=1260000 witness-items=[24] testmempoolaccept-allowed=true broadcast=none$/) bad=1
        if (tx && tx != $4) bad=1
        tx=$4
        if ($3=="spending" && $6=="witness-items=2") spending++
        else if ($3=="heir" && $6=="witness-items=4") heir++
        else bad=1
    }
    END { if (bad || spending!=1 || heir!=1) exit 1 }
' < "$log" 2>/dev/null || fail
