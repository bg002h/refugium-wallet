#!/usr/bin/env bash
# spec-gate-w2.sh: machine checks of design/SPEC_w2_mr_gui_sitting.md (W2, mr-gui's side of the
# sitting). Run from anywhere; it reads this repository at b4cd8744 and mnemonic-refugium at
# 5c4f5966 with `git show`, so the working trees' states do not matter.
#
# usage: scripts/spec-gate-w2.sh [SPEC]        exit 0 = every check passed, 1 = a miss
#        scripts/spec-gate-w2.sh --self-test   plants one fault per check in a copy; each must fail
# env:   MR_REPO  a mnemonic-refugium clone holding 5c4f5966
#                 (default /scratch/code/shibboleth/mnemonic-refugium)
#
# Checks:
#  1. every durable cite FILE@COMMIT:Lnnnn[-mmmm] resolves: `mr:` cites at mr 5c4f5966, others at
#     rw b4cd8744; no other commit; the file exists there and the lines are inside it;
#  2. every quote row (Q) of §W2-18 occurs, whitespace-normalised, inside its cited lines;
#  3. every code symbol row (K) of §W2-19 occurs, whitespace-normalised, inside its cited lines;
#  4. every §W2-20 key: I1/I2/I8/I9 keys are the first word of a grammar line of the merged W1
#     spec (I1 L224-249, I2 L338-363, I8 L411-417, I9 L433-439); every `mr create` flag is a
#     `pub <field>` of mr-cli's sources at 5c4f5966; every `mr-sitting` word occurs in W1 §3.1;
#  5. every printed-text id W2-… is defined once in §W2-17's table, every id the text names is
#     defined, and every defined id is named outside the table;
#  6. every TRACE row of §W2-21 has a non-empty Expected cell; names are unique; every `w2_` name
#     (or `w2_…_*` prefix) the text names is a row; every row is in the coverage paragraph;
#  7. STOP-1 … STOP-n are each defined once in §W2-24, numbered without a gap, and every STOP the
#     text names is defined;
#  8. §W2-23's Build impact items are numbered 1, 2, … without a gap;
#  9. the fixture plan of §W2-21 (```text w2-plan-example```) carries the plan-id §W2-5's rule
#     gives (SHA-256 of the bytes with `plan-id 00000000`, then the export time 1790985704).
#
# Does NOT check: that a text reads well or is the right decision; that a TRACE row's expected
# output is achievable (the build's RED/GREEN; `mr-sitting` and `plan::write` do not exist at mr
# 5c4f5966); that the request fields mint; that `x-terminal-emulator -e` takes a command and its
# arguments on the CI image; the parentage line's words beyond its cited line; cites to the
# coordinator status file (rulings are cited by number); that §W2-26's test list is complete.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/.." && pwd)
MR_REPO=${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}
export RW_REPO="$root" MR_REPO

run_gate() {
  python3 -I - "$1" <<'PY'
import hashlib, os, re, subprocess, sys

spec_path = sys.argv[1]
text = open(spec_path, encoding="utf-8").read()
lines = text.split("\n")
RW, MR = os.environ["RW_REPO"], os.environ["MR_REPO"]
COMMITS = {"b4cd8744": RW, "5c4f5966": MR}
fails = []
counts = {}

def fail(msg):
    fails.append(msg)

_cache = {}
def show(commit, path):
    key = (commit, path)
    if key not in _cache:
        r = subprocess.run(["git", "-C", COMMITS[commit], "show", f"{commit}:{path}"],
                           capture_output=True)
        _cache[key] = r.stdout.decode("utf-8", "replace").split("\n") if r.returncode == 0 else None
    return _cache[key]

def norm(s):
    return " ".join(s.split())

def section(num):
    m = re.search(rf"^## W2-{num} .*$", text, re.M)
    if not m:
        fail(f"section W2-{num} missing")
        return ""
    n = re.search(r"^## ", text[m.end():], re.M)
    return text[m.start(): m.end() + (n.start() if n else len(text) - m.end())]

def rows(sec, first):
    out = []
    for ln in sec.split("\n"):
        if ln.startswith("| ") and re.match(rf"\| {first}", ln):
            out.append([c.strip() for c in ln.strip().strip("|").split(" | ")])
    return out

# 1. cites
CITE = re.compile(r"(mr:)?`?([A-Za-z0-9_][A-Za-z0-9_./-]*)`?@([0-9a-f]{8}):L(\d+)(?:-(\d+))?")
n = 0
for m in CITE.finditer(text):
    n += 1
    mr, path, commit, a, b = m.group(1), m.group(2), m.group(3), int(m.group(4)), m.group(5)
    b = int(b) if b else a
    if commit not in COMMITS:
        fail(f"cite {m.group(0)}: commit {commit} is neither rw b4cd8744 nor mr 5c4f5966"); continue
    if bool(mr) != (commit == "5c4f5966"):
        fail(f"cite {m.group(0)}: `mr:` prefix and commit disagree"); continue
    body = show(commit, path)
    if body is None:
        fail(f"cite {m.group(0)}: {path} not at {commit}"); continue
    if not (1 <= a <= b <= len(body)):
        fail(f"cite {m.group(0)}: lines {a}-{b} outside the file ({len(body)} lines)")
counts["cites"] = n

def cited(cite):
    m = CITE.fullmatch(cite.strip("`"))
    if not m:
        m = CITE.search(cite)
    if not m:
        return None
    body = show(m.group(3), m.group(2)) if m.group(3) in COMMITS else None
    if body is None:
        return None
    a = int(m.group(4)); b = int(m.group(5) or a)
    return norm(" ".join(body[a - 1:b]))

# 2, 3. quotes and symbols
for num, first, label in (("18", "Q", "quote"), ("19", "K", "symbol")):
    rs = rows(section(num), first + r"\d")
    counts[label + "s"] = len(rs)
    for r in rs:
        if len(r) < 3:
            fail(f"{label} row {r[0]}: needs id | cite | text"); continue
        got = cited(r[1])
        want = norm(r[2])
        if got is None:
            fail(f"{label} {r[0]}: cite {r[1]} does not resolve")
        elif want not in got:
            fail(f"{label} {r[0]}: '{want}' not in {r[1]}")

# 4. keys, flags, words
w1 = show("5c4f5966", "design/SPEC_mr_sitting.md") or []
ranges = {"I1": (224, 249), "I2": (338, 363), "I8": (411, 417), "I9": (433, 439)}
cli = subprocess.run(["git", "-C", MR, "grep", "-h", "-E", r"pub [a-z_0-9]+:", "5c4f5966", "--",
                      "crates/mr-cli/src"], capture_output=True).stdout.decode()
fields = set(re.findall(r"pub ([a-z_0-9]+):", cli))
synopsis = norm(" ".join(w1[80:90]))
nf = 0
for r in rows(section("20"), r"F\d"):
    kind, toks = r[1], re.findall(r"`([^`]+)`", r[2])
    for t in toks:
        nf += 1
        if kind in ranges:
            a, b = ranges[kind]
            if not any(l.strip().split(" ")[0] == t for l in w1[a - 1:b]):
                fail(f"F {kind}: key `{t}` is not a grammar line of W1 L{a}-{b}")
        elif kind == "mr create":
            if t.lstrip("-").replace("-", "_") not in fields:
                fail(f"F mr create: `{t}` is no `pub` field of mr-cli at 5c4f5966")
        elif kind == "mr-sitting":
            if t not in synopsis:
                fail(f"F mr-sitting: `{t}` not in W1 §3.1 (L81-90)")
        else:
            fail(f"F row {r[0]}: unknown kind {kind}")
counts["file keys and flags"] = nf

# 5. text ids
ID = re.compile(r"\bW2-[A-Z]+-[A-Z]*[0-9]+\b")
sec17 = section("17")
defined = [r[0] for r in rows(sec17, r"W2-")]
for d in set(defined):
    if defined.count(d) > 1:
        fail(f"text {d} defined {defined.count(d)} times")
rest = text.replace(sec17, "")
named = set(ID.findall(text))
for t in sorted(named - set(defined)):
    fail(f"text {t} named but not defined in §W2-17")
for d in sorted(set(defined)):
    if d not in set(ID.findall(rest)):
        fail(f"text {d} defined but never named outside §W2-17")
counts["texts"] = len(defined)

# 6. TRACE rows
sec21 = section("21")
trs = rows(sec21, r"w2_")
names = [r[0] for r in trs]
for r in trs:
    if len(r) < 4 or not r[3].strip():
        fail(f"TRACE {r[0]}: no expected cell")
for nme in set(names):
    if names.count(nme) > 1:
        fail(f"TRACE {nme} twice")
cov = sec21[sec21.find("**Coverage"):]
for nme in names:
    if not re.search(rf"\b{nme}\b", cov):
        fail(f"TRACE {nme} not in the coverage paragraph")
for m in re.finditer(r"\bw2_[a-z0-9_]*[a-z0-9_](\*)?(\.rs)?", text):
    tok, star, rs_ = m.group(0), m.group(1), m.group(2)
    if rs_:
        continue
    if star:
        pre = tok[:-1]
        if not any(x.startswith(pre) for x in names):
            fail(f"TRACE prefix {tok} matches no row")
    elif tok not in names:
        fail(f"TRACE {tok} named but not a row")
counts["trace rows"] = len(names)

# 7. STOPs
sec24 = section("24")
sdef = [int(x) for x in re.findall(r"^- \*\*STOP-(\d+) ", sec24, re.M)]
for x in set(sdef):
    if sdef.count(x) > 1:
        fail(f"STOP-{x} defined twice")
if sorted(set(sdef)) != list(range(1, len(set(sdef)) + 1)):
    fail(f"STOPs not numbered 1..n: {sorted(set(sdef))}")
for x in set(int(y) for y in re.findall(r"STOP-(\d+)", text)):
    if x not in sdef:
        fail(f"STOP-{x} named but not defined")
counts["stops"] = len(sdef)

# 8. build impact numbering
sec23 = section("23")
items = [int(x) for x in re.findall(r"^(\d+)\. ", sec23, re.M)]
if items != list(range(1, len(items) + 1)):
    fail(f"Build impact items not 1..n: {items}")
counts["build impact"] = len(items)

# 9. plan fixture's plan-id
m = re.search(r"```text w2-plan-example\n(.*?)```", text, re.S)
if not m:
    fail("fixture block w2-plan-example missing")
else:
    body = m.group(1)
    pid = re.search(r"^plan-id ([0-9a-f]{8})$", body, re.M)
    zero = re.sub(r"^plan-id [0-9a-f]{8}$", "plan-id 00000000", body, flags=re.M)
    want = hashlib.sha256(zero.encode() + b"1790985704").hexdigest()[:8]
    if not pid or pid.group(1) != want:
        fail(f"fixture plan-id {pid.group(1) if pid else None} != {want}")

for f in fails:
    print("FAIL " + f)
print("spec-gate-w2: " + ", ".join(f"{k} {v}" for k, v in counts.items())
      + f"; {len(fails)} failure(s)")
sys.exit(1 if fails else 0)
PY
}

if [ "${1:-}" = "--self-test" ]; then
  spec="$root/design/SPEC_w2_mr_gui_sitting.md"
  tmp=$(mktemp -d "${TMPDIR:-/tmp}/spec-gate-w2.XXXXXX")
  trap 'rm -rf "$tmp"' EXIT
  ok=0
  plant() { # name, python expression turning s into the faulty text
    python3 -I -c "import sys; s=open(sys.argv[1]).read(); $2; open(sys.argv[2],'w').write(s)" "$spec" "$tmp/$1.md"
    if run_gate "$tmp/$1.md" >"$tmp/$1.out" 2>&1; then
      echo "self-test $1: NOT caught"; ok=1
    else
      echo "self-test $1: caught: $(grep -m1 '^FAIL' "$tmp/$1.out")"
    fi
  }
  plant cite   "s=s.replace('seats.rs@b4cd8744:L91','seats.rs@b4cd8744:L9999',1)"
  plant quote  "s=s.replace('| Q6 | mr:design/SPEC_mr_sitting.md@5c4f5966:L271 | one key per','| Q6 | mr:design/SPEC_mr_sitting.md@5c4f5966:L271 | two keys per',1)"
  plant symbol "s=s.replace('| pub fn seat_path |','| pub fn seat_paths_x |',1)"
  plant key    "s=s.replace('\`hot-plate\` \`hot-path\`','\`hot-plate\` \`hot-bogus\`',1)"
  plant flag   "s=s.replace('\`--root-record\` \`--root-first-card\`','\`--root-recrd\` \`--root-first-card\`',1)"
  plant text   "s=s.replace('| W2-K-02 |','| W2-K-01 |',1)"
  plant trace  "import re; s=re.sub(r'(\| w2_spend_or_watch \| [^|]*\| [^|]*\|)[^\n]*', lambda m: m.group(1)+'  |', s, count=1)"
  plant stop   "s=s.replace('- **STOP-12 (drafted','- **STOP-13 (drafted',1)"
  plant item   "s=s.replace('\n15. \`design/TRACE','\n16. \`design/TRACE',1)"
  plant planid "s=s.replace('plan-id 2290d2c2','plan-id 2290d2c3',1)"
  [ "$ok" = 0 ] && echo "spec-gate-w2 self-test: every planted fault caught" || { echo "spec-gate-w2 self-test: a fault was missed" >&2; exit 1; }
  exit 0
fi

run_gate "${1:-$root/design/SPEC_w2_mr_gui_sitting.md}"
