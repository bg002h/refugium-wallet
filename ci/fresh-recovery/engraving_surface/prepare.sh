#!/usr/bin/env bash
# Build the real CLI, version-matched sidecar and host firmware test executable.
set -euo pipefail
umask 077
[[ $# -ge 1 && $# -le 2 ]] || { echo "Usage: $0 ENGRAVE_CHECKOUT [OUTPUT_DIR]" >&2; exit 2; }
here=$(cd -- "$(dirname -- "$0")" && pwd)
source_dir=$(realpath -- "$1")
out=$(realpath -m -- "${2:-${FRESH_BUILD_ROOT:-$here/../../.build}/engraving-drill-bin}")
firmware=$source_dir/third_party/seedhammer
go_bin=${GO:-go}
if ! command -v -- "$go_bin" >/dev/null; then
    echo 'Set GO to a Go executable compatible with the SeedHammer checkout.' >&2
    exit 2
fi
go_version=$("$go_bin" env GOVERSION)
case "$go_version" in
    go1.26.*) ;;
    *) echo "The pinned firmware host tests use Go 1.26.x. Set GO to that toolchain (found $go_version)." >&2; exit 2;;
esac
# Bind the recorded revisions to the actual Rust and Go build inputs.
for tree in "$source_dir" "$firmware"; do
    if [[ -n $(git -C "$tree" status --porcelain --untracked-files=all --ignore-submodules=none) ]]; then
        echo "Engraving source checkout has uncommitted build inputs." >&2
        exit 2
    fi
done
revision=$(git -C "$source_dir" rev-parse HEAD)
expected=$(git -C "$source_dir" rev-parse "$revision:third_party/seedhammer")
actual=$(git -C "$firmware" rev-parse HEAD)
[[ "$actual" == "$expected" ]] || { echo 'The firmware checkout differs from the engraving submodule pin.' >&2; exit 2; }
mkdir -p -- "$out"
scratch=$(mktemp -d "$out/.prepare-XXXXXXXX")
trap 'rm -r -- "$scratch"' EXIT
# Compile immutable snapshots. Ignored files and later edits in the supplied
# checkout cannot silently enter the Go package or Rust build.
mkdir "$scratch/source"
git -C "$source_dir" archive "$revision" | tar -x -C "$scratch/source"
git -C "$firmware" archive "$actual" | tar -x -C "$scratch/source/third_party/seedhammer"
source_dir="$scratch/source"
firmware="$source_dir/third_party/seedhammer"
version=$(python3 - "$source_dir/crates/me-cli/Cargo.toml" <<'PY'
import sys, tomllib
with open(sys.argv[1], "rb") as f:
    print(tomllib.load(f)["package"]["version"])
PY
)
target=$(realpath -m -- "${CARGO_TARGET_DIR:-$out/cargo-target}")
(cd "$source_dir" && CARGO_TARGET_DIR="$target" cargo build --locked --bin me)
cp -- "$target/debug/me" "$scratch/me"
(cd "$source_dir/preview" && "$go_bin" build -ldflags "-X main.version=$version" -o "$scratch/me-preview" .)
[[ $("$scratch/me-preview" --version) == "me-preview $version" ]]
python3 - "$firmware/gui/fresh_drill_stepper_test.go" "$here/stepper_readback_test.go" "$scratch/overlay.json" <<'PY'
import json, pathlib, sys
pathlib.Path(sys.argv[3]).write_text(json.dumps({"Replace": {sys.argv[1]: sys.argv[2]}}))
PY
(cd "$firmware" && "$go_bin" test -c -overlay "$scratch/overlay.json" -o "$scratch/fw-cut.test" ./gui)
"$scratch/fw-cut.test" -test.list '^TestFreshCardMotion$' | grep -Fx TestFreshCardMotion >/dev/null
printf 'mnemonic-engrave %s\nseedhammer %s\n' "$revision" "$actual" > "$scratch/revisions.txt"
for artifact in me me-preview fw-cut.test revisions.txt; do mv -- "$scratch/$artifact" "$out/$artifact"; done
cat "$out/revisions.txt"
