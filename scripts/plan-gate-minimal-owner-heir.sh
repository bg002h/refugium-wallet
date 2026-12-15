#!/usr/bin/env bash
# plan-gate-minimal-owner-heir.sh: machine checks for design/PLAN_minimal_owner_heir.md and its coverage map.
#
# Usage: scripts/plan-gate-minimal-owner-heir.sh <stage>      stages: rows coverage impact tchange phases filters spec | all
#   no stage, or an unknown stage: usage on stderr, exit 2.   all: runs and prints every stage (even after a failure).
#   exit 0 every selected stage passed; 1 a stage failed; 2 bad usage; 3 a stage could not run (a tool or base tree missing).
# Env (defaults in brackets): PLAN [design/PLAN_minimal_owner_heir.md]  COVERAGE [design/PLAN_minimal_owner_heir-coverage.tsv]
#   SPEC [design/SPEC_minimal_owner_heir.md]  RW_BASE [/scratch/cache/plan-moh-rw] MR_BASE [/scratch/cache/plan-moh-mr]
#   (base worktrees of refugium-wallet at 06ca2b64 and mnemonic-refugium at d07a8a379)
#   LIST_DIR [$TMPDIR or /scratch/cache/tmp, /plan-moh-lists]: rw-list.txt and mr-list.txt, the `cargo nextest list --workspace`
#   output of the bases; a missing file is made by running nextest list in the base worktree (rw through `nix develop .# -c`).
#
# Stages:
#   rows      every spec section 11 row (R-1..R-66, M-1..M-40, 106) appears once in the plan's phase tables with the spec's exact test name and the
#             sha256 prefix of its Expected cell; plan rows P-* have unique `moh_p_` names; no test name is used twice; a row sits in the phase
#             whose table of rows lists it.
#   coverage  every TSV quote occurs in the spec (whitespace-normalised); every target is a plan row, `phase <id>`, or `not this plan's: <owner>`.
#   impact    section 10 items 1..32 each map to a phase whose Build impact column lists the item (item 15 is deferred).
#   tchange   T1..T26 each map to a phase whose Tests-that-change column lists it; every file path named exists at a base.
#   phases    one repo per phase, the dependencies are phases that come earlier in the table (acyclic), each phase with rows has a RED command
#             naming exactly its rows, rows live in files of its own repo.
#   filters   every printed RED command matches 0 tests on base (RED by absence; an `(extends)` row matches exactly 1) and each of its names too; every T that names a test matches 1.
#   spec      `bash scripts/spec-gate-minimal-owner-heir.sh` passes.
#
# Does NOT cover: that a RED row fails for the reason its RED observable cell gives; that a cited spec line says what a summary says; test-body
# behaviour; screen wording; the Rewalk steps; the toolkit `manual` CI job; whether a phase fits one builder's context; pictures; that two lanes' files merge.
set -uo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
stage=${1:-}
case "$stage" in
  rows|coverage|impact|tchange|phases|filters|spec|all) ;;
  *) echo "usage: $0 <rows|coverage|impact|tchange|phases|filters|spec|all>" >&2; exit 2 ;;
esac
export PLAN=${PLAN:-$ROOT/design/PLAN_minimal_owner_heir.md}
export COVERAGE=${COVERAGE:-$ROOT/design/PLAN_minimal_owner_heir-coverage.tsv}
export SPEC=${SPEC:-$ROOT/design/SPEC_minimal_owner_heir.md}
export RW_BASE=${RW_BASE:-/scratch/cache/plan-moh-rw}
export MR_BASE=${MR_BASE:-/scratch/cache/plan-moh-mr}
export LIST_DIR=${LIST_DIR:-${TMPDIR:-/scratch/cache/tmp}/plan-moh-lists}

run_spec() {
  if bash "$ROOT/scripts/spec-gate-minimal-owner-heir.sh" >"${TMPDIR:-/scratch/cache/tmp}/plan-moh-specgate.out" 2>&1; then
    echo "stage spec: PASS ($(tail -n 1 "${TMPDIR:-/scratch/cache/tmp}/plan-moh-specgate.out"))"; return 0
  fi
  echo "stage spec: FAIL"; tail -n 5 "${TMPDIR:-/scratch/cache/tmp}/plan-moh-specgate.out"; return 1
}

make_list() {  # make_list <base dir> <out file> <rw|mr>
  local base=$1 out=$2 kind=$3
  [ -s "$out" ] && return 0
  [ -d "$base" ] || { echo "stage filters: base tree $base missing" >&2; return 3; }
  mkdir -p "$(dirname "$out")"
  if [ "$kind" = rw ]; then
    (cd "$base" && nix develop .# -c cargo nextest list --locked --workspace >"$out" 2>"$out.err")
  else
    (cd "$base" && cargo nextest list --locked --workspace >"$out" 2>"$out.err")
  fi
  [ -s "$out" ]
}

run_py() {
  python3 -I - "$1" <<'PY'
import hashlib, os, re, sys
stage = sys.argv[1]
PLAN, COV, SPEC = os.environ["PLAN"], os.environ["COVERAGE"], os.environ["SPEC"]
RW, MR, LD = os.environ["RW_BASE"], os.environ["MR_BASE"], os.environ["LIST_DIR"]
plan = open(PLAN).read().split("\n")
spec_lines = open(SPEC).read().split("\n")
fails = []


def fail(m):
    fails.append(m)


def norm(s):
    return re.sub(r"\s+", " ", s)


def cells(l):
    return [c.strip() for c in l.strip().strip("|").split(" | ")]


# ---- plan parse
phases = {}      # id -> dict
order = []
rows = {}        # id -> dict (plan row tables)
cur = None
for l in plan:
    m = re.match(r"^### Phase (\S+): ", l)
    if m:
        cur = m.group(1)
        continue
    if l.startswith("## "):
        cur = None if not l.startswith("## 1.") else cur
    if not l.startswith("| "):
        continue
    c = cells(l)
    if re.match(r"^(M\d+|W\d+|TK|P|J)$", c[0]) and len(c) == 9:
        phases[c[0]] = dict(repo=c[1], title=c[2], dep=c[3], lane=c[4], cls=c[5], rows=[] if c[6] == "-" else [x.strip() for x in c[6].split(",")],
                            tch=[] if c[7] == "-" else [x.strip() for x in c[7].split(",")],
                            imp=[] if c[8] == "-" else [int(x) for x in c[8].split(",")])
        order.append(c[0])
    elif re.match(r"^[RM]-\d+$|^P-[A-Za-z0-9]+$", c[0]) and len(c) == 7:
        rows.setdefault(c[0], []).append(dict(test=re.sub(r" \(extends\)$", "", c[1]).strip("`"), ext=c[1].endswith("(extends)"), binary=c[2], file=c[3], hash=c[4], red=c[5], wrong=c[6], phase=cur))
tt = {}
for l in plan:
    if l.startswith("| T"):
        c = cells(l)
        if re.match(r"^T\d+$", c[0]) and len(c) == 5:
            tt[c[0]] = dict(phase=c[1], what=c[2], count=c[3])
imp = {}
for l in plan:
    if l.startswith("| I"):
        c = cells(l)
        if re.match(r"^I\d+$", c[0]) and len(c) == 3:
            imp[int(c[0][1:])] = c[1]
cmds = []   # (phase, pkg, [names], line)
curp = None
for l in plan:
    m = re.match(r"^### Phase (\S+): ", l)
    if m:
        curp = m.group(1)
    m = re.match(r"^    (?:nix develop \.# -c )?cargo nextest run --locked -p (\S+) -E 'test\(/\(\^\|::\)\(([^)]*)\)\$/\)'$", l)
    if m:
        cmds.append((curp, m.group(1), m.group(2).split("|"), l.strip()))


def spec_rows():
    out = {}
    for l in spec_lines[1386:1499]:
        if not l.startswith("| ") or l.startswith("| Spec"):
            continue
        c = cells(l)
        m = re.match(r"([RM]-\d+) `([^`]+)`", c[1])
        if m:
            out[m.group(1)] = (m.group(2), hashlib.sha256(c[2].encode()).hexdigest()[:8])
    return out


def load_list(name):
    p = os.path.join(LD, name)
    if not os.path.exists(p) or os.path.getsize(p) == 0:
        return None
    ents = []
    for l in open(p):
        l = l.rstrip("\n")
        if not l or l.startswith(" ") or " " not in l:
            continue
        b, t = l.split(" ", 1)
        ents.append((b, t.strip()))
    return ents


def matches(ents, pkg, rx):
    r = re.compile(rx)
    return [t for b, t in ents if (b == pkg or b.startswith(pkg + "::")) and r.search(t)]


if stage == "rows":
    sr = spec_rows()
    if len(sr) != 106:
        fail("spec section 11 has %d rows, expected 106" % len(sr))
    names = {}
    for rid, (nm, h) in sr.items():
        got = rows.get(rid)
        if not got:
            fail("spec row %s missing from the plan" % rid); continue
        if len(got) != 1:
            fail("row %s appears %d times" % (rid, len(got))); continue
        g = got[0]
        if g["test"] != nm:
            fail("row %s test name %s, spec says %s" % (rid, g["test"], nm))
        if g["hash"] != h:
            fail("row %s spec-cell hash %s, spec now %s (the spec moved)" % (rid, g["hash"], h))
    for rid, got in rows.items():
        if rid.startswith("P-"):
            if len(got) != 1:
                fail("plan row %s appears %d times" % (rid, len(got)))
            elif not got[0]["test"].startswith("moh_p_"):
                fail("plan row %s name %s lacks moh_p_" % (rid, got[0]["test"]))
        elif rid not in sr:
            fail("plan row %s is not in spec section 11" % rid)
        for g in got:
            names.setdefault(g["test"], []).append(rid)
            if g["phase"] is None or rid not in phases.get(g["phase"], {}).get("rows", []):
                fail("row %s sits in phase %s whose Rows column does not list it" % (rid, g["phase"]))
    for n, ids in names.items():
        if len(ids) != 1:
            fail("test name %s used by %s" % (n, ids))
    for pid, p in phases.items():
        for r in p["rows"]:
            if r not in rows:
                fail("phase %s lists row %s with no row table entry" % (pid, r))
    print("rows: %d spec rows, %d plan rows (%d P-)" % (len(sr), len(rows), len([r for r in rows if r.startswith('P-')])))

elif stage == "coverage":
    sp = norm(" ".join(spec_lines))
    n = 0
    for i, l in enumerate(open(COV).read().split("\n")):
        if i == 0 or not l:
            continue
        c = l.split("\t")
        if len(c) != 3:
            fail("coverage line %d: %d columns" % (i + 1, len(c))); continue
        q, sec, tg = c
        n += 1
        if norm(q) not in sp:
            fail("coverage line %d: quote not in spec: %s" % (i + 1, q[:60]))
        if tg in rows:
            pass
        elif re.match(r"^phase (\S+)$", tg) and tg.split()[1] in phases:
            pass
        elif re.match(r"^covered by (\S+)$", tg) and tg.split()[2] in rows:
            pass
        elif re.match(r"^not this plan's: \S", tg):
            pass
        else:
            fail("coverage line %d: target %r is not a plan row, phase, or owner" % (i + 1, tg))
    if n < 100:
        fail("coverage has only %d rows" % n)
    print("coverage: %d quotes checked" % n)

elif stage == "impact":
    got = 0
    for k in range(1, 33):
        ph = imp.get(k)
        if ph is None:
            fail("build impact item %d has no row" % k); continue
        got += 1
        if k == 15:
            if ph != "PIC-deferred":
                fail("item 15 must be PIC-deferred")
            continue
        if ph not in phases:
            fail("item %d closed by unknown phase %s" % (k, ph)); continue
        if k not in phases[ph]["imp"]:
            fail("item %d closed by %s whose Build impact column lacks it" % (k, ph))
    for pid, p in phases.items():
        for k in p["imp"]:
            if not 1 <= k <= 32:
                fail("phase %s lists item %d" % (pid, k))
    print("impact: %d items mapped" % got)

elif stage == "tchange":
    got = 0
    for k in range(1, 27):
        t = tt.get("T%d" % k)
        if not t:
            fail("T%d has no row" % k); continue
        got += 1
        p = phases.get(t["phase"])
        if not p:
            fail("T%d phase %s unknown" % (k, t["phase"])); continue
        if "T%d" % k not in p["tch"]:
            fail("T%d: phase %s Tests-that-change column lacks it" % (k, t["phase"]))
        for path in re.findall(r"`([^`]*\.(?:rs|py))", t["what"]):
            path = path.split(" ")[0]
            if not any(os.path.exists(os.path.join(b, path)) for b in (RW, MR)):
                if "/" in path:
                    fail("T%d: %s exists at neither base" % (k, path))
    for pid, p in phases.items():
        for t in p["tch"]:
            if t not in tt or tt[t]["phase"] != pid:
                fail("phase %s lists %s but the T table maps it to %s" % (pid, t, tt.get(t, {}).get("phase")))
    print("tchange: %d T rows mapped" % got)

elif stage == "phases":
    ids = set(phases)
    seen = set()
    for pid in order:
        p = phases[pid]
        if p["repo"] not in ("rw", "mr", "tk"):
            fail("phase %s repo %s" % (pid, p["repo"]))
        d = re.sub(r"M(\d)\.\.M(\d)", lambda m: " ".join("M%d" % i for i in range(int(m.group(1)), int(m.group(2)) + 1)), p["dep"])
        deps = re.findall(r"\b(?:M\d+|W\d+|TK|J|P)\b", d)
        for x in deps:
            if x not in ids:
                fail("phase %s depends on unknown %s" % (pid, x))
            elif x not in seen:
                fail("phase %s depends on %s which is not earlier in the table (cycle or order)" % (pid, x))
        if not deps and not p["dep"].startswith("base"):
            fail("phase %s dependency %r names neither a phase nor base" % (pid, p["dep"]))
        seen.add(pid)
        pr = [c for c in cmds if c[0] == pid]
        want = [rows[r][0]["test"] for r in p["rows"] if r in rows]
        have = [n for c in pr for n in c[2]]
        if sorted(want) != sorted(have):
            fail("phase %s: RED command names %s differ from its rows %s" % (pid, sorted(have), sorted(want)))
        for r in p["rows"]:
            for g in rows.get(r, []):
                f = g["file"]
                inrw = f.startswith("crates/refugium-") or f.startswith("crates/mr-gui")
                inmr = f.startswith("crates/mr-sitting") or f.startswith("crates/mr-codec") or f.startswith("crates/mr-cli")
                if (p["repo"] == "rw" and not inrw) or (p["repo"] == "mr" and not inmr):
                    fail("row %s file %s is not in repo %s" % (r, f, p["repo"]))
        if p["rows"] == [] and pid not in ("TK", "P", "J"):
            fail("phase %s has no rows" % pid)
        if not p["lane"]:
            fail("phase %s has no lane" % pid)
    print("phases: %d phases, %d RED commands" % (len(phases), len(cmds)))

elif stage == "filters":
    rw, mr = load_list("rw-list.txt"), load_list("mr-list.txt")
    if rw is None or mr is None:
        print("filters: nextest list files missing in %s" % LD); sys.exit(3)
    n = 0
    for pid, pkg, names, line in cmds:
        ents = rw if line.startswith("nix develop") else mr
        rx = r"(^|::)(%s)$" % "|".join(names)
        got = matches(ents, pkg, rx)
        extn = set(g["test"] for p in [phases[pid]] for r in p["rows"] for g in rows.get(r, []) if g["ext"])
        n += 1
        want = len([x for x in names if x in extn])
        if len(got) != want:
            fail("phase %s: command matches %d tests on base (expected %d): %s" % (pid, len(got), want, got[:2]))
        for nm in names:
            has = bool(matches(ents, pkg, r"(^|::)%s$" % nm))
            if has != (nm in extn):
                fail("phase %s: name %s %s on base (extends=%s)" % (pid, nm, "exists" if has else "is absent", nm in extn))
    for k, t in tt.items():
        if t["count"] != "1":
            continue
        for nm, bin_ in re.findall(r"`(\w+)` \(([\w:-]+)(?: [\w_]+)?\)", t["what"]):
            pkg = bin_.split("::")[0]
            ents = rw if pkg in ("refugium-view", "mr-gui", "refugium-node") else mr
            c = matches(ents, pkg, r"(^|::)%s$" % nm)
            n += 1
            if len(c) != 1:
                fail("%s: %s matches %d on base (expected 1)" % (k, nm, len(c)))
    print("filters: %d filters checked" % n)

if fails:
    print("stage %s: FAIL (%d)" % (stage, len(fails)))
    for f in fails[:40]:
        print("  - " + f)
    sys.exit(1)
print("stage %s: PASS" % stage)
PY
}

status=0
one() {
  case "$1" in
    spec) run_spec || status=1 ;;
    filters)
      make_list "$RW_BASE" "$LIST_DIR/rw-list.txt" rw || { echo "stage filters: cannot make the rw nextest list" >&2; status=3; return; }
      make_list "$MR_BASE" "$LIST_DIR/mr-list.txt" mr || { echo "stage filters: cannot make the mr nextest list" >&2; status=3; return; }
      run_py filters; rc=$?; [ $rc -ne 0 ] && status=$rc ;;
    *) run_py "$1" || status=1 ;;
  esac
}
mkdir -p "${TMPDIR:-/scratch/cache/tmp}"
if [ "$stage" = all ]; then
  for s in rows coverage impact tchange phases filters spec; do echo "== stage $s"; one "$s"; done
else
  one "$stage"
fi
exit $status
