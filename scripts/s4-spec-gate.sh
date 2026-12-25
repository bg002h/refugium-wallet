#!/usr/bin/env bash
# s4-spec-gate.sh: machine checks for design/SPEC_w14s2_s4_create.md.
#
# Checks, against the real files and the installed binaries:
#   1. every `(at <path>:<line>[-<line>] "<anchor>")` cite: the file exists and the
#      anchor occurs in that line (range). `<path>@<sha>` reads the mr repo at <sha>.
#   2. every W<n> / U<n> number: W in the walk handoff ("- W<n> ("), U in the
#      staging file on origin/design/w14s2-staging ("**U<n> (").
#   3. every test name in S4-12's "Existing tests that change" table exists as
#      `fn <name>(` in that crate's tests/<file>.rs.
#   4. every ```mr-row block: builds the shapes file, derives each seat's record
#      with `mnemonic convert` (m15_offline::record: one word x24, m/270028'/1'/j'),
#      runs `mr create` and checks the exit status and expected lines.
#
# It does NOT check: screen wording or layout, the soundness of a rule, the
# domination/U14 logic, the derivation code beyond the rows' templates,
# section references without an `at` cite, the new (not yet written) tests,
# or S2b's future lines.
#
# Usage: scripts/s4-spec-gate.sh [SPEC]       (default design/SPEC_w14s2_s4_create.md)
#        scripts/s4-spec-gate.sh --self-test  (plants one fault per check; each must fail)
# Env:   MR (default mr), MNEMONIC (default mnemonic), MR_REPO, WALK, STAGING_REF.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
export S4_ROOT=$here
export MR=${MR:-mr} MNEMONIC=${MNEMONIC:-mnemonic}
export MR_REPO=${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}
export WALK=${WALK:-/scratch/code/shibboleth/refugium-coordinator/coordinator/handoffs/w14s2-gui-walk.md}
export STAGING_REF=${STAGING_REF:-origin/design/w14s2-staging}

run_gate() { python3 -I - "$1" <<'PY'
import atexit, os, re, shutil, signal, subprocess, sys, tempfile
spec_path = sys.argv[1]
root = os.environ["S4_ROOT"]
text = open(spec_path, encoding="utf-8").read()
fails = []
def fail(m): fails.append(m); print("FAIL", m)
def ok(m): print("ok  ", m)

# 1. cites
def read_lines(path):
    if "@" in path:
        p, sha = path.split("@", 1)
        r = subprocess.run(["git", "-C", os.environ["MR_REPO"], "show", f"{sha}:{p}"],
                           capture_output=True, text=True)
        if r.returncode: return None
        return r.stdout.split("\n")
    f = os.path.join(root, path)
    return open(f, encoding="utf-8").read().split("\n") if os.path.isfile(f) else None
cites = re.findall(r'\(at\s+(\S+?):(\d+)(?:-(\d+))?\s+"([^"]+)"\)', re.sub(r"\s*\n\s*", " ", text))
for path, a, b, anchor in cites:
    lines = read_lines(path)
    a = int(a); b = int(b or a)
    if lines is None: fail(f"cite {path}: no such file"); continue
    seg = "\n".join(lines[a-1:b])
    if anchor in seg: ok(f"cite {path}:{a} \"{anchor}\"")
    else: fail(f"cite {path}:{a}-{b}: anchor \"{anchor}\" not there (line: {lines[a-1][:80] if a <= len(lines) else 'past end'!r})")
if not cites: fail("no cites found")

# 2. W and U numbers
walk = open(os.environ["WALK"], encoding="utf-8").read()
st = subprocess.run(["git", "-C", root, "show", os.environ["STAGING_REF"] + ":design/W14S2_STAGING.md"],
                    capture_output=True, text=True)
if st.returncode: fail("staging file unreadable"); staging = ""
else: staging = st.stdout
ws = sorted(set(re.findall(r"\bW(\d+)\b", text)), key=int)
us = sorted(set(re.findall(r"\bU(\d+)\b", text)), key=int)
for w in ws:
    (ok if re.search(rf"^- W{w} \(", walk, re.M) else lambda m: fail(m + ": not in the walk"))(f"W{w}")
for u in us:
    (ok if f"**U{u} (" in staging else lambda m: fail(m + ": not in staging"))(f"U{u}")

# 3. existing tests that change
sec = text.split("**Existing tests that change**", 1)
if len(sec) < 2: fail("no existing-tests table")
else:
    tbl = sec[1].split("**New tests**", 1)[0]
    rows = re.findall(r"^\| (refugium-view|mr-gui) (\w+)::(\w+) \|", tbl, re.M)
    if not rows: fail("existing-tests table empty")
    for crate, file, name in rows:
        f = os.path.join(root, "crates", crate, "tests", file + ".rs")
        src = open(f, encoding="utf-8").read() if os.path.isfile(f) else ""
        (ok if re.search(rf"\bfn {name}\(", src) else lambda m: fail(m + ": not found"))(f"test {crate} {file}::{name}")

# 4. mr rows
P = {"bacon": 138, "flag": 705, "gas": 768, "slice": 1627, "summer": 1737, "they": 1796, "zebra": 2044}
L = {"bacon": "B", "flag": "F", "gas": "G", "slice": "M", "summer": "N", "they": "O", "zebra": "P"}
cache = {}
def record(word, j):
    if (word, j) in cache: return cache[(word, j)]
    bits = "".join(format(P[word], "011b") for _ in range(24))[:256]
    hx = "%064x" % int(bits, 2)
    r = subprocess.run([os.environ["MNEMONIC"], "convert", "--from", "entropy=-", "--path",
                        f"m/270028'/1'/{j}'", "--to", "xpub,fingerprint", "--network", "signet"],
                       input=hx, capture_output=True, text=True, check=True)
    xp = re.search(r"xpub: (\S+)", r.stdout).group(1); fp = re.search(r"fingerprint: (\S+)", r.stdout).group(1)
    cache[(word, j)] = f"@{j}=[{fp}/270028'/1'/{j}']{xp}"
    return cache[(word, j)]
rows = re.findall(r"^```mr-row (\S+)[^\n]*\n(.*?)^```", text, re.M | re.S)
if not rows: fail("no mr rows")
tmp = tempfile.mkdtemp(prefix="s4gate-")
keep = False  # kept only when a failing row prints its path; removed on every other exit path
atexit.register(lambda: None if keep else shutil.rmtree(tmp, True))
for sig in (signal.SIGTERM, signal.SIGHUP):
    signal.signal(sig, lambda number, frame: sys.exit(128 + number))
for rid, body in rows:
    seats = []; args = []; shapes = []; exp_exit = None; expects = []; keyless = False
    for line in body.rstrip("\n").split("\n"):
        k, _, v = line.partition(" ")
        if k == "seats": seats = v.split()
        elif k == "role": args += ["--role", v]
        elif k == "heir-card": args += ["--heir-card", v]
        elif k == "arg": args += v.split()
        elif k == "keyless": keyless = True
        elif k == "shape": shapes.append([])
        elif k in ("template", "slots", "delta-blocks", "delta-seconds", "name", "anchor-height", "anchor-time"): shapes[-1].append(line)
        elif k == "exit": exp_exit = int(v)
        elif k in ("out", "err", "out~", "err~"): expects.append((k, v.strip()))
        else: fail(f"{rid}: unknown row line {line!r}")
    sf = os.path.join(tmp, rid + ".shapes")
    open(sf, "w").write("\n\n".join("\n".join(s) for s in shapes) + "\n")
    cmd = [os.environ["MR"], "create", "--shapes", sf, "--network", "signet", "--height", "324700",
           "--time", "1790985704", "--seat-map", ",".join(L[w] for w in seats),
           "--no-other-cards-on-these-paths"] + args
    if not keyless: cmd += ["--keys"] + [record(w, j) for j, w in enumerate(seats)]
    r = subprocess.run(cmd, capture_output=True, text=True)
    open(os.path.join(tmp, rid + ".out"), "w").write(r.stdout)
    open(os.path.join(tmp, rid + ".err"), "w").write(r.stderr)
    bad = []
    if r.returncode != exp_exit: bad.append(f"exit {r.returncode}, expected {exp_exit}")
    for k, v in expects:
        s = r.stdout if k.startswith("out") else r.stderr
        lines = [x.strip() for x in s.split("\n")]
        hit = (v in lines) if not k.endswith("~") else any(v in x for x in lines)
        if not hit: bad.append(f"{k} not printed: {v[:90]!r}")
    if bad: keep = True; fail(f"row {rid}: " + "; ".join(bad) + f" (output kept in {tmp}; remove it when done)")
    else: ok(f"row {rid}")
if not cites: print("no cites")
else: print(f"cites {len(cites)}, W {len(ws)}, U {len(us)}, mr rows {len(rows)}, failures {len(fails)}")
sys.exit(1 if fails else 0)
PY
}

if [[ ${1:-} == --self-test ]]; then
  spec="$here/design/SPEC_w14s2_s4_create.md"; t=$(mktemp -d); rc=0
  trap 'rm -r -- "$t"' EXIT
  plant() { # name sed-expression
    sed "$2" "$spec" > "$t/$1.md"
    if cmp -s "$spec" "$t/$1.md"; then echo "self-test $1: plant did not apply"; rc=1; return; fi
    if TMPDIR="$t" run_gate "$t/$1.md" > "$t/$1.log" 2>&1; then echo "self-test $1: gate PASSED a planted fault"; rc=1
    else echo "self-test $1: caught ($(grep -m1 '^FAIL' "$t/$1.log"))"; fi
  }
  plant cite   '0,/"Step 1.s cards")/s//"Step 9 cards")/'
  plant witem  '0,/(W71)/s//(W971)/'
  plant uitem  '0,/(U18)/s//(U98)/'
  plant test   's/create_round::create_step1_guided_presets |/create_round::no_such_test_s4 |/'
  plant mrout  's/^out spending path 3: @2 (heir1) alone, 26,280 blocks (164 to 201 days)/out spending path 3: @2 (heir1) alone, 26,280 blocks (165 to 201 days)/'
  plant mrexit '0,/^exit 1$/s//exit 0/'
  exit $rc
fi
run_gate "${1:-$here/design/SPEC_w14s2_s4_create.md}"
