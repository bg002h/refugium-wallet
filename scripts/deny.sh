#!/usr/bin/env bash
# cargo-deny against a PINNED RustSec advisory database (plan A0; addendum P-9).
#   1. Put the advisory database at the pinned commit under target/advisory-dbs
#      (the only network step; skipped when the commit is already there). The
#      pin is fetched by id, so it keeps working after upstream moves on.
#   2. Refuse a pinned commit older than the staleness limit (cargo-deny's own
#      check measures the local fetch time, not the commit's age).
#   3. Run `cargo deny --offline check` (root --offline: no fetching at all).
# `scripts/deny.sh --self-test` also proves the check fails on a planted
# banned crate (plan A0 Done-when).
set -euo pipefail

# Bump deliberately, after reading what changed upstream.
# 2026-12-27: bc59f0e1 is the newest commit before the advisory
# RUSTSEC-2026-0724 (zbus 5.19.0, a D-Bus denial of service, fixed only in
# zbus >= 6.9.0). On Linux, zbus comes in through Slint: its accessibility
# stack (accesskit_unix, atspi) and i-slint-backend-winit's desktop-settings
# watcher. No released Slint (up to 1.19.1) or accesskit_unix (up to 0.24.2)
# accepts zbus 6, so the next bump needs a ruling on an `ignore` in deny.toml:
# FOLLOWUPS rw-deny-zbus-0724.
ADVISORY_DB_REV=bc59f0e1a3b483937cc168f612e1fee83e0216ec
MAX_AGE_DAYS=30

root=$(git rev-parse --show-toplevel)
cd "$root"
dbroot=target/advisory-dbs

# cargo-deny 0.20.2 only ever holds upstream's newest `main` commit (`git.rs`
# fetch_repo: `clone --depth=1 --branch main`, then `fetch --depth=1 +main:main`
# and `reset --hard FETCH_HEAD`), so the pinned commit is fetched explicitly:
# GitHub serves any reachable commit by id. cargo-deny is never asked to fetch
# again; `--offline` below opens whatever is checked out.
db=$(ls -d "$dbroot"/advisory-db-* 2>/dev/null | head -n1 || true)
if [ -z "$db" ]; then
  echo "deny: creating the advisory database clone"
  cargo deny fetch db
  db=$(ls -d "$dbroot"/advisory-db-* | head -n1)
fi
if ! git -C "$db" cat-file -e "$ADVISORY_DB_REV^{commit}" 2>/dev/null; then
  echo "deny: fetching the pinned advisory database commit $ADVISORY_DB_REV"
  git -C "$db" fetch --quiet --depth=1 https://github.com/rustsec/advisory-db "$ADVISORY_DB_REV"
fi
git -C "$db" -c advice.detachedHead=false checkout --quiet --force --detach "$ADVISORY_DB_REV"
head=$(git -C "$db" rev-parse HEAD)
if [ "$head" != "$ADVISORY_DB_REV" ]; then
  echo "deny: the advisory database is at $head, not the pinned $ADVISORY_DB_REV" >&2
  exit 1
fi
# cargo-deny's own staleness check reads FETCH_HEAD's mtime, i.e. when this
# clone was last fetched; the age that matters is the pinned commit's, which is
# checked next, so the clone's fetch time is set to now.
touch "$db/.git/FETCH_HEAD"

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
