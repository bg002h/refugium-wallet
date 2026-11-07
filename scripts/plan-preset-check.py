#!/usr/bin/env python3
"""plan-preset-check.py: machine checks of the Preset multi-role build plan (its static part).

Reads (paths from environment; PLAN, SPEC, COV default to this repository's files; FOLLOWUPS is required,
exit 2 when unset):
  PLAN, SPEC, COV, FOLLOWUPS   the plan, the spec, the coverage TSV, the follow-ups file.
Usage: plan-preset-check.py [--want-post-edits]   exit 0 = all ok, 1 = a failure line printed.
Run from the repository root (the test-fn checks read crates/*/tests/*.rs).

Checks:
 1. the plan's row index: its pm_ rows equal the spec's PM-10 new tests (crate and binary from the
    spec's prefix), no row twice, pmp_ rows are the plan's own, every row has a group and a kind;
 2. CHANGE lines: the CHANGE set equals the spec's PM-10 existing-tests table; every CHANGE and
    CHANGE+ name is a `fn` in its crate's test binary; none twice;
 3. every FILTER/KILL line names only index rows of its group, crate and binary, and the union is the
    index; kill rows are KILL lines only;
 4. the coverage TSV: every normative unit of PM-1..PM-7 and PM-13 has a line (and no other line
    exists), each quote occurs on its line, each row is an index row, `existing:<test fn>` or
    `NOT:<owner>`; every spec PM-10 new test is used by a line;
 5. every FOLLOWUPS entry whose owning phase names Preset and whose status is deferred-minor,
    owed-to-build or open has a DISP line (apply group in the plan, or park owner); every
    owed-to-build entry has a CLOSE line with a group of the plan; no DISP/CLOSE names an unknown entry;
 6. spec edit E1: the Scope sentence holds the old text (before G0) or the new (with
    --want-post-edits only the new);
 7. every QUOTE line occurs verbatim in the spec.
Does not check: whether a row's expectation is what the spec means.
"""
import os, re, sys, glob

HERE = os.getcwd()
fails = 0


def fail(m):
    global fails
    fails += 1
    print("FAIL", m)


def ok(m):
    print("ok  ", m)


def env(k, d):
    return os.environ.get(k) or d


plan = open(env("PLAN", "design/PLAN_preset_multi_role.md"), encoding="utf-8").read()
spec = open(env("SPEC", "design/SPEC_preset_multi_role.md"), encoding="utf-8").read()
cov = open(env("COV", "design/PLAN_preset_multi_role-coverage.tsv"), encoding="utf-8").read().split("\n")
if not os.environ.get("FOLLOWUPS"):
    print("usage: FOLLOWUPS=<the follow-ups file> plan-preset-check.py [--want-post-edits]")
    sys.exit(2)
fu = open(os.environ["FOLLOWUPS"], encoding="utf-8").read()
SL = spec.split("\n")
PL = plan.split("\n")
post = "--want-post-edits" in sys.argv

CRATES = {"view": "refugium-view", "gui": "mr-gui"}


def fold(s):
    return re.sub(r"\s+", " ", s).strip()


def test_files(crate):
    d = "crates/%s/tests" % CRATES[crate]
    return glob.glob(d + "/*.rs") + glob.glob(d + "/*/*.rs")


def test_exists(crate, binary, name):
    p = "crates/%s/tests/%s.rs" % (CRATES[crate], binary)
    if not os.path.exists(p):
        return False
    return re.search(r"(?m)^\s*(?:pub )?fn %s\b" % re.escape(name), open(p, encoding="utf-8").read()) is not None


def test_exists_any(name):
    for c in CRATES:
        for p in test_files(c):
            if re.search(r"(?m)^\s*(?:pub )?fn %s\b" % re.escape(name), open(p, encoding="utf-8").read()):
                return True
    return False


# ---- 1. index
spec_new = {}
a = next(i for i, l in enumerate(SL) if l.startswith("**New tests**"))
b = next(i for i, l in enumerate(SL) if l.startswith("## PM-11 "))
for l in SL[a:b]:
    m = re.match(r"^\| (?:(create_menu|mr-gui) )?(pm_\w+) \|", l)
    if m:
        pre, n = m.groups()
        spec_new[n] = ("gui", "create_round_behaviour") if pre == "mr-gui" else ("view", "create_menu" if pre == "create_menu" else "create_round")
idx = {}
for l in PL:
    m = re.match(r"^\| `(pmp?_\w+)` \| (view|gui) \| (\w+) \| (G\d) \| (red|kill) \|$", l)
    if m:
        n, c, bn, g, k = m.groups()
        if n in idx:
            fail("index row twice: " + n)
        idx[n] = (c, bn, g, k)
mine = {n for n in idx if n.startswith("pm_")}
if mine != set(spec_new):
    fail("index pm_ rows differ from PM-10: only plan %s, only spec %s" % (sorted(mine - set(spec_new)), sorted(set(spec_new) - mine)))
else:
    bad = [n for n in mine if (idx[n][0], idx[n][1]) != spec_new[n]]
    if bad:
        fail("index crate/binary differs from PM-10 for %s" % bad)
    else:
        ok("index: %d rows, %d spec rows, crates and binaries agree" % (len(idx), len(mine)))
for n in idx:
    if not re.match(r"^pmp?_", n):
        fail("bad row name " + n)

# ---- 2. CHANGE
spec_chg = set()
a = next(i for i, l in enumerate(SL) if l.startswith("**Existing tests that change**"))
for l in SL[a:b]:
    m = re.match(r"^\| (refugium-view|mr-gui) (\w+)::(\w+) \|", l)
    if m:
        c, bn, n = m.groups()
        spec_chg.add(("view" if c == "refugium-view" else "gui", bn, n))
chg, chgp = {}, {}
for l in PL:
    m = re.match(r"^(CHANGE\+?) (view|gui) (\w+) (\w+) (G\d)$", l)
    if m:
        k, c, bn, n, g = m.groups()
        d = chgp if k == "CHANGE+" else chg
        if (c, bn, n) in chg or (c, bn, n) in chgp:
            fail("CHANGE twice: " + n)
        d[(c, bn, n)] = g
if set(chg) != spec_chg:
    fail("CHANGE lines differ from PM-10: only plan %s, only spec %s" % (sorted(set(chg) - spec_chg), sorted(spec_chg - set(chg))))
else:
    ok("CHANGE lines equal PM-10's existing table (%d) plus %d CHANGE+" % (len(chg), len(chgp)))
via = {}
for l in PL:
    m = re.match(r"^VIA (view|gui) (\w+) (\w+) (\w+)$", l)
    if m:
        via[(m.group(1), m.group(2), m.group(3))] = m.group(4)


def is_test(c, bn, n):
    p = "crates/%s/tests/%s.rs" % (CRATES[c], bn)
    if not os.path.exists(p):
        return False
    return re.search(r"(?m)^#\[test\]\s*\n(?:#\[[^\n]*\]\s*\n)*(?:pub )?fn %s\b" % re.escape(n), open(p, encoding="utf-8").read()) is not None


for (c, bn, n) in list(chg) + list(chgp):
    if not test_exists(c, bn, n):
        fail("CHANGE test is no fn in %s %s: %s" % (c, bn, n))
    elif not is_test(c, bn, n):
        v = via.get((c, bn, n))
        if not v:
            fail("CHANGE name %s is a helper with no VIA line" % n)
        elif not is_test(c, bn, v) or (n + "(") not in open("crates/%s/tests/%s.rs" % (CRATES[c], bn), encoding="utf-8").read():
            fail("VIA %s for %s is no test, or %s is never called" % (v, n, n))
for k in via:
    if k not in chg and k not in chgp:
        fail("VIA line for %s is no CHANGE name" % k[2])

# ---- 3. FILTER / KILL
filt = {}
allf = []
for l in PL:
    m = re.match(r"^(FILTER|KILL) (G\d) (view|gui) (\w+) (.+)$", l)
    if not m:
        continue
    kind, g, c, bn, names = m.groups()
    for n in names.split():
        allf.append(n)
        if n not in idx:
            fail("%s names %s, not an index row" % (kind, n)); continue
        if idx[n][:3] != (c, bn, g):
            fail("%s %s: row %s is %s in the index" % (kind, g, n, idx[n][:3]))
        if (kind == "KILL") != (idx[n][3] == "kill"):
            fail("%s line holds row %s of kind %s" % (kind, n, idx[n][3]))
if sorted(allf) != sorted(idx):
    fail("FILTER and KILL union differs from the index")
else:
    ok("FILTER and KILL lines cover the %d rows" % len(idx))

# ---- 4. coverage
def span(a_, b_):
    A = next(i for i, l in enumerate(SL) if l.startswith(a_))
    B = next(i for i, l in enumerate(SL) if l.startswith(b_))
    return range(A, B)

units = []
for r in (span("## PM-1 ", "## PM-8 "), span("## PM-13 ", "## PM-14 ")):
    first = True
    for i in r:
        l = SL[i]
        if not l.strip() or l.startswith("#") or re.match(r"^\|[-| ]+\|$", l):
            continue
        new = re.match(r"^(\s*)(- |\* |\d+\. |\| )", l) or first or not SL[i - 1].strip() or SL[i - 1].startswith("#")
        first = False
        if new:
            units.append([i + 1, i + 1])
        else:
            units[-1][1] = i + 1
covmap = {}
for ln in cov:
    if not ln.strip():
        continue
    f = ln.split("\t")
    if len(f) != 4:
        fail("coverage line is not 4 tab fields: " + ln[:60]); continue
    s, e, q, row = int(f[0]), int(f[1]), f[2], f[3]
    covmap[(s, e)] = row
    if q not in SL[s - 1] and fold(q) not in fold(SL[s - 1]):
        fail("coverage quote not on line %d: %s" % (s, q[:40]))
    if row.startswith("NOT:"):
        continue
    for r in row.split(","):
        if r.startswith("existing:"):
            if not test_exists_any(r[9:]):
                fail("existing: %s (line %d) is not a test fn" % (r[9:], s))
        elif r not in idx:
            fail("coverage row %s (line %d) is not in the index" % (r, s))
missing = [u for u in units if tuple(u) not in covmap]
if missing:
    fail("%d spec units without a coverage line, first %s" % (len(missing), missing[0]))
extra = [k for k in covmap if list(k) not in units]
if extra:
    fail("%d coverage lines match no unit, first %s" % (len(extra), extra[0]))
if not missing and not extra:
    ok("coverage: %d units, every one mapped" % len(units))
used = {r for v in covmap.values() if not v.startswith("NOT:") for r in v.split(",")}
for n in sorted(spec_new):
    if n not in used:
        fail("spec test %s is used by no coverage line" % n)

# ---- 5. FOLLOWUPS
disp, close = {}, {}
for l in PL:
    m = re.match(r"^DISP (\S+) (apply|park) (.+)$", l)
    if m:
        if m.group(1) in disp:
            fail("DISP twice: " + m.group(1))
        disp[m.group(1)] = (m.group(2), m.group(3))
    m = re.match(r"^CLOSE (\S+) (G\d)$", l)
    if m:
        close[m.group(1)] = m.group(2)
groups = set(re.findall(r"^\| (G\d) \| ", plan, re.M))
entries = {}
for m in re.finditer(r"(?ms)^## (\S+)\n(.*?)(?=^## |\Z)", fu):
    n, body = m.groups()
    st = re.search(r"^- Status: (\S+)", body, re.M)
    ow = re.search(r"^- Owning phase: (.*)$", body, re.M)
    entries[n] = (st.group(1) if st else "", ow.group(1) if ow else "")
need = [n for n, (st, ow) in entries.items() if re.search("preset", ow, re.I) and st in ("deferred-minor", "deferred", "owed-to-build", "open")]
for n in need:
    st = entries[n][0]
    if st == "owed-to-build":
        if n not in close:
            fail("owed-to-build %s has no CLOSE line" % n)
        elif close[n] not in groups:
            fail("CLOSE %s names unknown group %s" % (n, close[n]))
    elif n not in disp:
        fail("deferred-minor with no disposition: " + n)
for n in list(disp) + list(close):
    if n not in entries:
        fail("DISP/CLOSE names no FOLLOWUPS entry: " + n)
for n, (k, w) in disp.items():
    if k == "apply" and w.split()[0] not in groups:
        fail("DISP %s apply names unknown group %s" % (n, w.split()[0]))
for n, (k, w) in disp.items():
    if k == "park" and w.startswith("Preset plan r1 fold"):
        fail("DISP %s is parked to the plan's own r1 fold: the fold writes it as apply <group>" % n)
if not fails:
    ok("FOLLOWUPS: %d entries dispositioned, %d closing lines" % (len(need), len(close)))

# ---- 6. E1
old = "except for the Roles checkboxes (§PM-1), the instruction (§PM-1) and item 4's sentence (§PM-6)."
new = "Co-signer's disabled checkbox on `owner-heir` and `owner-heir-tr` (§PM-1) and a step 1 preset change that unticks a lone Co-signer (§PM-2)"
spec = fold(spec)
if post:
    if new in spec:
        ok("E1: new text present")
    else:
        fail("E1: new text absent")
else:
    if old in spec or new in spec:
        ok("E1: old or new text present")
    else:
        fail("E1: neither old nor new text present")

# ---- 7. QUOTE
nq = 0
for l in PL:
    m = re.match(r"^QUOTE (\S+) (.+)$", l)
    if m:
        nq += 1
        if m.group(2) not in spec:
            fail("QUOTE %s not in the spec: %s" % (m.group(1), m.group(2)[:50]))
if not fails:
    ok("%d QUOTE lines checked" % nq)

print("RESULT: %d failure(s)" % fails)
sys.exit(1 if fails else 0)
