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
cat > "$helper/Cargo.toml" <<'EOF'
[workspace.package]
version = "0.1.0-alpha.4"

[workspace.dependencies]
dep = "1.0.0"
EOF
# The helper's own packages have no source; "twin" is someone else's package
# that happens to carry the helper's release number.
cat > "$helper/Cargo.lock" <<'EOF'
[[package]]
name = "dep"
version = "1.0.0"
source = "registry+https://example.invalid/index"

[[package]]
name = "mr-cli"
version = "0.1.0-alpha.4"

[[package]]
name = "mr-codec"
version = "0.1.0-alpha.4"

[[package]]
name = "mr-sitting"
version = "0.1.0-alpha.4"

[[package]]
name = "twin"
version = "0.1.0-alpha.4"
source = "registry+https://example.invalid/index"
EOF
git -C "$helper" add -A
git -C "$helper" commit -q -m pin
pin=$(git -C "$helper" rev-parse HEAD)

passed=0
failed=0
expect() { # expect NAME STATUS FILE... : upstream master changes FILE...
  local name=$1 want=$2 f
  shift 2
  git -C "$helper" checkout -q --detach "$pin"
  for f in "$@"; do
    echo upstream > "$helper/$f"
  done
  judge "$name" "$want"
}

# The release number moves from alpha.4 to alpha.5 in Cargo.toml and in the
# helper's own entries of Cargo.lock; each further argument is FILE:SEDSCRIPT.
expect_release() { # expect_release NAME STATUS FILE:SEDSCRIPT...
  local name=$1 want=$2 edit
  shift 2
  git -C "$helper" checkout -q --detach "$pin"
  sed -i 's/^version = "0.1.0-alpha.4"$/version = "0.1.0-alpha.5"/' "$helper/Cargo.toml"
  sed -i '/^name = "mr-/{n;s/alpha.4/alpha.5/}' "$helper/Cargo.lock"
  for edit in "$@"; do
    sed -i "${edit#*:}" "$helper/${edit%%:*}"
  done
  judge "$name" "$want"
}

judge() { # judge NAME STATUS : commit the edits as upstream master and check
  local name=$1 want=$2 got=0 wanted_message=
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
expect_release only_release_number_differs 0
expect_release release_number_and_code_differ 1 'crates/x/src/lib.rs:s/pinned/upstream/'
expect_release locked_dependency_version_differs 1 'Cargo.lock:s/^version = "1.0.0"$/version = "1.0.1"/'
expect_release workspace_dependency_differs 1 'Cargo.toml:s/^dep = "1.0.0"$/dep = "1.0.1"/'
expect_release dependency_at_the_release_number_differs 1 'Cargo.lock:/^name = "twin"$/{n;s/alpha.4/alpha.5/}'

echo "check-recovery-helper: $passed passed, $failed failed"
[[ $failed == 0 ]]
