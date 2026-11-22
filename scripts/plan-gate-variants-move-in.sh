#!/usr/bin/env bash
# plan-gate-variants-move-in.sh: the gate of the S-8 variants move-in build plan
# (design/PLAN_variants_move_in.md; spec design/SPEC_variants_move_in.md). Patterns: scripts/plan-saveload-gate.sh and
# scripts/spec-gate-create-6-9.sh.
#
# usage: scripts/plan-gate-variants-move-in.sh [static]   plan checks, no build; exit 0 = all ok, 1 = a failure line
#        scripts/plan-gate-variants-move-in.sh self-test  plants one fault per static check; each must fail
#        scripts/plan-gate-variants-move-in.sh red0       S1: model + regtest binaries fail to build (E0432), 2 window
#                                                         rows and the 2 grid CHANGE tests fail
#        scripts/plan-gate-variants-move-in.sh build      S2: the 61 rows are listed by nextest; rows of A-F, H fail
#        scripts/plan-gate-variants-move-in.sh green-grid S3: the 2 CHANGE tests pass
#        scripts/plan-gate-variants-move-in.sh red G      a group's rows all fail (G = A..H)
#        scripts/plan-gate-variants-move-in.sh green-group G   the group's rows and every earlier group's rows pass
#        scripts/plan-gate-variants-move-in.sh docs       S12: the erratum texts are in SPEC_screens_plan.md, SPEC_grid.md
#        scripts/plan-gate-variants-move-in.sh green      static + docs + groups A-H + CHANGE + no todo!() + regtest.sh edit
# env:   PLAN, SPEC (defaults: this repository's files), OUT (log directory, default a fresh mktemp dir under
#        $TMPDIR-free ./target/plan-gate). Cargo runs on PATH (inside `nix develop 'git+file://<worktree>' -c`, the
#        devShell's cargo stays first; outside, ~/.cargo/bin is put first). mr-gui rows run with DISPLAY unset and
#        /scratch/cache/fakebin first in PATH.
#
# Static checks (python, below): see the plan's Gate section.
# It does NOT cover: that a row's expected output means what the spec means beyond the hash pin of the spec's cell;
# wording; layout, colours, focus order; that a RED row also fails for the wrong implementation named in its "catches"
# cell (the mutation gate of step Z and the phase review do); that the skeleton compiles before S2; the CI jobs, the
# xvfb, regtest and Windows lanes (CI on the head); the toolkit manual (no change owed); the WORDING_REVIEW rows
# (mnemonic-refugium); the cites of the spec (the spec's own gate, scripts/spec-gates.sh).
set -uo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$here"
[ -n "${IN_NIX_SHELL:-}" ] || export PATH="$HOME/.cargo/bin:$PATH"
mode=${1:-static}
export PLAN=${PLAN:-design/PLAN_variants_move_in.md}
export SPEC=${SPEC:-design/SPEC_variants_move_in.md}
out=${OUT:-$here/target/plan-gate}
mkdir -p "$out"
fails=0
bad() { echo "FAIL $*"; fails=$((fails + 1)); }
good() { echo "ok   $*"; }

static_check() {
python3 -I - <<'PY'
import hashlib, os, re, subprocess, sys

plan = open(os.environ["PLAN"], encoding="utf-8").read()
spec = open(os.environ["SPEC"], encoding="utf-8").read()
fails = []
def fail(m): fails.append(m)
def norm(s): return " ".join(s.replace("\\|", "|").split())
sl, pl = spec.split("\n"), plan.split("\n")

# ---- spec side
tr_start = next(i for i, l in enumerate(sl) if l.startswith("## VM-15 "))
tr_end = next(i for i, l in enumerate(sl) if l.startswith("## VM-16 "))
spec_rows, spec_hash = [], {}
for l in sl[tr_start:tr_end]:
    if l.startswith("| vm_"):
        c = l.strip().strip("|").split(" | ")
        if len(c) != 4: fail(f"spec row has {len(c)} cells: {l[:40]}"); continue
        n = c[0].strip().split(" ")[0]
        spec_rows.append(n); spec_hash[n] = hashlib.sha256(norm(c[3]).encode()).hexdigest()[:8]
if len(spec_rows) != len(set(spec_rows)): fail("a spec TRACE row twice")
OWED = {"vm_note_texts"}
if not OWED <= set(spec_rows): fail("vm_note_texts is not a spec row")
want_red = [n for n in spec_rows if n not in OWED]

def sect(a, b):
    i = next(k for k, l in enumerate(sl) if l.startswith(a)); j = next(k for k, l in enumerate(sl) if l.startswith(b))
    return sl[i:j]
live_t = [re.match(r"\| (T-VM-\d+[a-z]?) \|", l).group(1) for l in sect("## VM-11 ", "## VM-12 ")
          if l.startswith("| T-VM-") and "withdrawn" not in l]
orders = [f"VM-5/order{m.group(1)}" for l in sect("## VM-5 ", "## VM-6 ") if (m := re.match(r"\| (\d) \|", l))]
items = [f"VM-6/item{m.group(1)}" for l in sect("## VM-6 ", "## VM-7 ") if (m := re.match(r"(\d)\. ", l))]
steps = [f"VM-7/step{m.group(1)}" for l in sect("## VM-7 ", "## VM-8 ") if (m := re.match(r"(\d)\. ", l))]
fs = {m.group(1): re.findall(r"vm_[a-z0-9_]+", l.split(" | ")[-1])
      for l in sect("## VM-10 ", "## VM-11 ") if (m := re.match(r"\| (F\d+) \|", l))}
es = [m.group(1) for l in sect("## VM-13 ", "## VM-14 ") if (m := re.match(r"- \*\*(E-VM-\d)\*\*", l))]
FIXED = ["VM-3", "VM-4/when", "VM-4/where", "VM-4/item1", "VM-4/item2a", "VM-4/item2b", "VM-4/item2c", "VM-4/item2d",
         "VM-4/item3", "VM-4/item4", "VM-5/not-gated", "VM-5/pressing", "VM-6/continue", "VM-7/refusals",
         "VM-8/step2", "VM-8/note", "VM-8/panel", "VM-8/nothing-signed", "VM-9/b1", "VM-9/b2", "VM-9/b3", "VM-9/b4", "VM-14"]
need_units = FIXED + orders + items + steps + live_t + list(fs) + es
if len(orders) != 7 or len(items) != 9 or len(steps) != 6 or len(fs) != 13 or len(es) != 5:
    fail(f"spec structure moved: orders {len(orders)} items {len(items)} steps {len(steps)} F {len(fs)} E {len(es)}")
vm16 = "\n".join(sect("## VM-16 ", "## VM-17 "))
for r in set(re.findall(r"vm_[a-z0-9_]+", vm16)) - set(spec_rows): fail(f"VM-16 names {r}, not a VM-15 row")
for f, rs in fs.items():
    for r in rs:
        if r not in spec_rows: fail(f"VM-10 {f} names {r}, not a VM-15 row")

# ---- plan side: spec rows
plan_red, plan_vmp, group_count = {}, {}, {}
for l in pl:
    m = re.match(r"\| `(vm_[a-z0-9_]+)` \| ([A-H]) \| ([a-z-]+) / ([a-z_]+) \| ([0-9a-f]{8}) \| (.+) \| (.+) \|$", l)
    if m:
        n, g, crate, binf, h = m.group(1, 2, 3, 4, 5)
        if n in plan_red: fail(f"plan row twice: {n}")
        plan_red[n] = (g, crate, binf, h)
        if not m.group(6).strip() or not m.group(7).strip(): fail(f"empty RED or catches cell: {n}")
        continue
    m = re.match(r"\| `(vmp_[a-z0-9_]+)` \| ([A-H]) \| (.+?) \| (.+?) \| (.+?) \| (.+) \|$", l)
    if m:
        if m.group(1) in plan_vmp: fail(f"plan row twice: {m.group(1)}")
        plan_vmp[m.group(1)] = m.group(2)
        if any(not m.group(i).strip() for i in range(3, 7)): fail(f"empty cell in {m.group(1)}")
if sorted(plan_red) != sorted(want_red):
    miss = sorted(set(want_red) - set(plan_red)); extra = sorted(set(plan_red) - set(want_red))
    fail(f"plan RED rows differ from the spec's TRACE rows: missing {miss} extra {extra}")
for n, (g, crate, binf, h) in plan_red.items():
    if n in spec_hash and h != spec_hash[n]: fail(f"hash of {n}: plan {h}, spec cell {spec_hash[n]}")
    wc, wb = (("mr-gui", "variants_move_in_behaviour") if n.startswith("vm_gui_") else
              ("refugium-view", "regtest_variants") if n == "vm_regtest_move_in" else ("refugium-view", "variants_move_in"))
    if (crate, binf) != (wc, wb): fail(f"{n}: crate/binary {crate}/{binf}, spec says {wc}/{wb}")
    if (g == "G") != n.startswith("vm_gui_") or (g == "H") != (n == "vm_regtest_move_in"): fail(f"{n}: group {g} does not fit its binary")
m = re.search(r"owed, not a RED row: `vm_note_texts`.*hash ([0-9a-f]{8})", plan, re.I | re.S)
if not m or m.group(1) != spec_hash.get("vm_note_texts"): fail("owed row vm_note_texts hash missing or wrong")
if not plan_vmp: fail("no vmp_ plan rows")
groups = next((l.split()[1:] for l in pl if l.startswith("GROUPS ")), [])
if groups != list("ABCDEFGH"): fail(f"GROUPS line: {groups}")
for g in set(list(plan_vmp.values()) + [v[0] for v in plan_red.values()]):
    if g not in groups: fail(f"group {g} not in GROUPS")
for g in groups:
    group_count[g] = sum(1 for v in plan_red.values() if v[0] == g) + sum(1 for v in plan_vmp.values() if v == g)
    m = re.search(r"^\| %s \| .*\| (\d+) \|$" % g, plan, re.M)
    if not m or int(m.group(1)) != group_count[g]: fail(f"Groups table count of {g}: {m.group(1) if m else None}, rows {group_count[g]}")
if re.search(r"the 51 spec rows and 10 plan rows", plan) is None or len(want_red) != 51 or len(plan_vmp) != 10:
    fail(f"counts: plan text says 51 + 10, found {len(want_red)} + {len(plan_vmp)}")
if f"lists the {len(plan_red) + len(plan_vmp)} rows" not in plan: fail("S2 row count text differs from the rows")

# ---- coverage
cov, all_rows = {}, set(plan_red) | set(plan_vmp) | OWED
step_ids = set(re.findall(r"^\| (S\d+|Z)\b", plan, re.M)) | {"S12", "S3"}
for l in pl:
    m = re.match(r"COV (\S+) :: (.*)$", l)
    if not m: continue
    u, rest = m.group(1), m.group(2)
    if u in cov: fail(f"COV unit twice: {u}"); continue
    parts = [p.strip() for p in rest.split(";")]
    rows = re.findall(r"vmp?_[a-z0-9_]+", parts[0])
    steps_ = [re.sub(r"^step ", "", p) for p in parts[1:] if p.startswith("step ")]
    nots = [p for p in parts[1:] if p.startswith("NOT ")]
    cov[u] = (rows, steps_, nots)
    if not (rows or steps_ or nots): fail(f"COV {u} has no row, step or NOT")
    for r in rows:
        if r not in all_rows: fail(f"COV {u} names unknown row {r}")
    for s in steps_:
        if s not in step_ids: fail(f"COV {u} names unknown step {s}")
if sorted(cov) != sorted(need_units):
    fail(f"COV units differ: missing {sorted(set(need_units) - set(cov))} extra {sorted(set(cov) - set(need_units))}")
for f, rs in fs.items():
    if f in cov and set(cov[f][0]) != set(rs): fail(f"COV {f} rows differ from VM-10's rows column")
used = {r for v in cov.values() for r in v[0]}
for r in sorted(all_rows - used): fail(f"row named by no COV line: {r}")
m = re.search(r"^COVERAGE units=(\d+) rows=(\d+)$", plan, re.M)
if not m or (int(m.group(1)), int(m.group(2))) != (len(need_units), len(used)):
    fail(f"COVERAGE line {m.group(0) if m else None}, computed units={len(need_units)} rows={len(used)}")

# ---- CHANGE / GONE
def at_base(p): return subprocess.run(["git", "show", "df590a4a:" + p], capture_output=True, text=True, check=True).stdout
grid = at_base("crates/refugium-view/tests/grid.rs")
ch = re.findall(r"^CHANGE refugium-view grid (\S+)$", plan, re.M)
if sorted(ch) != ["grid_banner_variant_only_several", "grp_banner_texts_and_set"]: fail(f"CHANGE lines: {ch}")
for fn in ch:
    if not re.search(r"^(async )?fn %s\(" % fn, grid, re.M): fail(f"CHANGE test is no fn: {fn}")
gone = "a future version of Refugium Wallet can move"
if grid.count(gone) != 3: fail(f"grid.rs prints the GONE quote {grid.count(gone)} times at the base (plan: 3), or S3 is done")
texts = at_base("crates/refugium-view/src/dashboard/grid/texts.rs")
if texts.count(gone) != 3: fail(f"texts.rs prints the GONE quote {texts.count(gone)} times (plan: 3)")
sg = [l for l in at_base("design/SPEC_grid.md").split("\n") if re.match(r"\| T-GR-11[789] \|", l)]
if len(sg) != 3 or any(gone not in l for l in sg): fail("SPEC_grid.md T-GR-117..119 rows do not all hold the GONE quote at the base")

print(f"static: spec rows {len(spec_rows)} (red {len(want_red)}, owed {len(OWED)}), plan vmp rows {len(plan_vmp)}, "
      f"groups {group_count}, COV units {len(cov)}, rows used {len(used)}, T-VM live {len(live_t)}")
for f in fails: print("FAIL", f)
sys.exit(1 if fails else 0)
PY
}

expr_of() { local e="" n; for n in "$@"; do e="${e:+$e | }test(=$n)"; done; echo "$e"; }
rows_of() { # group -> "crate bin name..." lines (read from the plan)
  python3 -I - "$1" <<'PY'
import os, re, sys
g = sys.argv[1]; by = {}
for l in open(os.environ["PLAN"], encoding="utf-8"):
    m = re.match(r"\| `(vm_[a-z0-9_]+)` \| ([A-H]) \| ([a-z-]+) / ([a-z_]+) \|", l)
    if m and m.group(2) == g: by.setdefault((m.group(3), m.group(4)), []).append(m.group(1))
    m = re.match(r"\| `(vmp_[a-z0-9_]+)` \| ([A-H]) \|", l)
    if m and m.group(2) == g: by.setdefault(("refugium-view", "variants_move_in"), []).append(m.group(1))
for (c, b), ns in by.items(): print(c, b, *ns)
PY
}
run_env() { if [ "$1" = mr-gui ]; then env -u DISPLAY -u WAYLAND_DISPLAY PATH="/scratch/cache/fakebin:$PATH" "${@:2}"; else "${@:2}"; fi; }
run_rows() { # label red|green crate bin names...
  local label=$1 m=$2 c=$3 b=$4; shift 4
  local want=$# log="$out/run-$label-$m-$c-$b.txt" feat=()
  if [ "$b" = regtest_variants ]; then
    feat=(--features refugium-view/test-regtest --run-ignored only)
    export RW_REQUIRE_BITCOIND=1 RW_CORE_VERSION=310100 RW_BITCOIN_BIN="${RW_BITCOIN_BIN:?regtest rows need RW_BITCOIN_BIN = a Core 31.1 bin dir}"
  fi
  run_env "$c" cargo nextest run --locked -p "$c" --test "$b" "${feat[@]}" -E "$(expr_of "$@")" --no-fail-fast -j 8 > "$log" 2>&1
  local runs="$want tests"; [ "$want" = 1 ] && runs="1 test"
  if [ "$m" = red ]; then
    grep -q "$runs run: 0 passed, $want failed" "$log" && good "RED $label $b: $want rows run, all fail" || bad "RED $label $b: expected '$runs run: 0 passed, $want failed' ($log)"
  else
    grep -q "$runs run: $want passed" "$log" && good "GREEN $label $b: $want pass" || bad "GREEN $label $b: expected '$runs run: $want passed' ($log)"
  fi
}
group_rows() { while read -r c b names; do [ -n "$c" ] && echo "$c $b $names"; done < <(rows_of "$1"); }
run_group() { local g=$1 m=$2 c b names; while read -r c b names; do [ -n "$c" ] && run_rows "$g" "$m" "$c" "$b" $names; done < <(rows_of "$g"); }
change_names() { grep -E '^CHANGE refugium-view grid [a-z0-9_]+$' "$PLAN" | awk '{print $4}'; }

case $mode in
  static)
    static_check || bad "static checks"
    ;;
  self-test)
    w=$(mktemp -d "$out/self.XXXX")
    prove() { # label plan-file spec-file want-text
      local o rc
      o=$(PLAN="$2" SPEC="${3:-$SPEC}" static_check 2>&1); rc=$?
      if [ "$rc" = 1 ] && grep -q "$4" <<<"$o"; then good "self-test: $1 fails ($4)"; else bad "self-test: $1 did not fail as expected (rc=$rc)"; fi
    }
    first_row=$(grep -m1 -oE '^\| `vm_[a-z0-9_]+`' "$PLAN" | tr -d '|` ')
    grep -v "^| \`$first_row\` " "$PLAN" > "$w/p-delrow"
    sed "0,/^| \`$first_row\` | \([A-H]\) | \([a-z-]* \/ [a-z_]*\) | [0-9a-f]\{8\}/s//| \`$first_row\` | \1 | \2 | 00000000/" "$PLAN" > "$w/p-hash"
    grep -v '^COV VM-7/step3 ' "$PLAN" > "$w/p-cov"
    sed 's/^COV VM-3 :: .*/COV VM-3 :: vm_no_such_row/' "$PLAN" > "$w/p-covrow"
    sed 's/^COVERAGE units=[0-9]* /COVERAGE units=1 /' "$PLAN" > "$w/p-count"
    grep -v '^CHANGE refugium-view grid grp_banner_texts_and_set$' "$PLAN" > "$w/p-change"
    first_vmp=$(grep -m1 -oE '^\| `vmp_[a-z0-9_]+`' "$PLAN" | tr -d '|` ')
    grep -v "^| \`$first_vmp\` " "$PLAN" > "$w/p-vmp"
    sed 's/^GROUPS A B C D E F G H$/GROUPS A B C D E F G/' "$PLAN" > "$w/p-groups"
    prove "a RED row deleted from the plan" "$w/p-delrow" "$SPEC" "plan RED rows differ"
    prove "a hash changed" "$w/p-hash" "$SPEC" "hash of $first_row"
    prove "a COV unit deleted" "$w/p-cov" "$SPEC" "COV units differ"
    prove "a COV row unknown" "$w/p-covrow" "$SPEC" "unknown row"
    prove "wrong COVERAGE counts" "$w/p-count" "$SPEC" "COVERAGE line"
    prove "a CHANGE line deleted" "$w/p-change" "$SPEC" "CHANGE lines"
    prove "a plan row deleted (its COV line then names it unknown, group count off)" "$w/p-vmp" "$SPEC" "Groups table count"
    prove "GROUPS shortened" "$w/p-groups" "$SPEC" "GROUPS line"
    # a prose line starting `CHANGE ` must not count as a CHANGE row (I-1)
    n=$(PLAN="$PLAN" change_names | wc -l)
    [ "$n" = 2 ] && good "self-test: change_names counts 2 (prose CHANGE line ignored)" || bad "self-test: change_names counts $n, expected 2"
    # a spec row deleted from a copy of the spec
    grep -v '^| vm_header_line ' "$SPEC" > "$w/s-delrow"
    prove "a spec row deleted" "$PLAN" "$w/s-delrow" "plan RED rows differ"
    # a spec cell edited
    sed 's/with no variant with coins, no line/with no variant with coins, no lines/' "$SPEC" > "$w/s-edit"
    prove "a spec expected cell edited" "$PLAN" "$w/s-edit" "hash of vm_header_line"
    ;;
  red0)
    log="$out/red0-model.txt"
    cargo nextest run --locked -p refugium-view --test variants_move_in --no-fail-fast > "$log" 2>&1
    grep -q 'error\[E0432\]' "$log" && grep -q 'refugium_view::variants' "$log" && good "model binary: E0432 naming refugium_view::variants" || bad "model binary: no E0432 ($log)"
    log="$out/red0-regtest.txt"
    cargo nextest run --locked -p refugium-view --features refugium-view/test-regtest --test regtest_variants --run-ignored only > "$log" 2>&1
    grep -q 'error\[E0432\]' "$log" && grep -q 'refugium_view::variants' "$log" && good "regtest_variants: E0432 naming refugium_view::variants" || bad "regtest_variants: no E0432 ($log)"
    log="$out/red0-gui.txt"
    run_env mr-gui cargo nextest run --locked -p mr-gui --test variants_move_in_behaviour --no-fail-fast -j 8 > "$log" 2>&1
    grep -q '2 tests run: 0 passed, 2 failed' "$log" && grep -q 'no Move them into this wallet button' "$log" && good "window rows: 2 fail with the spec's message" || bad "window rows ($log)"
    run_rows grid red refugium-view grid $(change_names)
    ;;
  build)
    : "${RW_BITCOIN_BIN:?build needs RW_BITCOIN_BIN}"
    n=0
    for g in A B C D E F G H; do
      while read -r c b names; do
        [ -n "$c" ] || continue
        want=$(wc -w <<<"$names")
        feat=(); [ "$b" = regtest_variants ] && feat=(--features refugium-view/test-regtest --run-ignored only)
        got=$(cargo nextest list --locked -T human -p "$c" --test "$b" "${feat[@]}" -E "$(expr_of $names)" 2>/dev/null | grep -cE "^    (${names// /|})\$")
        [ "$got" = "$want" ] && good "group $g $b lists $got/$want" || bad "group $g $b lists $got of $want"
        n=$((n + want))
      done < <(rows_of "$g")
    done
    [ "$n" = 61 ] && good "61 rows listed" || bad "listed $n rows, plan says 61"
    for g in A B C D E F H; do run_group "$g" red; done
    ;;
  green-grid)
    run_rows grid green refugium-view grid $(change_names)
    ;;
  red)
    run_group "${2:?group A..H}" red
    ;;
  green-group)
    g=${2:?group A..H}
    for x in A B C D E F G H; do
      run_group "$x" green
      [ "$x" = "$g" ] && break
    done
    run_rows grid green refugium-view grid $(change_names)
    ;;
  docs)
    python3 -I - <<'PY' || bad "docs"
import re, sys
def n(p): return " ".join(open(p, encoding="utf-8").read().split())
sp, sg = n("design/SPEC_screens_plan.md"), n("design/SPEC_grid.md")
f = []
def need(txt, doc, label):
    if txt not in doc: f.append("missing " + label)
def gone(txt, doc, label):
    if txt in doc: f.append("still present " + label)
need("are v1 (Brian 2026-11-21, recon Q4) and are specified in `design/SPEC_variants_move_in.md`", sp, "E-VM-1")
gone("Variant stack, variant screens and \"Move them into this wallet\" (with pass 1 Q8's registration line): a variants spec.", sp, "E-VM-1 old")
need("the variant stack (a later version) and \"Move them into this wallet\" (`design/SPEC_variants_move_in.md`)", sp, "E-VM-2")
gone("the variant stack and \"Move them into this wallet\"", sp, "E-VM-2 old")
need("named on wallet (k, e)'s screen with their move-in (`design/SPEC_variants_move_in.md`)", sp, "E-VM-3")
gone("named in Send's stays line (SP-10) only.", sp, "E-VM-3 old")
rows = [l for l in open("design/SPEC_grid.md", encoding="utf-8") if re.match(r"\| T-GR-11[789] \|", l)]
if len(rows) != 3: f.append("T-GR rows")
for l in rows:
    if "can move" in l and "a future version of Refugium Wallet can move" in l: f.append("T-GR row keeps the old words")
    if "Move them into this wallet" not in l: f.append("T-GR row lacks the new words")
for x in f: print("FAIL", x)
sys.exit(1 if f else 0)
PY
    ;;
  green)
    static_check || bad "static checks"
    "$here/scripts/plan-gate-variants-move-in.sh" docs || bad "docs"
    for x in A B C D E F G H; do run_group "$x" green; done
    run_rows grid green refugium-view grid $(change_names)
    if grep -rnE 'todo!\(|unimplemented!\(' crates/*/src > "$out/todo.txt" 2>&1; then bad "todo!() left in crates/*/src ($out/todo.txt)"; else good "no todo!() in crates/*/src"; fi
    bash ci/code-docs-check.sh > "$out/code-docs.txt" 2>&1 && good "ci/code-docs-check.sh" || bad "ci/code-docs-check.sh ($out/code-docs.txt)"
    bash ci/run-decision-test.sh > "$out/run-decision.txt" 2>&1 && good "ci/run-decision-test.sh" || bad "ci/run-decision-test.sh ($out/run-decision.txt)"
    grep -q 'test(/^vm_regtest_/)' scripts/regtest.sh && grep -q '^EXPECT_310100=25$' scripts/regtest.sh && good "scripts/regtest.sh: vm_regtest_ filter and EXPECT_310100=25" || bad "scripts/regtest.sh edit missing"
    ;;
  *) echo "usage: $0 static|self-test|red0|build|green-grid|red G|green-group G|docs|green"; exit 2 ;;
esac
if [ "$fails" = 0 ]; then echo "PLAN GATE OK ($mode)"; exit 0; else echo "PLAN GATE FAILED ($mode): $fails"; exit 1; fi
