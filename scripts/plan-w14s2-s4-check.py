#!/usr/bin/env python3
"""plan-w14s2-s4-check.py: machine checks of the S4 build plan (its static part).

Reads (paths from environment, no literal docs paths here):
  PLAN, SPEC, COV, FOLLOWUPS   the plan, the spec, the coverage TSV, FOLLOWUPS.
Usage: plan-w14s2-s4-check.py [--want-post-edits]   exit 0 = all ok, 1 = a failure line printed.

Checks: (1) the plan's row index equals S4-12's new tests plus the s4p_ rows, none twice;
(2) the plan's group list names the 12 existing tests of S4-12 (by test name) and the
S4-12 existing table is 12 rows; (3) every FILTER line names only index rows of its group
and the union of all FILTERs is the index; (4) the coverage TSV: every spec unit of S4-1..S4-10
has a line, each quote occurs on the line, each row is an index row, `existing:` of S4-12's
table or `NOT:<owner>`; (5) every s4-spec-* FOLLOWUPS entry has a disposition in the plan;
(6) the three s4-build-* entries exist with Status owed-to-build or closed; (7) E1..E11: the
spec holds the old text (before S1) or the new text (after S1), and with --want-post-edits
only the new; (8) mutant models of the numeric rows.
Does not check: whether a row's expectation is what the spec means.
"""
import math, os, re, sys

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
for m in re.finditer(r"^\| `(s4p?_\w+)` \| (view|gui) \| (G\w+) \|$", plan, re.M):
    if m.group(1) in idx: fail("row twice in the index: " + m.group(1))
    idx[m.group(1)] = (m.group(2), m.group(3))
s412 = spec[spec.index("## S4-12 Tests"):spec.index("## S4-13")]
new_spec = set(re.findall(r"^\| (?:mr-gui )?(s4_\w+) \|", s412, re.M))
plan_s4 = {r for r in idx if r.startswith("s4_")}
if plan_s4 != new_spec: fail("index s4_ rows differ from S4-12: only plan %s, only spec %s" % (sorted(plan_s4 - new_spec), sorted(new_spec - plan_s4)))
else: ok("index holds the %d S4-12 new tests" % len(new_spec))
gui_spec = set(re.findall(r"^\| mr-gui (s4_\w+) \|", s412, re.M))
if {r for r in plan_s4 if idx[r][0] == "gui"} != gui_spec: fail("gui rows differ from S4-12's mr-gui rows")
nview = sum(1 for r in idx.values() if r[0] == "view"); ngui = len(idx) - nview
ok("index: %d view rows, %d gui rows (%d s4p_)" % (nview, ngui, len(idx) - len(plan_s4)))
if "%d view rows, %d gui rows" % (nview, ngui) not in plan: fail("plan prose count differs from the index (%d view, %d gui)" % (nview, ngui))

# 2. existing tests
ex_rows = re.findall(r"^\| (refugium-view|mr-gui) (\w+::\w+) \|", s412, re.M)
if len(ex_rows) != 12: fail("S4-12 existing table has %d rows, not 12" % len(ex_rows))
for crate, name in ex_rows:
    fn = name.split("::")[1]
    if "`%s::%s`" % (name.split("::")[0], fn) not in plan and "`%s`" % fn not in plan:
        fail("existing test not named in the plan: " + name)
ok("12 existing tests named in the plan")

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
units = []
for i in range(59, 729):
    l = SL[i]
    if not l.strip() or l.startswith("#") or re.match(r"^\|[-| ]+\|$", l): continue
    new = re.match(r"^(\s*)(- |\* |\d+\. |\| )", l) or i == 59 or not SL[i-1].strip() or SL[i-1].startswith("#")
    if new: units.append([i + 1, i + 1])
    else: units[-1][1] = i + 1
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
        if r.startswith("existing:"):
            nm = r[len("existing:"):]
            if not re.search(r"^\| %s \|" % re.escape(nm), s412, re.M): fail("existing: not in S4-12's table: " + nm)
        elif r not in idx: fail("coverage row %s (line %d) is not in the index" % (r, s))
missing = [u for u in units if tuple(u) not in covmap]
if missing: fail("%d spec units without a coverage line, first %s" % (len(missing), missing[0]))
extra = [k for k in covmap if list(k) not in units]
if extra: fail("%d coverage lines match no unit, first %s" % (len(extra), extra[0]))
if not missing and not extra: ok("coverage: %d units, every one mapped" % len(units))
used = {r for v in covmap.values() for r in v.split(",")}
unused = [r for r in idx if r not in used and not r.startswith("s4p_") and r not in ("s4_plane_on_screen", "s4_editor_on_screen")]
for r in unused: fail("S4-12 row with no coverage line: " + r)

# 5/6. follow-ups
disp = plan[plan.index("## Spec text edits"):plan.index("## Rows")]
for m in re.finditer(r"^## (s4-spec-[\w-]+)\n\n- Tier:.*\n- Status: (\S+)", fol, re.M):
    name, st = m.group(1), m.group(2)
    if st == "deferred-minor":
        short = re.sub(r"^(s4-spec-r\d)-(m\d|n\d)-.*$", r"\1-\2", name) if re.match(r"s4-spec-r\d-[mn]\d-", name) else name
        if short not in disp and name not in disp: fail("deferred-minor with no disposition: " + name)
for n in ("s4-spec-r3-i%d" % i for i in range(1, 10)):
    if "| %s |" % n not in plan: fail("owed-to-build with no closing GREEN: " + n)
for n in ("s4-spec-r4-i1", "s4-spec-r4-i2", "s4-spec-r4-i3"):
    if "| %s |" % n not in plan: fail("owed-to-build with no closing GREEN: " + n)
for n in ("s4-build-spec-ui-8-3", "s4-build-pin-bump", "s4-build-toolkit-manual-none"):
    if not re.search(r"^## %s\n\n- Tier:.*\n- Status: (owed-to-build|closed)" % n, fol, re.M): fail("FOLLOWUPS lacks " + n)
ok("follow-up dispositions and s4-build lines checked")

# 7. spec edits
E = {
 "E1": ("past any Mint on the next UTC day", "past any Mint on the same UTC day"),
 "E2": ("dominated by an earlier path i of the same", "dominated by another path i of the same"),
 "E3": ("The letters are, in letter order, the person's main seed's letter followed by their emergency seed's", "The letters are the person's main seed's letter (when they have a main seed) followed by their emergency seed's, whatever their order"),
 "E4": ("each value of one person lists the same letters.", "A person with no main seed seat lists only their emergency seed's letter."),
 "E5": ("from the hardware wallet that holds that seat's own seed.", "If one seed is meant to serve both, make a second seed and pick its letter at step 4."),
 "E6": ("tick an heir instead.", "tick an heir instead, or add one at step 2."),
 "E7": ("on every such path)", "when several fields of one path refuse, the first in the editor's order (keys, decay wait, wait after each deposit, Not before)"),
 "E8": ("a change of ticks, or of roles at step 2)", "a change of ticks)"),
 "E9": ("spending path(s) were removed", "spending path(s) <was|were> removed"),
 "E10": ("no control character, no space at its start or end", "Rust's `char::is_control`"),
 "E11": ("add them to one, or remove them at step 2.\"", "is on no spending path: add them to one.\""),
}
sf = fold(spec)
for k, (old, new) in E.items():
    has_old, has_new = old in sf, new in sf
    if k in ("E4", "E7", "E10") and not post: has_new = new in sf
    state = "post" if has_new and (not has_old or k in ("E4", "E5", "E7", "E6")) else "pre" if has_old and not has_new else "?"
    if k in ("E4", "E5", "E6", "E7"):  # old text stays; the new text is added
        state = "post" if has_new else "pre" if has_old else "?"
    if k == "E11":
        state = "post" if has_new else "pre" if has_old else "?"
    if state == "?": fail("%s: neither old nor new text found in the spec" % k)
    elif post and state != "post": fail("%s: new text not yet in the spec" % k)
    else: ok("%s spec edit state: %s" % (k, state))

# 8. mutant models of the numeric rows
enc = lambda d: 4194304 + math.ceil(d * 86400 / 512)
want = {1: 4194473, 91: 4209661, 180: 4224679, 388: 4259779}
if any(enc(d) != v for d, v in want.items()): fail("days encoding model differs from the spec values")
for name, f in (("floor", lambda d: 4194304 + d * 86400 // 512), ("round", lambda d: 4194304 + round(d * 86400 / 512))):
    if all(f(d) == v for d, v in want.items()): fail("mutant %s is not caught by s4_days_encoding values" % name)
maj = [n // 2 + 1 for n in range(1, 7)]
if maj != [1, 2, 2, 3, 3, 4]: fail("majority model differs")
if [math.ceil(n / 2) for n in range(1, 7)] == maj: fail("ceil(n/2) mutant not caught")
if 455 * 86400 >= 39321000 or 39321000 - 455 * 86400 != 9000: fail("455-day mutant model differs")
ok("numeric mutants are caught by the row values")

print("RESULT: %d failure(s)" % len(fails))
sys.exit(1 if fails else 0)
