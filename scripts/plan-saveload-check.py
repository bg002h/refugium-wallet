#!/usr/bin/env python3
"""plan-saveload-check.py: machine checks of the GUI save/load v0 build plan (its static part).

Reads (paths from the environment; PLAN, SPEC, COV default to this repository's files; FOLLOWUPS is
required, exit 2 when unset; SL_BASE_REV is the revision the GONE quotes are read at):
  PLAN, SPEC, COV, FOLLOWUPS, SL_BASE_REV
Usage: plan-saveload-check.py [--after <group>]   exit 0 = all ok, 1 = a failure line printed.
Run from the repository root (the checks read the crates' test files and the plan, spec and coverage files).

Checks:
 1. the row index: its sl<n>_ rows equal the spec's TRACE rows (SL-14), the group's phase digit equals the
    row's phase, every slp<n>_ row has its group's digit, crate and binary agree, no row twice;
 2. FILTER lines name only index rows of their group, crate and binary, and the union is the index;
 3. CHANGE lines equal the spec's SL-17 "Existing tests that change" table, each a `fn` in its test file;
    CONST lines name `const <NAME>` in crates/mr-gui/tests/<file>.rs; GOLDEN lines name a golden file;
 4. the coverage TSV: every normative unit of SL-2..SL-13 and SL-16 has a line and no line matches no unit,
    each quote occurs in its unit, each row is an index row, a SL-E<n> erratum, `existing:<fn>`, `NOT:<owner>`
    or `ITEM:<slug>`; SL-17 and SL-18 lines name the spec's tests and slugs; every index row is used;
 5. every `saveload-*` FOLLOWUPS entry that is deferred-minor, owed-to-build or open has a DISP line (apply
    <group> in the plan, or park <owner>); every owed-to-build entry has a CLOSE line with a group of the plan;
    no DISP or CLOSE names an unknown entry; every SL-18 slug has a CLOSE or DISP line;
 6. ERRATA lines: every spec erratum (the full set) has one; its groups are plan groups; GONE quotes occur in the
    file at SL_BASE_REV; with --after <G>, the GONE quotes of groups up to G are absent from the file, and the
    EDIT quotes are present; EDIT quotes occur verbatim in the spec (or are the SL-18-1 sentence);
 7. QUOTE lines occur verbatim in the spec; the SLOTS pairs equal 1 + u64 mod 48; VECTOR tags are hex;
 8. with --after <G>: CRATE lines of groups up to G are in Cargo.lock; VECTOR tags are in the test file;
    the BENCH test exists and is ignored (after P1d); the fuzz target exists and the root manifest excludes
    `fuzz` (after P1d); KDF_FROZEN is not pending (after P1d, only with --want-frozen).
Does not check: whether a row's expectation is what the spec means; the wording of any text.
"""
import os, re, sys, glob, subprocess

fails = 0


def fail(m):
    global fails
    fails += 1
    print("FAIL", m)


def ok(m):
    print("ok  ", m)


def env(k, d):
    return os.environ.get(k) or d


plan = open(env("PLAN", "design/PLAN_gui_save_load_v0.md"), encoding="utf-8").read()
spec = open(env("SPEC", "design/SPEC_gui_save_load_v0.md"), encoding="utf-8").read()
cov = open(env("COV", "design/PLAN_gui_save_load_v0-coverage.tsv"), encoding="utf-8").read().split("\n")
if not os.environ.get("FOLLOWUPS"):
    print("usage: FOLLOWUPS=<the follow-ups file> plan-saveload-check.py [--after <group>] [--want-frozen]")
    sys.exit(2)
fu = open(os.environ["FOLLOWUPS"], encoding="utf-8").read()
BASE = env("SL_BASE_REV", "")
PL = plan.split("\n")
argv = sys.argv[1:]
after = argv[argv.index("--after") + 1] if "--after" in argv else None
want_frozen = "--want-frozen" in argv
CRATES = {"view": "refugium-view", "gui": "mr-gui"}
BIN = {"view": "save_file", "gui": "save_load_behaviour"}


def fold(s):
    return re.sub(r"\s+", " ", s).strip()


def le(g, h):  # group g is at or before group h
    return GROUPS.index(g) <= GROUPS.index(h)


def section(text, name):
    m = re.search(r"^## " + re.escape(name) + r"\b.*?$(.*?)(?=^## |\Z)", text, re.M | re.S)
    return m.group(1) if m else ""


def fn_in(path, name, ignored=None):
    if not os.path.exists(path):
        return False
    t = open(path, encoding="utf-8").read()
    pat = r"(?m)^(?:#\[[^\n]*\]\s*\n)*\s*(?:pub )?fn %s\b" % re.escape(name)
    m = re.search(pat, t)
    if not m:
        return False
    if ignored is None:
        return True
    return ("#[ignore" in m.group(0)) == ignored


def test_exists_any(name):
    for c in CRATES.values():
        for p in glob.glob("crates/%s/tests/*.rs" % c) + glob.glob("crates/%s/tests/*/*.rs" % c):
            if fn_in(p, name):
                return True
    return False


def at_base(path):
    if not BASE:
        return None
    r = subprocess.run(["git", "show", "%s:%s" % (BASE, path)], capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else None


# ---- groups
gm = [l for l in PL if l.startswith("GROUPS ")]
GROUPS = gm[0].split()[1:] if gm else []
if not GROUPS:
    fail("no GROUPS line")
phases = {g[1] for g in GROUPS}
if phases != set("1234567"):
    fail("GROUPS do not cover phases 1..7: %s" % sorted(phases))

# ---- 1. index
trace = {}
tsec = section(spec, "SL-14")
for l in tsec.split("\n"):
    m = re.match(r"^\| (sl(\d)_\w+) \|.*\| (\d) \|$", l)
    if m:
        trace[m.group(1)] = m.group(3)
idx = {}
for l in PL:
    m = re.match(r"^\| `(slp?\d_\w+)` \| (view|gui) \| (\w+) \| (P\d[a-d]?) \|$", l)
    if m:
        n, c, bn, g = m.groups()
        if n in idx:
            fail("index row twice: " + n)
        idx[n] = (c, bn, g)
mine = {n for n in idx if re.match(r"sl\d_", n)}
if mine != set(trace):
    fail("index sl rows differ from TRACE: only plan %s, only spec %s" % (sorted(mine - set(trace)), sorted(set(trace) - mine)))
for n, (c, bn, g) in idx.items():
    if bn != BIN[c]:
        fail("row %s: binary %s is not %s's %s" % (n, bn, c, BIN[c]))
    if g not in GROUPS:
        fail("row %s: unknown group %s" % (n, g))
        continue
    d = re.match(r"slp?(\d)_", n).group(1)
    if g[1] != d:
        fail("row %s: group %s is not phase %s" % (n, g, d))
    if n in trace and trace[n] != d:
        fail("row %s: phase digit differs from TRACE phase %s" % (n, trace[n]))
if not fails:
    ok("index: %d rows (%d TRACE), phases and binaries agree" % (len(idx), len(mine)))

# ---- 2. FILTER
allf = []
for l in PL:
    m = re.match(r"^FILTER (P\d[a-d]?) (view|gui) (\w+) (.+)$", l)
    if not m:
        continue
    g, c, bn, names = m.groups()
    for n in names.split():
        allf.append(n)
        if n not in idx:
            fail("FILTER names %s, not an index row" % n)
        elif idx[n] != (c, bn, g):
            fail("FILTER %s: row %s is %s in the index" % (g, n, idx[n]))
if sorted(allf) != sorted(idx):
    fail("FILTER union differs from the index")
else:
    ok("FILTER lines cover the %d rows" % len(idx))

# ---- 3. CHANGE, CONST, GOLDEN
spec_chg = set()
s17 = section(spec, "SL-17")
for l in s17.split("\n"):
    m = re.match(r"^\| mr-gui (\w+)::(\w+) \|", l)
    if m:
        spec_chg.add(("gui", m.group(1), m.group(2)))
chg = {}
for l in PL:
    m = re.match(r"^CHANGE (view|gui) (\w+) (\w+) (P\d[a-d]?)$", l)
    if m:
        c, bn, n, g = m.groups()
        if (c, bn, n) in chg:
            fail("CHANGE twice: " + n)
        chg[(c, bn, n)] = g
        if g not in GROUPS:
            fail("CHANGE %s: unknown group %s" % (n, g))
if set(chg) != spec_chg:
    fail("CHANGE lines differ from SL-17: only plan %s, only spec %s" % (sorted(set(chg) - spec_chg), sorted(spec_chg - set(chg))))
else:
    ok("CHANGE lines equal SL-17's table (%d)" % len(chg))
for (c, bn, n) in chg:
    if not fn_in("crates/%s/tests/%s.rs" % (CRATES[c], bn), n):
        fail("CHANGE test is no fn in %s: %s" % (bn, n))
for l in PL:
    m = re.match(r"^CONST (\w+) (\w+) (P\d[a-d]?)$", l)
    if m:
        f, n, g = m.groups()
        p = "crates/mr-gui/tests/%s.rs" % f
        if not (os.path.exists(p) and re.search(r"(?m)^const %s\b" % n, open(p, encoding="utf-8").read())):
            fail("CONST %s is not a const in %s" % (n, p))
    m = re.match(r"^GOLDEN ([\w-]+) (P\d[a-d]?)$", l)
    if m and not os.path.exists("crates/mr-gui/tests/goldens/%s@1x.png" % m.group(1)):
        fail("GOLDEN %s: no file" % m.group(1))

# ---- 4. coverage
def blocks(s):
    out, cur = [], []
    for ln in s.split("\n"):
        st = ln.strip()
        if not st:
            if cur:
                out.append(" ".join(cur)); cur = []
            continue
        if re.match(r"^(- |\d+\. |\| )", ln) and cur and not ln.startswith("   "):
            out.append(" ".join(cur)); cur = []
        if re.match(r"^\|[-| ]+\|$", st) or re.match(r"^\| (Offset|Kind|Rule|Ruling|Test|Phase) ", st):
            continue
        cur.append(st)
    if cur:
        out.append(" ".join(cur))
    return out


SECS = ["SL-2", "SL-3", "SL-4", "SL-5", "SL-6", "SL-7", "SL-8", "SL-9", "SL-10", "SL-11", "SL-12", "SL-13", "SL-16"]
units = []
for n in SECS:
    for b in blocks(section(spec, n)):
        units.append((n, fold(b)))
erra = {}
for l in PL:
    m = re.match(r"^ERRATA (SL-E\d+) (\S+)$", l)
    if m:
        erra[m.group(1)] = m.group(2).split(",")
slugs = re.findall(r"`(saveload-[\w-]+)`", section(spec, "SL-18"))
used = set()
claimed = [0] * len(units)
extra = []
s17f = fold(s17)
s18f = fold(section(spec, "SL-18"))
for ln in cov:
    if not ln.strip():
        continue
    f = ln.split("\t")
    if len(f) != 3:
        fail("coverage line is not 3 tab fields: " + ln[:60]); continue
    sec, q, row = f
    q = fold(q)
    if sec == "SL-17":
        if q not in s17f:
            fail("coverage quote not in SL-17: " + q[:40])
    elif sec == "SL-18":
        if q not in s18f:
            fail("coverage quote not in SL-18: " + q[:40])
    else:
        cand = [i for i, (n, b) in enumerate(units) if n == sec and q in b]
        if not cand:
            fail("coverage quote not in %s: %s" % (sec, q[:40])); continue
        if len(cand) > 1:
            fail("coverage quote in %s is ambiguous (%d units): %s" % (sec, len(cand), q[:40])); continue
        claimed[cand[0]] += 1
    if row.startswith("NOT:"):
        continue
    for r in row.split(","):
        if r.startswith("existing:"):
            if not test_exists_any(r[9:]):
                fail("existing: %s is not a test fn" % r[9:])
        elif r.startswith("ITEM:"):
            extra.append(r[5:])
            if r[5:] not in slugs:
                fail("ITEM %s is no SL-18 slug" % r[5:])
        elif re.match(r"^SL-E\d+$", r):
            if r not in erra:
                fail("coverage row %s has no ERRATA line" % r)
        elif r in idx:
            used.add(r)
        else:
            fail("coverage row %s is not in the index" % r)
miss = [i for i, c in enumerate(claimed) if c == 0]
if miss:
    fail("%d spec units without a coverage line, first: %s %s" % (len(miss), units[miss[0]][0], units[miss[0]][1][:60]))
else:
    ok("coverage: %d units, every one mapped" % len(units))
for n in sorted(set(idx) - used):
    fail("index row %s is used by no coverage line" % n)
for s in slugs:
    if s not in extra:
        fail("SL-18 slug %s has no coverage line" % s)
for fn in [n for (_, _, n) in spec_chg]:
    if "existing:" + fn not in cov_rows if False else False:
        pass
covtxt = "\n".join(cov)
for (_, _, n) in spec_chg:
    if "\texisting:" + n not in covtxt:
        fail("SL-17 test %s has no coverage line" % n)

# ---- 5. FOLLOWUPS
disp, close = {}, {}
for l in PL:
    m = re.match(r"^DISP (\S+) (apply|park) (.+)$", l)
    if m:
        if m.group(1) in disp:
            fail("DISP twice: " + m.group(1))
        disp[m.group(1)] = (m.group(2), m.group(3))
    m = re.match(r"^CLOSE (\S+) (P\d[a-d]?)$", l)
    if m:
        close[m.group(1)] = m.group(2)
entries = {}
for m in re.finditer(r"(?ms)^## (saveload-\S+)\n(.*?)(?=^## |\Z)", fu):
    n, body = m.groups()
    st = re.search(r"^- Status: (\S+)", body, re.M)
    entries[n] = st.group(1) if st else ""
need = [n for n, st in entries.items() if st in ("deferred-minor", "deferred", "owed-to-build", "open")]
for n in need:
    if entries[n] == "owed-to-build":
        if n not in close:
            fail("owed-to-build %s has no CLOSE line" % n)
        elif close[n] not in GROUPS:
            fail("CLOSE %s names unknown group %s" % (n, close[n]))
    elif n not in disp:
        fail("deferred-minor with no disposition: " + n)
for n in list(disp) + list(close):
    if n not in entries:
        fail("DISP/CLOSE names no FOLLOWUPS entry: " + n)
for n, (k, w) in disp.items():
    if k == "apply" and w.split()[0] not in GROUPS:
        fail("DISP %s apply names unknown group %s" % (n, w.split()[0]))
for s in slugs:
    if s not in close and s not in disp:
        fail("SL-18 slug %s has no CLOSE or DISP line" % s)
if not fails:
    ok("FOLLOWUPS: %d entries dispositioned, %d closing lines" % (len(need), len(close)))

# ---- 6. ERRATA
spec_err = set(re.findall(r"^- \*\*(SL-E\d+)", section(spec, "SL-15"), re.M))
if set(erra) != spec_err:
    fail("ERRATA lines differ from SL-15: only plan %s, only spec %s" % (sorted(set(erra) - spec_err), sorted(spec_err - set(erra))))
for e, gs in erra.items():
    for g in gs:
        if g not in GROUPS:
            fail("ERRATA %s names unknown group %s" % (e, g))
specf = fold(spec)
nedit = ngone = 0
for l in PL:
    m = re.match(r"^GONE (SL-E\d+) (\S+) (.+)$", l)
    if m:
        e, f, q = m.groups(); ngone += 1
        if e not in erra:
            fail("GONE for %s has no ERRATA line" % e); continue
        base = at_base(f)
        if base is None:
            fail("GONE %s: cannot read %s at SL_BASE_REV %r" % (e, f, BASE))
        elif fold(q) not in fold(base):
            fail("GONE %s: quote not in %s at the base revision: %s" % (e, f, q[:40]))
        if after and le(erra[e][0], after):
            cur = fold(open(f, encoding="utf-8").read())
            if fold(q) in cur:
                fail("GONE %s still present in %s after %s: %s" % (e, f, after, q[:40]))
    m = re.match(r"^EDIT (SL-E\d+|SL-18-1) (P\d[a-d]?) (\S+) (.+)$", l)
    if m:
        e, g, f, q = m.groups(); nedit += 1
        if e != "SL-18-1" and e not in erra:
            fail("EDIT for %s has no ERRATA line" % e)
        if g not in GROUPS:
            fail("EDIT %s unknown group %s" % (e, g))
        if fold(q) not in specf:
            fail("EDIT %s: quote not in the spec: %s" % (e, q[:40]))
        if after and le(g, after) and fold(q) not in fold(open(f, encoding="utf-8").read()):
            fail("EDIT %s: quote absent from %s after %s: %s" % (e, f, after, q[:40]))
    m = re.match(r"^MANUAL (SL-E\d+) (P\d[a-d]?)$", l)
    if m and m.group(1) not in erra:
        fail("MANUAL for %s has no ERRATA line" % m.group(1))
if not fails:
    ok("ERRATA: %d errata, %d GONE, %d EDIT" % (len(erra), ngone, nedit))

# ---- 7. QUOTE, SLOTS, VECTOR
nq = 0
for l in PL:
    m = re.match(r"^QUOTE (\S+) (.+)$", l)
    if m:
        nq += 1
        if fold(m.group(2)) not in specf:
            fail("QUOTE %s not in the spec: %s" % (m.group(1), m.group(2)[:50]))
sl = [l for l in PL if l.startswith("SLOTS ")]
if len(sl) != 1:
    fail("expected one SLOTS line")
else:
    for p in sl[0].split()[1:]:
        v, s = p.split(":")
        if 1 + int(v) % 48 != int(s):
            fail("SLOTS %s: slot is %d" % (p, 1 + int(v) % 48))
vec = [re.match(r"^VECTOR (P\d[a-d]?) (\w+) (\S+) ([0-9a-f]+)$", l) for l in PL if l.startswith("VECTOR ")]
for m in vec:
    if not m or len(m.group(4)) not in (32, 64):
        fail("bad VECTOR line")
if not fails:
    ok("%d QUOTE lines, SLOTS recomputed, %d VECTOR lines well formed" % (nq, len(vec)))

# ---- 8. after a group
kf = [l for l in PL if l.startswith("KDF_FROZEN ")]
if len(kf) != 1 or not (kf[0].startswith("KDF_FROZEN pending") or re.match(r"^KDF_FROZEN m_kib=262144 passes=([3-9]|1[0-9]|20) lanes=1 machine=.+", kf[0])):
    fail("KDF_FROZEN line is neither `pending` nor `m_kib=.. passes=.. lanes=1 machine=..`")
if after:
    lock = open("Cargo.lock", encoding="utf-8").read()
    for l in PL:
        m = re.match(r"^CRATE (P\d[a-d]?) (\S+)$", l)
        if m and le(m.group(1), after) and not re.search(r'(?m)^name = "%s"$' % re.escape(m.group(2)), lock):
            fail("CRATE %s (group %s) is not in Cargo.lock" % (m.group(2), m.group(1)))
    for m in vec:
        if m and le(m.group(1), after):
            t = open("crates/refugium-view/tests/save_file.rs", encoding="utf-8").read().lower() if os.path.exists("crates/refugium-view/tests/save_file.rs") else ""
            if m.group(4) not in re.sub(r"[^0-9a-f]", "", t) and m.group(4) not in t:
                fail("VECTOR %s tag not found in tests/save_file.rs" % m.group(2))
    if le("P1d", after):
        for l in PL:
            m = re.match(r"^BENCH view (\w+) (\w+)$", l)
            if m and not fn_in("crates/refugium-view/tests/%s.rs" % m.group(1), m.group(2), ignored=True):
                fail("BENCH %s is not an ignored test" % m.group(2))
        if not os.path.exists("fuzz/fuzz_targets/save_body.rs"):
            fail("fuzz/fuzz_targets/save_body.rs is missing")
        if not re.search(r'(?m)^exclude\s*=\s*\[[^\]]*"fuzz"', open("Cargo.toml", encoding="utf-8").read()):
            fail("root Cargo.toml does not exclude fuzz")
        if want_frozen and kf and kf[0].startswith("KDF_FROZEN pending"):
            fail("KDF_FROZEN is pending: the freeze commit (P1d step 4) has not landed")
if not fails:
    ok("post-state checks%s" % (" after " + after if after else " (none asked)"))

print("RESULT: %d failure(s)" % fails)
sys.exit(1 if fails else 0)
