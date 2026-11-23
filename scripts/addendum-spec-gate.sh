#!/usr/bin/env bash
# addendum-spec-gate.sh: machine checks for design/SPEC_addendum_after_mint.md.
#
# Checks, against the real files:
#   1. every `at <repo>:<path>@<commit>:L<n>[-L<m>] "<anchor>")` cite, after `(` or inside
#      a parenthesis: `git show
#      <commit>:<path>` in that repo (rw = this repository, mr = MR_REPO, coord =
#      COORD_REPO, tk = TK_REPO) and the anchor occurs in that line range (lines joined
#      by spaces, each stripped).
#   2. every test in §AA-14's mr list (`- <crate> <file>::<name>`) exists as
#      `fn <name>(` in MR_REPO's crates/<crate>/tests/<file>.rs at MR_MASTER.
#   3. every AA-T id used in the spec is defined in §AA-12's table, and every
#      defined id is used outside that table.
#
# It does NOT check: that a build follows the spec; the new TRACE rows (not yet
# written); layout or PROVISIONAL wording; the must-decides; that §AA-14's list is
# the whole set of tests that change (that came from the scratch run, §AA-16).
#
# Usage: scripts/addendum-spec-gate.sh [SPEC]   (default design/SPEC_addendum_after_mint.md)
#        scripts/addendum-spec-gate.sh --self-test  (plants one fault per check; each must fail)
# Env:   MR_REPO, MR_MASTER, COORD_REPO, TK_REPO.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
export AA_ROOT=$here
export MR_REPO=${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}
export MR_MASTER=${MR_MASTER:-d19c61c09}
export COORD_REPO=${COORD_REPO:-/scratch/code/shibboleth/refugium-coordinator}
export TK_REPO=${TK_REPO:-/scratch/code/shibboleth/mnemonic-toolkit}

run_gate() { python3 -I - "$1" <<'PY'
import os, re, subprocess, sys
text = open(sys.argv[1], encoding="utf-8").read()
fails = []
def fail(m): fails.append(m); print("FAIL", m)
def ok(m): print("ok  ", m)
REPOS = {"rw": os.environ["AA_ROOT"], "mr": os.environ["MR_REPO"],
         "coord": os.environ["COORD_REPO"], "tk": os.environ["TK_REPO"]}
def show(repo, ref):
    r = subprocess.run(["git", "-C", REPOS[repo], "show", ref], capture_output=True, text=True)
    return None if r.returncode else r.stdout

# 1. cites
flat = re.sub(r"\s*\n\s*", " ", text)
cites = re.findall(r'\bat (rw|mr|coord|tk):([\w./-]+)@([0-9a-f]{7,40}):L(\d+)(?:-L(\d+))?\s+"((?:[^"\\]|\\.)+)"\)', flat)
for repo, path, sha, a, b, anchor in cites:
    anchor = anchor.replace('\\"', '"')
    src = show(repo, f"{sha}:{path}")
    a = int(a); b = int(b or a)
    if src is None: fail(f"cite {repo}:{path}@{sha}: no such file"); continue
    lines = src.split("\n")
    seg = " ".join(x.strip() for x in lines[a-1:b])
    if anchor in seg: ok(f"cite {repo}:{path}@{sha}:L{a} \"{anchor[:50]}\"")
    else: fail(f"cite {repo}:{path}@{sha}:L{a}-L{b}: anchor \"{anchor}\" not there")
if not cites: fail("no cites found")
loose = len(re.findall(r"\bat (rw|mr|coord|tk):", flat)) - len(cites)
if loose: fail(f"{loose} `(at …` cites not of the cite form")

# 2. mr tests that change
sec = text.split("## AA-14", 1)
body = sec[1].split("## AA-15", 1)[0] if len(sec) > 1 else ""
rows = re.findall(r"^- (mr-cli|mr-codec|mr-sitting) (\w+)::(\w+)$", body, re.M)
if not rows: fail("AA-14: no mr tests listed")
mr, sha = os.environ["MR_REPO"], os.environ["MR_MASTER"]
for crate, file, name in rows:
    src = show("mr", f"{sha}:crates/{crate}/tests/{file}.rs") or ""
    (ok if re.search(rf"\bfn {name}\(", src) else lambda m: fail(m + ": not found"))(f"test {crate} {file}::{name}")

# 3. AA-T ids
tbl = text.split("## AA-12", 1)[1].split("## AA-13", 1)[0] if "## AA-12" in text else ""
defined = set(re.findall(r"^\| (AA-T\d+) \|", tbl, re.M))
rest = text.replace(tbl, "")
used = set(re.findall(r"\bAA-T\d+\b", rest))
for i in sorted(used - defined): fail(f"{i} used but not defined in AA-12")
for i in sorted(defined - used): fail(f"{i} defined but not used")
if defined and used <= defined and defined <= used: ok(f"{len(defined)} AA-T ids defined and used")

print(f"{len(fails)} failure(s)")
sys.exit(1 if fails else 0)
PY
}

spec=${1:-$here/design/SPEC_addendum_after_mint.md}
if [ "$spec" = "--self-test" ]; then
  tmp=$(mktemp -d "${TMPDIR:-/tmp}/aa-gate.XXXXXX"); trap 'rm -r -- "$tmp"' EXIT
  src=$here/design/SPEC_addendum_after_mint.md
  bad=0
  sed '0,/"every call attests")/s//"every call never attests")/' "$src" > "$tmp/1.md"
  sed '0,/^- mr-cli fj1_add::\(\w*\)$/s//- mr-cli fj1_add::no_such_test_zz/' "$src" > "$tmp/2.md"
  sed '0,/AA-T53 in place of Receive/s//AA-T99 in place of Receive/' "$src" > "$tmp/3.md"
  for n in 1 2 3; do
    if cmp -s "$src" "$tmp/$n.md"; then echo "self-test plant $n changed nothing"; bad=1; continue; fi
    if run_gate "$tmp/$n.md" > "$tmp/$n.out" 2>&1; then echo "self-test plant $n: gate passed (should fail)"; bad=1
    else echo "self-test plant $n: gate failed as it should ($(grep -c '^FAIL' "$tmp/$n.out") FAIL)"; fi
  done
  exit $bad
fi
run_gate "$spec"
