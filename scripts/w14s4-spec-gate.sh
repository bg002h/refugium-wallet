#!/usr/bin/env bash
# w14s4-spec-gate.sh: the build gate of the W-14 stage-4 spec (Make a root).
#
# Usage: scripts/w14s4-spec-gate.sh SPEC
#        scripts/w14s4-spec-gate.sh --self-test SPEC
# Env:   MR            the mr binary (default: mr on PATH); `$MR --version` must
#                      name the spec's mr-rev, or MR_BUILD_REV when that is set
#        MR_BUILD_REV  optional: the commit a step-1 build's mr reports
#        MR_REPO       mnemonic-refugium checkout (default
#                      /scratch/code/shibboleth/mnemonic-refugium)
#        COORD_REPO    refugium-coordinator checkout (default
#                      /scratch/code/shibboleth/refugium-coordinator)
#
# Checks (each prints PASS or FAIL; exit 1 on any FAIL):
#  1 cites `at REPO:PATH@COMMIT:Ln[-Lm] "ANCHOR"`: file at that commit,
#    anchor within those lines (stripped, joined by spaces); a cite-like
#    `at REPO:` that does not parse fails;
#  2 text blocks (```text ID KIND): mr-const PATH#NAME equals the mr string
#    constant at mr-rev (escapes resolved); arch occurs quoted in the architect
#    report; mr-sub lines occur in the mr file; mr-line ROW equals a line ROW
#    prints (less "mr: "); IDs unique; every S4-T/S4-R/S4-X id used is defined;
#  3 tests blocks: each name is `fn NAME(` in that mr file at mr-rev;
#  4 mr-cmd rows against the real binary: exit code, whole lines, substrings,
#    absent substrings, line counts, and with `exact` whole streams in order;
#  5 gui-row rows: fp, words and refusal against their same-as row's output;
#  6 the cargo-gate block on a scratch crate named mr-gui under target/:
#    off (exit 0, no needle), --features sitting (needle), default=["sitting"]
#    (needle; the old command shows none), and a cargo error (non-zero exit,
#    empty stdout: a bare grep pipeline would pass);
#  7 every backquoted `mr SUBCOMMAND` is a subcommand of mr's Command enum;
#  8 no ```sh or ```bash block; not-run commands are listed NOT RUN;
#  9 no "pending STOP" marker followed by a number is left (every STOP ruled).
#
# Does NOT cover: layout, colours or the spoken form; the wording of `gui`
# blocks; that any build follows the spec; the new tests (not yet written);
# the answers to the spec's STOPs; GUI behaviour on screen (gui-row rows are
# only cross-checked against mr's output); the errata's replacement texts
# (only that the cited old text exists); FOLLOWUPS entries; mr flags beyond
# the rows; the commands in not-run blocks.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
export GATE_ROOT="$here"
export MR="${MR:-mr}"
export MR_REPO="${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}"
export COORD_REPO="${COORD_REPO:-/scratch/code/shibboleth/refugium-coordinator}"
export MR_BUILD_REV="${MR_BUILD_REV:-}"

run_gate() {
    python3 -I - "$1" <<'PY'
import os, re, shlex, subprocess, sys

spec_path = sys.argv[1]
spec = open(spec_path, encoding="utf-8").read()
ROOT = os.environ["GATE_ROOT"]
REPOS = {"rw": ROOT, "mr": os.environ["MR_REPO"], "coord": os.environ["COORD_REPO"]}
MR = os.environ["MR"]
fails = []
npass = 0

def ok(what):
    global npass
    npass += 1
    print("PASS " + what)

def bad(what):
    fails.append(what)
    print("FAIL " + what)

_show = {}
def show(repo, rev, path):
    key = (repo, rev, path)
    if key not in _show:
        r = subprocess.run(["git", "-C", REPOS[repo], "show", f"{rev}:{path}"],
                           capture_output=True)
        _show[key] = r.stdout.decode("utf-8") if r.returncode == 0 else None
    return _show[key]

def unq(s):
    return re.sub(r"\\(.)", r"\1", s)

# ---- fenced blocks ----
blocks = []  # (info, lines)
cur = None
for line in spec.split("\n"):
    if cur is None:
        m = re.match(r"^```(\S.*)?$", line)
        if m:
            cur = ((m.group(1) or "").strip(), [])
    elif line.startswith("```"):
        blocks.append(cur)
        cur = None
    else:
        cur[1].append(line)
if cur is not None:
    bad("an unclosed fenced block: " + cur[0])

# ---- gate-env ----
env = [b for b in blocks if b[0] == "gate-env"]
if len(env) != 1:
    bad("exactly one gate-env block")
    print("w14s4-spec-gate: FAIL"); sys.exit(1)
MR_REV = None; ARCH = None; INPUTS = {}
for l in env[0][1]:
    if not l.strip():
        continue
    w = l.split(" ", 1)
    if w[0] == "mr-rev":
        MR_REV = w[1].strip()
    elif w[0] == "arch":
        m = re.match(r"(\w+):(\S+)@([0-9a-f]+)$", w[1].strip())
        ARCH = show(m.group(1), m.group(3), m.group(2)) if m else None
    elif w[0] == "input":
        name, kind, rest = w[1].split(" ", 2)
        if kind == "literal":
            INPUTS[name] = rest
        elif kind == "repeat":
            n, pat = rest.split(" ", 1)
            INPUTS[name] = (pat * (int(n) // len(pat) + 1))[: int(n)]
        elif kind == "words":
            n, word = rest.split(" ", 1)
            INPUTS[name] = " ".join([word] * int(n))
        else:
            bad("input kind " + kind)
if not MR_REV or ARCH is None:
    bad("gate-env names mr-rev and a readable arch report")
    print("w14s4-spec-gate: FAIL"); sys.exit(1)

# ---- 8: no shell blocks ----
for info, _ in blocks:
    if info.split(" ")[0] in ("sh", "bash", "shell", "console"):
        bad("a ```" + info + " block (commands go in mr-cmd rows or not-run)")

# ---- 1: cites ----
CITE = re.compile(r'\b[Aa]t (rw|mr|coord):([\w./-]+)@([0-9a-f]{7,40}):L(\d+)(?:-L(\d+))?\s+"((?:[^"\\]|\\.)+)"')
loose = len(re.findall(r"\b[Aa]t (?:rw|mr|coord):", spec))
cites = CITE.findall(spec)
if loose != len(cites):
    bad(f"cites: {loose} cite-like 'at REPO:' but {len(cites)} parse")
for repo, path, rev, a, b, anchor in cites:
    text = show(repo, rev, path)
    tag = f"cite {repo}:{path}@{rev}:L{a}" + (f"-L{b}" if b else "")
    if text is None:
        bad(tag + ": no such file at that commit"); continue
    lines = text.split("\n")
    lo, hi = int(a), int(b or a)
    joined = " ".join(x.strip() for x in lines[lo - 1:hi])
    if unq(anchor) in joined:
        ok(tag)
    else:
        bad(tag + ': anchor "' + unq(anchor) + '" not there')

# ---- Rust string constants ----
def rust_str_lits(src, start):
    """Concatenate the string literals from src[start:] up to the next ';'."""
    out = []; i = start
    while i < len(src) and src[i] != ";":
        if src[i] == '"':
            i += 1; s = []
            while src[i] != '"':
                c = src[i]
                if c == "\\":
                    n = src[i + 1]
                    if n == "n": s.append("\n"); i += 2
                    elif n == "t": s.append("\t"); i += 2
                    elif n in '"\\\'': s.append(n); i += 2
                    elif n == "u":
                        j = src.index("}", i); s.append(chr(int(src[i + 3:j], 16))); i = j + 1
                    elif n == "\n":
                        i += 2
                        while src[i] in " \t\n": i += 1
                    else: s.append(c); i += 1
                else:
                    s.append(c); i += 1
            out.append("".join(s)); i += 1
        else:
            i += 1
    return "".join(out)

def mr_const(path, name):
    src = show("mr", MR_REV, path)
    if src is None:
        return None
    m = re.search(r"const " + re.escape(name) + r"\s*:\s*&(?:'static )?str\s*=", src)
    return rust_str_lits(src, m.end()) if m else None

# ---- 2: text blocks (all but mr-line, which needs the rows) ----
TEXT = {}
mr_line_blocks = []
for info, lines in blocks:
    w = info.split(" ")
    if w[0] != "text":
        continue
    if len(w) < 3:
        bad("text block without ID and kind: " + info); continue
    bid, kind, arg = w[1], w[2], " ".join(w[3:])
    body = "\n".join(lines)
    if bid in TEXT:
        bad("duplicate text ID " + bid)
    TEXT[bid] = lines
    if kind == "gui":
        ok(f"text {bid} gui (PROVISIONAL, wording not checked)")
    elif kind == "arch":
        cands = {body, body.replace("`", "\\`")}
        if any(("`" + c + "`") in ARCH or ('"' + c + '"') in ARCH for c in cands):
            ok(f"text {bid} arch")
        else:
            bad(f"text {bid} arch: not quoted in the architect report")
    elif kind == "mr-const":
        path, _, name = arg.partition("#")
        v = mr_const(path, name)
        if v is None:
            bad(f"text {bid}: no const {name} in {path}@{MR_REV}")
        elif v == body:
            ok(f"text {bid} mr-const {name}")
        else:
            bad(f"text {bid} mr-const {name}: differs\n  spec: {body!r}\n  mr:   {v!r}")
    elif kind == "mr-sub":
        src = show("mr", MR_REV, arg)
        miss = [l for l in lines if src is None or l not in src]
        if miss:
            bad(f"text {bid} mr-sub: not in {arg}: {miss}")
        else:
            ok(f"text {bid} mr-sub")
    elif kind == "mr-line":
        mr_line_blocks.append((bid, arg, lines))
    else:
        bad(f"text {bid}: unknown kind {kind}")

used = set(re.findall(r"\bS4-[TRXE]\d+\b", spec))
undef = sorted(i for i in used if i not in TEXT and not i.startswith("S4-E"))
if undef:
    bad("text IDs used but not defined: " + ", ".join(undef))
else:
    ok(f"text IDs: {len(used)} used ids defined, {len(TEXT)} blocks")
for ref in sorted(set(re.findall(r"@(S4-[A-Z]\d+)", spec))):
    if ref not in TEXT:
        bad("@" + ref + " names no text block")

# ---- 3: tests blocks ----
for info, lines in blocks:
    w = info.split(" ")
    if w[0] != "tests":
        continue
    src = show(w[1], MR_REV if w[1] == "mr" else "HEAD", w[2])
    for n in (l.strip() for l in lines if l.strip()):
        if src is not None and re.search(r"\bfn " + re.escape(n) + r"\(", src):
            ok(f"test {w[2]}::{n}")
        else:
            bad(f"test {w[2]}::{n}: no fn {n}( at {MR_REV}")

# ---- 4: mr-cmd rows ----
ver = subprocess.run([MR, "--version"], capture_output=True, text=True).stdout.strip()
want_rev = os.environ.get("MR_BUILD_REV") or MR_REV
if want_rev[:8] in ver:
    ok(f"mr --version: {ver}")
else:
    bad(f"mr --version {ver!r} does not name {want_rev}")

def expand(v):
    if v.startswith("@") and v[1:] in TEXT:
        return TEXT[v[1:]]
    return [v]

ROWS = {}
for info, lines in blocks:
    w = info.split(" ")
    if w[0] != "mr-cmd":
        continue
    rid = w[1]
    if rid in ROWS:
        bad("duplicate mr-cmd row " + rid)
    run = stdin = None; exit_want = None; exact = False; exps = []; nlines = None
    for l in lines:
        if not l.strip():
            continue
        k, _, v = l.partition(" ")
        if k == "run": run = v
        elif k == "stdin": stdin = v
        elif k == "exit": exit_want = int(v)
        elif k == "exact": exact = True
        elif k == "lines": nlines = int(v)
        elif k in ("out", "err", "out~", "err~", "out!", "err!"): exps.append((k, v))
        else: bad(f"row {rid}: unknown key {k}")
    argv = shlex.split(run)
    if argv[0] != "mr":
        bad(f"row {rid}: run must start with mr"); continue
    data = b""
    if stdin is not None:
        missing = [n for n in re.findall(r"\$([A-Z][A-Z0-9]*)", stdin) if n not in INPUTS]
        if missing:
            bad(f"row {rid}: undefined inputs {missing}")
        s = re.sub(r"\$([A-Z][A-Z0-9]*)", lambda m: INPUTS.get(m.group(1), ""), stdin)
        data = s.replace("\\n", "\n").encode()
    r = subprocess.run([MR] + argv[1:], input=data, capture_output=True, timeout=120)
    out = r.stdout.decode("utf-8", "replace"); err = r.stderr.decode("utf-8", "replace")
    ROWS[rid] = {"stdin": stdin or "", "out": out, "err": err}
    o_l = [x.rstrip() for x in out.split("\n")]; e_l = [x.rstrip() for x in err.split("\n")]
    while o_l and o_l[-1] == "": o_l.pop()
    while e_l and e_l[-1] == "": e_l.pop()
    rf = []
    if exit_want is not None and r.returncode != exit_want:
        rf.append(f"exit {r.returncode}, want {exit_want}")
    want = {"out": [], "err": []}
    for k, v in exps:
        stream, got = (o_l, out) if k.startswith("out") else (e_l, err)
        vs = expand(v)
        if k in ("out", "err"):
            want[k].extend(vs)
            for x in vs:
                if x not in stream: rf.append(f"{k} line missing: {x[:90]!r}")
        elif k.endswith("~"):
            for x in vs:
                if x not in got: rf.append(f"{k} substring missing: {x[:90]!r}")
        else:
            for x in vs:
                if x in got: rf.append(f"{k} present: {x[:90]!r}")
    if exact:
        if o_l != want["out"]: rf.append(f"exact stdout differs: got {o_l!r}")
        if e_l != want["err"]: rf.append(f"exact stderr differs: got {e_l!r}")
    if nlines is not None and len(o_l) != nlines:
        rf.append(f"stdout has {len(o_l)} lines, want {nlines}")
    if rf:
        bad(f"row {rid}: " + "; ".join(rf))
    else:
        ok(f"row {rid}: {run} (exit {r.returncode})")

# mr-line blocks need the rows
for bid, row, lines in mr_line_blocks:
    if row not in ROWS:
        bad(f"text {bid} mr-line: no row {row}"); continue
    printed = [re.sub(r"^mr: ", "", x.rstrip()) for x in (ROWS[row]["out"] + ROWS[row]["err"]).split("\n")]
    miss = [l for l in lines if l not in printed]
    if miss:
        bad(f"text {bid} mr-line {row}: not printed: {miss}")
    else:
        ok(f"text {bid} mr-line {row}")

# ---- 5: gui-row rows ----
for info, lines in blocks:
    w = info.split(" ")
    if w[0] != "gui-row":
        continue
    gid = w[1]; kv = {}
    for l in lines:
        k, _, v = l.partition(" ")
        kv.setdefault(k, v)
    rf = []
    if "refusal-text" in kv:
        if kv["refusal-text"][1:] not in TEXT: rf.append("refusal-text names no block")
    sa = kv.get("same-as")
    if sa is not None:
        R = ROWS.get(sa)
        if R is None:
            rf.append(f"same-as {sa}: no such row")
        else:
            printed = [x.rstrip() for x in (R["out"] + R["err"]).split("\n")]
            if "fp" in kv and not any("root fingerprint" in x and kv["fp"] in x for x in printed):
                rf.append(f"fp {kv['fp']} not in {sa}'s fingerprint line")
            if "words" in kv and kv["words"] not in printed:
                rf.append(f"words not a line {sa} prints")
            if "refusal" in kv:
                t = TEXT.get(kv["refusal"][1:])
                errs = [re.sub(r"^mr: ", "", x.rstrip()) for x in R["err"].split("\n") if x.startswith("mr: ")]
                if t is None or "\n".join(t) not in errs:
                    rf.append(f"refusal {kv['refusal']} is not {sa}'s error line")
            d = kv.get("draws")
            if d is not None:
                if d.startswith("$"):
                    if not re.search(re.escape(d) + r"(?![A-Z0-9])", R["stdin"]):
                        rf.append(f"draws {d} is not {sa}'s input")
                elif not R["stdin"].startswith(d):
                    rf.append(f"draws {d!r} is not {sa}'s input")
    if rf:
        bad(f"gui-row {gid}: " + "; ".join(rf))
    else:
        ok(f"gui-row {gid}" + (f" (against {sa})" if sa else ""))

# ---- 6: cargo-gate ----
cg = [b for b in blocks if b[0] == "cargo-gate"]
if len(cg) != 1:
    bad("exactly one cargo-gate block")
else:
    kv = {}
    for l in cg[0][1]:
        k, _, v = l.partition(" ")
        kv[k] = v
    check, needle, old = shlex.split(kv["check"]), kv["needle"], shlex.split(kv["old"])
    d = os.path.join(ROOT, "target", "w14s4-gate-scratch", "mr-gui")
    os.makedirs(os.path.join(d, "src"), exist_ok=True)
    open(os.path.join(d, "src", "lib.rs"), "w").write("")
    def manifest(default):
        open(os.path.join(d, "Cargo.toml"), "w").write(
            '[package]\nname = "mr-gui"\nversion = "0.0.0"\nedition = "2021"\n\n'
            '[features]\ndefault = [' + ('"sitting"' if default else "") + ']\n'
            'sitting = []\n\n[workspace]\n')
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=d, capture_output=True)
    def tree(argv):
        r = subprocess.run(argv, cwd=d, capture_output=True, text=True)
        return r.returncode, [l for l in r.stdout.split("\n") if needle in l]
    manifest(False)
    rc, hit = tree(check)
    (ok if rc == 0 and not hit else bad)(f"cargo-gate off: exit {rc}, needle lines {len(hit)} (want 0, 0)")
    rc, hit = tree(check + ["--features", "sitting"])
    (ok if rc == 0 and hit else bad)(f"cargo-gate --features sitting: exit {rc}, needle lines {len(hit)} (want 0, >0)")
    manifest(True)
    rc, hit = tree(check)
    (ok if rc == 0 and hit else bad)(f"cargo-gate default=[sitting]: exit {rc}, needle lines {len(hit)} (want 0, >0)")
    rc, hit = tree(old)
    (ok if rc == 0 and not hit else bad)(f"cargo-gate old command, default=[sitting]: exit {rc}, needle lines {len(hit)} (want 0, 0: F1, it cannot fail)")
    bogus = [x if x != "mr-gui" or i == 0 or check[i - 1] != "-i" else "mr-gui-no-such-package"
             for i, x in enumerate(check)]
    r = subprocess.run(bogus, cwd=d, capture_output=True, text=True)
    (ok if r.returncode != 0 and r.stdout.strip() == "" else bad)(
        f"cargo-gate cargo error: exit {r.returncode}, stdout empty {r.stdout.strip() == ''} (a bare grep would pass)")

# ---- 7: subcommands ----
msrc = show("mr", MR_REV, "crates/mr-cli/src/main.rs")
body = msrc[msrc.index("enum Command {"):]
body = body[: body.index("\n}")]
subs = set()
for v in re.findall(r"^    ([A-Z]\w*)", body, re.M):
    subs.add(re.sub(r"(?<!^)([A-Z])", r"-\1", v).lower())
for s in sorted(set(re.findall(r"`mr ([a-z][a-z0-9-]*)", spec))):
    (ok if s in subs else bad)(f"subcommand mr {s}" + ("" if s in subs else " not in Command"))

# ---- 9: no open STOP ----
left = re.findall(r"pending STOP[- ]?\d", spec)
(ok if not left else bad)(f"no open STOP marker ({len(left)} 'pending STOP' left)")

# ---- 8: not-run ----
for info, lines in blocks:
    if info == "not-run":
        for l in lines:
            if l.strip():
                print("NOT RUN (build-owed): " + l.strip())

print(f"w14s4-spec-gate: {npass} passed, {len(fails)} failed")
sys.exit(1 if fails else 0)
PY
}

if [ "${1:-}" = "--self-test" ]; then
    spec=${2:?usage: $0 --self-test SPEC}
    scratch="$here/target/w14s4-gate-scratch"
    mkdir -p "$scratch"
    python3 -I - "$spec" "$scratch/plants.txt" <<'PY'
import sys
spec = open(sys.argv[1], encoding="utf-8").read()
P = [
 ("cite", '"pub fn ask_root_passphrase("', '"pub fn ask_root_passphrasX("'),
 ("mr-const", "ONE DRAW = ONE PILL TOSSED: shake", "ONE DRAW = ONE PILL TOSSED: shook"),
 ("arch", "No letter names no letter: tick it alone", "No letter names no letter: tick it only"),
 ("mr-line", "pills: give exactly 22 draws, you gave 1\n", "pills: give exactly 22 draws, you gave 2\n"),
 ("exit", "exit 2\nerr mr: `--letters none`", "exit 1\nerr mr: `--letters none`"),
 ("exact", "err @S4-X1\nerr @S4-T10\n", "err @S4-T10\nerr @S4-X1\n"),
 ("gui-fp", "fp 9a63e0b1", "fp 9a63e0b2"),
 ("test-name", "fi_mr_root_destroy_line\n", "fi_mr_root_destroy_lines\n"),
 ("subcommand", "`mr procedure the-first-sitting`", "`mr procedures the-first-sitting`"),
 ("cargo-needle", 'needle mr-gui feature "sitting"', 'needle mr-gui feature "sittin_"'),
 ("sh-block", "## S4-22 ", "```sh\necho hi\n```\n\n## S4-22 "),
 ("undefined-id", "## S4-22 ", "S4-T99\n\n## S4-22 "),
 ("loose-cite", "## S4-22 ", "at mr:nowhere\n\n## S4-22 "),
 ("open-stop", "## S4-22 ", "(pending STOP 7)\n\n## S4-22 "),
 ("erratum-cite", 'L819 "removed by the sitting\'s wipe"', 'L819 "removed by the sitting\'s wipX"'),
]
with open(sys.argv[2], "w") as f:
    for name, old, new in P:
        if old not in spec:
            print(f"self-test: plant {name} does not apply"); sys.exit(1)
        out = sys.argv[2].rsplit("/", 1)[0] + "/planted-" + name + ".md"
        open(out, "w", encoding="utf-8").write(spec.replace(old, new, 1))
        f.write(name + "\t" + out + "\n")
PY
    n=0; bad=0
    while IFS=$'\t' read -r name planted; do
        n=$((n + 1))
        if run_gate "$planted" > "$scratch/planted.out" 2>&1; then
            echo "self-test FAIL: plant $name passed the gate"; bad=$((bad + 1))
        else
            echo "self-test ok: plant $name fails: $(grep -m1 '^FAIL' "$scratch/planted.out" | cut -c1-150)"
        fi
    done < "$scratch/plants.txt"
    [ "$bad" -eq 0 ] || { echo "w14s4-spec-gate self-test: $bad of $n plants passed"; exit 1; }
    echo "w14s4-spec-gate self-test: all $n plants fail the gate"
    exit 0
fi

run_gate "${1:?usage: $0 SPEC | --self-test SPEC}"
