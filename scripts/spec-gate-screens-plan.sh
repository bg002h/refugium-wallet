#!/usr/bin/env bash
# spec-gate-screens-plan.sh: machine checks of the screens-plan spec (the v1 screen set in the
# new shell; its path is the first argument, so this script names no docs file:
# ci/code-docs-check.sh). It reads this repository at 9eb7c616 and mnemonic-refugium
# at 3815bb4e with `git show`, so the working trees' states do not matter, and it runs `mr` built
# at 3815bb4e in a scratch worktree for the SP-16 rows.
#
# usage: scripts/spec-gate-screens-plan.sh SPEC              exit 0 = every check passed, 1 = a miss
#        scripts/spec-gate-screens-plan.sh --self-test SPEC  plants one fault per check in a copy;
#                                                            each must fail (reuses the mr run)
# env:   MR_REPO     a mnemonic-refugium clone holding 3815bb4e
#                    (default /scratch/code/shibboleth/mnemonic-refugium)
#        MR_GATE_WT  the scratch worktree the mr run builds in (never under /tmp;
#                    default /scratch/cache/wt-mr-screens-gate)
#
# Checks:
#  1. every cite FILE@COMMIT:Lnnn[-mmm] resolves: `mr:` cites at mr 3815bb4e, others at rw
#     9eb7c616; no other commit; the file exists there and the lines are inside it;
#  2. every SP-15 quote row occurs, whitespace-normalised (Rust `\`-newline continuations joined,
#     `\|` read as `|`), inside its cited lines;
#  3. every SP-16 mr output row is a line of the mr run's output (mr built at 3815bb4e, the
#     run's commands in run_mr below);
#  4. every T-… id is defined once in SP-14's table, every id the text names is defined, every
#     defined id is named outside the table; the same for Q-… (SP-15) and M-… (SP-16) ids;
#  5. every SP-20 TRACE row has a non-empty rule and expected cell, a unique name starting `scp_`;
#  6. STOP-1 … STOP-n are each defined once in SP-21, numbered without a gap, and every STOP the
#     text names is defined;
#  7. the spec has no fenced code block (texts are read aloud) and no SP-14 text contains a hedge
#     word (may, maybe, might, could) outside a quoted built text;
#  8. no "(epoch 0 in mr)" follows a Roman numeral (the first epoch is Origin; pass 2 I1).
#
# Does NOT check: that a text reads well or is the right decision; that a TRACE row's expected
# output is achievable (the build's RED/GREEN); that the UI spec errata in SP-17 are complete
# (only their quoted old text, via SP-15); cites to coordinator files (rulings are cited by
# number); that SP-19's list of changing tests is complete (it was made by `git grep` at
# 9eb7c616); the boards' drawings; mr behaviour beyond the SP-16 lines.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/.." && pwd)
MR_REPO=${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}
MR_GATE_WT=${MR_GATE_WT:-/scratch/cache/wt-mr-screens-gate}
# old on purpose: The screen plan cites this revision and compares its output.
MR_PIN=3815bb4e16cdbb6e662752ce10f711004bf3d417
export RW_REPO="$root" MR_REPO
export PATH="$HOME/.cargo/bin:$PATH"

case "$MR_GATE_WT" in /tmp/*) echo "MR_GATE_WT must not be under /tmp" >&2; exit 2;; esac

run_mr() {
  # Builds mr at the pin in a scratch worktree and prints the run's output to $1.
  local out=$1
  if [ ! -d "$MR_GATE_WT" ]; then
    git -C "$MR_REPO" worktree add --detach "$MR_GATE_WT" "$MR_PIN" >/dev/null
  fi
  [ "$(git -C "$MR_GATE_WT" rev-parse HEAD)" = "$MR_PIN" ] || { echo "$MR_GATE_WT is not at $MR_PIN" >&2; exit 2; }
  cat > "$MR_GATE_WT/crates/mr-cli/tests/zz_screens_gate.rs" <<'RS'
mod m11_common;
use m11_common::*;
use mr_codec::corpus_m10a::SeedSpec;

const OH: &str = "wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))";

fn run(fx: &Fx, tip: (i64, i64), verb: &str, rest: &[&str]) {
    let mut a = args(verb, &fx.strings(), &[]);
    a.extend(["--network".into(), "testnet".into(), "--height".into(), tip.0.to_string(), "--time".into(), tip.1.to_string()]);
    a.extend(rest.iter().map(|s| s.to_string()));
    let o = mr(&a);
    println!("$ mr {verb} {}\n[exit {}]\n{}{}", rest.join(" "), o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
}

fn addr(fx: &Fx, tip: (i64, i64), e: u64, rest: &[&str]) {
    let specs: Vec<&SeedSpec> = fx.owners.iter().collect();
    let sd = seeds_arg(&specs);
    let es = e.to_string();
    let mut r: Vec<&str> = vec!["--epoch", &es, "--slot", "0", "--index", "0", "--seeds", &sd];
    r.extend_from_slice(rest);
    run(fx, tip, "address", &r);
}

#[test]
fn screens_gate() {
    let tip = (1_302_560, 2_081_536_000);
    let fx = Fx::new(OH);
    run(&fx, tip, "current", &["--lead", "180d"]);
    addr(&fx, tip, 0, &[]);
    addr(&fx, tip, 0, &["--accept-deadline"]);
    addr(&fx, tip, 1, &["--min-lead", "180"]);
    addr(&fx, tip, 1, &["--accept-deadline", "--min-lead", "180"]);
    addr(&fx, tip, 2, &["--min-lead", "180"]);
}
RS
  local toml="$MR_GATE_WT/crates/mr-cli/Cargo.toml"
  grep -q 'name = "zz_screens_gate"' "$toml" || printf '\n[[test]]\nname = "zz_screens_gate"\npath = "tests/zz_screens_gate.rs"\n' >> "$toml"
  (cd "$MR_GATE_WT" && cargo nextest run --locked -p mr-cli --test zz_screens_gate --no-capture) > "$out" 2>&1 \
    || { echo "mr run failed; see $out" >&2; exit 2; }
}

run_gate() {
  python3 -I - "$1" "$2" <<'PY'
import os, re, subprocess, sys

spec_path, mr_out = sys.argv[1], sys.argv[2]
text = open(spec_path, encoding="utf-8").read()
RW, MR = os.environ["RW_REPO"], os.environ["MR_REPO"]
COMMITS = {"9eb7c616": RW, "3815bb4e": MR}
fails, counts = [], {}
def fail(m): fails.append(m)

_cache = {}
def show(commit, path):
    k = (commit, path)
    if k not in _cache:
        r = subprocess.run(["git", "-C", COMMITS[commit], "show", f"{commit}:{path}"], capture_output=True)
        _cache[k] = r.stdout.decode("utf-8", "replace").split("\n") if r.returncode == 0 else None
    return _cache[k]

def norm(s):
    s = re.sub(r"\\\n\s*", "", s)
    return " ".join(s.split())

def section(tag):
    m = re.search(rf"^## {re.escape(tag)} .*$", text, re.M)
    if not m:
        fail(f"section {tag} missing"); return ""
    n = re.search(r"^## ", text[m.end():], re.M)
    return text[m.start(): m.end() + (n.start() if n else len(text) - m.end())]

def rows(sec, first):
    out = []
    for ln in sec.split("\n"):
        if re.match(rf"\| {first}", ln):
            cells = re.split(r"(?<!\\) \| ", ln.strip().strip("|").strip())
            out.append([c.strip().replace("\\|", "|") for c in cells])
    return out

# 1. cites
CITE = re.compile(r"(mr:)?`?([A-Za-z0-9_][A-Za-z0-9_./-]*)`?@([0-9a-f]{8}):L(\d+)(?:-(\d+))?")
n = 0
for m in CITE.finditer(text):
    n += 1
    mr, path, commit, a, b = m.group(1), m.group(2), m.group(3), int(m.group(4)), m.group(5)
    b = int(b) if b else a
    if commit not in COMMITS:
        fail(f"cite {m.group(0)}: commit {commit} is neither rw 9eb7c616 nor mr 3815bb4e"); continue
    if bool(mr) != (commit == "3815bb4e"):
        fail(f"cite {m.group(0)}: `mr:` prefix and commit disagree"); continue
    body = show(commit, path)
    if body is None:
        fail(f"cite {m.group(0)}: {path} not at {commit}"); continue
    if not (1 <= a <= b <= len(body)):
        fail(f"cite {m.group(0)}: lines {a}-{b} outside the file ({len(body)} lines)")
counts["cites"] = n

# 2. quotes
qs = rows(section("SP-15"), r"Q-\d")
counts["quotes"] = len(qs)
for r in qs:
    if len(r) != 3:
        fail(f"quote row {r[0]}: needs id | cite | quote"); continue
    m = CITE.search(r[1])
    if not m:
        fail(f"quote row {r[0]}: no cite"); continue
    body = show(m.group(3), m.group(2)) if m.group(3) in COMMITS else None
    if body is None:
        fail(f"quote row {r[0]}: cite does not resolve"); continue
    a = int(m.group(4)); b = int(m.group(5) or a)
    got = norm("\n".join(body[a - 1:b]))
    if norm(r[2]) not in got:
        fail(f"quote row {r[0]}: not in {r[1]}: {r[2][:80]}")

# 3. mr output rows
out = open(mr_out, encoding="utf-8", errors="replace").read().split("\n")
outset = {ln.strip() for ln in out}
ms = rows(section("SP-16"), r"M-\d")
counts["mr lines"] = len(ms)
if not ms:
    fail("SP-16 has no mr rows")
for r in ms:
    if len(r) != 3 or r[2].strip() not in outset:
        fail(f"mr row {r[0]}: line not in the mr run: {r[-1][:90]}")

# 4. ids
def ids_check(prefix, sec, label):
    sec_text = section(sec)
    defined = [r[0] for r in rows(sec_text, prefix + r"\d")]
    counts[label] = len(defined)
    for d in set(defined):
        if defined.count(d) > 1:
            fail(f"{label}: {d} defined {defined.count(d)} times")
    outside = text.replace(sec_text, "")
    named = set(re.findall(rf"\b{prefix}\d+\b", text))
    for x in sorted(named - set(defined)):
        fail(f"{label}: {x} named but not defined")
    for d in sorted(set(defined)):
        if not re.search(rf"\b{re.escape(d)}\b", outside):
            fail(f"{label}: {d} defined but never named outside its table")
ids_check(r"T-[A-Z]{2}-", "SP-14", "texts")
ids_check(r"Q-", "SP-15", "quote ids")
ids_check(r"M-", "SP-16", "mr ids")

# 5. TRACE rows
tr = rows(section("SP-20"), r"scp_")
counts["trace rows"] = len(tr)
names = [r[0] for r in tr]
for r in tr:
    if len(r) != 3 or not r[1] or not r[2]:
        fail(f"trace row {r[0]}: needs name | rule | expected, none empty")
for x in set(names):
    if names.count(x) > 1:
        fail(f"trace row {x}: name used {names.count(x)} times")
if not tr:
    fail("SP-20 has no scp_ rows")

# 6. STOPs
sec = section("SP-21")
defs = [int(x) for x in re.findall(r"^### STOP-(\d+) ", sec, re.M)]
counts["stops"] = len(defs)
if defs != list(range(1, len(defs) + 1)):
    fail(f"STOPs numbered {defs}, want 1..{len(defs)}")
for x in sorted({int(v) for v in re.findall(r"STOP-(\d+)", text)}):
    if x not in defs:
        fail(f"STOP-{x} named but not defined")

# 7. no fenced code; no hedge words in SP-14 texts
if re.search(r"^\s*```", text, re.M):
    fail("a fenced code block (texts are read aloud: plain text only)")
for r in rows(section("SP-14"), r"T-[A-Z]{2}-\d"):
    if len(r) >= 3 and re.search(r"\b(may|maybe|might|could)\b", r[2], re.I):
        fail(f"text {r[0]}: hedge word: {r[2][:80]}")

# 8. Origin, never "Epoch I (epoch 0 in mr)"
if re.search(r"Epoch [IVXL]+ \(epoch 0 in mr\)", text):
    fail('a Roman numeral glossed "(epoch 0 in mr)": the first epoch is Origin')

print("counts: " + ", ".join(f"{k} {v}" for k, v in counts.items()))
for f in fails:
    print("FAIL " + f)
sys.exit(1 if fails else 0)
PY
}

cache=${MR_GATE_WT}.out
if [ "${1:-}" = "--self-test" ]; then
  [ -s "$cache" ] || run_mr "$cache"
  spec=${2:?usage: $0 --self-test SPEC}
  work=$(mktemp -d "${TMPDIR:-/tmp}/scp-selftest.XXXXXX")
  trap 'rm -rf "$work"' EXIT
  plant() { # name, python expression over s (the spec text) giving the planted text
    python3 -I -c "import sys,re; s=open(sys.argv[1]).read(); open(sys.argv[2],'w').write($2)" "$spec" "$work/$1.md"
    if run_gate "$work/$1.md" "$cache" >"$work/$1.log" 2>&1; then
      echo "self-test: plant $1 was NOT caught" >&2; return 1
    fi
    echo "self-test: plant $1 caught: $(grep -m1 '^FAIL' "$work/$1.log")"
  }
  ok=0
  plant cite      "s.replace('L145-151', 'L145-99999', 1)" || ok=1
  plant quote     "s.replace('| Press Refresh to read this Refugium', '| Press Recheck to read this Refugium', 1)" || ok=1
  plant mrline    "s.replace('slot 0: epoch 2', 'slot 0: epoch 1', 1)" || ok=1
  plant textid    "s.replace('T-WS-20', 'T-WS-99', 1)" || ok=1
  plant trace     "s.replace('| scp_window_min_and_top_bar |', '| scp_recheck_texts |', 1)" || ok=1
  plant stop      "s.replace('STOP-2', 'STOP-3')" || ok=1
  plant fence     "s + '\n\`\`\`\ncode\n\`\`\`\n'" || ok=1
  plant hedge     "s.replace('This wallet holds no coins.', 'This wallet may hold no coins.', 1)" || ok=1
  plant origin    "s.replace('\"Origin (epoch 0 in mr)\"', '\"Epoch I (epoch 0 in mr)\"', 1)" || ok=1
  [ $ok -eq 0 ] && echo "self-test: every plant caught" || exit 1
  exit 0
fi

spec=${1:?usage: $0 SPEC}
run_mr "$cache"
if run_gate "$spec" "$cache"; then
  echo "spec-gate-screens-plan: PASS"
else
  echo "spec-gate-screens-plan: FAIL" >&2; exit 1
fi
