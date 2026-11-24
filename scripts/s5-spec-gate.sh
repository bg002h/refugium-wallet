#!/usr/bin/env bash
# s5-spec-gate.sh: machine checks for design/SPEC_w14s2_s5_seeds.md (adapted from
# scripts/s4-spec-gate.sh).
#
# Checks, against the real files and the installed binaries:
#   1. every `at <path>:<line>[-<line>] "<anchor>")` cite (opened by "(" or inside
#      a parenthesis): the file exists and the
#      anchor occurs in that line (range). `<path>@<sha>` reads the mr repo at <sha>.
#   2. every W<n> / U<n> number: W in the walk handoff ("- W<n> ("), U in the
#      staging file on origin/design/w14s2-staging ("**U<n> (").
#   3. every test name in S5-12's "Existing tests that change" table exists as
#      `fn <name>(` in that crate's tests/<file>.rs.
#   4. every ```mr-row block: builds the shapes file, derives each seat's record
#      with `mnemonic convert` (m15_offline::record: one word x24, m/270028'/1'/j'),
#      runs `mr create` and checks the exit status and expected lines.
#   5. every ```gui-cmd block (a command the GUI prints) is run by at least one
#      ```cmd-row, and every cmd-row runs its command with bash in a fresh folder
#      (values put in for <name>, files written from signet test words, stdin
#      typed) and checks the exit status, the lines printed (`out` lines, when
#      given with no `out~`, must be the whole stdout) and `then count <k>`
#      (seed-<L>.txt then holds k words). `out>= <name> <x.y.z>` checks a
#      stdout line `<name> <a.b.c>` with a.b.c at or above x.y.z.
#   6. no `[ARCHITECT` placeholder is left, unless --allow-placeholders is given.
#
# It does NOT check: screen wording, layout or roles; the soundness of a rule;
# that a sorted refuge's addresses ignore seat order (fact-check and mr's own
# tests, not re-run); the seat derivation code; section references without an
# `at` cite; the new (not yet written) tests; the toolkit manual's pages; any
# hardware signer (BitBox02's sorted multisig is the architect's source read).
#
# Usage: scripts/s5-spec-gate.sh [--allow-placeholders] [SPEC]
#                                  (default design/SPEC_w14s2_s5_seeds.md)
#        scripts/s5-spec-gate.sh --self-test  (plants one fault per check; each must fail)
# Env:   MR (default mr), MNEMONIC (default mnemonic), MR_REPO, WALK, STAGING_REF.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
export S5_ROOT=$here ALLOW_PH=0
export MR=${MR:-mr} MNEMONIC=${MNEMONIC:-mnemonic}
export MR_REPO=${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}
export WALK=${WALK:-/scratch/code/shibboleth/refugium-coordinator/coordinator/handoffs/w14s2-gui-walk.md}
export STAGING_REF=${STAGING_REF:-origin/design/w14s2-staging}

run_gate() { python3 -I - "$1" <<'PY'
import os, re, subprocess, sys, tempfile
spec_path = sys.argv[1]
root = os.environ["S5_ROOT"]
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
cites = re.findall(r'\bat\s+([\w./@-]+):(\d+)(?:-(\d+))?\s+"([^"]+)"\)', re.sub(r"\s*\n\s*", " ", text))
for path, a, b, anchor in cites:
    lines = read_lines(path)
    a = int(a); b = int(b or a)
    if lines is None: fail(f"cite {path}: no such file"); continue
    seg = " ".join(x.strip() for x in lines[a-1:b])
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
    trows = re.findall(r"^\| (refugium-view|mr-gui) (\w+)::(\w+) \|", tbl, re.M)
    if not trows: fail("existing-tests table empty")
    for crate, file, name in trows:
        f = os.path.join(root, "crates", crate, "tests", file + ".rs")
        src = open(f, encoding="utf-8").read() if os.path.isfile(f) else ""
        (ok if re.search(rf"\bfn {name}\(", src) else lambda m: fail(m + ": not found"))(f"test {crate} {file}::{name}")

def ver_ge(line, v):
    # `out>= <name> <x.y.z>`: a stdout line "<name> <a.b.c>[ ...]" with a.b.c >= x.y.z.
    name, _, want = v.rpartition(" ")
    m = re.fullmatch(re.escape(name) + r" (\d+)\.(\d+)\.(\d+)\b.*", line)
    return bool(m) and tuple(map(int, m.groups())) >= tuple(map(int, want.split(".")))

def check_expects(r, expects, exact_out):
    bad = []
    for k, v in expects:
        if k == "out>=":
            if not any(ver_ge(x.strip(), v) for x in r.stdout.split("\n")):
                bad.append(f"out>= not printed: {v[:90]!r} (stdout {r.stdout[:80]!r})")
            continue
        s = r.stdout if k.startswith("out") else r.stderr
        lines = [x.strip() for x in s.split("\n")]
        hit = (v in lines) if not k.endswith("~") else any(v in x for x in lines)
        if not hit: bad.append(f"{k} not printed: {v[:90]!r}")
    if exact_out:
        outs = [v for k, v in expects if k == "out"]
        got = [x.strip() for x in r.stdout.split("\n") if x.strip()]
        if outs and not any(k == "out~" for k, _ in expects) and got != outs:
            bad.append(f"stdout is not exactly the out lines: {r.stdout[:200]!r}")
    return bad

# 4. mr rows
P = {"abandon": 0, "bacon": 138, "bag": 140, "flag": 705, "gas": 768, "slice": 1627,
     "summer": 1737, "they": 1796, "zebra": 2044}
L = {w: "ABCDEFGHIJKLMNOP"[i >> 7] for w, i in P.items()}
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
tmp = tempfile.mkdtemp(prefix="s5gate-")
for rid, body in rows:
    seats = []; args = []; shapes = []; exp_exit = None; expects = []
    for line in body.rstrip("\n").split("\n"):
        k, _, v = line.partition(" ")
        if k == "seats": seats = v.split()
        elif k == "role": args += ["--role", v]
        elif k == "heir-card": args += ["--heir-card", v]
        elif k == "arg": args += v.split()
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
    cmd += ["--keys"] + [record(w, j) for j, w in enumerate(seats)]
    r = subprocess.run(cmd, capture_output=True, text=True)
    open(os.path.join(tmp, rid + ".out"), "w").write(r.stdout)
    open(os.path.join(tmp, rid + ".err"), "w").write(r.stderr)
    bad = [] if r.returncode == exp_exit else [f"exit {r.returncode}, expected {exp_exit}"]
    bad += check_expects(r, expects, False)
    if bad: fail(f"row {rid}: " + "; ".join(bad) + f" (output in {tmp})")
    else: ok(f"row {rid}")

# 5. printed commands
guis = {gid: [x.strip() for x in b.rstrip("\n").split("\n")]
        for gid, b in re.findall(r"^[ \t]*```gui-cmd (\S+)[^\n]*\n(.*?)^[ \t]*```", text, re.M | re.S)}
crows = re.findall(r"^```cmd-row (\S+)[^\n]*\n(.*?)^```", text, re.M | re.S)
if not guis: fail("no gui-cmd blocks")
used = set()
for rid, body in crows:
    uses = None; vals = {}; files = {}; stdin = ""; exp_exit = None; expects = []; counts = []
    for line in body.rstrip("\n").split("\n"):
        k, _, v = line.partition(" ")
        if k == "uses": uses = v.strip()
        elif k == "set": vals.update(dict(x.split("=", 1) for x in v.split()))
        elif k == "file": n, _, w = v.partition(" "); files[n] = w.strip()
        elif k == "stdin": stdin += v + "\n"
        elif k == "exit": exp_exit = int(v)
        elif k in ("out", "err", "out~", "err~", "out>="): expects.append((k, v.strip()))
        elif k == "then": counts.append(v.split())
        else: fail(f"{rid}: unknown row line {line!r}")
    if uses not in guis: fail(f"cmd-row {rid}: uses unknown gui-cmd {uses!r}"); continue
    used.add(uses)
    cmd = "\n".join(guis[uses])
    for name, val in vals.items(): cmd = cmd.replace(f"<{name}>", val)
    if re.search(r"<[A-Za-z]+>", cmd): fail(f"cmd-row {rid}: a value is not set in {cmd!r}"); continue
    d = tempfile.mkdtemp(prefix=rid + "-", dir=tmp)
    for n, w in files.items(): open(os.path.join(d, n), "w").write(w + "\n")
    r = subprocess.run(["bash", "-c", cmd], cwd=d, input=stdin, capture_output=True, text=True)
    bad = [] if r.returncode == exp_exit else [f"exit {r.returncode}, expected {exp_exit}"]
    bad += check_expects(r, expects, True)
    for what, k in counts:
        fn = os.path.join(d, "seed-" + vals.get("L", "") + ".txt")
        got = len(open(fn).read().split()) if os.path.isfile(fn) else -1
        if what != "count" or got != int(k): bad.append(f"then {what} {k}: file holds {got} words")
    if bad: fail(f"cmd-row {rid}: " + "; ".join(bad) + f" (in {d})")
    else: ok(f"cmd-row {rid}")
for gid in guis:
    if gid not in used: fail(f"gui-cmd {gid}: no cmd-row runs it")

# 6. placeholders
ph = re.findall(r"\[ARCHITECT Q-[A-D]\]", text)
if ph and os.environ["ALLOW_PH"] != "1": fail(f"{len(ph)} [ARCHITECT Q-x] placeholders left")
elif ph: ok(f"{len(ph)} [ARCHITECT Q-x] placeholders left (allowed)")
print(f"cites {len(cites)}, W {len(ws)}, U {len(us)}, mr rows {len(rows)}, gui-cmds {len(guis)}, cmd rows {len(crows)}, failures {len(fails)}")
sys.exit(1 if fails else 0)
PY
}

if [[ ${1:-} == --self-test ]]; then
  spec="$here/design/SPEC_w14s2_s5_seeds.md"; t=$(mktemp -d); rc=0
  if ! run_gate "$spec" > "$t/base.log" 2>&1; then echo "self-test: the spec itself fails the gate"; exit 1; fi
  plant() { # name sed-expression
    sed "$2" "$spec" > "$t/$1.md"
    if cmp -s "$spec" "$t/$1.md"; then echo "self-test $1: plant did not apply"; rc=1; return; fi
    if run_gate "$t/$1.md" > "$t/$1.log" 2>&1; then echo "self-test $1: gate PASSED a planted fault"; rc=1
    else echo "self-test $1: caught ($(grep -m1 '^FAIL' "$t/$1.log"))"; fi
  }
  plant cite     '0,/"\*\*Letter defaults\.\*\*")/s//"Letter defaults are")/'
  plant witem    '0,/(W17, U6)/s//(W917, U6)/'
  plant uitem    '0,/(W17, U6)/s//(W17, U96)/'
  plant test     's/create_menu::s4_seed_letters |/create_menu::no_such_test_s5 |/'
  plant mrout    's/^out template, in the stored numbering: wsh(sortedmulti(2,@0,@1,@2))/out template, in the stored numbering: wsh(sortedmulti(2,@1,@0,@2))/'
  plant mrexit   '0,/^exit 1$/s//exit 0/'
  plant ver      's/^out>= mnemonic 0.106.0$/out>= mnemonic 99.0.0/'
  plant cmdout   's/^out cupboard$/out cupbord/'
  plant cmdtext  's/^   cat >> seed-<L>.txt$/   cat > seed-<L>.txt/'
  plant unused   's/^uses count$/uses final-word/'
  plant holder   '0,/^## S5-1 /s//[ARCHITECT Q-A]\n## S5-1 /'
  find "$t" -type f -delete; rmdir "$t"; exit $rc
fi
if [[ ${1:-} == --allow-placeholders ]]; then export ALLOW_PH=1; shift; fi
run_gate "${1:-$here/design/SPEC_w14s2_s5_seeds.md}"
