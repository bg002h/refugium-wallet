#!/usr/bin/env bash
# preset-spec-gate.sh: machine checks for design/SPEC_preset_multi_role.md
# (adapted from scripts/s5-spec-gate.sh).
#
# Checks, against the real files and the installed binaries:
#   1. every `at <ref>:<line>[-<line>] "<anchor>")` cite (opened by "(" or inside
#      a parenthesis): the file exists and the anchor occurs in that line (range,
#      lines joined by one space). <ref> is `<path>` (this repository's working
#      tree), `mr:<path>@<sha>` (the mr repository at <sha>) or
#      `coord:<path>@<sha>` (the coordinator repository at <sha>).
#   2. every row of the "Walk-ruled texts" table: its `text` occurs in the cited
#      line of the walk notes (coord cite, as check 1), and occurs verbatim in some
#      ```text block of the spec.
#   3. every test name in the "Existing tests that change" table exists as
#      `fn <name>(` in that crate's tests/<file>.rs.
#   4. every ```mr-row block, run with the installed mr in preset mode
#      (`mr create --template-preset <p> --preset <slots>`, signet, tip 324,700 /
#      1,790,985,704, each seat's record derived with `mnemonic convert` from a
#      one-word x24 test seed at m/270028'/1'/j'): the exit status; `kit` lines,
#      when given, are exactly mr's `kit <token> (<role>):` header lines, in
#      order; `out`/`err` lines are whole lines of stdout/stderr (`~`: a part).
#   5. every ```text <ID> block's ID is listed in the wording-review section
#      (§PM-11), and every ID listed there has its block.
#   6. no `[TBD` placeholder is left.
#
# It does NOT check: screen layout, roles or wording beyond the walk-ruled
# texts; the soundness of a rule; that the GUI's gate refuses what the spec
# says (the GUI is unbuilt; mr accepts rows PM-02, PM-03 and PM-10, which is
# why the GUI must refuse them); the FOLLOWUPS entries the spec closes or
# files; section references without an `at` cite; the new (not yet written)
# tests; the toolkit manual; the S6 kits spec (on its own branch).
#
# Usage: scripts/preset-spec-gate.sh [SPEC]   (default design/SPEC_preset_multi_role.md)
#        scripts/preset-spec-gate.sh --self-test  (plants one fault per check; each must fail)
# Env:   MR (default mr), MNEMONIC (default mnemonic), MR_REPO, COORD_REPO.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
export PM_ROOT=$here
export MR=${MR:-mr} MNEMONIC=${MNEMONIC:-mnemonic}
export MR_REPO=${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}
export COORD_REPO=${COORD_REPO:-/scratch/code/shibboleth/refugium-coordinator}

run_gate() { python3 -I - "$1" <<'PY'
import os, re, subprocess, sys, tempfile
spec_path = sys.argv[1]
root = os.environ["PM_ROOT"]
text = open(spec_path, encoding="utf-8").read()
flat = re.sub(r"\s*\n\s*", " ", text)
fails = []
def fail(m): fails.append(m); print("FAIL", m)
def ok(m): print("ok  ", m)

# 1. cites
def read_lines(repo, path, sha):
    if repo:
        d = os.environ["MR_REPO"] if repo == "mr" else os.environ["COORD_REPO"]
        r = subprocess.run(["git", "-C", d, "show", f"{sha}:{path}"], capture_output=True, text=True)
        return None if r.returncode else r.stdout.split("\n")
    f = os.path.join(root, path)
    return open(f, encoding="utf-8").read().split("\n") if os.path.isfile(f) else None
CITE = r'\bat\s+(?:(mr|coord):)?([\w./-]+?)(?:@([0-9a-f]{7,40}))?:(\d+)(?:-(\d+))?\s+"([^"]+)"\)'
def seg_of(repo, path, sha, a, b):
    lines = read_lines(repo, path, sha)
    if lines is None: return None
    return " ".join(x.strip() for x in lines[a-1:b])
cites = re.findall(CITE, flat)
for repo, path, sha, a, b, anchor in cites:
    if repo and not sha: fail(f"cite {repo}:{path}: a {repo} cite needs @<sha>"); continue
    a = int(a); b = int(b or a)
    seg = seg_of(repo, path, sha, a, b)
    name = f"{repo + ':' if repo else ''}{path}:{a}"
    if seg is None: fail(f"cite {name}: no such file"); continue
    if anchor in seg: ok(f"cite {name} \"{anchor[:60]}\"")
    else: fail(f"cite {name}-{b}: anchor \"{anchor}\" not there (line: {seg[:90]!r})")
if not cites: fail("no cites found")

# 2. walk-ruled texts
blocks = {bid: b for bid, b in re.findall(r"^```text (\S+)[^\n]*\n(.*?)^```", text, re.M | re.S)}
alltext = "\n".join(blocks.values())
sec = text.split("**Walk-ruled texts**", 1)
wrows = []
if len(sec) < 2: fail("no walk-ruled texts table")
else:
    tbl = sec[1].split("\n\n", 2)
    tbl = "\n".join(tbl[:2])
    wrows = re.findall(r"^\| (\w[\w-]*) \| `([^`]+)` \| coord:([\w./-]+)@([0-9a-f]{7,40}):(\d+) \|", tbl, re.M)
    if not wrows: fail("walk-ruled texts table empty")
    for wid, wtext, path, sha, line in wrows:
        seg = seg_of("coord", path, sha, int(line), int(line))
        bad = []
        if seg is None: bad.append(f"no file {path}@{sha}")
        elif wtext not in seg: bad.append(f"not in the walk notes line {line}")
        if wtext not in alltext: bad.append("in no ```text block of the spec")
        if bad: fail(f"walk text {wid}: " + "; ".join(bad))
        else: ok(f"walk text {wid}")

# 3. existing tests that change
sec = text.split("**Existing tests that change**", 1)
trows = []
if len(sec) < 2: fail("no existing-tests table")
else:
    tbl = sec[1].split("**New tests**", 1)[0]
    trows = re.findall(r"^\| (refugium-view|mr-gui) (\w+)::(\w+) \|", tbl, re.M)
    if not trows: fail("existing-tests table empty")
    for crate, file, name in trows:
        f = os.path.join(root, "crates", crate, "tests", file + ".rs")
        src = open(f, encoding="utf-8").read() if os.path.isfile(f) else ""
        (ok if re.search(rf"\bfn {name}\(", src) else lambda m: fail(m + ": not found"))(f"test {crate} {file}::{name}")

# 4. mr rows
P = {"bacon": 138, "flag": 705, "gas": 768, "slice": 1627, "summer": 1737, "they": 1796, "zebra": 2044}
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
tmp = tempfile.mkdtemp(prefix="pmgate-")
for rid, body in rows:
    preset = None; slots = "none"; seats = []; args = []; exp_exit = None; expects = []; kits = []
    for line in body.rstrip("\n").split("\n"):
        k, _, v = line.partition(" ")
        if k == "preset": preset = v.strip()
        elif k == "slots": slots = v.strip()
        elif k == "seats": seats = v.split()
        elif k == "role": args += ["--role", v.strip()]
        elif k == "heir-card": args += ["--heir-card", v.strip()]
        elif k == "exit": exp_exit = int(v)
        elif k == "kit": kits.append(line.strip())
        elif k in ("out", "err", "out~", "err~"): expects.append((k, v.strip()))
        else: fail(f"{rid}: unknown row line {line!r}")
    if not preset or not seats or exp_exit is None: fail(f"row {rid}: needs preset, seats and exit"); continue
    cmd = [os.environ["MR"], "create", "--template-preset", preset, "--preset", slots,
           "--network", "signet", "--height", "324700", "--time", "1790985704",
           "--seat-map", ",".join(L[w] for w in seats), "--no-other-cards-on-these-paths"] + args
    cmd += ["--keys"] + [record(w, j) for j, w in enumerate(seats)]
    r = subprocess.run(cmd, capture_output=True, text=True)
    open(os.path.join(tmp, rid + ".out"), "w").write(r.stdout)
    open(os.path.join(tmp, rid + ".err"), "w").write(r.stderr)
    bad = [] if r.returncode == exp_exit else [f"exit {r.returncode}, expected {exp_exit}"]
    for k, v in expects:
        s = r.stdout if k.startswith("out") else r.stderr
        lines = [x.strip() for x in s.split("\n")]
        hit = (v in lines) if not k.endswith("~") else any(v in x for x in lines)
        if not hit: bad.append(f"{k} not printed: {v[:90]!r}")
    if kits:
        got = [x.strip() for x in r.stdout.split("\n") if re.match(r"kit [^,]*:$", x.strip())]
        if got != kits: bad.append(f"kit lines {got} != {kits}")
    if bad: fail(f"row {rid}: " + "; ".join(bad) + f" (output in {tmp})")
    else: ok(f"row {rid}")

# 5. drafted texts listed for the wording review
wsec = re.split(r"^## PM-11 ", text, flags=re.M)
listed = set(re.findall(r"`(PT-\d+)`", wsec[1].split("\n## ", 1)[0])) if len(wsec) > 1 else set()
if len(wsec) < 2: fail("no PM-11 wording-review section")
pts = {b for b in blocks if b.startswith("PT-")}
for b in sorted(pts):
    (ok if b in listed else lambda m: fail(m + ": not listed in PM-11"))(f"text {b}")
for b in sorted(listed - pts): fail(f"PM-11 lists {b}, which has no ```text block")

# 6. placeholders
ph = re.findall(r"\[TBD", text)
if ph: fail(f"{len(ph)} [TBD placeholders left")
if not fails:
    import shutil; shutil.rmtree(tmp, ignore_errors=True)
print(f"cites {len(cites)}, walk texts {len(wrows)}, tests {len(trows)}, mr rows {len(rows)}, texts {len(pts)}, failures {len(fails)}")
sys.exit(1 if fails else 0)
PY
}

if [[ ${1:-} == --self-test ]]; then
  spec="$here/design/SPEC_preset_multi_role.md"; t=$(mktemp -d); rc=0
  if ! run_gate "$spec" > "$t/base.log" 2>&1; then echo "self-test: the spec itself fails the gate"; exit 1; fi
  plant() { # name sed-expression
    sed "$2" "$spec" > "$t/$1.md"
    if cmp -s "$spec" "$t/$1.md"; then echo "self-test $1: plant did not apply"; rc=1; return; fi
    if run_gate "$t/$1.md" > "$t/$1.log" 2>&1; then echo "self-test $1: gate PASSED a planted fault"; rc=1
    else echo "self-test $1: caught ($(grep -m1 '^FAIL' "$t/$1.log"))"; fi
  }
  plant cite      '0,/ "const HEIR_ANY_TIME")/s// "const HEIR_ANYTIME")/'
  plant coordcite '0,/ "two kits for one person")/s// "two kits for each person")/'
  plant walktext  '0,/^| Q3 | `This setup has no keys for co-signers` |/s//| Q3 | `This setup has no key for co-signers` |/'
  plant walkblock 's/^This setup has no keys for co-signers\.$/This setup has no keys for cosigners./'
  plant test      's/^| refugium-view create_round::step2_letter_loss |/| refugium-view create_round::no_such_test_pm |/'
  plant mrexit    '/^```mr-row PM-02 /,/^```$/s/^exit 0$/exit 1/'
  plant mrkit     '0,/^kit cosigner1 (heir):$/s//kit cosigner1 (co-signer):/'
  plant mrerr     's/^err mr: two `--role` values for bob as heir: list every letter in one value$/err mr: two `--role` values for bob as heir/'
  plant wording   '0,/^- `PT-1`/s//- `PT-91`/'
  plant holder    '0,/^## PM-1 /s//[TBD]\n## PM-1 /'
  find "$t" -type f -delete; rmdir "$t"; exit $rc
fi
run_gate "${1:-$here/design/SPEC_preset_multi_role.md}"
