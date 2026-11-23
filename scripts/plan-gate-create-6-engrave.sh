#!/usr/bin/env bash
# plan-gate-create-6-engrave.sh: static machine checks of the Create step 6 Engrave build plan (S4).
#
# usage: scripts/plan-gate-create-6-engrave.sh PLAN              exit 0 = every check passed
#        scripts/plan-gate-create-6-engrave.sh --self-test PLAN  plants one fault per check; each must fail
# env:   SPEC (required, so this script names no docs file: ci/code-docs-check.sh), REF (default origin/main: the ref where existing tests are
#        looked up with `git grep`), both relative to the repository root.
#
# Checks:
#  1. every E6-16 TRACE name of the spec is exactly one RED row of the plan; every plan RED row is a spec TRACE name or
#     the OWED id rw170-step6-omits-extra-mk1-plates (the owed row has a phase and a step) or a `c6ep_` row (Q1 ruling):
#     its expected cell starts `T-KE-<id>: "<the E6-11 text verbatim>"`, its id is a spec text and is unique;
#  2. every T-KE id defined in the spec's E6-11 table is in the plan's text coverage table once, with tags that are a
#     plan RED row or CHG:<a test of the changes table> (no OPEN-Q1), at least one tag is such a row, and the text's c6ep
#     row, if any, is among its tags;
#  3. every numbered item of E6-3, E6-4, E6-5, E6-7, E6-8 and E6-10, E6-6, E6-9 and every E-K id of the spec is a
#     coverage-map key once, its tags a plan RED row, OWED:<id>, CHG:<test>, DEP:<D-id>, ERR or NOTE;
#  4. every test the spec's E6-15 names is in the plan's changes table, and every test of that table (and the fixture
#     s6_creator_only_kit_save_holds_extra_plates) exists as `fn <name>` at REF;
#  5. every FILTER line: its count equals its names; each name is a plan row of that phase and where (model or gui);
#     every plan TRACE row is in exactly one FILTER line;
#  6. the COUNTS line equals the counts the gate measures; OWED lines are unique kebab ids with a phase;
#  7. no fenced code block in the plan.
#
# Does NOT check: that a row's expected output is what the spec means (the cell is cited, not compared); that a test
# fails for the reason printed; that a phase placement is right beyond the FILTER bookkeeping; layout or wording
# beyond the ids; a real SeedHammer or mr-sitting; that E6-15 lists every test that changes; any spec sentence that is
# not a coverage key.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/.." && pwd)
export ROOT=$root
export SPEC=${SPEC:?set SPEC to the spec path}
export REF=${REF:-origin/main}

check() {  # plan
python3 -I - "$1" <<'PY'
import os, re, subprocess, sys

ROOT = os.environ["ROOT"]
plan = open(sys.argv[1], encoding="utf-8").read()
spec = open(os.path.join(ROOT, os.environ["SPEC"]), encoding="utf-8").read()
REF = os.environ["REF"]
fails = []
OWEDROW = "rw170-step6-omits-extra-mk1-plates"

def cells(ln):
    return [c.strip() for c in re.split(r"(?<!\\)\|", ln)[1:-1]]

def section(text, pat):
    m = re.search(r"^## " + pat + r"\b.*?$(.*?)(?=^## |\Z)", text, re.M | re.S)
    return m.group(1) if m else ""

def table(text):
    return [cells(l) for l in text.splitlines() if l.startswith("|") and not re.match(r"^\|[-| ]+\|$", l)][1:]

# ---- spec side
trace = [c[0] for c in table(section(spec, "E6-16 TRACE rows"))]
tke = [c[0] for c in table(section(spec, "E6-11 Texts"))]
changes_spec = []
for c in table(section(spec, "E6-15 Tests that change")):
    changes_spec += [t.strip() for t in c[1].split(",")]
keys = []
for sec, n in (("E6-3", 7), ("E6-4", 7), ("E6-5", 4), ("E6-7", 4), ("E6-8", 3), ("E6-10", 6)):
    body = section(spec, sec + " ")
    nums = [int(x) for x in re.findall(r"^(\d+)\. ", body, re.M)]
    if nums != list(range(1, n + 1)):
        fails.append("spec %s numbered items are %s, expected 1..%d" % (sec, nums, n))
    keys += ["%s.%d" % (sec, i) for i in nums]
keys += ["E6-6", "E6-9"]
keys += re.findall(r"^- \*\*(E-K\d+)", section(spec, "E6-13 Errata"), re.M)

# ---- plan side
if re.search(r"^```", plan, re.M):
    fails.append("7: a fenced code block in the plan")

rows = table(section(plan, "Rows"))
rowname, rowinfo = [], {}
for c in rows:
    if len(c) != 6:
        fails.append("1: a rows table line has %d cells: %s" % (len(c), c[:1])); continue
    name = c[0].replace("OWED ", "")
    rowname.append(name)
    rowinfo[name] = (c[1], c[2], c[3])
for t in trace:
    n = rowname.count(t)
    if n != 1:
        fails.append("1: spec row %s is %d plan rows (want 1)" % (t, n))
for r in rowname:
    if r not in trace and r != OWEDROW and not r.startswith("c6ep_"):
        fails.append("1: plan row %s is not a spec row or the owed id" % r)
if rowname.count(OWEDROW) != 1:
    fails.append("1: the owed row %s is not exactly once" % OWEDROW)
sptext = {}
for m in re.finditer(r"^\| (T-KE-\d+) \| [^|]*\| (.*?) \| [^|]*\|$", spec, re.M):
    sptext[m.group(1)] = m.group(2)
pid = {}
for c in rows:
    if len(c) == 6 and c[0].startswith("c6ep_"):
        m = re.match(r'^(T-KE-\d+): "(.*)" \(', c[4])
        if not m or m.group(1) not in tke:
            fails.append("1: c6ep row %s expected cell is not T-KE-<id>: \"text\" (where)" % c[0]); continue
        if sptext.get(m.group(1)) != m.group(2):
            fails.append("1: c6ep row %s text is not the spec's %s text verbatim" % (c[0], m.group(1)))
        if m.group(1) in pid:
            fails.append("1: two c6ep rows for %s" % m.group(1))
        pid[m.group(1)] = c[0]
for r in rowname:
    if r in rowinfo and not (rowinfo[r][0] in "ABC" and rowinfo[r][1] in ("model", "gui")):
        fails.append("1: row %s has phase/where %s" % (r, rowinfo[r][:2]))

chg_rows = table(section(plan, "Tests that change"))
chg = []
for c in chg_rows:
    chg_file = c[0]
    for t in c[1].split(","):
        chg.append((t.strip(), chg_file))
chg_names = [t for t, _ in chg]
for t in changes_spec:
    if t not in chg_names:
        fails.append("4: E6-15 test %s is not in the plan's changes table" % t)
for t, f in chg + [("s6_creator_only_kit_save_holds_extra_plates", "crates/refugium-view/tests/create_menu.rs")]:
    r = subprocess.run(["git", "-C", ROOT, "grep", "-q", "-E", r"fn %s\b" % t, REF, "--", f],
                       capture_output=True)
    if r.returncode != 0:
        fails.append("4: test %s not found as fn in %s at %s" % (t, f, REF))

def tags_ok(tags, where):
    for t in [x.strip() for x in tags.split(",")]:
        if t in rowname or t == "ERR" or t == "NOTE":
            continue
        if t.startswith("CHG:") and t[4:] in chg_names:
            continue
        if t.startswith("OWED:") and t[5:] == OWEDROW:
            continue
        if re.fullmatch(r"DEP:D-S(1|1b|2|3)", t):
            continue
        fails.append("%s: bad tag %r" % (where, t))

tcov = table(section(plan, "Text coverage"))
tids = [c[0] for c in tcov]
for t in tke:
    if tids.count(t) != 1:
        fails.append("2: text %s is in the text coverage %d times (want 1)" % (t, tids.count(t)))
for t in tids:
    if t not in tke:
        fails.append("2: coverage names %s, not a spec text" % t)
for c in tcov:
    tags_ok(c[1], "2:" + c[0])
    tl = [x.strip() for x in c[1].split(",")]
    if not any(x in rowname or x.startswith("CHG:") for x in tl):
        fails.append("2: text %s maps to no row" % c[0])
    if c[0] in pid and pid[c[0]] not in tl:
        fails.append("2: text %s does not list its row %s" % (c[0], pid[c[0]]))

cmap = table(section(plan, "Coverage map, by spec section and item"))
kids = [c[0] for c in cmap]
for k in keys:
    if kids.count(k) != 1:
        fails.append("3: key %s is in the coverage map %d times (want 1)" % (k, kids.count(k)))
for k in kids:
    if k not in keys:
        fails.append("3: coverage map key %s is not a spec item" % k)
for c in cmap:
    tags_ok(c[1], "3:" + c[0])

seen = []
for m in re.finditer(r"^FILTER (\S+) (\S+) (\S+) (\d+) (.*)$", plan, re.M):
    ph, crate, fil, n, names = m.groups()
    names = names.split()
    if int(n) != len(names):
        fails.append("5: FILTER %s %s count %s != %d names" % (ph, crate, n, len(names)))
    where = "model" if crate == "refugium-view" else "gui" if crate == "mr-gui" else "?"
    for nm in names:
        seen.append(nm)
        if nm not in rowinfo or rowinfo[nm][:2] != (ph, where):
            fails.append("5: FILTER %s %s name %s is not a plan row of that phase and where" % (ph, crate, nm))
for t in trace + sorted(pid.values()):
    if seen.count(t) != 1:
        fails.append("5: TRACE row %s is in %d FILTER lines (want 1)" % (t, seen.count(t)))

owed = re.findall(r"^OWED (\S+) (\S+)$", plan, re.M)
ids = [o[0] for o in owed]
if len(set(ids)) != len(ids) or any(not re.fullmatch(r"[a-z0-9]+(-[a-z0-9]+)*", i) for i in ids):
    fails.append("6: OWED ids are not unique kebab ids")
if OWEDROW not in ids:
    fails.append("6: OWED line %s is missing" % OWEDROW)

measured = "rows=%d prows=%d owed=%d texts=%d changes=%d items=%d" % (
    len([r for r in rowname if r != OWEDROW and not r.startswith("c6ep_")]), len(pid), rowname.count(OWEDROW), len(tke),
    len(set(chg_names)), len(keys))
m = re.search(r"^COUNTS (.*)$", plan, re.M)
if not m or m.group(1).strip() != measured:
    fails.append("6: COUNTS line is %r, measured %r" % (m.group(1) if m else None, measured))

if fails:
    print("\n".join("FAIL " + f for f in fails))
    print("plan gate: %d failure(s)" % len(fails))
    sys.exit(1)
print("plan gate: ok (" + measured + ")")
PY
}

selftest() {  # plan
  local plan=$1 tmp rc=0 name
  tmp=$(mktemp -d "${TMPDIR:-/scratch/cache}/plan-gate-c6e.XXXXXX")
  plant() {  # name sed-expression
    sed -E "$2" "$plan" > "$tmp/p.md"
    if check "$tmp/p.md" > "$tmp/out" 2>&1; then echo "SELF-TEST FAIL: fault '$1' not caught"; rc=1
    else echo "self-test caught: $1 ($(grep -c '^FAIL' "$tmp/out") FAIL lines)"; fi
  }
  plant "a RED row deleted" '/^\| c6e_kit_complete \|/d'
  plant "a text row deleted" '/^\| T-KE-17 \|/d'
  plant "a coverage key deleted" '/^\| E6-5\.3 \|/d'
  plant "a changed test dropped" 's/, c69_rail_locked_reason//'
  plant "a FILTER count wrong" 's/^FILTER A refugium-view create_6_engrave 13/FILTER A refugium-view create_6_engrave 12/'
  plant "a row of the wrong phase" 's/^\| c6e_md1_switch \| B \|/| c6e_md1_switch | A |/'
  plant "a code fence added" '$a\
```'
  plant "an unknown row name" 's/^\| c6e_resume_line \|/| c6e_resume_lines |/'
  plant "a c6ep row deleted" '/^\| c6ep_part4_lead \|/d'
  plant "a c6ep text altered" 's/(T-KE-29: "After the last plate, have)/\1 you/'
  plant "a text maps to no row" 's/^\| T-KE-28 \| [^|]*\|/| T-KE-28 | NOTE |/'
  plant "OPEN-Q1 reintroduced" 's/^\| T-KE-13 \| [^|]*\|/| T-KE-13 | OPEN-Q1 |/'
  plant "a c6ep row missing from FILTER" 's/ c6ep_part3_heading//'
  plant "the COUNTS line off" 's/ rows=18 / rows=19 /'
  rm -f "$tmp/p.md" "$tmp/out"; rmdir "$tmp"
  return $rc
}

if [ "${1:-}" = "--self-test" ]; then
  selftest "${2:?plan path}"
else
  check "${1:?plan path}"
fi
