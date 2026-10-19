#!/usr/bin/env python3
"""Draft 23 cite check: every `crates/...:L[-M]` citation in the draft-23 sections of
the UI spec resolves at mnemonic-refugium 94757414 (file exists, lines in range), and
prints each cited line so a reader can confirm it. Also checks Core RPC names at v31.1."""
import re, subprocess, sys
SPEC = "design/SPEC_ui_refugium_wallet.md"  # run from the repo root
MR = "../mnemonic-refugium"; REV = "94757414"  # a mnemonic-refugium clone beside this one
s = open(SPEC).read()
cites = list(set(re.findall(r"`(crates/[\w/.-]+\.rs):(\d+)(?:-(\d+))?`", s)))
# second form: "`file:4519`, `4521`" -> extra lines on the same file
extra = re.findall(r"`(crates/[\w/.-]+\.rs):\d+`((?:, `\d+`)+)", s)
for f, rest in extra:
    for n in re.findall(r"`(\d+)`", rest):
        cites.append((f, n, ""))
miss = 0
for f, a, b in sorted(set(cites)):
    try:
        txt = subprocess.run(["git", "-C", MR, "show", f"{REV}:{f}"], capture_output=True, text=True, check=True).stdout.split("\n")
    except subprocess.CalledProcessError:
        print(f"MISS file {f}"); miss += 1; continue
    lo = int(a); hi = int(b) if b else lo
    if hi > len(txt):
        print(f"MISS range {f}:{a}-{b}"); miss += 1; continue
    print(f"{f}:{lo}{'-'+str(hi) if b else ''}: {txt[lo-1].strip()[:150]}")
print(f"mr citations: {len(set(cites))}, misses: {miss}")
CORE = "../../bitcoin"  # a bitcoin/bitcoin clone with tag v31.1
rpcs = ["createwallet","loadwallet","listwalletdir","listwallets","importdescriptors","listdescriptors",
        "getbalances","listunspent","getwalletinfo","rescanblockchain","walletcreatefundedpsbt",
        "getreceivedbyaddress","getaddressinfo","deriveaddresses","decodepsbt","getblockchaininfo",
        "getnetworkinfo","validateaddress","getblocktemplate"]
rm = 0
for r in rpcs:
    out = subprocess.run(["git","-C",CORE,"grep","-c",f"RPCHelpMan {r}()","v31.1","--","src"],capture_output=True,text=True).stdout.strip()
    n = sum(int(x.rsplit(":",1)[1]) for x in out.split("\n") if x)
    used = s.count(f"`{r}`")
    print(f"rpc {r}: defined {n} at v31.1, cited {used} times")
    if n == 0: rm += 1
print(f"rpc misses: {rm}")
sys.exit(1 if miss or rm else 0)
