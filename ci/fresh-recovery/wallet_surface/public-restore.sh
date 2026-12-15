#!/usr/bin/env bash
# Run the exact GUI restore with a new root filesystem containing only public
# backups, system libraries and the compiled test program.
set -euo pipefail
wallet=$1
public=$2
case_name=w2_sitting_wiring::fresh::fresh_profile_reads_public_plates
target=$(cd "$wallet" && cargo test --locked --offline -p mr-gui --test gui_tests --no-run --message-format=json |
    python3 -c 'import json, sys
rows = (json.loads(s) for s in sys.stdin if s.startswith("{"))
paths = [r["executable"] for r in rows if r["reason"] == "compiler-artifact" and r["target"]["name"] == "gui_tests" and r.get("executable")]
if len(paths) != 1:
    raise SystemExit("expected exactly one matching wallet GUI test artifact")
print(paths[0])')
args=(bwrap --die-with-parent --unshare-all --new-session --clearenv
      --ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/lib /lib
      --ro-bind /lib64 /lib64 --ro-bind-try /nix/store /nix/store --proc /proc --dev /dev --tmpfs /tmp
      --setenv HOME /tmp --setenv XDG_CONFIG_HOME /tmp/config
      --setenv XDG_RUNTIME_DIR /tmp/runtime --setenv XDG_STATE_HOME /tmp/state
      --setenv XDG_CACHE_HOME /tmp/cache --setenv RW_PUBLIC_KIT_DIR /public
      --ro-bind "$target" /wallet-test --bind "$public" /public --chdir /tmp)
if [[ -d /etc/fonts ]]; then args+=(--ro-bind /etc/fonts /etc/fonts); fi
# rw#328: keep the case's own output; the test's panic is on stdout and was lost on a red run.
if ! output=$("${args[@]}" /wallet-test --exact --ignored "$case_name" 2>&1); then
    printf '%s\n' "$output" | tail -25 | cut -c1-240 >&2
    echo 'The public-plate GUI test exited non-zero.' >&2
    exit 1
fi
[[ $output == *"test $case_name ... ok"* && $output == *'1 passed; 0 failed'* ]] || {
    echo 'The required public-plate GUI test did not pass.' >&2
    exit 1
}
