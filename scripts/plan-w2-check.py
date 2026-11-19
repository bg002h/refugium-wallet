#!/usr/bin/env python3
"""plan-w2-check.py: machine checks of the W2 build plan (static part).

Paths come from the environment (no docs path is written here: ci/code-docs-check.sh):
  PLAN, SPEC, COV, FOLLOWUPS   the plan, the spec, the coverage TSV, the follow-ups file
Run from the repository root (the `existing:` and CHANGE checks read crates/*/tests/*.rs).
Usage: plan-w2-check.py        exit 0 = all ok, 1 = a FAIL line printed.

Checks:
 1. the spec's TRACE rows (W2-21 table) are the rows every FILTER line names: each spec row is the subject
    of exactly one FILTER name; a plan row (w2p_*) is defined once in a plan table and named by exactly one
    FILTER; a FILTER's count equals its names; its package and test target match the row's suite (a spec
    row whose Covers cell names mr-gui runs in mr-gui's w2_sitting_behaviour, every other row in
    refugium-view's w2_sitting); every EXTEND name was FILTERed in an earlier step; a CHANGE name is a fn
    in its crate's test file at the current tree;
 2. the coverage TSV: each quote occurs in the spec (whitespace-normalised) and starts on the recorded
    line; each row tag is a spec row, a plan row, a leg Ln defined in the plan, existing:<fn>, a known
    GATE: tag, STOP-Pn defined in the plan, or NOT:<owner>; every spec row is used by some line;
 3. the plan names every owed-to-build FOLLOWUPS entry of the W2 build (w2-build-*, w2-plate-title-fill,
    w2-trace-*, w2-closing-*) and every deferred-minor w2-m-*, w2-n-*, w2-r3-*;
 4. the plan has no code fence and lists errata E-W2-1 .. E-W2-11 in its errata table;
 5. every Ln leg names a spec row.
Does not check: whether a row's expectation is what the spec means; a spec sentence the coverage
author did not list.
"""
import os, re, sys, glob

def env(k):
    v = os.environ.get(k)
    if not v:
        print("FAIL missing environment variable", k); sys.exit(1)
    return v

plan = open(env("PLAN"), encoding="utf-8").read()
spec = open(env("SPEC"), encoding="utf-8").read()
cov = open(env("COV"), encoding="utf-8").read().split("\n")
fol = open(env("FOLLOWUPS"), encoding="utf-8").read()
fails = []
def fail(m): fails.append(m); print("FAIL", m)
def ok(m): print("ok  ", m)
fold = lambda s: re.sub(r"\s+", " ", s).strip()

# ---- spec rows
s21 = spec[spec.index("## W2-21 TRACE rows"):spec.index("## W2-22")]
spec_rows = {}
for m in re.finditer(r"^\| (w2_\w+) \| ([^|]*) \|", s21, re.M):
    if m.group(1) in spec_rows: fail("spec row twice: " + m.group(1))
    spec_rows[m.group(1)] = "mr-gui" in m.group(2)
ok("spec holds %d TRACE rows (%d mr-gui)" % (len(spec_rows), sum(spec_rows.values())))

# ---- plan rows, legs, STOPs
plan_rows = {}
for m in re.finditer(r"^\| (w2p_\w+)(?: \(gui\))? \|", plan, re.M):
    plan_rows[m.group(1)] = plan_rows.get(m.group(1), 0) + 1
for m in re.finditer(r"^\*\*(w2p_\w+)\*\*", plan, re.M):
    plan_rows[m.group(1)] = plan_rows.get(m.group(1), 0) + 1
for r, n in plan_rows.items():
    if n != 1: fail("plan row defined %d times: %s" % (n, r))
gui_plan = set(re.findall(r"^\| (w2p_\w+) \(gui\) \|", plan, re.M))
legs = {}
for m in re.finditer(r"^\| (L\d+) \| (w2_\w+) \|", plan, re.M):
    legs[m.group(1)] = m.group(2)
for l, r in legs.items():
    if r not in spec_rows: fail("leg %s names %s, not a spec row" % (l, r))
stops = set(re.findall(r"^### (STOP-P\d+)", plan, re.M))
ok("plan holds %d plan rows, %d legs, %d STOPs" % (len(plan_rows), len(legs), len(stops)))

# ---- 1. FILTER lines
first_step = {}
used_new = {}
order = []
for ln in plan.split("\n"):
    m = re.match(r"^(FILTER|EXTEND|CHANGE) (\S+) (\S+) (\S+) (\d+) (.+)$", ln)
    if not m: continue
    kind, step, pkg, tgt, cnt, names = m.groups()
    names = names.split()
    if int(cnt) != len(names): fail("%s %s %s: count %s but %d names" % (kind, step, tgt, cnt, len(names)))
    if int(cnt) == 0: fail("%s %s: zero count" % (kind, step))
    for n in names:
        if kind == "CHANGE":
            src = glob.glob("crates/%s/tests/%s.rs" % (pkg, tgt))
            if not src: fail("CHANGE %s: no test file crates/%s/tests/%s.rs" % (step, pkg, tgt)); continue
            if not re.search(r"^(?:async )?fn %s\b" % re.escape(n), open(src[0], encoding="utf-8").read(), re.M):
                fail("CHANGE %s: no fn %s in %s" % (step, n, src[0]))
            continue
        if n in spec_rows:
            want = ("mr-gui", "w2_sitting_behaviour") if spec_rows[n] else ("refugium-view", "w2_sitting")
        elif n in plan_rows:
            want = ("mr-gui", "w2_sitting_behaviour") if n in gui_plan else ("refugium-view", "w2_sitting")
        else:
            fail("%s %s names %s, in neither the spec nor the plan" % (kind, step, n)); continue
        if (pkg, tgt) != want: fail("%s %s: %s belongs to %s %s, not %s %s" % (kind, step, n, want[0], want[1], pkg, tgt))
        if kind == "FILTER":
            if n in used_new: fail("%s FILTERed twice (%s and %s)" % (n, used_new[n], step))
            used_new[n] = step
        else:
            if n not in used_new: fail("EXTEND %s names %s before any FILTER of it" % (step, n))
    order.append((kind, step))
missing = [r for r in list(spec_rows) + list(plan_rows) if r not in used_new]
if missing: fail("rows with no FILTER: " + ", ".join(missing))
else: ok("every spec row and plan row is in exactly one FILTER (%d rows)" % len(used_new))

# ---- 2. coverage
specl = spec.split("\n")
norm = ""; starts = []
for i, l in enumerate(specl, 1):
    starts.append((len(norm), i)); norm += fold(l) + " "
def line_of(off):
    ln = 1
    for s, i in starts:
        if s <= off: ln = i
        else: break
    return ln
GATE = {"phaseD-ci", "phaseD-followups", "trace-file", "fixture", "errata-applied", "changed-tests"}
used = set(); nlines = 0
for l in cov:
    if not l.strip() or l.startswith("#"): continue
    nlines += 1
    p = l.split("\t")
    if len(p) != 4: fail("coverage line with %d columns: %s" % (len(p), l[:60])); continue
    line, sec, quote, rows = p
    q = fold(quote)
    if norm.count(q) < 1: fail("coverage quote not in the spec: " + q[:70]); continue
    if line_of(norm.index(q)) != int(line): fail("coverage quote on line %d, recorded %s: %s" % (line_of(norm.index(q)), line, q[:50]))
    for t in rows.split(","):
        t = t.strip()
        if t in spec_rows: used.add(t)
        elif t in plan_rows: pass
        elif t in legs: used.add(legs[t])
        elif t.startswith("existing:"):
            fn = t[9:]
            hit = any(re.search(r"^fn %s\b" % re.escape(fn), open(f, encoding="utf-8").read(), re.M) for f in glob.glob("crates/*/tests/*.rs"))
            if not hit: fail("coverage tag %s: no such test fn" % t)
        elif t.startswith("GATE:"):
            if t[5:] not in GATE: fail("unknown GATE tag " + t)
        elif t.startswith("NOT:"):
            if not t[4:].strip(): fail("empty NOT owner")
        elif t in stops: pass
        else: fail("coverage tag %r on line %s is not a row, leg, plan row or owner" % (t, line))
unused = [r for r in spec_rows if r not in used]
if unused: fail("spec rows no coverage line uses: " + ", ".join(unused))
else: ok("coverage: %d lines, every spec row used" % nlines)

# ---- 3. FOLLOWUPS
names = re.findall(r"^## (w2-\S+)", fol, re.M)
for n in names:
    blk = fol[fol.index("## " + n + "\n"):]
    blk = blk.split("\n## ")[0]
    st = re.search(r"^- Status: (.*)$", blk, re.M).group(1)
    needs = st.startswith("owed-to-build") or st.startswith("deferred-minor") or n.startswith("w2-hot-") or n == "w2-real-terminal-e"
    if needs and n not in plan: fail("FOLLOWUPS %s (%s) is not named in the plan" % (n, st.split()[0]))
ok("FOLLOWUPS: %d w2 entries checked against the plan" % len(names))

# ---- 4. slim, errata
if "```" in plan: fail("the plan holds a code fence")
else: ok("no code fence")
for i in range(1, 12):
    if "E-W2-%d" % i not in plan: fail("errata table lacks E-W2-%d" % i)
if not [f for f in fails if "E-W2" in f]: ok("errata E-W2-1..11 listed")

print("RESULT", "FAIL (%d)" % len(fails) if fails else "ok")
sys.exit(1 if fails else 0)
