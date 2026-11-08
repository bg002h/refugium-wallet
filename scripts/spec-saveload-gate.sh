#!/usr/bin/env bash
# spec-saveload-gate.sh: machine checks for design/SPEC_gui_save_load_v0.md.
#
# Checks, against the real files:
#   1. every `at <path>:L<n>[-L<m>] "<quote>")` cite: the file has those lines and
#      the quote occurs in them (whitespace joined). `<path>@<rev>` reads this repo
#      at <rev> (git show); a path starting `coordinator/` is read from $COORD_ROOT.
#      Every `:L<n>` in the spec belongs to such a cite.
#   2. the TRACE table (section SL-14): every rule id is unique, is
#      `sl<phase>_<name>`, its phase column is 1-7 and equals the id's phase, its
#      quoted sentence occurs verbatim (whitespace joined) in the spec outside
#      SL-14, and every phase 1-7 has a row.
#   3. every erratum bullet (section SL-15, `- **SL-E<n>`) has a cite at
#      `@origin/main` (so check 1 matches its old text at origin/main).
#   4. every test in SL-17's "Existing tests that change" exists as `fn <name>(`
#      in crates/<crate>/tests/<file>.rs.
#   5. no `STOP-<n>` (n a number) remains anywhere in the spec: every STOP was
#      ruled (architect report architect-saveload-spec-stops, 2026-11-07).
#   6. every SL-18 slug has a `## <slug>` entry in the follow-ups file
#      ($FOLLOWUPS_FILE; this script does not name it, so CI's code-docs list need not).
#
# It does NOT check: wording, wisdom or layout of any text or rule; the format's
# arithmetic; that named crates exist or pass cargo deny; the new tests (not yet
# written); the walk's or the architect's own claims; quotes outside a cite.
#
# Usage: scripts/spec-saveload-gate.sh [SPEC]   (default design/SPEC_gui_save_load_v0.md)
#        scripts/spec-saveload-gate.sh --self-test   (plants one fault per check; each must fail)
# Env:   FOLLOWUPS_FILE (required): the follow-ups file the spec's SL-20 names
#        SL_BASE_REV (optional): a commit to read `@origin/main` cites, and every other
#        repository path a cite names, at; so a build that later edits those files can
#        still run this gate (the plan gate pins it). Check 4 still reads the working tree.
#        COORD_ROOT (default /scratch/code/shibboleth/refugium-coordinator/coordinator)
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
export SL_ROOT=$here
export COORD_ROOT=${COORD_ROOT:-/scratch/code/shibboleth/refugium-coordinator/coordinator}

check() {
  SPEC=$1 python3 -I - <<'PY'
import os, re, subprocess, sys
root = os.environ["SL_ROOT"]; coord = os.environ["COORD_ROOT"]
spec_path = os.environ["SPEC"]
text = open(spec_path, encoding="utf-8").read()
ws = lambda s: re.sub(r"\s+", " ", s).strip()
errs = []

def section(name):
    m = re.search(r"^## " + re.escape(name) + r"\b.*?$(.*?)(?=^## |\Z)", text, re.M | re.S)
    if not m:
        errs.append(f"section {name} missing"); return ""
    return m.group(1)

# 1. cites
flat = ws(text)
cite_re = re.compile(r'\bat\s+([\w./@-]+):L(\d+)(?:-L(\d+))?\s+"([^"]+)"\)')
cache = {}
def lines_of(path):
    if path in cache: return cache[path]
    if path.startswith("coordinator/"):
        p = os.path.join(coord, path[len("coordinator/"):])
        out = open(p, encoding="utf-8").read() if os.path.isfile(p) else None
    elif "@" in path:
        f, rev = path.split("@", 1)
        if rev == "origin/main" and os.environ.get("SL_BASE_REV"):
            rev = os.environ["SL_BASE_REV"]
        r = subprocess.run(["git", "-C", root, "show", f"{rev}:{f}"], capture_output=True, text=True)
        out = r.stdout if r.returncode == 0 else None
    elif os.environ.get("SL_BASE_REV"):
        r = subprocess.run(["git", "-C", root, "show", f"{os.environ['SL_BASE_REV']}:{path}"], capture_output=True, text=True)
        out = r.stdout if r.returncode == 0 else None
    else:
        p = os.path.join(root, path)
        out = open(p, encoding="utf-8").read() if os.path.isfile(p) else None
    cache[path] = None if out is None else out.split("\n")
    return cache[path]
n_cites = 0; spans = []
for m in cite_re.finditer(flat):
    n_cites += 1; spans.append(m.span())
    path, a, b, q = m.group(1), int(m.group(2)), m.group(3), m.group(4)
    b = int(b) if b else a
    ls = lines_of(path)
    if ls is None:
        errs.append(f"cite: no file {path}"); continue
    if not (1 <= a <= b <= len(ls)):
        errs.append(f"cite: {path}:L{a}-L{b} out of range ({len(ls)} lines)"); continue
    if ws(q) not in ws(" ".join(ls[a-1:b])):
        errs.append(f'cite: {path}:L{a}-L{b} lacks "{q}"')
for m in re.finditer(r":L\d+", flat):
    if not any(s <= m.start() < e for s, e in spans):
        errs.append(f"cite: malformed cite near '{flat[max(0,m.start()-60):m.end()+20]}'")

# 2. TRACE
trace = section("SL-14 TRACE")
rest = ws(text.replace(trace, ""))
ids = set(); phases = set(); n_rows = 0
for row in trace.split("\n"):
    cells = [c.strip() for c in row.strip().strip("|").split("|")] if row.startswith("|") else []
    if len(cells) != 4 or cells[0] in ("Rule", "---") or set(cells[0]) <= set("-"):
        continue
    n_rows += 1
    rid, quote, _, ph = cells
    m = re.fullmatch(r"sl([1-7])_[a-z0-9_]+", rid)
    if not m: errs.append(f"trace: bad rule id {rid!r}")
    if rid in ids: errs.append(f"trace: duplicate rule id {rid}")
    ids.add(rid)
    if not re.fullmatch(r"[1-7]", ph): errs.append(f"trace: {rid} has no phase 1-7 ({ph!r})")
    elif m and m.group(1) != ph: errs.append(f"trace: {rid} phase {ph} does not match its id")
    else: phases.add(ph)
    if ws(quote) not in rest: errs.append(f"trace: {rid} sentence not in spec: {quote!r}")
for p in "1234567":
    if p not in phases: errs.append(f"trace: phase {p} has no row")

# 3. errata
errata = section("SL-15 Errata")
blocks = re.split(r"^(?=- \*\*SL-E)", errata, flags=re.M)
n_err = 0
for blk in blocks:
    m = re.match(r"- \*\*(SL-E\d+)", blk)
    if not m: continue
    n_err += 1
    if not re.search(r'at\s+[\w./-]+@origin/main:L\d+', ws(blk)):
        errs.append(f"erratum {m.group(1)}: no cite at @origin/main")

# 4. tests that change
tests = section("SL-17 Tests")
n_tests = 0
for crate, f, name in re.findall(r"^\| ([\w-]+) (\w+)::(\w+) \|", tests, re.M):
    n_tests += 1
    p = os.path.join(root, "crates", crate, "tests", f + ".rs")
    if not (os.path.isfile(p) and re.search(r"\bfn " + name + r"\(", open(p).read())):
        errs.append(f"test: no fn {name}( in crates/{crate}/tests/{f}.rs")

# 5. STOPs: every one is ruled, so none may remain
left = sorted(set(re.findall(r"STOP-(\d+)", text)), key=int)
for n in left: errs.append(f"stop: STOP-{n} is still in the spec (every STOP is ruled)")

# 6. FOLLOWUPS slugs
bi = section("SL-18 Build impact")
fu_path = os.environ.get("FOLLOWUPS_FILE", "")
if os.path.isfile(fu_path):
    fu = open(fu_path, encoding="utf-8").read()
else:
    fu = ""; errs.append(f"followups: set FOLLOWUPS_FILE to the follow-ups file (got {fu_path!r})")
slugs = re.findall(r"^\d+\. `([a-z0-9-]+)`", bi, re.M)
for s in slugs:
    if not re.search(r"^## " + re.escape(s) + r"\s*$", fu, re.M):
        errs.append(f"followups: no '## {s}' in {fu_path}")

for e in errs: print("FAIL", e)
print(f"cites {n_cites}, trace rows {n_rows}, errata {n_err}, tests-that-change {n_tests}, "
      f"stops left {len(left)}, build-impact slugs {len(slugs)}: {len(errs)} failures")
sys.exit(1 if errs else 0)
PY
}

if [ "${1-}" = "--self-test" ]; then
  spec=$here/design/SPEC_gui_save_load_v0.md
  tmp=$(mktemp -d); trap 'rm -r -- "$tmp"' EXIT
  # A plant counts as caught only if the unplanted spec passes.
  if ! check "$spec" >"$tmp/base.out" 2>&1; then
    cat "$tmp/base.out"; echo "SELF-TEST: the unplanted spec fails, so no plant can show a catch"; exit 1
  fi
  fails=0
  plant() { # name, python replacement expression on s
    SRC=$spec DST=$tmp/$1.md EXPR=$2 python3 -I -c '
import os; s=open(os.environ["SRC"],encoding="utf-8").read(); t=eval(os.environ["EXPR"])
assert t!=s, "plant did not change the spec"; open(os.environ["DST"],"w",encoding="utf-8").write(t)'
    if check "$tmp/$1.md" >"$tmp/$1.out" 2>&1; then echo "SELF-TEST $1: gate PASSED a planted fault"; fails=1
    else echo "SELF-TEST $1: caught ($(grep -m1 '^FAIL' "$tmp/$1.out"))"; fi
  }
  plant cite-quote 's.replace("\"That file exists: open it, or choose another name\")", "\"That file exists: open it now\")", 1)'
  plant cite-range 's.replace(":L4533 ", ":L4534 ", 1)'
  plant cite-malformed 's.replace("(at crates/refugium-view/src/restore/scan_record.rs:L616 \"pub fn config_dir\")", "(scan_record.rs:L616)", 1)'
  plant trace-quote 's.replace("| The password is never the body key. |", "| The password is never used as the body key. |", 1)'
  plant trace-dup 's.replace("| sl1_kdf_params |", "| sl1_file_size_fixed |", 1)'
  plant trace-phase 's.replace("| An 8-character password shows T26 and saves | 7 |", "| An 8-character password shows T26 and saves | 6 |", 1)'
  plant erratum-rev 's.replace("IMPLEMENTATION_PLAN_mr_gui_v1.md@origin/main:L4533", "IMPLEMENTATION_PLAN_mr_gui_v1.md:L4533", 1)'
  plant test-name 's.replace("behaviour::start_screen_lists_every_profile", "behaviour::start_screen_lists_no_profile", 1)'
  plant stop-left 's.replace("**Close and new items.**", "**Close and new items** [STOP-7].", 1)'
  plant followups 's.replace("`saveload-crates`", "`saveload-crates-missing`", 1)'
  [ $fails = 0 ] && echo "SELF-TEST: every planted fault caught" || { echo "SELF-TEST: FAILED"; exit 1; }
  exit 0
fi
check "${1:-$here/design/SPEC_gui_save_load_v0.md}"
