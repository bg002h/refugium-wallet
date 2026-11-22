#!/usr/bin/env bash
# plan-gate-create-6-9.sh: machine checks of the Create steps 6-9 build plan (its path is the first argument, so this
# script names no docs file). It reads the plan, the spec and the coverage TSV from this working tree.
#
# usage: scripts/plan-gate-create-6-9.sh PLAN                 static checks, no build; exit 0 = every check passed
#        scripts/plan-gate-create-6-9.sh --existing PLAN      static, then `cargo nextest list` for the filters of
#                                                             tests that exist today (run once to a file; a helper marked "helper, not a test" is skipped)
#        scripts/plan-gate-create-6-9.sh --built PHASE PLAN   static, then the errata lines up to PHASE, the fact report
#                                                             (from C) and the FILTER counts of PHASE in nextest list
#        scripts/plan-gate-create-6-9.sh --self-test PLAN     plants one fault per check; each must fail
# env (required, so this script names no docs file: ci/code-docs-check.sh): SPEC (the spec path), COV (the coverage
#        TSV path), both relative to the repository root; FACTS (the phase C fact report path, built mode only).
#        Optional: RW_RUN (words that run cargo; default empty = the cargo on PATH; put $HOME/.cargo/bin first),
#        OUT (output dir for nextest list files)
#
# Static checks:
#  1. every coverage quote occurs, whitespace-normalised, in the spec; every coverage tag is a spec TRACE row, a plan
#     row, CHG:<a test of the plan's tables>, GATE:<x> or NOT:<x>;
#  2. every spec C9-17 TRACE row has exactly one plan row (phase A to E, where model or gui) and at least one coverage
#     line; every plan row is a spec row or a c69p_ row defined once; every T-CE and T-HD id occurs in a coverage line;
#  3. every test in the plan's change tables exists as `fn <name>` in its file; every test C9-16 names is in the tables;
#  4. every FILTER line: count equals its names, each name a plan row of that phase and where (model = refugium-view,
#     gui = mr-gui; the test file is the line's own); every plan row is in exactly one FILTER line;
#  5. placement: the rows that need `api::member_policy` are in phase C or later; the plan names C1 the first step of C;
#  6. the mutant vectors: the reference matcher passes every VEC line, each of six wrong matchers fails at least one;
#  7. no fenced code block; OWED lines are unique kebab ids with a phase, eleven in all.
#
# Does NOT check: that a row's expected output is what the spec means beyond the quotes; that a builder's test fails
# for the reason printed (each RED run shows it); layout, colours, spoken forms; a real node or display; Coldcard
# behaviour (the C0 fact report); a spec sentence the coverage author did not list; that the changes table is complete
# beyond C9-16 and the plan's grep (C9-22).
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/.." && pwd)
export ROOT=$root
export SPEC=${SPEC:?SPEC is the spec path}
export COV=${COV:?COV is the coverage TSV path}
export FACTS=${FACTS:-}

check() {  # plan spec cov
python3 -I - "$1" "$2" "$3" <<'PY'
import os, re, sys

plan = open(sys.argv[1], encoding="utf-8").read()
spec = open(sys.argv[2], encoding="utf-8").read()
cov = open(sys.argv[3], encoding="utf-8").read()
ROOT = os.environ["ROOT"]
fails = []

def norm(s):
    return " ".join(s.replace("\\|", "|").split())

def section(text, name):
    m = re.search(r"^## " + re.escape(name) + r"\b.*?$(.*?)(?=^## |\Z)", text, re.M | re.S)
    return m.group(1) if m else ""

def cells(ln):
    return [c.strip() for c in re.split(r"(?<!\\)\|", ln)[1:-1]]

nspec = norm(spec)
# spec TRACE rows and C9-16 tests
trace = []
for ln in section(spec, "C9-17").split("\n"):
    if ln.startswith("| c69_"):
        trace.append(cells(ln)[0])
c16 = []
for ln in section(spec, "C9-16").split("\n"):
    if ln.startswith("| crates"):
        c = cells(ln)
        for n in c[1].split(","):
            c16.append((c[0], n.strip()))
tids = set(re.findall(r"\bT-(?:CE|HD)-\d+\b", section(spec, "C9-12")))

# plan rows
rows = {}
for ln in plan.split("\n"):
    m = re.match(r"\| (c69p?_[a-z0-9_]+) \| ([A-E]) \| (model|gui) \|", ln)
    if m:
        if m.group(1) in rows:
            fails.append(f"2 row defined twice: {m.group(1)}")
        rows[m.group(1)] = (m.group(2), m.group(3))
for r in trace:
    if r not in rows:
        fails.append(f"2 spec TRACE row has no plan row: {r}")
for r in rows:
    if r.startswith("c69_") and r not in trace:
        fails.append(f"2 plan row not in spec C9-17: {r}")

# change tables
chg = []
for ln in plan.split("\n"):
    m = re.match(r"\| ([A-E]) \| (crates/\S+) \| (\w+) \|", ln)
    if m:
        chg.append((m.group(2), m.group(3), m.group(1)))
chg_names = {n for _, n, _ in chg}
for f, n, _ in chg:
    p = os.path.join(ROOT, f)
    if not os.path.isfile(p):
        fails.append(f"3 no file {f}")
        continue
    src = open(p, encoding="utf-8").read()
    if not re.search(r"\bfn " + re.escape(n) + r"[(<]", src):
        # A test C9-16 renames (its row says "renamed `<new>`") exists under the new name.
        ren = None
        for ln in section(spec, "C9-16").split("\n"):
            c = cells(ln) if ln.startswith("| crates") else []
            if len(c) > 2 and n in [x.strip() for x in c[1].split(",")]:
                ren = re.findall(r"renamed `(\w+)`", c[2])
        if not (ren and any(re.search(r"\bfn " + re.escape(r) + r"[(<]", src) for r in ren)):
            fails.append(f"3 no fn {n} in {f}")
for f, n in c16:
    if (f, n) not in {(a, b) for a, b, _ in chg}:
        fails.append(f"3 C9-16 test missing from the plan tables: {n} in {f}")

# coverage
covtags = set()
covtext = []
for ln in cov.split("\n"):
    if not ln.strip() or ln.startswith("#"):
        continue
    p = ln.split("\t")
    if len(p) != 3:
        fails.append(f"1 coverage line is not three cells: {ln[:60]}")
        continue
    q, sec, tags = p
    covtext.append(ln)
    if norm(q) not in nspec:
        fails.append(f"1 coverage quote not in the spec: {q[:70]}")
    for t in tags.split(","):
        covtags.add(t)
        if t.startswith("c69_"):
            if t not in trace:
                fails.append(f"1 coverage tag not a spec TRACE row: {t}")
        elif t.startswith("c69p_"):
            if t not in rows:
                fails.append(f"1 coverage tag not a plan row: {t}")
        elif t.startswith("CHG:"):
            if t[4:] not in chg_names:
                fails.append(f"1 coverage tag not a test of the plan tables: {t}")
        elif t.startswith("GATE:") or t.startswith("NOT:"):
            pass
        else:
            fails.append(f"1 coverage tag unknown: {t}")
for r in trace:
    if r not in covtags:
        fails.append(f"2 spec TRACE row in no coverage line: {r}")
joined = "\n".join(covtext)
for t in sorted(tids):
    if not re.search(r"\b" + re.escape(t) + r"\b", joined):
        fails.append(f"2 text id in no coverage line: {t}")

# filters
seen = {}
for ln in plan.split("\n"):
    m = re.match(r"FILTER ([A-E]) (\S+) (\S+) (\d+) (.+)$", ln)
    if not m:
        continue
    ph, pkg, tgt, n, names = m.group(1), m.group(2), m.group(3), int(m.group(4)), m.group(5).split()
    if n != len(names):
        fails.append(f"4 FILTER {ph} {tgt} says {n}, names {len(names)}")
    for nm in names:
        if nm not in rows:
            fails.append(f"4 FILTER names an unknown row: {nm}")
            continue
        rp, rw = rows[nm]
        # where a row lives is the FILTER line's own (package, test file): a model row is in refugium-view, a gui row in
        # mr-gui, in any test file the line names (built mode then checks that file's nextest list)
        want = "refugium-view" if rw == "model" else "mr-gui"
        if rp != ph or pkg != want:
            fails.append(f"4 FILTER {ph} {pkg} {tgt} holds {nm}, a row of phase {rp} where {rw}")
        seen[nm] = seen.get(nm, 0) + 1
for r in rows:
    if seen.get(r, 0) != 1:
        fails.append(f"4 plan row in {seen.get(r, 0)} FILTER lines: {r}")

# placement
for r in ("c69_register_file", "c69_register_file_no_node", "c69_register_refuge_choice_bmo", "c69_register_typed_tip", "c69p_c_typed_tip_step8"):
    if r in rows and rows[r][0] < "C":
        fails.append(f"5 {r} needs api::member_policy but is in phase {rows[r][0]}")
if "C1 is the first step of phase C" not in plan:
    fails.append("5 the plan does not name C1 the first step of phase C")
i4 = re.search(r"Its new TRACE rows,(.*?)\(the code they need", spec, re.S)
if i4:
    for r in re.findall(r"c69_[a-z0-9_]+", i4.group(1)):
        if r not in rows:
            fails.append(f"5 C9-20 item 4 row not in the plan: {r}")

# mutants
def ref_range(s, a, typed):
    t = "".join(typed.split()).lower()
    return t == s[a - 1:a + 3]
def ref_whole(s, typed):
    t = "".join(typed.split()).lower()
    return sum(1 for x, y in zip(t, s) if x != y) + abs(len(t) - len(s))
def m_range(k):
    def f(s, a, typed):
        t = "".join(typed.split()).lower()
        if k == 1: return "".join(typed.split()) == s[a - 1:a + 3]
        if k == 2: return typed.lower() == s[a - 1:a + 3]
        if k == 3: return t == s[a:a + 4]
        if k == 4:
            d = s.rindex("1") + 1
            return t == s[d + a - 1:d + a + 3]
        if k == 5: return s[a - 1:a + 3].startswith(t) or t.startswith(s[a - 1:a + 3])
        return ref_range(s, a, typed)
    return f
def m_whole6(s, typed):
    t = "".join(typed.split()).lower()
    return sum(1 for x, y in zip(t, s) if x != y)
vecs = []
for ln in plan.split("\n"):
    m = re.match(r"VEC (range|whole) (\S+) (.+)$", ln)
    if m:
        vecs.append((m.group(1), m.group(2), m.group(3)))
if not vecs:
    fails.append("6 no VEC lines")
rng, who = [], []
for kind, s, rest in vecs:
    if kind == "range":
        a, typed, exp = re.match(r"(\d+) (.*) (true|false)$", rest).groups()
        rng.append((s, int(a), typed, exp == "true"))
    else:
        mm = re.match(r"(.*) (\d+)$", rest)
        who.append((s, mm.group(1), int(mm.group(2))))
for s, a, typed, exp in rng:
    if ref_range(s, a, typed) != exp:
        fails.append(f"6 reference matcher fails a vector: range {a} {typed}")
for s, typed, exp in who:
    if ref_whole(s, typed) != exp:
        fails.append(f"6 reference count fails a vector: whole {typed}")
for k in range(1, 6):
    if all(m_range(k)(s, a, typed) == exp for s, a, typed, exp in rng):
        fails.append(f"6 mutant M{k} passes every range vector")
if all(m_whole6(s, typed) == exp for s, typed, exp in who):
    fails.append("6 mutant M6 passes every whole vector")

# form
if re.search(r"^\s*```", plan, re.M):
    fails.append("7 fenced code block")
owed = re.findall(r"^OWED (\S+) ([A-E])$", plan, re.M)
if len(owed) != 11 or len({o[0] for o in owed}) != 11 or not all(re.fullmatch(r"[a-z0-9][a-z0-9-]*", o[0]) for o in owed):
    fails.append(f"7 OWED lines: {len(owed)}, want 11 unique kebab ids")

for f in fails:
    print("MISS", f)
print(f"plan-gate-create-6-9: {len(fails)} miss(es), {len(rows)} plan rows, {len(chg)} changed tests")
sys.exit(1 if fails else 0)
PY
}

# nextest list counts: group (pkg, target) -> names; run `cargo nextest list` and compare counts.
list_counts() {  # lines on stdin: pkg target name ; prints MISS lines
    local out=${OUT:-/scratch/cache/c69-plan-out}
    mkdir -p "$out"
    read -r -a run <<<"${RW_RUN:-}"
    python3 -I -c "
import sys, collections
g = collections.OrderedDict()
for ln in sys.stdin:
    p, t, n = ln.split()
    g.setdefault((p, t), []).append(n)
for (p, t), ns in g.items():
    print(p, t, len(ns), ' | '.join('test(=%s)' % n for n in ns))
" | while read -r pkg tgt cnt expr; do
        if ! "${run[@]}" cargo nextest list --locked -p "$pkg" --test "$tgt" -E "$expr" --message-format oneline >"$out/list-$tgt.txt" 2>"$out/list-$tgt.err"; then
            echo "MISS list $pkg $tgt: nextest list failed (see $out/list-$tgt.err)"; continue
        fi
        got=$(grep -c "" "$out/list-$tgt.txt" || true)
        if [[ $got -ne $cnt ]]; then echo "MISS list $pkg $tgt: $got matches, printed $cnt"; else echo "ok list $pkg $tgt: $cnt"; fi
    done
}

if [[ "${1:-}" == "--self-test" ]]; then
    plan=$2
    tmp=$(mktemp -d "${TMPDIR:-/tmp}/c69p-selftest.XXXXXX")
    trap 'rm -rf "$tmp"' EXIT
    check "$plan" "$ROOT/$SPEC" "$ROOT/$COV" >/dev/null || { echo "self-test: the plan itself fails"; exit 1; }
    planted=0; caught=0
    plant() {  # name, file kind (plan|cov|spec), python program on t
        local name=$1 kind=$2 prog=$3
        local src_plan=$plan src_cov=$ROOT/$COV src_spec=$ROOT/$SPEC
        local p=$tmp/plan.md c=$tmp/cov.tsv s=$tmp/spec.md
        cp "$src_plan" "$p"; cp "$src_cov" "$c"; cp "$src_spec" "$s"
        local tgt
        case $kind in plan) tgt=$p;; cov) tgt=$c;; spec) tgt=$s;; esac
        python3 -I -c "import sys,re; t=open(sys.argv[1]).read(); $prog; open(sys.argv[1],'w').write(t)" "$tgt"
        planted=$((planted+1))
        if check "$p" "$s" "$c" >/dev/null; then echo "self-test: NOT caught: $name"; else caught=$((caught+1)); echo "self-test: caught: $name"; fi
    }
    plant "1 coverage quote altered" cov "t=t.replace('The first \"Registered\" makes the setup live','The first \"Registered\" makes the setup dead',1)"
    plant "1 coverage tag unknown" cov "t=t.replace('c69_off_modal','c69_off_modalx',1)"
    plant "1 coverage tag CHG unknown" cov "t=t.replace('CHG:minted_todo_list','CHG:no_such_test',1)"
    plant "2 TRACE row missing in the plan" plan "t=t.replace('| c69_step5_bar | A |','| c69_step5_barx | A |',1)"
    plant "2 plan row defined twice" plan "t=t.replace('| c69_finish_order | D |','| c69_finish_runs_when_done | D |',1)"
    plant "2 TRACE row in no coverage line" cov "t=t.replace('c69_fw_settings_item','c69_off_modal')"
    plant "2 text id in no coverage line" cov "t='\n'.join(l for l in t.split('\n') if 'T-CE-52' not in l)"
    plant "3 changed test missing" plan "t=t.replace('| s4_rail_ten_steps |','| s4_rail_nine_steps |',1)"
    plant "3 C9-16 test dropped" plan "t=t.replace('| scp_create_finish_not_tied_stays |','| ',1) if False else t.replace('scp_create_finish_not_tied_stays','scp_create_finish_not_tied_stay',1)"
    plant "4 FILTER count" plan "t=t.replace('FILTER A refugium-view create_6_9 5 ','FILTER A refugium-view create_6_9 6 ',1)"
    plant "4 FILTER phase" plan "t=t.replace('FILTER B mr-gui create_6_9_behaviour 2 c69_engrave_list','FILTER B mr-gui create_6_9_behaviour 2 c69_register_file',1)"
    plant "4 row in no FILTER" plan "t=t.replace(' c69p_c_continue_first_undone\nFILTER C mr-gui','\nFILTER C mr-gui',1).replace('FILTER C refugium-view create_6_9 12','FILTER C refugium-view create_6_9 11',1)"
    plant "5 member_policy row too early" plan "t=t.replace('| c69_register_file | C | gui |','| c69_register_file | B | gui |',1)"
    plant "5 C1 not first" plan "t=t.replace('C1 is the first step of phase C','C1 is a step of phase C',1)"
    plant "6 mutant passes (vector dropped)" plan "t='\n'.join(l for l in t.split('\n') if not l.startswith('VEC range'))"
    plant "6 reference fails (vector wrong)" plan "t=t.replace('VEC range mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l 5 pzry true','VEC range mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l 5 pzry false',1)"
    plant "7 fenced block" plan "t=t+'\n\`\`\`\nx\n\`\`\`\n'"
    plant "7 OWED count" plan "t=t.replace('OWED c69-build-phase-a A\n','',1)"
    plant "spec: TRACE row dropped" spec "t=t.replace('| c69_fw_settings_item |','| c69_fw_settings_itemx |',1)"
    echo "self-test: $caught of $planted planted faults caught"
    [[ $caught -eq $planted ]]
    exit $?
fi

mode=static; phase=
if [[ "${1:-}" == "--existing" ]]; then mode=existing; shift
elif [[ "${1:-}" == "--built" ]]; then mode=built; phase=${2:?phase}; shift 2; fi
plan=${1:?usage: $0 [--self-test | --existing | --built PHASE] PLAN}

rc=0
check "$plan" "$ROOT/$SPEC" "$ROOT/$COV" || rc=1

if [[ $mode == existing ]]; then
    res=$(python3 -I - "$plan" <<'PY' | list_counts
import re, sys
for ln in open(sys.argv[1], encoding="utf-8"):
    m = re.match(r"\| ([A-E]) \| crates/([^/]+)/tests/(\S+)\.rs \| (\w+) \| (.*) \|$", ln)
    if m and "helper, not a test" not in m.group(5):
        print(m.group(2), m.group(3), m.group(4))
PY
    ) || true
    echo "$res"
    grep -q '^MISS' <<<"$res" && rc=1
fi

if [[ $mode == built ]]; then
    python3 -I - "$plan" "$phase" "$ROOT" "$FACTS" <<'PY' || rc=1
import os, re, sys
plan, phase, root, facts = open(sys.argv[1], encoding="utf-8").read(), sys.argv[2], sys.argv[3], sys.argv[4]
bad = 0
for m in re.finditer(r"^ERRATA ([A-E]) (\S+) (.+)$", plan, re.M):
    if m.group(1) <= phase:
        p = os.path.join(root, m.group(2))
        if not os.path.isfile(p) or m.group(3) not in open(p, encoding="utf-8").read():
            print(f"MISS errata {m.group(1)}: {m.group(3)!r} not in {m.group(2)}"); bad += 1
if phase >= "C" and (not facts or not os.path.isfile(os.path.join(root, facts))):
    print("MISS C0: the fact report (FACTS) is absent"); bad += 1
sys.exit(1 if bad else 0)
PY
    res=$(python3 -I - "$plan" "$phase" <<'PY' | list_counts
import re, sys
for ln in open(sys.argv[1], encoding="utf-8"):
    m = re.match(r"FILTER ([A-E]) (\S+) (\S+) (\d+) (.+)$", ln)
    if m and m.group(1) == sys.argv[2]:
        for n in m.group(5).split():
            print(m.group(2), m.group(3), n)
PY
    ) || true
    echo "$res"
    grep -q '^MISS' <<<"$res" && rc=1
fi
exit $rc
