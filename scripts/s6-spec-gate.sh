#!/usr/bin/env bash
# s6-spec-gate.sh: machine checks for design/SPEC_w14s2_s6_kits.md (adapted from
# scripts/s5-spec-gate.sh).
#
# Checks, against the real files and the installed binaries:
#   1. every `(at <repo>:<path>@<commit>:L<n>[-L<m>] "<anchor>")` cite: `git show
#      <commit>:<path>` in that repo (rw = this repository, mr = MR_REPO, coord =
#      COORD_REPO) and the anchor occurs in that line range (lines joined by spaces).
#   2. the walk texts: the spec's ```text S6-T1 (K1 title), S6-T2 (K1 intro), S6-T3
#      (K2 titles: each title the walk notes quote is one of its lines), S6-T4 (K3's
#      line) and S6-T8 (K6's line) blocks equal the walk notes' quoted texts, read
#      with `git show $WALK_NOTES_REF` from COORD_REPO; and K3's template line with
#      <E>=F, <M>=B equals S6-T4.
#   3. every W<n> number, against the walk handoff ("- W<n> (").
#   4. every test name in S6-11's two "Existing tests that change" tables exists as
#      `fn <name>(` in that crate's tests/<file>.rs.
#   5. every ```mr-row block: builds the shapes file, derives each seat's record with
#      `mnemonic convert` (m15_offline::record: one word x24, m/270028'/1'/j'), runs
#      `mr create` and checks the exit status, `out`/`err` whole lines, `out~`/`err~`
#      substrings, `out!` (a substring no stdout line holds) and `nocard` (no kit
#      line holds an mr1 card chunk).
#   6. every ```verify-row: takes the card chunks and the creator kit's
#      `mr verify MR1_CARD --network signet --digest <d>` from the named mr-row's
#      stdout, runs it with the card put in, checks exit and lines, and checks that
#      every kit's own lines name `mr verify`.
#   7. every ```mr-cmd: runs its `run` command (mr = $MR), checks exit, `out` lines
#      and `lines <n>` (the stdout's line count).
#   8. every `mr <subcommand>` in backticks in the spec is a subcommand of mr
#      master's `Command` enum (crates/mr-cli/src/main.rs at MR_MASTER).
#
# It does NOT check: layout, roles, colours or the spoken form; the PROVISIONAL
# words (WORDING_REVIEW); that a build follows the spec; the new (not yet written)
# tests; the STOPs' answers; the save dialog (today's, not re-run); mr's kit rule
# beyond the rows; cites written without `(at ...)`; flags of an mr subcommand
# (only the subcommand's name); the FOLLOWUPS entries (checked by hand in the
# author's report, so this script names no FOLLOWUPS file).
#
# Usage: scripts/s6-spec-gate.sh [SPEC]   (default design/SPEC_w14s2_s6_kits.md)
#        scripts/s6-spec-gate.sh --self-test  (plants one fault per check; each must fail)
# Env:   MR (default mr), MNEMONIC (default mnemonic), MR_REPO, MR_MASTER, COORD_REPO,
#        WALK, WALK_NOTES_REF.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
export S6_ROOT=$here
export MR=${MR:-mr} MNEMONIC=${MNEMONIC:-mnemonic}
export MR_REPO=${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}
export MR_MASTER=${MR_MASTER:-e329ab29}
export COORD_REPO=${COORD_REPO:-/scratch/code/shibboleth/refugium-coordinator}
export WALK=${WALK:-$COORD_REPO/coordinator/handoffs/w14s2-gui-walk.md}
export WALK_NOTES_REF=${WALK_NOTES_REF:-a1331dca:coordinator/agent-reports/s6-walk-notes.md}

run_gate() { python3 -I - "$1" <<'PY'
import os, re, shlex, subprocess, sys, tempfile
spec_path = sys.argv[1]
root = os.environ["S6_ROOT"]
text = open(spec_path, encoding="utf-8").read()
fails = []
def fail(m): fails.append(m); print("FAIL", m)
def ok(m): print("ok  ", m)
REPOS = {"rw": root, "mr": os.environ["MR_REPO"], "coord": os.environ["COORD_REPO"]}
def show(repo, ref):
    r = subprocess.run(["git", "-C", REPOS[repo], "show", ref], capture_output=True, text=True)
    return None if r.returncode else r.stdout

# 1. cites
flat = re.sub(r"\s*\n\s*", " ", text)
cites = re.findall(r'\(at (rw|mr|coord):([\w./-]+)@([0-9a-f]{7,40}):L(\d+)(?:-L(\d+))?\s+"((?:[^"\\]|\\.)+)"\)', flat)
for repo, path, sha, a, b, anchor in cites:
    anchor = anchor.replace('\\"', '"')
    src = show(repo, f"{sha}:{path}")
    a = int(a); b = int(b or a)
    if src is None: fail(f"cite {repo}:{path}@{sha}: no such file"); continue
    lines = src.split("\n")
    seg = " ".join(x.strip() for x in lines[a-1:b])
    if anchor in seg: ok(f"cite {repo}:{path}@{sha}:L{a} \"{anchor[:50]}\"")
    else: fail(f"cite {repo}:{path}@{sha}:L{a}-L{b}: anchor \"{anchor}\" not there (line: {lines[a-1][:90] if a <= len(lines) else 'past end'!r})")
if not cites: fail("no cites found")
loose = len(re.findall(r"\(at (?!<repo>|…|its seeds prompt)", flat)) - len(cites)
if loose: fail(f"{loose} `(at …` cites not of the form (at <repo>:<path>@<commit>:L<n> \"<anchor>\")")

# 2. walk texts
blocks = {bid: b.rstrip("\n") for bid, b in re.findall(r"^```text (S6-T\d+)[^\n]*\n(.*?)^```", text, re.M | re.S)}
notes = show("coord", os.environ["WALK_NOTES_REF"])
if notes is None: fail("walk notes unreadable")
else:
    k = {m.group(1): m.group(2) for m in re.finditer(r"^- (K\d) \(.*?\)\.(.*)$", notes, re.M)}
    want = {}
    m = re.search(r'title "([^"]+)"; intro "([^"]+)"', k.get("K1", "")); want["S6-T1"], want["S6-T2"] = (m.group(1), m.group(2)) if m else (None, None)
    m = re.search(r'kit card: "([^"]+)"', k.get("K3", "")); want["S6-T4"] = m.group(1) if m else None
    m = re.search(r'after the cards: "([^"]+)"', k.get("K6", "")); want["S6-T8"] = m.group(1) if m else None
    for bid, w in want.items():
        if w is None: fail(f"{bid}: the walk notes' text not found")
        elif blocks.get(bid) == w: ok(f"{bid} equals the walk notes")
        else: fail(f"{bid}: spec {blocks.get(bid)!r} != walk {w!r}")
    k2 = re.findall(r'"([^"]+\'s kit \([^"]+\))"', k.get("K2", ""))
    t3 = blocks.get("S6-T3", "").split("\n")
    if not k2: fail("S6-T3: no K2 titles in the walk notes")
    for t in k2:
        (ok if t in t3 else lambda x: fail(x + " not in S6-T3"))(f"S6-T3 holds {t!r}")
    tm = re.search(r"^    (Keep seed plate <E>[^\n]+)$", text, re.M)
    inst = tm.group(1).replace("<E>", "F").replace("<M>", "B") if tm else None
    if inst and inst == want.get("S6-T4"): ok("K3 template with E=F, M=B equals S6-T4")
    else: fail(f"K3 template {inst!r} does not give the walk text")

# 3. W numbers
walk = open(os.environ["WALK"], encoding="utf-8").read()
ws = sorted(set(re.findall(r"\bW(\d+)\b", text)), key=int)
for w in ws:
    (ok if re.search(rf"^- W{w} \(", walk, re.M) else lambda m: fail(m + ": not in the walk"))(f"W{w}")

# 4. existing tests that change (both tables)
sec = text.split("**Existing tests that change", 1)
if len(sec) < 2: fail("no existing-tests table")
else:
    tbl = sec[1].split("**New tests**", 1)[0]
    trows = re.findall(r"^\| (refugium-view|mr-gui) (\w+)::(\w+) \|", tbl, re.M)
    if not trows: fail("existing-tests table empty")
    for crate, file, name in trows:
        f = os.path.join(root, "crates", crate, "tests", file + ".rs")
        src = open(f, encoding="utf-8").read() if os.path.isfile(f) else ""
        (ok if re.search(rf"\bfn {name}\(", src) else lambda m: fail(m + ": not found"))(f"test {crate} {file}::{name}")

def check_expects(out, err, expects):
    bad = []
    for k, v in expects:
        s = err if k.startswith("err") else out
        lines = [x.strip() for x in s.split("\n")]
        if k == "out!":
            if any(v in x for x in lines): bad.append(f"out! printed: {v[:90]!r}")
            continue
        hit = (v in lines) if not k.endswith("~") else any(v in x for x in lines)
        if not hit: bad.append(f"{k} not printed: {v[:90]!r}")
    return bad

def kit_blocks(out):
    ls = out.split("\n"); blocks = []; cur = None
    for l in ls:
        if re.match(r"^kit \S+ \([a-z-]+\):$", l): cur = [l]; blocks.append(cur)
        elif cur is not None and l.startswith("  "): cur.append(l)
        else: cur = None
    return blocks

# 5. mr rows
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
tmp = tempfile.mkdtemp(prefix="s6gate-")
outs = {}
for rid, body in rows:
    seats = []; args = []; shapes = []; exp_exit = None; expects = []; nocard = False
    for line in body.rstrip("\n").split("\n"):
        k, _, v = line.partition(" ")
        if k == "seats": seats = v.split()
        elif k == "role": args += ["--role", v]
        elif k == "heir-card": args += ["--heir-card", v]
        elif k == "shape": shapes.append([])
        elif k in ("template", "slots", "delta-blocks", "delta-seconds", "name"): shapes[-1].append(line)
        elif k == "exit": exp_exit = int(v)
        elif k in ("out", "err", "out~", "err~", "out!"): expects.append((k, v.strip()))
        elif k == "nocard": nocard = True
        else: fail(f"{rid}: unknown row line {line!r}")
    sf = os.path.join(tmp, rid + ".shapes")
    open(sf, "w").write("\n\n".join("\n".join(s) for s in shapes) + "\n")
    cmd = [os.environ["MR"], "create", "--shapes", sf, "--network", "signet", "--height", "324700",
           "--time", "1790985704", "--seat-map", ",".join(L[w] for w in seats),
           "--no-other-cards-on-these-paths"] + args
    cmd += ["--keys"] + [record(w, j) for j, w in enumerate(seats)]
    r = subprocess.run(cmd, capture_output=True, text=True)
    outs[rid] = r.stdout
    open(os.path.join(tmp, rid + ".out"), "w").write(r.stdout)
    open(os.path.join(tmp, rid + ".err"), "w").write(r.stderr)
    bad = [] if r.returncode == exp_exit else [f"exit {r.returncode}, expected {exp_exit}"]
    bad += check_expects(r.stdout, r.stderr, expects)
    if nocard:
        kb = kit_blocks(r.stdout)
        if not kb: bad.append("nocard: no kit blocks")
        if any(re.search(r"mr1[02-9ac-hj-np-z]{40,}", l) for b in kb for l in b): bad.append("nocard: a kit line holds a card chunk")
    if bad: fail(f"row {rid}: " + "; ".join(bad) + f" (output in {tmp})")
    else: ok(f"row {rid}")

# 6. verify rows
for rid, body in re.findall(r"^```verify-row (\S+)[^\n]*\n(.*?)^```", text, re.M | re.S):
    src = None; exp_exit = None; expects = []
    for line in body.rstrip("\n").split("\n"):
        k, _, v = line.partition(" ")
        if k == "from": src = v.strip()
        elif k == "exit": exp_exit = int(v)
        elif k in ("out", "err", "out~", "err~", "out!"): expects.append((k, v.strip()))
        else: fail(f"{rid}: unknown row line {line!r}")
    out = outs.get(src)
    if out is None: fail(f"verify-row {rid}: no mr-row {src!r}"); continue
    ls = out.split("\n"); chunks = []
    for i, l in enumerate(ls):
        if re.match(r"^card \(\d+ chunks?\):$", l):
            j = i + 1
            while j < len(ls) and ls[j].startswith("  mr1"): chunks.append(ls[j].strip()); j += 1
            break
    kb = kit_blocks(out)
    creator = next((b for b in kb if b[0] == "kit creator (creator):"), [])
    m = re.search(r"`mr verify MR1_CARD --network signet --digest ([0-9a-f]+)`", "\n".join(creator))
    bad = []
    if not chunks: bad.append("no card chunks")
    if not m: bad.append("no digest check in the creator kit")
    no_verify = [b[0] for b in kb if not any("`mr verify" in l for l in b)]
    if not kb: bad.append("no kits")
    if no_verify: bad.append(f"kits naming no `mr verify`: {no_verify}")
    if chunks and m:
        r = subprocess.run([os.environ["MR"], "verify", *chunks, "--network", "signet", "--digest", m.group(1)],
                           capture_output=True, text=True)
        if r.returncode != exp_exit: bad.append(f"exit {r.returncode}, expected {exp_exit}")
        bad += check_expects(r.stdout, r.stderr, expects)
    if bad: fail(f"verify-row {rid}: " + "; ".join(bad))
    else: ok(f"verify-row {rid} ({len(kb)} kits name `mr verify`)")

# 7. mr-cmd rows
for rid, body in re.findall(r"^```mr-cmd (\S+)[^\n]*\n(.*?)^```", text, re.M | re.S):
    run = None; exp_exit = None; expects = []; nlines = None
    for line in body.rstrip("\n").split("\n"):
        k, _, v = line.partition(" ")
        if k == "run": run = shlex.split(v)
        elif k == "exit": exp_exit = int(v)
        elif k in ("out", "err", "out~", "err~", "out!"): expects.append((k, v.strip()))
        elif k == "lines": nlines = int(v)
        else: fail(f"{rid}: unknown row line {line!r}")
    if not run or run[0] != "mr": fail(f"mr-cmd {rid}: run is not an mr command"); continue
    r = subprocess.run([os.environ["MR"]] + run[1:], capture_output=True, text=True)
    bad = [] if r.returncode == exp_exit else [f"exit {r.returncode}, expected {exp_exit}"]
    bad += check_expects(r.stdout, r.stderr, expects)
    got = len([x for x in r.stdout.split("\n") if x.strip()])
    if nlines is not None and got != nlines: bad.append(f"{got} lines, expected {nlines}")
    if bad: fail(f"mr-cmd {rid}: " + "; ".join(bad))
    else: ok(f"mr-cmd {rid}")

# 8. mr subcommands exist on master
main = show("mr", os.environ["MR_MASTER"] + ":crates/mr-cli/src/main.rs") or ""
enum = re.search(r"enum Command \{(.*?)\n\}", main, re.S)
variants = set(re.findall(r"^\s{4}([A-Z]\w*)\b", enum.group(1), re.M)) if enum else set()
kebab = {re.sub(r"(?<!^)([A-Z])", r"-\1", v).lower() for v in variants}
if not kebab: fail("mr master's Command enum unreadable")
subs = sorted(set(re.findall(r"`mr ([a-z][a-z-]*)", text)))
for s in subs:
    (ok if s in kebab else lambda m: fail(m + ": no such subcommand on mr master (a command not yet built: a STOP)"))(f"mr {s}")

if not os.environ.get("S6GATE_KEEP"): subprocess.run(["rm", "-rf", tmp])
print(f"cites {len(cites)}, texts {len(blocks)}, W {len(ws)}, mr rows {len(rows)}, mr subcommands {len(subs)}, failures {len(fails)}")
sys.exit(1 if fails else 0)
PY
}

if [[ ${1:-} == --self-test ]]; then
  spec="$here/design/SPEC_w14s2_s6_kits.md"; t=$(mktemp -d); rc=0
  [ -n "${S6GATE_KEEP:-}" ] || trap 'rm -rf "$t"' EXIT
  if ! run_gate "$spec" > "$t/base.log" 2>&1; then echo "self-test: the spec itself fails the gate"; exit 1; fi
  plant() { # name sed-expression
    sed "$2" "$spec" > "$t/$1.md"
    if cmp -s "$spec" "$t/$1.md"; then echo "self-test $1: plant did not apply"; rc=1; return; fi
    if run_gate "$t/$1.md" > "$t/$1.log" 2>&1; then echo "self-test $1: gate PASSED a planted fault"; rc=1
    else echo "self-test $1: caught ($(grep -m1 '^FAIL' "$t/$1.log"))"; fi
  }
  plant cite     '0,/"| VI | Plate plan | What each kit gets |")/s//"| VI | Plate plan | What kits get |")/'
  plant k1title  's/^Backup kits$/Backup kit/'
  plant k1intro  's/^Each person gets a kit made for them\. /Each person gets a kit. /'
  plant k2title  "s/^Bob's kit (Heir)\$/Bob's kit (heir)/"
  plant k3line   's/^Keep seed plate F in a different place/Keep seed plate F in another place/'
  plant k3tmpl   's/^    Keep seed plate <E> in a different/    Keep seed plate <M> in a different/'
  plant k6line   's/check each kit with `mr verify`, then/check each kit, then/'
  plant witem    '0,/(walk K1, W56)/s//(walk K1, W956)/'
  plant test     's/create_menu::s4_rail_ten_steps | §S6-2/create_menu::no_such_test_s6 | §S6-2/'
  plant mrout    's/^out ms1 plates: seed B, seed F$/out ms1 plates: seed F, seed B/'
  plant mrabsent '0,/^out! sealed in a tamper-evident bag$/s//out! kit helper1 (helper):/'
  plant mrexit   '0,/^exit 1$/s//exit 0/'
  plant verify   's/^out verify: passed$/out verify: failed/'
  plant mrcmd    's/^lines 27$/lines 26/'
  plant subcmd   's/stage 5a `mr child --parent`/stage 5a `mr grow --parent`/'
  exit $rc
fi
run_gate "${1:-$here/design/SPEC_w14s2_s6_kits.md}"
