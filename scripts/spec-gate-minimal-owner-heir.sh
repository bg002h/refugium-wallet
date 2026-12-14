#!/usr/bin/env bash
# spec-gate-minimal-owner-heir.sh: machine checks for design/SPEC_minimal_owner_heir.md.
#
# Checks:
#   1. Every cite `<repo>:<path>:<line>[-<last>]@<sha>` resolves: the file exists at that sha
#      (`git cat-file -e`) and has at least <last> lines. repo rw = this repo; mr = $MR_REPO;
#      co = $CO_REPO. `@WT` means the file on disk in that repo's working tree.
#   2. Every `> Instruction:` line has at most 20 words (`wc -w`) after each <fill> is replaced by
#      its longest value from the FILLS table below; an unknown fill fails.
#   3. No `> Instruction:`, `> Shows:` or `> Printed:` line holds a 10-digit number (a Unix time).
#   4. Every row of section 9 ("Tests that change") carries at least one cite (so check 1 covers it).
#   5. Every TRACE row of section 11 has a unique id (R-n, M-n) and a unique `moh_` name.
#   6. No "provisional" mark and no "[STOP" bracket is left anywhere (every STOP is ruled).
#   7. Every `> Shows:` or `> Printed:` line that says "passphrase guesses" names its remedy
#      ("Use a long passphrase"), per the standing rule that a warning names the next step.
#   8. The ids R-n and M-n of section 11 run 1..n with no gap.
#   9. No phrase the journey walk retired is left: a kit page is "made" (shown or printed), never
#      "printed and checked" or "printed, not read back"; no "Open <path>" viewer instruction.
#
# NOT covered: that a cited line says what the spec says of it; text that is not a `>` line
# (button labels, More texts, prose); TRACE row names against real tests; pictures; screen order
# against the code; cites written as a bare `:<line>` continuation after a full cite.
#
# Usage: scripts/spec-gate-minimal-owner-heir.sh   (SPEC=<file> to check another copy)
# Exit 0 when every check passes, 1 otherwise.
set -u
here=$(cd "$(dirname "$0")/.." && pwd)
SPEC=${SPEC:-$here/design/SPEC_minimal_owner_heir.md}
MR_REPO=${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}
CO_REPO=${CO_REPO:-/scratch/code/shibboleth/refugium-coordinator}
export SPEC MR_REPO CO_REPO RW_REPO="$here"
exec python3 -I - <<'PY'
import os, re, subprocess, sys

spec = os.environ["SPEC"]
repos = {"rw": os.environ["RW_REPO"], "mr": os.environ["MR_REPO"], "co": os.environ["CO_REPO"]}
FILLS = {  # longest value each fill takes, for the word count
    "<owner>": "Owner", "<heir>": "Heir", "<fp>": "0a1b2c3d", "<height>": "1,234,567",
    "<date>": "13 December 2026", "<k>": "3", "<n>": "10,000", "<lock>": "1,260,000",
    "<path>": "/run/ram/x.html", "<form>": "steel", "<kit>": "Heir's kit",
    "<refuge>": "Family Refugium", "<set id>": "0123456789abcdef",
    "<xxxx xxxx xxxx xxxx>": "ab12 cd34 ef56 0789", "<L>": "C",
}
text = open(spec, encoding="utf-8").read().splitlines()
fails = 0
cites = 0
cite_re = re.compile(r"\b(rw|mr|co):([A-Za-z0-9_./-]+):(\d+)(?:-(\d+))?@([0-9a-f]{7,40}|WT)\b")
cache = {}
for n, line in enumerate(text, 1):
    for m in cite_re.finditer(line):
        cites += 1
        repo, path, first, last, sha = m.groups()
        last = int(last or first)
        key = (repo, path, sha)
        if key not in cache:
            root = repos[repo]
            if sha == "WT":
                p = os.path.join(root, path)
                cache[key] = open(p, encoding="utf-8").read().count("\n") if os.path.isfile(p) else None
            else:
                r = subprocess.run(["git", "-C", root, "show", f"{sha}:{path}"], capture_output=True)
                cache[key] = r.stdout.count(b"\n") if r.returncode == 0 else None
        have = cache[key]
        if have is None:
            print(f"FAIL cite L{n}: {m.group(0)}: no such file at {sha}"); fails += 1
        elif have < last:
            print(f"FAIL cite L{n}: {m.group(0)}: file has {have} lines"); fails += 1
words = 0
for n, line in enumerate(text, 1):
    s = line.strip()
    if s.startswith("> Instruction:"):
        body = s[len("> Instruction:"):]
        for k, v in FILLS.items():
            body = body.replace(k, v)
        unknown = re.findall(r"<[^>]+>", body)
        if unknown:
            print(f"FAIL words L{n}: unknown fill {unknown}"); fails += 1
        c = len(body.split())
        words += 1
        print(f"words L{n}: {c}")
        if c > 20:
            print(f"FAIL words L{n}: {c} > 20: {body.strip()}"); fails += 1
    if s.startswith("> Instruction:") or s.startswith("> Shows:") or s.startswith("> Printed:"):
        if re.search(r"(?<![0-9,])[0-9]{10}(?![0-9,])", s):
            print(f"FAIL unixtime L{n}: {s}"); fails += 1
in9 = False
rows9 = 0
for n, line in enumerate(text, 1):
    if line.startswith("## "):
        in9 = line.startswith("## 9.")
    elif in9 and re.match(r"\| T\d+ ", line):
        rows9 += 1
        if not cite_re.search(line):
            print(f"FAIL tests L{n}: section 9 row without a cite"); fails += 1
in11 = False
ids, names = {}, {}
for n, line in enumerate(text, 1):
    if line.startswith("## "):
        in11 = line.startswith("## 11.")
    elif in11:
        m = re.match(r"\| [^|]+ \| ([RM]-\d+) `([a-z][a-z0-9_]+)` \|", line)
        if m:
            for kind, val, seen in (("id", m.group(1), ids), ("name", m.group(2), names)):
                if val in seen:
                    print(f"FAIL trace L{n}: duplicate {kind} {val} (first at L{seen[val]})"); fails += 1
                else:
                    seen[val] = n
for n, line in enumerate(text, 1):
    if re.search(r"provisional|\[STOP", line, re.I):
        print(f"FAIL provisional L{n}: {line.strip()[:80]}"); fails += 1
for n, line in enumerate(text, 1):
    s = line.strip()
    if (s.startswith("> Shows:") or s.startswith("> Printed:")) and "passphrase guesses" in s \
            and "Use a long passphrase" not in s:
        print(f"FAIL remedy L{n}: a passphrase warning names no remedy: {s[:80]}"); fails += 1
STALE = ("printed and checked", "printed, not read back", "Open <path> in")
for n, line in enumerate(text, 1):
    low = line.lower()
    for ph in STALE:
        if ph.lower() in low:
            print(f"FAIL stale L{n}: retired phrase {ph!r}: {line.strip()[:80]}"); fails += 1
for letter in "RM":
    nums = sorted(int(i.split("-")[1]) for i in ids if i.startswith(letter + "-"))
    if nums != list(range(1, len(nums) + 1)):
        print(f"FAIL ids: {letter}-n ids are not 1..{len(nums)}: {nums}"); fails += 1
print(f"trace_rows={len(ids)}")
print(f"cites={cites} instruction_lines={words} section9_rows={rows9} fails={fails}")
print("NOT covered: cited text vs the spec's claim; non-'>' text; TRACE names vs tests; pictures; order vs code; bare ':<line>' continuations.")
sys.exit(1 if fails else 0)
PY
