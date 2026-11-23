#!/usr/bin/env bash
# spec-gate-create-6-engrave.sh: machine checks of the S4 delta spec (Create step 6 becomes the engraving workflow;
# its path is the first argument, so this script names no docs file). It reads this repository at df590a4a and
# 77c2f2c9, mnemonic-refugium at 2c67cebf, mnemonic-engrave at aa1bc2db, seedhammer at 25abe8e and the coordinator at
# 0c4065bdb with `git show`, so working trees do not matter.
#
# usage: scripts/spec-gate-create-6-engrave.sh SPEC              exit 0 = every check passed, 1 = a miss
#        scripts/spec-gate-create-6-engrave.sh --self-test SPEC  plants one fault per check in a copy; each must fail
# env:   MR_REPO     a mnemonic-refugium clone (default /scratch/code/shibboleth/mnemonic-refugium)
#        ME_REPO     a mnemonic-engrave clone (default /scratch/code/shibboleth/mnemonic-engrave)
#        SH_REPO     a seedhammer clone (default /scratch/code/shibboleth/seedhammer)
#        COORD_REPO  the coordinator checkout (default /scratch/code/shibboleth/refugium-coordinator/coordinator)
#
# Checks:
#  1. every cite FILE@COMMIT:Lnnn[-mmm] resolves at its allowed commit (rw df590a4a or 77c2f2c9; mr: 2c67cebf;
#     me: aa1bc2db; sh: 25abe8e; C: 0c4065bdb) and its lines are inside the file;
#  2. every Q row of E6-12 occurs, whitespace-normalised (`\|` read as `|`), inside its cited lines;
#  3. every T-KE id is defined once in E6-11, every one named is defined, every defined one is named outside the
#     table; every Q- id named is defined once;
#  4. every E6-16 TRACE row has a unique name matching c6e_[a-z0-9_]+ and non-empty section and rule cells;
#  5. STOP-1 … STOP-n are defined once (### in E6-17) without a gap, every one named is defined, every defined one
#     is named outside E6-17, and each STOP section holds a line starting `- Recommendation`;
#  6. every test or helper E6-15 names exists as `fn <name>(` or `fn <name><` in its file at 77c2f2c9;
#  7. no fenced code block; no E6-11 text holds a hedge word (may, maybe, might, could).
#
# Does NOT check: that a text reads well or is the right decision; that a STOP's options are complete; that a TRACE
# row is achievable (the build's RED/GREEN); that E6-15 lists every test that changes; that the fork, S1, S1b or S3
# behaves as E6-10 says; the measured packer counts (they come from the S4 report's run, not from this gate).
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
export RW_REPO=$(cd "$here/.." && pwd)
export MR_REPO=${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}
export ME_REPO=${ME_REPO:-/scratch/code/shibboleth/mnemonic-engrave}
export SH_REPO=${SH_REPO:-/scratch/code/shibboleth/seedhammer}
export COORD_REPO=${COORD_REPO:-/scratch/code/shibboleth/refugium-coordinator/coordinator}

check() {
python3 -I - "$1" <<'PYEND'
import os, re, subprocess, sys

text = open(sys.argv[1], encoding="utf-8").read()
RW, MR, ME, SH, CO = (os.environ[k] for k in ("RW_REPO", "MR_REPO", "ME_REPO", "SH_REPO", "COORD_REPO"))
ALLOWED = {"": (RW, {"df590a4a", "77c2f2c9"}), "mr:": (MR, {"2c67cebf"}), "me:": (ME, {"aa1bc2db"}),
           "sh:": (SH, {"25abe8e"}), "C:": (CO, {"0c4065bdb"})}
fails, cache = [], {}

def show(repo, commit, path):
    key = (repo, commit, path)
    if key not in cache:
        p = ("./" + path) if repo == CO else path
        r = subprocess.run(["git", "-C", repo, "show", f"{commit}:{p}"], capture_output=True, text=True)
        cache[key] = r.stdout.split("\n") if r.returncode == 0 else None
    return cache[key]

def norm(s):
    return " ".join(s.replace("\\|", "|").split())

def section(name):
    m = re.search(r"^## " + re.escape(name) + r"\b.*?$(.*?)(?=^## |\Z)", text, re.M | re.S)
    return m.group(1) if m else ""

def rows(sec):
    out = []
    for ln in sec.split("\n"):
        if ln.startswith("| ") and not ln.startswith("|---"):
            out.append([c.strip() for c in re.split(r"(?<!\\)\|", ln)[1:-1]])
    return out

cite_re = re.compile(r"(?<![\w/.:-])(mr:|me:|sh:|C:)?([A-Za-z0-9_][A-Za-z0-9_./-]*\.[A-Za-z]+)@([0-9a-f]{7,40}):L(\d+)(?:-(\d+))?")

def resolve(m):
    pre = m.group(1) or ""
    repo, ok = ALLOWED[pre]
    if m.group(3) not in ok:
        return None, f"cite at an unexpected commit: {m.group(0)}"
    body = show(repo, m.group(3), m.group(2))
    if body is None:
        return None, f"cite file missing at its commit: {m.group(0)}"
    n = len(body) - (1 if body and body[-1] == "" else 0)
    a, b = int(m.group(4)), int(m.group(5) or m.group(4))
    if not (1 <= a <= b <= n):
        return None, f"cite lines outside the file ({n} lines): {m.group(0)}"
    return body[a - 1:b], None

# 1. cites
for m in cite_re.finditer(text):
    _, err = resolve(m)
    if err:
        fails.append("1 " + err)

# 2. quote rows
defined_q = {}
for r in rows(section("E6-12")):
    if len(r) < 3 or not re.fullmatch(r"Q-\d+", r[0]):
        continue
    rid, where, quote = r[0], r[1], r[2]
    defined_q[rid] = defined_q.get(rid, 0) + 1
    m = cite_re.fullmatch(where)
    if not m:
        fails.append(f"2 {rid}: cite cell is not one cite: {where}"); continue
    lines, err = resolve(m)
    if err:
        fails.append(f"2 {rid}: {err}"); continue
    if norm(quote) not in norm(" ".join(lines)):
        fails.append(f"2 {rid}: quote not in {where}: {quote[:70]}")

# 3. ids
tsec = section("E6-11")
tdef = {}
for r in rows(tsec):
    if r and re.fullmatch(r"T-KE-\d+", r[0]):
        tdef[r[0]] = tdef.get(r[0], 0) + 1
for k, v in tdef.items():
    if v != 1:
        fails.append(f"3 {k} defined {v} times")
outside = text.replace(tsec, "")
for k in sorted(set(re.findall(r"\bT-KE-\d+\b", text))):
    if k not in tdef:
        fails.append(f"3 {k} named but not defined")
for k in tdef:
    if not re.search(r"\b" + re.escape(k) + r"\b", outside):
        fails.append(f"3 {k} defined but not named outside E6-11")
for k, v in defined_q.items():
    if v != 1:
        fails.append(f"3 {k} defined {v} times")
for k in sorted(set(re.findall(r"\bQ-\d+\b", text))):
    if k not in defined_q:
        fails.append(f"3 {k} named but not defined")

# 4. TRACE rows
names = {}
for r in rows(section("E6-16")):
    if not r or r[0] == "Row":
        continue
    if not re.fullmatch(r"c6e_[a-z0-9_]+", r[0]):
        fails.append(f"4 bad TRACE name: {r[0]}")
    names[r[0]] = names.get(r[0], 0) + 1
    if len(r) < 3 or not r[1] or not r[2]:
        fails.append(f"4 {r[0]}: empty cell")
for k, v in names.items():
    if v != 1:
        fails.append(f"4 {k} appears {v} times")
if not names:
    fails.append("4 no TRACE rows")

# 5. STOPs
ssec = section("E6-17")
sdef = [int(x) for x in re.findall(r"^### STOP-(\d+)\b", ssec, re.M)]
if sorted(sdef) != list(range(1, len(sdef) + 1)) or len(set(sdef)) != len(sdef):
    fails.append(f"5 STOP headings not 1..n once each: {sdef}")
souts = text.replace(ssec, "")
for n in sorted(set(int(x) for x in re.findall(r"\bSTOP-(\d+)\b", text))):
    if n not in sdef:
        fails.append(f"5 STOP-{n} named but not defined")
for n in sdef:
    if not re.search(rf"\bSTOP-{n}\b", souts):
        fails.append(f"5 STOP-{n} not named outside E6-17")
for part in re.split(r"(?m)^(?=### STOP-)", ssec)[1:]:
    if not re.search(r"(?m)^- Recommendation", part):
        fails.append("5 " + part.split("\n")[0].split(" ")[1] + " has no recommendation")

# 6. tests that change
for r in rows(section("E6-15")):
    if not r or r[0] == "File":
        continue
    body = show(RW, "77c2f2c9", r[0])
    if body is None:
        fails.append(f"6 no file {r[0]} at 77c2f2c9"); continue
    src = "\n".join(body)
    for t in [x.strip() for x in r[1].split(",")]:
        if not re.search(r"\bfn " + re.escape(t) + r"[(<]", src):
            fails.append(f"6 no fn {t} in {r[0]}")

# 7. form
if re.search(r"^\s*```", text, re.M):
    fails.append("7 fenced code block")
for r in rows(tsec):
    if r and re.fullmatch(r"T-KE-\d+", r[0]) and len(r) > 2:
        if re.search(r"\b(may|maybe|might|could)\b", r[2], re.I):
            fails.append(f"7 hedge word in {r[0]}")

for f in fails:
    print("MISS", f)
print(f"spec-gate-create-6-engrave: {len(fails)} miss(es)")
sys.exit(1 if fails else 0)
PYEND
}

if [[ "${1:-}" == "--self-test" ]]; then
    spec=$2
    tmp=$(mktemp -d "${TMPDIR:-/tmp}/c6e-selftest.XXXXXX")
    trap 'rm -rf "$tmp"' EXIT
    check "$spec" >/dev/null || { echo "self-test: the spec itself fails"; exit 1; }
    planted=0; caught=0
    plant() {  # name, python replacement program on the text
        local name=$1 prog=$2
        python3 -I -c "import sys,re; t=open(sys.argv[1]).read(); t0=t; $prog; assert t != t0, 'plant changed nothing'; open(sys.argv[2],'w').write(t)" "$spec" "$tmp/s.md" || { echo "self-test: plant failed: $name"; exit 1; }
        planted=$((planted+1))
        if check "$tmp/s.md" >/dev/null; then echo "self-test: NOT caught: $name"; else caught=$((caught+1)); echo "self-test: caught: $name"; fi
    }
    plant "1 cite commit" "t=t.replace('@df590a4a:L64','@1234567:L64',1)"
    plant "1 cite lines" "t=t.replace('@df590a4a:L64','@df590a4a:L999999',1)"
    plant "2 quote" "t=t.replace('Sealed Payload stays frozen. |','Sealed Payload stays thawed. |',1)"
    plant "3 id undefined" "t=t.replace('Intro T-KE-01.','Intro T-KE-99.',1)"
    plant "3 id unused" "t=t.replace('or T-KE-07 when the kit','or its holder when the kit',1)"
    plant "3 Q undefined" "t=t.replace('(Q-28)','(Q-99)',1)"
    plant "4 TRACE dup" "t=t.replace('| c6e_seed_rows_bmo |','| c6e_seed_rows_preset |',1)"
    plant "5 STOP gap" "t=t.replace('### STOP-1 ','### STOP-2 ',1)"
    plant "5 STOP no recommendation" "t=t.replace('- Recommendation (a). This spec','- Advice (a). This spec',1)"
    plant "6 test missing" "t=t.replace('| c69_engrave_list |','| c69_engrave_gone |',1)"
    plant "7 fence" "t=t+'\n\`\`\`\nx\n\`\`\`\n'"
    plant "7 hedge" "t=t.replace('| Seed plates (MS1) |','| Seed plates (MS1) may be |',1)"
    echo "self-test: $caught of $planted planted faults caught"
    [[ $caught -eq $planted ]]
    exit $?
fi

check "${1:?usage: $0 [--self-test] SPEC}"
