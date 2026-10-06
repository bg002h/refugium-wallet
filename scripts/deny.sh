#!/usr/bin/env bash
# cargo-deny against a PINNED RustSec advisory database (plan A0; addendum P-9).
#   1. Put the advisory database at the pinned commit under target/advisory-dbs
#      (the only network step; skipped when already there).
#   2. Refuse a pinned commit older than the staleness limit (cargo-deny's own
#      check measures the local fetch time, not the commit's age).
#   3. Run `cargo deny --offline check` (root --offline: no fetching at all).
# `scripts/deny.sh --self-test` also proves the check fails on a planted
# banned crate (plan A0 Done-when).
set -euo pipefail

# Bump deliberately, after reading what changed upstream.
ADVISORY_DB_REV=ef6173cbc5c50ec8166f9a5b28f07834144373ee
MAX_AGE_DAYS=30

root=$(git rev-parse --show-toplevel)
cd "$root"
dbroot=target/advisory-dbs

db=$(ls -d "$dbroot"/advisory-db-* 2>/dev/null | head -n1 || true)
if [ -z "$db" ] || ! git -C "$db" cat-file -e "$ADVISORY_DB_REV^{commit}" 2>/dev/null; then
  echo "deny: fetching the advisory database (pinned $ADVISORY_DB_REV)"
  cargo deny fetch db
  db=$(ls -d "$dbroot"/advisory-db-* | head -n1)
fi
git -C "$db" -c advice.detachedHead=false checkout --quiet --force "$ADVISORY_DB_REV"

age_days=$(( ( $(date +%s) - $(git -C "$db" show -s --format=%ct HEAD) ) / 86400 ))
if [ "$age_days" -gt "$MAX_AGE_DAYS" ]; then
  echo "deny: the pinned advisory database is $age_days days old (limit $MAX_AGE_DAYS); bump ADVISORY_DB_REV" >&2
  exit 1
fi
echo "deny: advisory database $ADVISORY_DB_REV, $age_days days old"

cargo deny --offline --locked check advisories bans sources

if [ "${1:-}" = "--self-test" ]; then
  planted=$(mktemp -d "$root/target/deny-selftest.XXXXXX")
  trap 'rm -rf "$planted"' EXIT
  # Ban a crate the graph really contains: the check must now fail.
  sed 's|^deny = \[|deny = [\n    { name = "png", reason = "planted by the self-test" },|' deny.toml > "$planted/deny.toml"
  if cargo deny --offline --locked --config "$planted/deny.toml" check bans > "$planted/out.txt" 2>&1; then
    cat "$planted/out.txt" >&2
    echo "deny: self-test FAILED: a planted banned crate passed" >&2
    exit 1
  fi
  grep -q 'png' "$planted/out.txt"
  echo "deny: self-test passed (a planted banned crate fails the check)"
fi
