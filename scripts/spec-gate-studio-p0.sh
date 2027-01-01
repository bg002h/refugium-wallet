#!/usr/bin/env bash
# spec-gate-studio-p0.sh: machine checks of the Studio factory P0 spec (the mr-gui split and the
# three edit zones). The spec's path is an argument, so this script names no docs file
# (ci/code-docs-check.sh). It reads this repository with `git show` at the pinned commits, using the wallet at bc15dcf5 and the Studio branch at 3cae2d6f
# (both in this repository's object store; 3cae2d6f is on a local branch, not on origin).
#
# The current route count and manifest totals also use the working tree.
# usage: scripts/spec-gate-studio-p0.sh STAGE SPEC [SCREENS]
#   STAGE   cites | tests | counts | screens | stops | cases | all
#   SPEC    the spec file
#   SCREENS optional, for `screens` and `all`: a file whose first tab-separated column lists the
#           screen ids the Studio engine prints for bc15dcf5 (one per line; a header line holding a
#           space is skipped); with it the spec's 37 + 29 lists must equal the engine's ids.
#        scripts/spec-gate-studio-p0.sh --self-test SPEC
#           checks SPEC passes `all`, then plants ten faults in copies of SPEC (two cites, a test
#           name, three counts, a STOP gap, an ST gap, the TRACE ST count, a screen twice); each must fail its stage.
# exit:  0 every check passed; 1 a check failed; 2 bad usage or an unknown stage;
#        3 cannot run (git, python3 or a pinned commit missing).
#
# Checks:
#  cites   every `rw:<path>[:<line>[-<last>]]@<sha>` cite names a pinned commit (bc15dcf5 or
#          3cae2d6f), the file exists at it, and the lines are inside the file;
#  tests   every `test:<path>::<name>@<sha>` cite: the file at that commit holds `fn <name>(`;
#  counts  every count the spec states about the tree (the list in COUNTS below) equals the value
#          measured at bc15dcf5, and the spec states it in the expected words;
#  screens the funds list has 37 ids, the not-funds list 29, disjoint, the 14 "missed" all in the
#          funds list, the 7 "flagged" all in the not-funds list, no id twice; with SCREENS, the
#          union equals the engine's ids;
#  stops   STOP-1 .. STOP-n are each defined once as a bold item, numbered without a gap, and
#          every STOP-k named in the text is defined.
#  cases   the self-test rows ST-1 .. ST-n of the zone check (SP-8) are numbered without a gap, no
#          ST-k beyond n is named, and the TRACE row `zone_self_test_catches_every_plant` names ST-n.
#
# Does NOT check: that a decision is right or a text reads well; a bare `:<line>` that follows a
#   cite (only the first line of such a group is a cite); line numbers quoted from the recon or the
#   synthesis; the zone check script and studio-base.toml (they do not exist until the build); that
#   the SP-11 list of changing tests is complete (made by `git grep` at bc15dcf5 and by reading
#   real_source.rs at 3cae2d6f); the engine's screen ids themselves (pass SCREENS from an engine run
#   to check them); the literal counts measured with Studio's Rust text index (4,422 / 1,499 / 668 /
#   831 / 2,025 / 310: an engine run, recorded in the author's report).
set -euo pipefail

usage() {
  sed -n '8,18p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//' >&2
  exit 2
}

[ $# -ge 2 ] || usage
stage=$1
spec=$2
screens=${3:-}
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/.." && pwd)

case "$stage" in
  cites|tests|counts|screens|stops|cases|all|--self-test) ;;
  *) echo "unknown stage: $stage" >&2; usage ;;
esac
[ -f "$spec" ] || { echo "no such spec: $spec" >&2; exit 2; }
command -v python3 >/dev/null || { echo "python3 missing" >&2; exit 3; }
command -v git >/dev/null || { echo "git missing" >&2; exit 3; }
for c in bc15dcf5 3cae2d6f; do
  case "$stage" in
    cites|tests|all|--self-test) ;;  # Both historical sources are needed.
    counts) [[ $c == bc15dcf5 ]] || continue ;;
    *) continue ;;
  esac
  git -C "$root" cat-file -e "$c^{commit}" 2>/dev/null || { echo "commit $c not in $root" >&2; exit 3; }
done

run() {
  # run STAGE SPEC [SCREENS]: the checks, in python, with the repository at $root.
  ROOT="$root" python3 -I - "$@" <<'PY'
import os, re, subprocess, sys, tomllib

ROOT = os.environ["ROOT"]
stage, spec_path = sys.argv[1], sys.argv[2]
screens_path = sys.argv[3] if len(sys.argv) > 3 and sys.argv[3] else None
PINS = ("bc15dcf5", "3cae2d6f")
spec = open(spec_path, encoding="utf-8").read()
fails = []
cache = {}

def show(sha, path):
    key = (sha, path)
    if key not in cache:
        r = subprocess.run(["git", "-C", ROOT, "show", f"{sha}:{path}"], capture_output=True)
        cache[key] = r.stdout.decode("utf-8", "replace") if r.returncode == 0 else None
    return cache[key]

def ls(sha, prefix):
    r = subprocess.run(["git", "-C", ROOT, "ls-tree", "-r", "--name-only", sha, "--", prefix],
                       capture_output=True, check=True)
    return r.stdout.decode().split()

def cites():
    n = 0
    for m in re.finditer(r"\brw:([A-Za-z0-9_./{}-]+?)(?::(\d+)(?:-(\d+))?)?@([0-9a-f]{7,40})\b", spec):
        path, a, b, sha = m.group(1), m.group(2), m.group(3), m.group(4)
        n += 1
        if sha not in PINS:
            fails.append(f"cite rw:{path}@{sha}: not a pinned commit"); continue
        text = show(sha, path)
        if text is None:
            fails.append(f"cite rw:{path}@{sha}: no such file"); continue
        lines = text.count("\n") + (0 if text.endswith("\n") else 1)
        for x in (a, b):
            if x and not 1 <= int(x) <= lines:
                fails.append(f"cite rw:{path}:{x}@{sha}: past the end ({lines} lines)")
        if a and b and int(b) < int(a):
            fails.append(f"cite rw:{path}:{a}-{b}@{sha}: range runs backwards")
    print(f"cites: {n} checked")

def tests():
    n = 0
    for m in re.finditer(r"\btest:([A-Za-z0-9_./-]+)::([A-Za-z0-9_]+)@([0-9a-f]{7,40})\b", spec):
        path, name, sha = m.groups()
        n += 1
        if sha not in PINS:
            fails.append(f"test {name}@{sha}: not a pinned commit"); continue
        text = show(sha, path)
        if text is None:
            fails.append(f"test {name}: no file {path} at {sha}"); continue
        if not re.search(r"\bfn\s+" + re.escape(name) + r"\s*\(", text):
            fails.append(f"test {name}: no `fn {name}(` in {path} at {sha}")
    print(f"tests: {n} checked")

def strip_comments(s):
    s = re.sub(r"/\*.*?\*/", "", s, flags=re.S)
    return re.sub(r"//[^\n]*", "", s)

def counts():
    W = "bc15dcf5"
    ui = ls(W, "crates/mr-gui/ui")
    slint = [p for p in ui if p.endswith(".slint")]
    src = {p: strip_comments(show(W, p)) for p in slint}
    texts = [p for p in ls(W, "crates/refugium-view/src") if p.endswith("/texts.rs")]
    gui_src = [p for p in ls(W, "crates/mr-gui/src") if p.endswith(".rs")]
    # `Route::ALL` is measured as it is now: the split moved it, and Kits added a route.
    route = open(os.path.join(ROOT, "crates/refugium-bridge/src/route.rs"), encoding="utf-8").read()
    base = tomllib.load(open(os.path.join(ROOT, "studio-base.toml"), "rb"))["funds"]
    allmods = show(W, "crates/mr-gui/tests/all.rs")
    measured = {
        "ui files": (len(ui), r"all (\d+) files: the"),
        "slint files": (len(slint), r"the (\d+) `\.slint` files \(app,"),
        "texts.rs files": (len(texts), r"the (\d+) files total"),
        "texts.rs lines": (sum(show(W, p).count("\n") for p in texts), r"files total ([\d,]+) lines"),
        "mr-gui src files": (len(gui_src), r"keeps its (\d+) files"),
        "mr-gui src lines": (sum(show(W, p).count("\n") for p in gui_src), r"files \(([\d,]+) lines\)"),
        "Route ALL": (int(re.search(r"ALL: \[Route; (\d+)\]", route).group(1)), r"ALL\.len\(\) == (\d+)"),
        "bridge globals": (sum(len(re.findall(r"\bglobal\s+\w+Bridge\s*\{", s)) for s in src.values()),
                           r"comments removed: (\d+) `global"),
        "structs": (sum(len(re.findall(r"\bstruct\s+\w+\s*\{", s)) for s in src.values()),
                    r"(\d+) `struct` declarations"),
        "bridge tokens": (sum(len(re.findall(r"\b\w+Bridge\.[a-z0-9-]+", s)) for s in src.values()),
                          r"([\d,]+) `<Name>Bridge\.<member>` tokens"),
        "route tokens": (sum(len(re.findall(r"\bRoute\.[a-z0-9-]+", s)) for s in src.values()),
                         r"([\d,]+) `Route\.<name>` tokens"),
        "funds screens now": (len(base["screens"]), r"\((\d+) funds screens\)"),
        "funds files now": (len(base["files"]), r"\((\d+) funds files\)"),
        "goldens": (len(ls(W, "crates/mr-gui/tests/goldens")), r"; (\d+) files in"),
        "gui_tests mods": (len(re.findall(r"^\s*mod\s+\w+\s*;", allmods, flags=re.M)), r"(\d+) modules\)"),
    }
    for name, (value, pat) in measured.items():
        m = re.search(pat.replace(" ", r"\s+"), spec)
        if not m:
            fails.append(f"count {name}: the spec does not state it (pattern {pat!r}); measured {value}")
            continue
        said = int(m.group(1).replace(",", ""))
        if said != value:
            fails.append(f"count {name}: the spec says {said}, measured {value}")
        else:
            print(f"count {name}: {value} ok")

def idlist(label):
    m = re.search(r"\*\*" + re.escape(label) + r"\*\*(.*?)(?:\n\n)", spec, flags=re.S)
    if not m:
        fails.append(f"screens: no list headed {label!r}"); return []
    return [x.strip().rstrip(".") for x in re.sub(r"\s+", " ", m.group(1)).split(",") if x.strip()]

def screens():
    funds = idlist("Funds (37):")
    notf = idlist("Not funds (29):")
    missed = idlist("Missed by the word list, funds after (14):")
    over = idlist("Flagged by the word list, not funds after (7):")
    for name, lst, k in (("funds", funds, 37), ("not funds", notf, 29), ("missed", missed, 14), ("flagged", over, 7)):
        if len(lst) != k:
            fails.append(f"screens: {name} list has {len(lst)} ids, the heading says {k}")
        if len(set(lst)) != len(lst):
            fails.append(f"screens: {name} list holds an id twice")
    if set(funds) & set(notf):
        fails.append(f"screens: in both lists: {sorted(set(funds) & set(notf))}")
    for x in missed:
        if x not in funds: fails.append(f"screens: missed id {x} is not in the funds list")
    for x in over:
        if x not in notf: fails.append(f"screens: flagged id {x} is not in the not-funds list")
    if screens_path:
        ids = set()
        for line in open(screens_path, encoding="utf-8"):
            first = line.rstrip("\n").split("\t")[0].strip()
            if first and " " not in first: ids.add(first)
        if ids != set(funds) | set(notf):
            fails.append(f"screens: engine ids differ: only engine {sorted(ids - set(funds) - set(notf))}, "
                         f"only spec {sorted(set(funds) | set(notf) - ids)}")
        else:
            print(f"screens: spec lists equal the engine's {len(ids)} ids")
    print(f"screens: {len(funds)} funds, {len(notf)} not")

def stops():
    defined = re.findall(r"^- \*\*STOP-(\d+)\b", spec, flags=re.M)
    nums = [int(x) for x in defined]
    if sorted(nums) != list(range(1, len(nums) + 1)):
        fails.append(f"stops: defined {nums}, not 1..n without a gap")
    if len(set(nums)) != len(nums):
        fails.append("stops: a STOP defined twice")
    for k in sorted({int(x) for x in re.findall(r"STOP-(\d+)", spec)}):
        if k not in nums: fails.append(f"stops: STOP-{k} named but not defined")
    print(f"stops: {len(nums)} defined")

def cases():
    nums = [int(x) for x in re.findall(r"^\| ST-(\d+) \|", spec, flags=re.M)]
    if not nums:
        fails.append("cases: no self-test rows"); return
    n = len(nums)
    if nums != list(range(1, n + 1)):
        fails.append(f"cases: self-test rows {nums}, not 1..n in order")
    m = re.search(r"`zone_self_test_catches_every_plant`[^\n]*?`ok ST-1` \.\. `ok ST-(\d+)`", spec)
    if not m:
        fails.append("cases: the TRACE row zone_self_test_catches_every_plant names no `ok ST-1` .. `ok ST-n`")
    elif int(m.group(1)) != n:
        fails.append(f"cases: the TRACE row names ST-{m.group(1)}, the table ends at ST-{n}")
    for k in sorted({int(x) for x in re.findall(r"\bST-(\d+)\b", spec)}):
        if k > n: fails.append(f"cases: ST-{k} named, the table ends at ST-{n}")
    print(f"cases: {n} self-test rows")

steps = {"cites": [cites], "tests": [tests], "counts": [counts], "screens": [screens], "stops": [stops],
         "cases": [cases], "all": [cites, tests, counts, screens, stops, cases]}[stage]
for f in steps: f()
for f in fails: print("FAIL " + f)
print(f"spec gate {stage}: " + ("PASS" if not fails else f"FAIL ({len(fails)} problems)"))
sys.exit(1 if fails else 0)
PY
}

if [ "$stage" != "--self-test" ]; then
  run "$stage" "$spec" "$screens"
  exit $?
fi

# --self-test: each plant must make its stage fail; the unplanted spec must pass that stage.
scratch_root=${SPEC_GATE_SCRATCH:-/scratch/cache}
case "$scratch_root" in /tmp|/tmp/*) echo "SPEC_GATE_SCRATCH must not be under /tmp" >&2; exit 2;; esac
scratch=$(mktemp -d "$scratch_root/spec-gate-studio-p0.XXXXXX")
trap 'find "$scratch" -type f -delete; rmdir "$scratch"' EXIT
bad=0
if run all "$spec" "" >/dev/null 2>&1; then echo "self-test unplanted: passes all"
else echo "self-test unplanted: FAILS all"; bad=1; fi
plant() {
  # plant NAME STAGE PYTHON-EXPR-ON-s
  local name=$1 st=$2 expr=$3 copy="$scratch/$1"
  python3 -I -c "import sys; s=open(sys.argv[1]).read(); s=$expr; open(sys.argv[2],'w').write(s)" "$spec" "$copy"
  if cmp -s "$spec" "$copy"; then echo "self-test $name: the plant changed nothing"; bad=1; return; fi
  if run "$st" "$copy" "" >/dev/null 2>&1; then echo "self-test $name: NOT caught"; bad=1
  else echo "self-test $name: caught"; fi
}
plant broken-path cites "s.replace('rw:flake.nix:48@bc15dcf5', 'rw:flake.nixx:48@bc15dcf5', 1)"
plant past-end cites "s.replace('rw:flake.nix:48@bc15dcf5', 'rw:flake.nix:99999@bc15dcf5', 1)"
plant broken-test tests "s.replace('::route_all_is_the_ui_route_enum@', '::route_all_is_the_ui_route_enumx@', 1)"
plant wrong-count counts "s.replace('99 \`struct\` declarations', '98 \`struct\` declarations', 1)"
plant old-route counts "s.replace('ALL.len() == 28', 'ALL.len() == 27')"
plant old-funds counts "s.replace('(40 funds screens)', '(39 funds screens)', 1)"
plant stop-gap stops "s.replace('- **STOP-2 ', '- **STOP-7 ', 1)"
plant st-gap cases "s.replace('| ST-2 |', '| ST-20 |', 1)"
plant trace-st cases "s.replace('\`ok ST-21\`', '\`ok ST-20\`', 1)"
plant screen-twice screens "s.replace('**Funds (37):** round-send,', '**Funds (37):** round-send, round-send,', 1)"
[ $bad -eq 0 ] && echo "self-test: PASS" || { echo "self-test: FAIL"; exit 1; }
