#!/usr/bin/env python3
"""plan-grid-check.py: machine checks of the grid build plan (static part).

Paths come from the environment (no docs path is written here: ci/code-docs-check.sh):
  PLAN, SPEC, COV, FOLLOWUPS   the plan, the spec, the coverage TSV, the follow-ups file
Run from the repository root (CHANGE checks read crates/*/tests/*.rs).
Usage: plan-grid-check.py        exit 0 = all ok, 1 = a FAIL line printed.

Checks:
 1. the spec's TRACE rows (GR-23, `grid_*`) and the plan's rows (`grp_*`, one table row each, five non-empty cells)
    are each the subject of exactly one FILTER name; a FILTER's count equals its names; its step equals the row's
    step; its package and target match the row (a `(gui)` row: mr-gui grid_behaviour; `grp_regtest_`: refugium-view
    regtest_grid; every other row: refugium-view grid); every FILTER, CHANGE and SEAM step has a step heading; a
    CHANGE name is a fn in its crate's test file at the current tree (SEAM names exist only after the screens
    build: counted in built mode);
 2. the coverage TSV: each quote occurs in the spec on its recorded line; each tag is a spec row, a plan row,
    GATE:<known> or NOT:<owner>; every spec row is used; every T-GR id, every erratum E-G1..E-G11 and every GR-23
    row has a line; EVERY SENTENCE of GR-2..GR-18, GR-20, GR-22, GR-23 (scripts/plan-grid-units.py) has a line whose
    quote is its first words on its line;
 3. FOLLOWUPS: every entry the file marks `Owning phase: grid build` or `the grid build brief` is named in the plan
    (except the coordinator's own); the six owed names are named whether or not the file has them;
 4. the plan has no code fence; its errata table lists E-G1..E-G11.
Does not check: whether a row's expectation is what the spec means; that a sentence's assigned row is the right one.
"""
import glob, importlib.util, os, re, sys

here = os.path.dirname(os.path.abspath(__file__))
_s = importlib.util.spec_from_file_location("units", os.path.join(here, "plan-grid-units.py"))
U = importlib.util.module_from_spec(_s)
_s.loader.exec_module(U)


def env(k):
    v = os.environ.get(k)
    if not v:
        print("FAIL missing environment variable", k)
        sys.exit(1)
    return v


plan = open(env("PLAN"), encoding="utf-8").read()
spec = open(env("SPEC"), encoding="utf-8").read()
cov = open(env("COV"), encoding="utf-8").read().split("\n")
fol = open(env("FOLLOWUPS"), encoding="utf-8").read()
fails = []


def fail(m):
    fails.append(m)
    print("FAIL", m)


def ok(m):
    print("ok  ", m)


fold = U.fold
spec_lines = spec.split("\n")

# ---- spec rows (GR-23) and text ids (GR-18)
g23 = spec[spec.index("## GR-23 TRACE rows"):spec.index("## GR-24")]
spec_rows = []
for m in re.finditer(r"^\| (grid_[a-z0-9_]+) \|", g23, re.M):
    if m.group(1) in spec_rows:
        fail("spec row twice: " + m.group(1))
    spec_rows.append(m.group(1))
g18 = spec[spec.index("## GR-18 Texts"):spec.index("## GR-19")]
text_ids = re.findall(r"^\| (T-GR-\d+) \|", g18, re.M)
ok("spec holds %d TRACE rows and %d text ids" % (len(spec_rows), len(text_ids)))

# ---- plan rows: `| name [(gui)] | step | expected | red | catches |`
plan_rows = {}
spec_in_plan = {}
for ln in plan.split("\n"):
    m = re.match(r"^\| ((?:grid|grp)_\w+)( \(gui\))? \|(.*)\|$", ln)
    if not m:
        continue
    name, gui, rest = m.group(1), bool(m.group(2)), m.group(3)
    cells = [c.strip() for c in rest.split("|")]
    if len(cells) != 4 or not all(cells):
        fail("row %s: needs step, expected, RED, catches, all non-empty (got %d cells)" % (name, len(cells)))
        continue
    step = cells[0]
    if name.startswith("grp_"):
        if name in plan_rows:
            fail("plan row defined twice: " + name)
        plan_rows[name] = (gui, step)
    else:
        if name in spec_in_plan:
            fail("spec row appears twice in the plan's tables: " + name)
        if name not in spec_rows:
            fail("plan table names %s, not a spec row" % name)
        spec_in_plan[name] = (gui, step)
for r in spec_rows:
    if r not in spec_in_plan:
        fail("spec row has no plan table row: " + r)
ok("plan holds %d plan rows and %d spec-row entries" % (len(plan_rows), len(spec_in_plan)))
allrows = dict(plan_rows)
allrows.update(spec_in_plan)

# ---- 1. FILTER / CHANGE / SEAM
used = {}
steps_seen = set()
for ln in plan.split("\n"):
    m = re.match(r"^(FILTER|CHANGE|SEAM) (\d\.\d) (\S+) (\S+) (\d+)(?: (.+))?$", ln)
    if not m:
        continue
    kind, step, pkg, tgt, cnt, names = m.groups()
    names = (names or "").split()
    steps_seen.add(step)
    if int(cnt) != len(names):
        fail("%s %s %s: count %s but %d names" % (kind, step, tgt, cnt, len(names)))
    if int(cnt) == 0:
        fail("%s %s: zero count" % (kind, step))
    for n in names:
        if kind == "SEAM":
            continue
        if kind == "CHANGE":
            src = glob.glob("crates/%s/tests/%s.rs" % (pkg, tgt))
            if not src:
                fail("CHANGE %s: no test file crates/%s/tests/%s.rs" % (step, pkg, tgt))
                continue
            if not re.search(r"^\s*(?:async )?fn %s\b" % re.escape(n), open(src[0], encoding="utf-8").read(), re.M):
                fail("CHANGE %s: no fn %s in %s" % (step, n, src[0]))
            continue
        if n not in allrows:
            fail("FILTER %s names %s, in neither the spec nor the plan" % (step, n))
            continue
        gui, rstep = allrows[n]
        if n.startswith("grp_regtest_"):
            want = ("refugium-view", "regtest_grid")
        elif gui:
            want = ("mr-gui", "grid_behaviour")
        else:
            want = ("refugium-view", "grid")
        if (pkg, tgt) != want:
            fail("FILTER %s: %s belongs to %s %s, not %s %s" % (step, n, want[0], want[1], pkg, tgt))
        if rstep != step:
            fail("FILTER %s names %s, whose table row says step %s" % (step, n, rstep))
        if n in used:
            fail("%s FILTERed twice (%s and %s)" % (n, used[n], step))
        used[n] = step
missing = [r for r in allrows if r not in used]
if missing:
    fail("rows with no FILTER: " + ", ".join(missing))
else:
    ok("every spec row and plan row is in exactly one FILTER (%d rows)" % len(used))
for st in sorted(steps_seen):
    if not re.search(r"^\*\*%s[ :(.]" % re.escape(st), plan, re.M):
        fail("no step heading for " + st)
ok("%d steps have headings" % len(steps_seen))

# ---- 2. coverage
sents, norm, line_of = U.sentences(spec_lines)
GATE = {"errata", "changed-tests", "followups"}
cov_used = set()
nlines = 0
covered_ids = set()
have = set()
quotes = []
for l in cov:
    if not l.strip() or l.startswith("#"):
        continue
    nlines += 1
    p = l.split("\t")
    if len(p) != 4:
        fail("coverage line with %d columns: %s" % (len(p), l[:60]))
        continue
    line, sec, quote, rows = p
    q = fold(quote)
    quotes.append(q)
    offs = [m.start() for m in re.finditer(re.escape(q), norm)]
    if not offs:
        fail("coverage quote not in the spec: " + q[:70])
        continue
    if int(line) not in {line_of(o) for o in offs}:
        fail("coverage quote not on recorded line %s: %s" % (line, q[:50]))
    have.add((int(line), q))
    m = re.match(r"^\| (T-GR-\d+) \|", q)
    if m:
        covered_ids.add(m.group(1))
    for t in rows.split(","):
        t = t.strip()
        if t in spec_rows:
            cov_used.add(t)
        elif t in plan_rows:
            pass
        elif t.startswith("GATE:"):
            if t[5:] not in GATE:
                fail("unknown GATE tag " + t)
        elif t.startswith("NOT:"):
            if not t[4:].strip():
                fail("empty NOT owner")
        else:
            fail("coverage tag %r on line %s is not a row or owner" % (t, line))
unlisted = [(k, i, ln, q) for k, i, ln, q, _s in sents if (ln, q) not in have]
if unlisted:
    for k, i, ln, q in unlisted[:8]:
        fail("spec sentence has no coverage line: %s#%d line %d: %s" % (k, i, ln, q[:60]))
    if len(unlisted) > 8:
        fail("... and %d more sentences with no coverage line" % (len(unlisted) - 8))
unused = [r for r in spec_rows if r not in cov_used]
if unused:
    fail("spec rows no coverage line uses: " + ", ".join(unused))
nt = [t for t in text_ids if t not in covered_ids]
if nt:
    fail("text ids with no coverage line: " + ", ".join(nt[:12]) + (" ..." if len(nt) > 12 else ""))
for i in range(1, 12):
    if not any(re.match(r"^\*\*E-G%d\*\*" % i, q) for q in quotes):
        fail("no coverage line for erratum E-G%d" % i)
if not [f for f in fails if f.startswith(("coverage", "spec sentence", "spec rows no", "text ids", "no coverage", "..."))]:
    ok("coverage: %d lines, %d sentences each listed, every spec row used, %d text ids, E-G1..E-G11" % (nlines, len(sents), len(text_ids)))

# ---- 3. FOLLOWUPS
names = []
for blk in re.split(r"^## ", fol, flags=re.M)[1:]:
    head, _, body = blk.partition("\n")
    head = head.strip()
    if ("Owning phase: grid build" in body or "the grid build brief" in body) and head:
        names.append(head)
for n in names:
    if n not in plan:
        fail("FOLLOWUPS %s is not named in the plan" % n)
for n in ("mrgui-w3d-balance-to-grid", "grid-spec-r3-i1", "grid-spec-r3-i2", "lock-kind-grid-coin-opening",
          "lock-kind-grid-unordered", "grid-amount-fit"):
    if n not in plan:
        fail("owed FOLLOWUPS line %s is not named in the plan" % n)
ok("FOLLOWUPS: %d grid-build entries in the file checked against the plan" % len(names))

# ---- 4. slim, errata
if "```" in plan:
    fail("the plan holds a code fence")
else:
    ok("no code fence")
for i in range(1, 12):
    if not re.search(r"^\| E-G%d \|" % i, plan, re.M):
        fail("errata table lacks E-G%d" % i)
if not [f for f in fails if "errata table" in f]:
    ok("errata E-G1..E-G11 listed")

print("RESULT", "FAIL (%d)" % len(fails) if fails else "ok")
sys.exit(1 if fails else 0)
