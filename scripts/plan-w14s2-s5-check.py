#!/usr/bin/env python3
"""plan-w14s2-s5-check.py: machine checks of the S5 build plan (its static part).

Reads (paths from environment, no literal docs paths here):
  PLAN, SPEC, COV, FOLLOWUPS   the plan, the spec, the coverage TSV, FOLLOWUPS.
Usage: plan-w14s2-s5-check.py [--want-post-edits]   exit 0 = all ok, 1 = a failure line printed.
Run from the repository root (the `existing:` check reads crates/*/tests/*.rs).

Checks:
 1. the plan's row index: its s5_ rows equal S5-12's new tests (mr-gui rows are gui rows), no row
    twice, the s5p_ rows are the plan's own; the prose counts equal the index;
 2. the plan's CHANGE lines: the tests that change equal S5-12's existing table plus the two the
    plan adds (ADD lines), each name is a `fn` in its crate's tests, none twice;
 3. every FILTER line names only index rows of its group, and the union is the index;
 4. the coverage TSV: every spec unit of S5-1..S5-9 has a line, each quote occurs on the line, each
    row is an index row, `existing:<test fn>`, `GATE:<mr-row or cmd-row id of S5-10>` or
    `NOT:<owner>`; every S5-12 new test is used by some line;
 5. every s5-spec-* FOLLOWUPS entry: a deferred-minor has a disposition line in the plan, an
    owed-to-build has a closing line (`| <name> | ... |` in the closing table);
 6. S0's spec edits E1..E4: the spec holds the old text (before S0) or the new (after S0); with
    --want-post-edits only the new;
 7. CASE lines of s5_sorted_shape: the correct model gives each printed result, and each mutant
    (n up to 16, locks ignored, other paths ignored, Decaying sorted) differs on some case.
Does not check: whether a row's expectation is what the spec means.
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
post = "--want-post-edits" in sys.argv
fails = []
def fail(m): fails.append(m); print("FAIL", m)
def ok(m): print("ok  ", m)
fold = lambda s: re.sub(r"\s+", " ", s)
SL = spec.split("\n")

# 1. row index
idx = {}
for m in re.finditer(r"^\| `(s5p?_\w+)` \| (view|gui) \| (G\w+) \|$", plan, re.M):
    if m.group(1) in idx: fail("row twice in the index: " + m.group(1))
    idx[m.group(1)] = (m.group(2), m.group(3))
s512 = spec[spec.index("## S5-12 Tests"):spec.index("## S5-13")]
new_spec = set(re.findall(r"^\| (?:mr-gui )?(s5_\w+) \|", s512, re.M))
gui_spec = set(re.findall(r"^\| mr-gui (s5_\w+) \|", s512, re.M))
plan_s5 = {r for r in idx if r.startswith("s5_")}
if plan_s5 != new_spec: fail("index s5_ rows differ from S5-12: only plan %s, only spec %s" % (sorted(plan_s5 - new_spec), sorted(new_spec - plan_s5)))
else: ok("index holds the %d S5-12 new tests" % len(new_spec))
if {r for r in plan_s5 if idx[r][0] == "gui"} != gui_spec: fail("gui rows differ from S5-12's mr-gui rows")
nview = sum(1 for r in idx.values() if r[0] == "view"); ngui = len(idx) - nview
ok("index: %d view rows, %d gui rows (%d s5p_)" % (nview, ngui, len(idx) - len(plan_s5)))
if "%d view rows and %d gui rows" % (nview, ngui) not in plan: fail("plan prose count differs from the index (%d view rows and %d gui rows)" % (nview, ngui))

# 2. tests that change
chg = {}
for m in re.finditer(r"^(CHANGE\+?) (view|gui) (\w+) (\w+) (G\w+|S1)$", plan, re.M):
    if m.group(4) in chg: fail("CHANGE twice: " + m.group(4))
    chg[m.group(4)] = (m.group(1), m.group(2), m.group(3), m.group(5))
ex_rows = set(re.findall(r"^\| (?:refugium-view|mr-gui) \w+::(\w+) \|", s512, re.M))
added = {n for n, v in chg.items() if v[0] == "CHANGE+"}
if added != {"s4_what_mint_makes", "s4_hot_cold_consent"}: fail("CHANGE+ lines are not s4_what_mint_makes and s4_hot_cold_consent: %s" % sorted(added))
if set(chg) != ex_rows | added: fail("CHANGE lines differ from S5-12's table plus the two additions: %s" % sorted(set(chg) ^ (ex_rows | added)))
if len(ex_rows - added) != 6: fail("S5-12 existing table (less the two E1/E2 rows) has %d rows, not 6" % len(ex_rows - added))
if post and not added <= ex_rows: fail("S0 not done: the two added rows are not in S5-12's existing table")
tfiles = {os.path.basename(p)[:-3]: open(p, encoding="utf-8").read() for p in glob.glob("crates/*/tests/*.rs")}
def test_exists(name, binary=None):
    pool = [tfiles[binary]] if binary and binary in tfiles else list(tfiles.values())
    return any(re.search(r"^\s*(?:pub )?fn %s\(" % re.escape(name), t, re.M) for t in pool)
for n, (_, c, b, g) in chg.items():
    if not test_exists(n, b): fail("test %s is not a fn in tests/%s.rs" % (n, b))
ok("%d tests that change (%d in S5-12 plus %d the plan adds)" % (len(chg), len(ex_rows), len(added)))

# 3. filters
filt = {}
for m in re.finditer(r"^FILTER (G\w+) (view|gui) (\w+) (.+)$", plan, re.M):
    names = m.group(4).split()
    if len(set(names)) != len(names): fail("duplicate in FILTER " + m.group(1))
    for n in names:
        if n not in idx: fail("FILTER %s names a non-row %s" % (m.group(1), n))
        elif idx[n] != (m.group(2), m.group(1)): fail("FILTER %s: %s is indexed as %s" % (m.group(1), n, idx[n]))
    filt[m.group(1)] = names
allf = [n for v in filt.values() for n in v]
if sorted(allf) != sorted(idx): fail("FILTER union differs from the index")
else: ok("%d FILTER lines cover the %d rows" % (len(filt), len(idx)))

# 4. coverage
a = next(i for i, l in enumerate(SL) if l.startswith("## S5-1 "))
b = next(i for i, l in enumerate(SL) if l.startswith("## S5-10 "))
units = []
for i in range(a, b):
    l = SL[i]
    if not l.strip() or l.startswith("#") or re.match(r"^\|[-| ]+\|$", l): continue
    new = re.match(r"^(\s*)(- |\* |\d+\. |\| )", l) or i == a or not SL[i-1].strip() or SL[i-1].startswith("#")
    if new: units.append([i + 1, i + 1])
    else: units[-1][1] = i + 1
gate_ids = set(re.findall(r"^```(?:mr-row|cmd-row) (S5-[MC]\w+)", spec, re.M))
covmap = {}
for ln in cov:
    if not ln.strip(): continue
    f = ln.split("\t")
    if len(f) != 4: fail("coverage line is not 4 tab fields: " + ln[:60]); continue
    s, e, q, row = int(f[0]), int(f[1]), f[2], f[3]
    covmap[(s, e)] = row
    if q not in SL[s - 1] and fold(q) not in fold(SL[s - 1]): fail("coverage quote not on line %d: %s" % (s, q[:40]))
    for r in row.split(","):
        if r.startswith("NOT:"): continue
        if r.startswith("GATE:"):
            if r[5:] not in gate_ids: fail("GATE row %s (line %d) is not an S5-10 row" % (r[5:], s))
        elif r.startswith("existing:"):
            if not test_exists(r[len("existing:"):]): fail("existing: %s (line %d) is not a test fn" % (r[9:], s))
        elif r not in idx: fail("coverage row %s (line %d) is not in the index" % (r, s))
missing = [u for u in units if tuple(u) not in covmap]
if missing: fail("%d spec units without a coverage line, first %s" % (len(missing), missing[0]))
extra = [k for k in covmap if list(k) not in units]
if extra: fail("%d coverage lines match no unit, first %s" % (len(extra), extra[0]))
if not missing and not extra: ok("coverage: %d units, every one mapped" % len(units))
used = {r for v in covmap.values() for r in v.split(",")}
for r in sorted(new_spec):
    if r not in used: fail("S5-12 row with no coverage line: " + r)
for r in sorted(ex_rows | added):
    if "existing:" + r not in used: fail("S5-12 existing test with no coverage line: " + r)

# 5. follow-ups
disp = plan[plan.index("## Deferred minors"):plan.index("## Rows")]
close = plan[plan.index("## FOLLOWUPS: each owed-to-build line"):plan.index("## Gates")]
n_def = n_owed = 0
for m in re.finditer(r"^## (s5-spec-[\w-]+)\n\n- Tier:.*\n- Status: (\S+)", fol, re.M):
    name, st = m.group(1), m.group(2)
    if st == "deferred-minor":
        n_def += 1
        if "`%s`" % name not in disp: fail("deferred-minor with no disposition: " + name)
    elif st == "owed-to-build":
        n_owed += 1
        if "| `%s` |" % name not in close: fail("owed-to-build with no closing GREEN: " + name)
    elif st != "closed": fail("%s has status %s" % (name, st))
ok("follow-ups: %d deferred-minor dispositions, %d owed-to-build closing lines" % (n_def, n_owed))

# 6. spec edits
E = {
 "E1": ("| refugium-view create_menu::s4_what_mint_makes |", "create_menu::s4_what_mint_makes | §S5-3: Bob's Co-signer seed and Heir seed (two letters), 4 seats' seeds, 4 first-word ticks, `mr_full` with four words |"),
 "E2": ("| refugium-view create_menu::s4_hot_cold_consent |", "create_menu::s4_hot_cold_consent | §S5-3: seeds carry a kind; the Creator's and a Co-signer's seeds are named as before (rows S4-M03 and S4-M15 keep their values; helper calls rewritten) |"),
 "E3": ("Status: draft 1 for review (spec round 1).", "Status: signed off after review r3 (fold 07bec64)."),
 "E4": ("mr stores the `@i` of a `sortedmulti` in card seat order; the GUI's seats are already ascending, so the template mr stores is the one the GUI wrote (row S5-M01).", "mr stores a sorted unit's `@i` as the GUI wrote them; any order gives the same addresses (row S5-M01)."),
 "E5": ("each with a Copy button as today's command lines have):", "each with a Copy button as §S5-11 S5-E9 rules):"),
 "E6": ("- No spec text affected: Q1 (shape)", "- **S5-E9 (plan Q-1, architect).** §S5-6's \"each with a Copy button as today's command lines have\": no command line has one today"),
}
sf = fold(spec)
for k, (old, new) in E.items():
    has_old = old in sf if k in ("E3", "E4", "E5") else False
    has_new = new in sf
    if k in ("E1", "E2", "E6"):
        state = "post" if has_new else "pre"
    else:
        state = "post" if has_new and not has_old else "pre" if has_old and not has_new else "?"
    if state == "?": fail("%s: neither old nor new text found in the spec" % k)
    elif post and state != "post": fail("%s: new text not yet in the spec" % k)
    else: ok("%s spec edit state: %s" % (k, state))

# 7. sorted-shape cases and mutants
def sorted_model(paths, kind, n, lock):
    return paths == 1 and kind == "multisig" and 2 <= n <= 15 and not lock
mutants = {
 "n up to 16": lambda p, k, n, l: p == 1 and k == "multisig" and 2 <= n <= 16 and not l,
 "locks ignored": lambda p, k, n, l: p == 1 and k == "multisig" and 2 <= n <= 15,
 "other paths ignored": lambda p, k, n, l: k == "multisig" and 2 <= n <= 15 and not l,
 "decaying sorted too": lambda p, k, n, l: p == 1 and k in ("multisig", "decaying") and 2 <= n <= 15 and not l,
 "n from 3": lambda p, k, n, l: p == 1 and k == "multisig" and 3 <= n <= 15 and not l,
 "n up to 14": lambda p, k, n, l: p == 1 and k == "multisig" and 2 <= n <= 14 and not l,
}
cases = []
for m in re.finditer(r"^CASE sorted (\d+) (multisig|decaying|emergency|primary) (\d+) (lock|free) (yes|no)$", plan, re.M):
    cases.append((int(m.group(1)), m.group(2), int(m.group(3)), m.group(4) == "lock", m.group(5) == "yes"))
if not cases: fail("no CASE sorted lines in the plan")
for c in cases:
    if sorted_model(*c[:4]) != c[4]: fail("CASE sorted %s: the model says %s" % (c, sorted_model(*c[:4])))
for name, f in mutants.items():
    if not any(f(*c[:4]) != c[4] for c in cases): fail("mutant '%s' is not caught by the CASE lines" % name)
ok("sorted-shape mutants (%d) are each caught by the %d CASE lines" % (len(mutants), len(cases)))

print("RESULT: %d failure(s)" % len(fails))
sys.exit(1 if fails else 0)
