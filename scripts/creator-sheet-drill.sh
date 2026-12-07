#!/usr/bin/env bash
# Linux. Generate a public signet test wallet, photograph the rendered frame,
# recover it in a new process, and import its verified public kit in Restore.
set -euo pipefail
wallet=$(cd -- "$(dirname -- "$0")/.." && pwd)
helper=$(cd -- "${MR_SOURCE:-$wallet/../mnemonic-refugium}" && pwd)
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
export MR_SITTING_TEST_CREATOR_PNG="$work/creator.png"
export MR_SITTING_TEST_CREATOR_BATCH="$work/scans.txt"
export MR_SITTING_TEST_HOLDER_BATCH="$work/holder.txt"
export MR_SITTING_TEST_HOLDER_PNG="$work/holder.png"
export MR_CREATOR_TEST_PUBLIC_KIT="$work/public.txt"
(
    cd "$helper"
    if [[ -n ${MR_HELPER_TARGET:-} ]]; then export CARGO_TARGET_DIR="$MR_HELPER_TARGET"; fi
    cargo test --locked -p mr-sitting --bin mr-sitting creator_photo_rebuilds
    cargo test --locked -p mr-sitting --bin mr-sitting holder_scan_and_photo
)
test -s "$MR_SITTING_TEST_CREATOR_PNG"
if [[ -z ${MR_SITTING:-} ]]; then
    (cd "$helper" && cargo build --locked --bin mr-sitting)
    target=$(cd "$helper" && cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
    MR_SITTING="$target/debug/mr-sitting"
fi
export MR_SITTING
python3 - <<'PY'
import os
import re
from pathlib import Path
import pexpect

photo = os.environ["MR_SITTING_TEST_CREATOR_PNG"]
public = Path(os.environ["MR_CREATOR_TEST_PUBLIC_KIT"])

def recover(root_password, expected, status):
    cmd = pexpect.spawn(os.environ["MR_SITTING"], [
        "restore-sheet", "--photo", photo, "--network", "signet", "--public-out", str(public)
    ], encoding="utf-8", timeout=120)
    answers = ["", root_password, "public test independent passphrase"]
    while True:
        i = cmd.expect(["press Enter to go on", "Passphrase for root 1", "Passphrase for key C", expected, pexpect.EOF])
        if i == 4:
            raise RuntimeError(f"Helper stopped early: {cmd.before}")
        if i == 3:
            break
        cmd.sendline(answers[i])
    cmd.expect(pexpect.EOF)
    cmd.close()
    assert cmd.exitstatus == status, (cmd.exitstatus, status)

recover("wrong fixture password", "did not reproduce", 2)
assert not public.exists()
recover("public test root passphrase", "Creator recovery sheet verified", 0)
original = public.read_bytes()
recover("public test root passphrase", "Could not create the public kit", 32)
assert public.read_bytes() == original and public.stat().st_mode & 0o077 == 0

# Use one scanner burst, including the newlines inside manifest records.
# An incomplete submit must preserve the buffer and ask for missing records.
scanned = public.with_name("scanner-kit.txt")
records = Path(os.environ["MR_SITTING_TEST_CREATOR_BATCH"]).read_text()
seed = next(s for s in records.splitlines() if s.startswith("ms1"))
p = pexpect.spawn(os.environ["MR_SITTING"], [
    "restore-sheet", "--scan", "--network", "signet", "--public-out", str(scanned)
], encoding="utf-8", timeout=120)
while p.expect(["press Enter to go on", "Ctrl-D checks the batch"]) == 0:
    p.sendline()
p.send(seed + "\r\n" + "\x04")
p.expect("Scan the recovery metadata QRs too")
# The original first scan stays in the editor. An extra scan is harmless.
p.send(records.replace("\n", "\r\n") + "\r\n")
# The operator submits explicitly when the scanner has finished.
p.expect(re.escape(str(len(seed)+2 + len(records) + records.count("\n") + 2)) + r" bytes collected")
p.sendcontrol("d")
p.expect("Passphrase for root 1")
p.sendline("public test root passphrase")
p.expect("Passphrase for key C")
p.sendline("public test independent passphrase")
p.expect("Creator recovery sheet verified")
p.expect(pexpect.EOF)
p.close()
assert p.exitstatus == 0 and scanned.read_bytes() == original

# Holder kits have their own recovery path and ask for that holder's password.
holder_kits=[]
for source in ("photo","scan"):
    output = public.with_name("holder-kit-" + source)
    args = ["restore-sheet","--holder","--network","signet","--public-out",str(output)]
    args += ["--photo", os.environ["MR_SITTING_TEST_HOLDER_PNG"]] if source=="photo" else ["--scan"]
    p = pexpect.spawn(os.environ["MR_SITTING"],args,encoding="utf-8",timeout=120)
    while True:
        i=p.expect(["press Enter to go on","Ctrl-D checks the batch","Passphrase for key C","Holder packet read",pexpect.EOF])
        if i==0:
            p.sendline()
        elif i==1:
            p.send(Path(os.environ["MR_SITTING_TEST_HOLDER_BATCH"]).read_text() + "\r\x04")
        elif i==2:
            p.sendline("public test independent passphrase")
        elif i==3:
            break
        else:
            raise RuntimeError(f"Holder recovery failed: {p.before}")
    p.expect(pexpect.EOF)
    p.close()
    assert p.exitstatus == 0
    holder_kits.append(output.read_bytes())
assert holder_kits[0] == holder_kits[1] and holder_kits[0] != original
PY
cd "$wallet"
cargo test --locked -p refugium-view --test restore_check restore_creator_photo_public_kit -- --ignored --exact
