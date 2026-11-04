#!/usr/bin/env bash
# w14s2-ledger-check.sh: mechanical checks of design/W14S2_LEDGER.tsv
# against the W-14 Stage 2 walk file.
#
# Usage: scripts/w14s2-ledger-check.sh <walk-file> [ledger.tsv]
#
# CHECKS:
#   1. every W id in the walk (lines "- Wn (") appears exactly once in
#      column 1 of the ledger, and the ledger holds no id the walk lacks;
#   2. every row has 7 tab-separated columns;
#   3. class and status come from the allowed lists;
#   4. every superseded-by-Wn target is a ledger id;
#   5. every binding row has a non-empty, non-"-" stage.
#
# DOES NOT CHECK:
#   - that a row's class, status, decision or stage is the right reading of
#     the walk text (that is a reader's judgement);
#   - that a superseded-by target is itself binding or not superseded again;
#   - that the cited spec sections exist or are the right ones;
#   - that stage names match those in design/W14S2_STAGING.md;
#   - the unnumbered "Divergence raised" bullet between W93 and W94.
set -euo pipefail
walk=${1:?usage: $0 <walk-file> [ledger.tsv]}
ledger=${2:-$(dirname "$0")/../design/W14S2_LEDGER.tsv}
fail=0
err() { echo "FAIL: $*"; fail=1; }

walk_ids=$(grep -oE '^[[:space:]]*- W[0-9]+ \(' "$walk" | grep -oE 'W[0-9]+' | sort -u)
ledger_ids=$(tail -n +2 "$ledger" | cut -f1)

echo "walk ids: $(echo "$walk_ids" | wc -l)"
echo "ledger rows: $(echo "$ledger_ids" | wc -l)"

for id in $walk_ids; do
  n=$(echo "$ledger_ids" | grep -cx "$id" || true)
  [ "$n" -eq 1 ] || err "$id appears $n times in ledger"
done
for id in $ledger_ids; do
  echo "$walk_ids" | grep -qx "$id" || err "$id in ledger but not in walk"
done

# awk, not `read`: tab is IFS whitespace, so `read` would collapse empty fields.
rowfails=$(awk -F'\t' -v ids="$(echo $ledger_ids)" '
  BEGIN { n = split(ids, a, " "); for (i = 1; i <= n; i++) known[a[i]] = 1
          cls = "^(refusal|warning|default|design rule|finding|not our concern|documentation only)$" }
  NR == 1 { next }
  NF != 7 { print "FAIL: " $1 " has " NF " columns, not 7"; next }
  $3 !~ cls { print "FAIL: " $1 " bad class \x27" $3 "\x27" }
  $4 == "binding" { if ($6 == "" || $6 == "-") print "FAIL: " $1 " binding with no stage"; next }
  $4 == "open" { next }
  $4 ~ /^superseded-by-W[0-9]+$/ { t = substr($4, 15); if (!(t in known)) print "FAIL: " $1 " superseded by missing " t; next }
  { print "FAIL: " $1 " bad status \x27" $4 "\x27" }
' "$ledger")
if [ -n "$rowfails" ]; then echo "$rowfails"; fail=1; fi

for s in binding open superseded; do
  echo "$s: $(tail -n +2 "$ledger" | cut -f4 | grep -c "^$s" || true)"
done
[ "$fail" -eq 0 ] && echo "OK" || { echo "FAILED"; exit 1; }
