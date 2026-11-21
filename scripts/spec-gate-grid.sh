#!/usr/bin/env bash
# spec-gate-grid.sh: machine checks of the grid spec (the dashboard's grid body; its path is
# the first argument, so this script names no docs file: ci/code-docs-check.sh). It reads this
# repository at 38ad064 and 5ce5f3a7 (rw#140's erratum; and the mr-gui rules branch at 3617b94), mnemonic-refugium at
# 3815bb4e and the coordinator at 28f29cbb0, 0bf321ec6, 6083f2c5f, 12908cad5, d36049a80, d54ac039a, 3e77615a1, 7d86a96dd, a0d75c028, 56ecb7ecb and 2513b5a1a with `git show`, so working trees do not matter.
#
# usage: scripts/spec-gate-grid.sh SPEC              exit 0 = every check passed, 1 = a miss
#        scripts/spec-gate-grid.sh --self-test SPEC  plants one fault per check in a copy;
#                                                    each must fail
# env:   MR_REPO      a mnemonic-refugium clone holding 3815bb4e
#                     (default /scratch/code/shibboleth/mnemonic-refugium)
#        COORD_REPO   the refugium-coordinator checkout holding 28f29cbb0
#                     (default /scratch/code/shibboleth/refugium-coordinator/coordinator)
#        INPUTS       the board copies the `I:` cites name (default /scratch/cache/grid-spec-inputs)
#
# Checks:
#  1. every cite FILE@COMMIT:Lnnn[-mmm] resolves: rw cites at 38ad064, 5ce5f3a7 or 3617b94, `mr:` cites at
#     3815bb4e, `C:` cites at 28f29cbb0, 0bf321ec6, 6083f2c5f, 12908cad5, d36049a80, d54ac039a, 3e77615a1, 7d86a96dd, a0d75c028, 56ecb7ecb or 2513b5a1a; no other commit; the file exists there and the lines are
#     inside it; every `I:` board path exists under INPUTS;
#  2. every GR-19 quote row occurs, whitespace-normalised (`\|` read as `|`), inside its cited
#     lines; and every rw quote at 38ad064 or 5ce5f3a7 still occurs in the same file at origin/main;
#  3. every T-GR id is defined once in GR-18's table, every T-GR id the text names is defined,
#     every defined T-GR id is named outside the table; every parent id (T-DB-, T-WS-, T-RC-,
#     T-NV-, ...) the spec names is defined in the parent spec (GR-0's Parent line) at 38ad064;
#     every Q- id is defined once in GR-19 and every Q- id named is defined;
#  4. every GR-23 TRACE row has a unique name matching grid_[a-z0-9_]+ and non-empty rule and
#     expected cells;
#  5. STOP-G1 … STOP-Gn are each defined once (### heading in GR-25), numbered without a gap,
#     every STOP-G the text names is defined, every defined one is named outside its section;
#  5b. every STOP section opens with RULED or OPEN; a RULED one cites its ruling
#     (C:...@0bf321ec6:Lnn, @6083f2c5f:Lnn, @12908cad5:Lnn, @d36049a80:Lnn or @d54ac039a:Lnn);
#  6. errata E-G1 … E-Gn are defined once in GR-20, without a gap, and every E-G named is defined;
#  7. the spec has no fenced code block, and no GR-18 text holds a hedge word
#     (may, maybe, might, could);
#  8. no "(epoch 0 in mr)" follows a Roman numeral (the first epoch is Origin; pass 2 I1).
#
# Does NOT check: that a text reads well or is the right decision; that a ruling says what the
# spec says it says (only GR-19's quoted ruling lines are matched); that a TRACE row's expected
# value is achievable (the build's RED/GREEN); that the Inputs, Board and Rulings tables of the
# author report are complete; board geometry (px values are read off the boards by hand); that
# GR-22's list of changing tests is complete (made by `git grep` at 38ad064); mr behaviour.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/.." && pwd)
export RW_REPO="$root"
export MR_REPO=${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}
export COORD_REPO=${COORD_REPO:-/scratch/code/shibboleth/refugium-coordinator/coordinator}
export INPUTS=${INPUTS:-/scratch/cache/grid-spec-inputs}

check() {
python3 -I - "$1" <<'PY'
import os, re, subprocess, sys

spec_path = sys.argv[1]
text = open(spec_path, encoding="utf-8").read()
lines = text.split("\n")
RW, MR, CO, INP = (os.environ[k] for k in ("RW_REPO", "MR_REPO", "COORD_REPO", "INPUTS"))
RW_COMMITS = {"38ad064", "3617b94", "5ce5f3a7"}
CO_COMMITS = {"28f29cbb0", "0bf321ec6", "6083f2c5f", "12908cad5", "d36049a80", "d54ac039a", "3e77615a1", "7d86a96dd", "a0d75c028", "56ecb7ecb", "2513b5a1a"}  # rulings; Brian's 2026-11-19 STOP rulings; fold 2 rulings (STOP-G11, variant marks, rings); fold 3 rulings (canvas review, grid keys); fold 4 rulings (STOP-G12, drag and scroll texts, time format); fold 6 rulings (review r3 I-2: tags by kind, Move now); erratum fold (V3 shelves, drop the 2nd pill: ruled in the coordinator brief); fold 7 (variant-only arrival banner: the architect report and the brief recording the ruling); fold 8 (two stacked arrival banners: the brief recording Brian's rulings)
fails = []
cache = {}

def show(repo, commit, path):
    key = (repo, commit, path)
    if key not in cache:
        spec_path_in_repo = ("./" + path) if repo == CO else path
        r = subprocess.run(["git", "-C", repo, "show", f"{commit}:{spec_path_in_repo}"],
                           capture_output=True, text=True)
        cache[key] = r.stdout.split("\n") if r.returncode == 0 else None
    return cache[key]

def norm(s):
    return " ".join(s.replace("\\|", "|").split())

def section(name):
    # text of section "## <name> ..." up to the next "## "
    m = re.search(r"^## " + re.escape(name) + r"\b.*?$(.*?)(?=^## |\Z)", text, re.M | re.S)
    return m.group(1) if m else ""

def table_rows(sec):
    rows = []
    for ln in sec.split("\n"):
        if ln.startswith("| ") and not ln.startswith("|---"):
            cells = [c.strip() for c in re.split(r"(?<!\\)\|", ln)[1:-1]]
            rows.append(cells)
    return rows

# 1. cites
cite_re = re.compile(r"(?<![\w/.:-])(mr:|C:)?([A-Za-z0-9_][A-Za-z0-9_./-]*\.[A-Za-z]+)@([0-9a-f]{7,40}):L(\d+)(?:-(\d+))?")
cites = []
for m in cite_re.finditer(text):
    pre, path, commit, a, b = m.group(1), m.group(2), m.group(3), int(m.group(4)), int(m.group(5) or m.group(4))
    if pre == "mr:":
        repo, ok = MR, commit == "3815bb4e"
    elif pre == "C:":
        repo, ok = CO, commit in CO_COMMITS
    else:
        repo, ok = RW, commit in RW_COMMITS
    if not ok:
        fails.append(f"1 cite at an unexpected commit: {m.group(0)}"); continue
    body = show(repo, commit, path)
    if body is None:
        fails.append(f"1 cite file missing at its commit: {m.group(0)}"); continue
    n = len(body) - (1 if body and body[-1] == "" else 0)
    if not (1 <= a <= b <= n):
        fails.append(f"1 cite lines outside the file ({n} lines): {m.group(0)}"); continue
    cites.append(m.group(0))
for m in re.finditer(r"\bI:([A-Za-z0-9_][A-Za-z0-9_./-]*\.[A-Za-z]+)", text):
    if not os.path.isfile(os.path.join(INP, m.group(1))):
        fails.append(f"1 board path missing: I:{m.group(1)}")

# 2. quote rows
qrows = [r for r in table_rows(section("GR-19")) if r and re.fullmatch(r"Q-\d+", r[0])]
qdef = {}
for r in qrows:
    qid, cite, quote = r[0], r[1], r[2]
    qdef[qid] = qdef.get(qid, 0) + 1
    m = cite_re.fullmatch(cite)
    if not m:
        fails.append(f"2 {qid}: bad cite {cite}"); continue
    pre, path, commit, a, b = m.group(1), m.group(2), m.group(3), int(m.group(4)), int(m.group(5) or m.group(4))
    repo = MR if pre == "mr:" else CO if pre == "C:" else RW
    body = show(repo, commit, path)
    if body is None:
        fails.append(f"2 {qid}: file missing"); continue
    got = norm(" ".join(body[a - 1:b]))
    if norm(quote) not in got:
        fails.append(f"2 {qid}: quote not in {cite}: {quote!r}")
    if pre is None and commit in ("38ad064", "5ce5f3a7"):
        main = show(RW, "origin/main", path)
        if main is None or norm(quote) not in norm(" ".join(main)):
            fails.append(f"2 {qid}: quote no longer in {path} at origin/main")

# 3. ids
trows = [r for r in table_rows(section("GR-18")) if r and re.fullmatch(r"T-GR-\d+", r[0])]
tdef = {}
for r in trows:
    tdef[r[0]] = tdef.get(r[0], 0) + 1
for k, v in tdef.items():
    if v != 1:
        fails.append(f"3 {k} defined {v} times")
table18 = section("GR-18")
outside = text.replace(table18, "")
for k in sorted(set(re.findall(r"T-GR-\d+", text))):
    if k not in tdef:
        fails.append(f"3 {k} named but not defined")
for k in tdef:
    if not re.search(re.escape(k) + r"\b", outside):
        fails.append(f"3 {k} defined but never named outside GR-18")
pm = re.search(r"^- Parent: (\S+\.md) binds", text, re.M)
parent_path = pm.group(1) if pm else ""
parent = (show(RW, "38ad064", parent_path) if parent_path else None) or []
if not parent:
    fails.append("3 the parent spec named on GR-0's Parent line is missing at 38ad064")
pdef = set(re.findall(r"^\| (T-[A-Z]{2}-\d+) \|", "\n".join(parent), re.M))
for k in sorted(set(re.findall(r"\bT-(?!GR-)[A-Z]{2}-\d+", text))):
    if k not in pdef:
        fails.append(f"3 parent id {k} not defined in the parent spec at 38ad064")
for k, v in qdef.items():
    if v != 1:
        fails.append(f"3 {k} defined {v} times")
for k in sorted(set(re.findall(r"\bQ-\d+\b", text))):
    if k not in qdef:
        fails.append(f"3 {k} named but not defined")

# 4. TRACE rows
names = {}
for r in table_rows(section("GR-23")):
    if not r or r[0] == "name":
        continue
    if not re.fullmatch(r"grid_[a-z0-9_]+", r[0]):
        fails.append(f"4 bad TRACE name {r[0]!r}"); continue
    names[r[0]] = names.get(r[0], 0) + 1
    if len(r) < 3 or not r[1] or not r[2]:
        fails.append(f"4 {r[0]}: empty rule or expected")
for k, v in names.items():
    if v != 1:
        fails.append(f"4 TRACE name {k} appears {v} times")
if not names:
    fails.append("4 no TRACE rows")

# 5. STOPs
heads = re.findall(r"^### (STOP-G\d+)\b", text, re.M)
nums = [int(h[6:]) for h in heads]
if nums != list(range(1, len(nums) + 1)):
    fails.append(f"5 STOP headings not 1..n once each: {heads}")
for k in sorted(set(re.findall(r"STOP-G\d+", text))):
    if k not in heads:
        fails.append(f"5 {k} named but not defined")
stops_sec = section("GR-25")
rest = text.replace(stops_sec, "")
for k in heads:
    if not re.search(re.escape(k) + r"\b", rest):
        fails.append(f"5 {k} defined but never named outside GR-25")

# 5b. STOP states
for m in re.finditer(r"^### (STOP-G\d+)\b[^\n]*\n(.*?)(?=^### |^## |\Z)", stops_sec, re.M | re.S):
    body = m.group(2).strip()
    if not re.match(r"(RULED|OPEN)\b", body):
        fails.append(f"5b {m.group(1)} does not open with RULED or OPEN")
    elif body.startswith("RULED") and not re.search(r"@(0bf321ec6|6083f2c5f|12908cad5|d36049a80|d54ac039a):L\d+", body.split("\n")[0]):
        fails.append(f"5b {m.group(1)} is RULED without a ruling cite on its first line")

# 6. errata
eheads = re.findall(r"^- \*\*(E-G\d+)\*\*", section("GR-20"), re.M)
enums = [int(h[3:]) for h in eheads]
if enums != list(range(1, len(enums) + 1)):
    fails.append(f"6 errata not E-G1..n once each: {eheads}")
for k in sorted(set(re.findall(r"\bE-G\d+\b", text))):
    if k not in eheads:
        fails.append(f"6 {k} named but not defined")

# 7. fences and hedge words
if re.search(r"^\s*(```|~~~)", text, re.M):
    fails.append("7 fenced code block")
for r in trows:
    if len(r) > 2 and re.search(r"\b(may|maybe|might|could)\b", r[2], re.I):
        fails.append(f"7 hedge word in {r[0]}: {r[2]!r}")

# 8. Origin gloss
if re.search(r"\b[IVXL]+ \(epoch 0 in mr\)", text):
    fails.append("8 a Roman numeral glossed as epoch 0")

for f in fails:
    print("FAIL", f)
print(f"spec-gate-grid: {len(cites)} cites, {len(qrows)} quote rows, {len(tdef)} texts, "
      f"{len(names)} TRACE rows, {len(heads)} STOPs, {len(eheads)} errata; "
      f"{'PASS' if not fails else str(len(fails)) + ' FAIL'}")
sys.exit(1 if fails else 0)
PY
}

if [ "${1:-}" = "--self-test" ]; then
  spec=$2
  scratch=$(mktemp -d "${root}/.gate-selftest.XXXXXX")
  trap 'rm -rf "$scratch"' EXIT
  check "$spec" >/dev/null || { echo "self-test: the unplanted spec fails; fix it first" >&2; exit 2; }
  plant() { # name, python expression on s
    local name=$1 expr=$2
    python3 -I -c "import sys,re; s=open(sys.argv[1]).read(); s2=$expr; assert s2!=s, 'plant changed nothing'; open(sys.argv[2],'w').write(s2)" "$spec" "$scratch/$name.md"
    if check "$scratch/$name.md" > "$scratch/$name.out"; then
      echo "self-test: planted fault '$name' was NOT caught"; return 1
    fi
    echo "self-test: '$name' caught: $(grep -m1 '^FAIL' "$scratch/$name.out")"
  }
  bad=0
  plant cite-range "s.replace('format.rs@38ad064:L147', 'format.rs@38ad064:L99147', 1)" || bad=1
  plant cite-commit "s.replace('theme.slint@38ad064:L32', 'theme.slint@0000000:L32', 1)" || bad=1
  plant board-path "s.replace('I:canvas-DSKMYG9xNuziAEyHxrMJro/project/RingAlign.dc.html', 'I:canvas-DSKMYG9xNuziAEyHxrMJro/project/RingAlignX.dc.html', 1)" || bad=1
  plant cite-line-5ce5f3a7 "s.replace('SPEC_screens_plan.md@5ce5f3a7:L78 |', 'SPEC_screens_plan.md@5ce5f3a7:L79 |', 1)" || bad=1
  plant quote "s.replace('| opens <EPOCH WHEN> at the latest |', '| opens <EPOCH WHEN> at the earliest |', 1)" || bad=1
  plant text-id "s.replace('Hover look', 'Hover look', 1) + '\nSee T-GR-199.\n'" || bad=1
  plant parent-id "s + '\nSee T-DB-99.\n'" || bad=1
  plant trace-dup "s.replace('| grid_tab_order |', '| grid_footer_totals |', 1)" || bad=1
  plant stop-ref "s + '\nSee STOP-G99.\n'" || bad=1
  plant stop-state "s.replace('RULED (b) (', 'DECIDED (b) (', 1)" || bad=1
  plant stop-ruling-cite "s.replace('@0bf321ec6:L52)', '@28f29cbb0:L52)', 1)" || bad=1
  plant stop-ruling-cite-g11 "s.replace('@6083f2c5f:L62)', '@28f29cbb0:L62)', 1)" || bad=1
  plant stop-ruling-cite-g13 "s.replace('@12908cad5:L67; canvas review', '@28f29cbb0:L67; canvas review', 1)" || bad=1
  plant stop-ruling-cite-g12 "s.replace('@d36049a80:L70; Brian', '@28f29cbb0:L70; Brian', 1)" || bad=1
  plant stop-ruling-cite-g14 "s.replace('@d54ac039a:L72; Brian by', '@28f29cbb0:L72; Brian by', 1)" || bad=1
  plant cite-commit-coordinator-g14 "s.replace('@d54ac039a:L72 | \"Date', '@0000000:L72 | \"Date', 1)" || bad=1
  plant cite-commit-coordinator-new "s.replace('@12908cad5:L65', '@0000000:L65', 1)" || bad=1
  plant cite-commit-coordinator "s.replace('@0bf321ec6:L50)', '@0000000:L50)', 1)" || bad=1
  plant cite-commit-coordinator-r3 "s.replace('@3e77615a1:L76 | \"If heir', '@0000000:L76 | \"If heir', 1)" || bad=1
  plant errata-ref "s + '\nSee E-G99.\n'" || bad=1
  plant fence "s + '\n\`\`\`\nx\n\`\`\`\n'" || bad=1
  plant hedge "s.replace('| Hide earlier epochs |', '| Hide earlier epochs if you may |', 1)" || bad=1
  plant origin-gloss "s + '\nEpoch I (epoch 0 in mr)\n'" || bad=1
  [ $bad = 0 ] && echo "self-test: every planted fault was caught" || { echo "self-test: FAILED"; exit 1; }
  exit 0
fi

check "$1"
