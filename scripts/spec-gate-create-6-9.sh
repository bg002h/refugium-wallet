#!/usr/bin/env bash
# spec-gate-create-6-9.sh: machine checks of the Create steps 6-9 spec (its path is the first argument, so this
# script names no docs file). It reads this repository at ae4f190, mnemonic-refugium at 3815bb4e and da1115c1, the
# coordinator at f3746d9c7, 28f29cbb0 and 783a8f658 and Coldcard's Edge firmware at 825ab7d with `git show`, so
# working trees do not matter, and the canvas boards from INPUTS.
#
# usage: scripts/spec-gate-create-6-9.sh SPEC              exit 0 = every check passed, 1 = a miss
#        scripts/spec-gate-create-6-9.sh --self-test SPEC  plants one fault per check in a copy; each must fail
# env:   MR_REPO     a mnemonic-refugium clone (default /scratch/code/shibboleth/mnemonic-refugium)
#        COORD_REPO  the coordinator checkout (default /scratch/code/shibboleth/refugium-coordinator/coordinator)
#        CC_REPO     a Coldcard firmware clone holding 825ab7d (default /scratch/code/fw-src/fw-edge)
#        INPUTS      the board copies `I:` names (default /scratch/cache/canvas-chosen-screens/project)
#
# Checks:
#  1. every cite FILE@COMMIT:Lnnn[-mmm] resolves at its allowed commit (rw ae4f190; mr: 3815bb4e or da1115c1;
#     C: f3746d9c7, 28f29cbb0 or 783a8f658; CC: 825ab7d), the lines are inside the file; every I: board exists;
#  2. every Q row of C9-13 occurs, whitespace-normalised (`\|` read as `|`), inside its cited lines;
#  3. every B row of C9-13 occurs, whitespace-normalised, in its board's text (scripts, styles and tags removed);
#  4. every T-CE / T-EX / T-HD id is defined once in C9-12, every one named is defined, every defined one is named
#     outside the table; every Q- and B- id named is defined once;
#  5. every C9-17 TRACE row has a unique name matching c69_[a-z0-9_]+ and non-empty section and rule cells;
#  6. STOP-1 … STOP-n are defined once (### in C9-18) without a gap, every one named is defined, every defined one
#     is named outside C9-18;
#  7. every test C9-16 names exists as `fn <name>(` or `fn <name><` in its file at ae4f190;
#  9. every STOP section of C9-18 holds a paragraph starting `**Ruled: `;
#  8. no fenced code block; no C9-12 text holds a hedge word (may, maybe, might, could).
#
# Does NOT check: that a text reads well or is the right decision; that a STOP's options are complete; that a TRACE
# row is achievable (the build's RED/GREEN); that C9-16 lists every test that changes; board geometry; Coldcard
# behaviour (owed to the build's fact check, C9-20 item 3).
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
export RW_REPO=$(cd "$here/.." && pwd)
export MR_REPO=${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}
export COORD_REPO=${COORD_REPO:-/scratch/code/shibboleth/refugium-coordinator/coordinator}
export CC_REPO=${CC_REPO:-/scratch/code/fw-src/fw-edge}
export INPUTS=${INPUTS:-/scratch/cache/canvas-chosen-screens/project}

check() {
python3 -I - "$1" <<'PY'
import html, os, re, subprocess, sys

text = open(sys.argv[1], encoding="utf-8").read()
RW, MR, CO, CC, INP = (os.environ[k] for k in ("RW_REPO", "MR_REPO", "COORD_REPO", "CC_REPO", "INPUTS"))
ALLOWED = {"": (RW, {"ae4f190"}), "mr:": (MR, {"3815bb4e", "da1115c1"}),
           "C:": (CO, {"f3746d9c7", "28f29cbb0", "783a8f658"}), "CC:": (CC, {"825ab7d"})}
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

cite_re = re.compile(r"(?<![\w/.:-])(mr:|C:|CC:)?([A-Za-z0-9_][A-Za-z0-9_./-]*\.[A-Za-z]+)@([0-9a-f]{7,40}):L(\d+)(?:-(\d+))?")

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

# 1. cites and boards
for m in cite_re.finditer(text):
    _, err = resolve(m)
    if err:
        fails.append("1 " + err)
for m in re.finditer(r"\bI:([A-Za-z0-9_][A-Za-z0-9_./-]*\.[A-Za-z]+)", text):
    if not os.path.isfile(os.path.join(INP, m.group(1))):
        fails.append(f"1 board missing: I:{m.group(1)}")

# 2, 3. quote rows and board rows
qb = rows(section("C9-13"))
defined_q, defined_b = {}, {}
boards = {}
for r in qb:
    if len(r) < 3:
        continue
    rid, where, quote = r[0], r[1], r[2]
    if re.fullmatch(r"Q-\d+", rid):
        defined_q[rid] = defined_q.get(rid, 0) + 1
        m = cite_re.fullmatch(where)
        if not m:
            fails.append(f"2 {rid}: cite cell is not one cite: {where}"); continue
        lines, err = resolve(m)
        if err:
            fails.append(f"2 {rid}: {err}"); continue
        if norm(quote.strip("`")) not in norm(" ".join(lines)) and norm(quote) not in norm(" ".join(lines)):
            fails.append(f"2 {rid}: quote not in {where}: {quote[:70]}")
    elif re.fullmatch(r"B-\d+", rid):
        defined_b[rid] = defined_b.get(rid, 0) + 1
        bm = re.fullmatch(r"I:(\S+)", where)
        if not bm or not os.path.isfile(os.path.join(INP, bm.group(1))):
            fails.append(f"3 {rid}: no board {where}"); continue
        f = bm.group(1)
        if f not in boards:
            t = open(os.path.join(INP, f), encoding="utf-8").read()
            t = re.sub(r"<(script|style)[^>]*>.*?</\1>", " ", t, flags=re.S)
            boards[f] = norm(html.unescape(" ".join(re.split(r"<[^>]+>", t))))
        if norm(quote) not in boards[f]:
            fails.append(f"3 {rid}: text not on {f}: {quote[:70]}")

# 4. ids
tsec = section("C9-12")
tdef = {}
for r in rows(tsec):
    if r and re.fullmatch(r"T-(CE|EX|HD)-\d+", r[0]):
        tdef[r[0]] = tdef.get(r[0], 0) + 1
for k, v in tdef.items():
    if v != 1:
        fails.append(f"4 {k} defined {v} times")
outside = text.replace(tsec, "")
for k in sorted(set(re.findall(r"\bT-(?:CE|EX|HD)-\d+\b", text))):
    if k not in tdef:
        fails.append(f"4 {k} named but not defined")
for k in tdef:
    if not re.search(r"\b" + re.escape(k) + r"\b", outside):
        fails.append(f"4 {k} defined but not named outside C9-12")
for kind, d in (("Q", defined_q), ("B", defined_b)):
    for k, v in d.items():
        if v != 1:
            fails.append(f"4 {k} defined {v} times")
    for k in sorted(set(re.findall(r"\b" + kind + r"-\d+\b", text))):
        if k not in d:
            fails.append(f"4 {k} named but not defined")

# 5. TRACE rows
names = {}
for r in rows(section("C9-17")):
    if not r or r[0] == "Row":
        continue
    if not re.fullmatch(r"c69_[a-z0-9_]+", r[0]):
        fails.append(f"5 bad TRACE name: {r[0]}")
    names[r[0]] = names.get(r[0], 0) + 1
    if len(r) < 3 or not r[1] or not r[2]:
        fails.append(f"5 {r[0]}: empty cell")
for k, v in names.items():
    if v != 1:
        fails.append(f"5 {k} appears {v} times")
if not names:
    fails.append("5 no TRACE rows")

# 6. STOPs
ssec = section("C9-18")
sdef = [int(x) for x in re.findall(r"^### STOP-(\d+)\b", ssec, re.M)]
if sorted(sdef) != list(range(1, len(sdef) + 1)) or len(set(sdef)) != len(sdef):
    fails.append(f"6 STOP headings not 1..n once each: {sdef}")
souts = text.replace(ssec, "")
for n in sorted(set(int(x) for x in re.findall(r"\bSTOP-(\d+)\b", text))):
    if n not in sdef:
        fails.append(f"6 STOP-{n} named but not defined")
for n in sdef:
    if not re.search(rf"\bSTOP-{n}\b", souts):
        fails.append(f"6 STOP-{n} not named outside C9-18")

# 9. every STOP section ends in a ruling paragraph
for part in re.split(r"(?m)^(?=### STOP-)", ssec)[1:]:
    if not re.search(r"(?m)^\*\*Ruled: ", part):
        fails.append("9 " + part.split("\n")[0].split(" ")[1] + " has no ruling paragraph")

# 7. tests that change
for r in rows(section("C9-16")):
    if not r or r[0] == "File":
        continue
    body = show(RW, "ae4f190", r[0])
    if body is None:
        fails.append(f"7 no file {r[0]} at ae4f190"); continue
    src = "\n".join(body)
    for t in [x.strip() for x in r[1].split(",")]:
        if not re.search(r"\bfn " + re.escape(t) + r"[(<]", src):
            fails.append(f"7 no fn {t} in {r[0]}")

# 8. form
if re.search(r"^\s*```", text, re.M):
    fails.append("8 fenced code block")
for r in rows(tsec):
    if r and re.fullmatch(r"T-(CE|EX|HD)-\d+", r[0]) and len(r) > 2:
        if re.search(r"\b(may|maybe|might|could)\b", r[2], re.I):
            fails.append(f"8 hedge word in {r[0]}")

for f in fails:
    print("MISS", f)
print(f"spec-gate-create-6-9: {len(fails)} miss(es)")
sys.exit(1 if fails else 0)
PY
}

if [[ "${1:-}" == "--self-test" ]]; then
    spec=$2
    tmp=$(mktemp -d "${TMPDIR:-/tmp}/c69-selftest.XXXXXX")
    trap 'rm -rf "$tmp"' EXIT
    check "$spec" >/dev/null || { echo "self-test: the spec itself fails"; exit 1; }
    planted=0; caught=0
    plant() {  # name, python replacement program on the text
        local name=$1 prog=$2
        python3 -I -c "import sys,re; t=open(sys.argv[1]).read(); $prog; open(sys.argv[2],'w').write(t)" "$spec" "$tmp/s.md"
        planted=$((planted+1))
        if check "$tmp/s.md" >/dev/null; then echo "self-test: NOT caught: $name"; else caught=$((caught+1)); echo "self-test: caught: $name"; fi
    }
    plant "1 cite commit" "t=t.replace('@ae4f190:L97','@1234567:L97',1)"
    plant "1 cite lines" "t=t.replace('@ae4f190:L97','@ae4f190:L999999',1)"
    plant "2 quote" "t=t.replace('Create step 9 when steps 6 to 9 are built, SP-22','Create step 10 when steps 6 to 9 are built',1)"
    plant "3 board text" "t=t.replace('| B-8 | I:D7-entry-links.dc.html | Every step is done.','| B-8 | I:D7-entry-links.dc.html | Every step is nearly done.',1)"
    plant "4 id undefined" "t=t.replace('Intro T-CE-01.','Intro T-CE-99.',1)"
    plant "4 id unused" "t=t.replace('Intro T-CE-01.','Intro.',1)"
    plant "5 TRACE dup" "t=t.replace('| c69_journey_bmo |','| c69_journey_preset |',1)"
    plant "6 STOP gap" "t=t.replace('### STOP-13 ','### STOP-14 ',1)"
    plant "9 STOP not ruled" "t=t.replace('**Ruled: (a) stands, no fold.** A checklist','**Open: (a) stands, no fold.** A checklist',1)"
    plant "7 test missing" "t=t.replace('| create_steps_6_to_9_disabled |','| create_steps_6_to_9_gone |',1)"
    plant "8 fence" "t=t+'\n\`\`\`\nx\n\`\`\`\n'"
    plant "8 hedge" "t=t.replace('| Engraved | author |','| Engraved, it may be | author |',1)"
    echo "self-test: $caught of $planted planted faults caught"
    [[ $caught -eq $planted ]]
    exit $?
fi

check "${1:?usage: $0 [--self-test] SPEC}"
