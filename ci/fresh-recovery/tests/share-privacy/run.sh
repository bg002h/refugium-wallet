#!/usr/bin/env bash
# Usage: bash run.sh /path/to/mnemonic-secret /path/to/mnemonic-toolkit
set -eu
test "$#" = 2
here=$(cd -- "$(dirname -- "$0")" && pwd)
standalone=$(realpath "$1")
toolkit=$(realpath "$2")
scratch=$(mktemp -d "${TMPDIR:-/tmp}/share-privacy.XXXXXXXX")
trap 'rm -rf -- "$scratch"' EXIT
status=0
for project in standalone toolkit; do
  case $project in
    standalone) tree=$standalone; codec=$tree/crates/ms-codec ;;
    toolkit) tree=$toolkit; codec=$tree/vendor/ms-codec ;;
  esac
  mkdir -p "$scratch/$project/.cargo"
  cd "$scratch/$project"
  cp "$here/mask_support.rs" main.rs
  cp "$tree/Cargo.lock" Cargo.lock
  python3 - "$tree" "$codec" "$project" "$standalone" <<'PY'
import hashlib, json, re, subprocess, sys, tomllib
from pathlib import Path
tree, codec = map(Path, sys.argv[1:3])
version = tomllib.loads((codec / "Cargo.toml").read_text())["package"]["version"]
if sys.argv[3] == "toolkit":
    locked, = [p for p in tomllib.loads((tree / "Cargo.lock").read_text())["package"] if p["name"] == "ms-codec"]
    assert locked["version"] == version
    manifest = json.loads((codec / ".cargo-checksum.json").read_bytes())
    if locked["source"].startswith("registry+"):
        assert locked["checksum"] == manifest["package"]
    else:
        pin = re.fullmatch(r"git\+https://github\.com/bg002h/mnemonic-secret\?rev=([a-f0-9]{40})#\1", locked["source"])
        assert pin and manifest["package"] is None, "expected an immutable ms-codec pin"
        rev = pin.group(1)
        def git(*args):
            return subprocess.check_output(["git", "-C", sys.argv[4], *args])
        subtree = f"{rev}:crates/ms-codec/src"
        names = set(git("ls-tree", "-rz", "--name-only", subtree).decode().split("\0")[:-1])
        vendored = {p.relative_to(codec / "src").as_posix() for p in (codec / "src").rglob("*") if p.is_file()}
        assert vendored == names, "vendored codec sources differ from the pinned file set"
        for name in names:
            assert (codec / "src" / name).read_bytes() == git("show", f"{subtree}/{name}"), name
        print(f"Verified vendored codec sources at {rev}", flush=True)
    for name, expected in manifest["files"].items():
        assert hashlib.sha256((codec / name).read_bytes()).hexdigest() == expected, name
print(f"{sys.argv[3]} ms-codec {version}", flush=True)
PY
  git -C "$tree" rev-parse HEAD
  cat > .cargo/config.toml <<'TOML'
[source.crates-io]
replace-with = "vendored"
[source.vendored]
TOML
  python3 -c 'import json,sys; print("directory =",json.dumps(sys.argv[1]))' "$tree/vendor" >> .cargo/config.toml
  cat > Cargo.toml <<'TOML'
[package]
name = "mask-support-audit"
version = "0.1.0"
edition = "2021"
[[bin]]
name = "mask-support-audit"
path = "main.rs"
[dependencies]
getrandom = "0.3"
[features]
preimage = []
[profile.dev]
opt-level = 2
TOML
  python3 - "$codec" >> Cargo.toml <<'PYMODULE'
import json, sys
print("[dependencies.ms-codec]")
print("path =", json.dumps(sys.argv[1]))
PYMODULE
  options=()
  if rg -q '^    Preimage\(' "$codec/src/payload.rs"; then options+=(--features preimage); fi
  # This offline binary has only a self-test entry point. The custom backend
  # is confined to its build directory and its inputs are fixed public data.
  RUSTFLAGS='--cfg getrandom_backend="custom"' CARGO_TARGET_DIR="$scratch/target" \
    cargo run --offline --quiet "${options[@]}" || status=1
done
exit "$status"
