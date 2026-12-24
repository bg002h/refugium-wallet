#!/usr/bin/env bash
# Tests for ci/regtest/check-recovery-helper.sh: a throwaway git repo stands in
# for the helper checkout, HEAD is the pinned revision and
# refs/remotes/upstream/master a commit that differs from it in the named files.
# Exits non-zero, naming each failed case.
#
# usage: bash ci/regtest/check-recovery-helper-test.sh
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
check="$here/check-recovery-helper.sh"
message="Helper source changed since the tested revision. The wallet maintainer must review compatibility and update ci/regtest/recovery-helper.rev."

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# A repo that ignores the caller's git config (signing, hooks, identity).
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.invalid
export GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.invalid
helper="$work/helper"
git init -q -b main "$helper"
files=(Cargo.lock crates/x/tests/t.rs crates/x/src/lib.rs crates/x/src/tests/t.rs)
for f in "${files[@]}"; do
  mkdir -p "$(dirname "$helper/$f")"
  echo pinned > "$helper/$f"
done
git -C "$helper" add -A
git -C "$helper" commit -q -m pin
pin=$(git -C "$helper" rev-parse HEAD)

passed=0
failed=0
expect() { # expect NAME STATUS FILE... : upstream master changes FILE...
  local name=$1 want=$2 f got=0 wanted_message=
  shift 2
  git -C "$helper" checkout -q --detach "$pin"
  for f in "$@"; do
    echo upstream > "$helper/$f"
  done
  git -C "$helper" commit -q -a -m "$name"
  git -C "$helper" update-ref refs/remotes/upstream/master HEAD
  git -C "$helper" checkout -q --detach "$pin"
  bash "$check" "$helper" > /dev/null 2> "$work/stderr" || got=$?
  if [[ $want != 0 ]]; then
    wanted_message=$message
  fi
  if [[ $got == "$want" && $(<"$work/stderr") == "$wanted_message" ]]; then
    passed=$((passed + 1))
  else
    echo "FAIL $name: exit $got, expected $want; stderr: $(<"$work/stderr")" >&2
    failed=$((failed + 1))
  fi
}

expect only_crate_tests_differ 0 crates/x/tests/t.rs
expect crate_src_differs 1 crates/x/src/lib.rs
expect crate_tests_and_src_differ 1 crates/x/tests/t.rs crates/x/src/lib.rs
expect src_tests_folder_differs 1 crates/x/src/tests/t.rs
expect cargo_lock_differs 1 Cargo.lock

echo "check-recovery-helper: $passed passed, $failed failed"
[[ $failed == 0 ]]
