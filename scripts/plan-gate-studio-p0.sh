#!/usr/bin/env bash
# plan-gate-studio-p0.sh: machine checks of the Studio factory P0 build plan. The plan, the spec
# and the coverage map are arguments (the map is the plan's path with `.md` replaced by
# `-coverage.tsv`), so this script names no docs file (ci/code-docs-check.sh).
#
# usage: scripts/plan-gate-studio-p0.sh STAGE PLAN SPEC
#        scripts/plan-gate-studio-p0.sh --self-test PLAN SPEC
#   STAGE  spec | coverage | cites | rows | phases | vectors | lists | readme | filters | suite | all
# exit:  0 every check passed; 1 a check failed; 2 bad usage or an unknown stage;
#        3 cannot run (git, python3, cargo or a pinned commit missing).
# environment (all optional):
#   WALLET_WT   the wallet worktree the `filters`, `suite`, `lists` stages read (default: this checkout)
#   STUDIO_WT   a worktree of the Studio branch (default: none; `filters` then reads the Studio
#               rows from STUDIO_LIST and `suite` skips Studio with a printed SKIP)
#   WALLET_LIST, STUDIO_LIST   files of `cargo nextest list --message-format json` output; when
#               set, `filters` reads them instead of running nextest
#   P0_BUILT=1  the build is done: `filters` expects each row's `after` count, and `lists` and
#               `readme` FAIL instead of printing PENDING when their target file is missing
#   CARGO_TARGET_DIR, P0_SCRATCH (default /scratch/cache; never /tmp)
#
# Stages:
#  spec      the spec's own gate (`scripts/spec-gate-studio-p0.sh all`) passes on SPEC;
#  coverage  every quote of the coverage map occurs in SPEC (whitespace-normalised) and every
#            row, step, ST case or owner tag it names exists in PLAN;
#  cites     the spec gate's `cites` and `tests` stages on PLAN (rw: and test: cites at the pins);
#  rows      the 29 TRACE rows of SP-12 are each in the rows table once; every row has a RED
#            reason and a mutant; every step row is a row and every row is in a step; B-1..B-18
#            and I-1..I-9 each appear once in their tables; every STOP-n named is defined;
#  phases    each step's `needs` are earlier steps, no W step needs an S step or has a path under
#            `studio/`, the first S step needs W5, and W1..W6 are in the stated order;
#  vectors   the `after` hashes of the Vectors table equal sha256 of their compact JSON;
#  lists     `studio-base.toml` [funds] lists equal SP-5's lists with what the spec says the
#            manifest has gained since: 40, 29 and 19 (PENDING until built);
#  readme    the Studio README names every verb of SP-4.5 and the exit codes (PENDING until built);
#  filters   every nextest filterset of the rows and tests-that-change tables matches the stated
#            count (before the build; after it with P0_BUILT=1), evaluated on the JSON list, and
#            three of them re-run with real `cargo nextest list -E` to check the evaluator;
#  suite     `cargo nextest run --locked` of the wallet workspace (without mr-gui-ui) and of
#            studio-engine passes (output kept under P0_SCRATCH);
#  all       every stage above, in that order, each announced as it runs.
#
# Does NOT cover: whether a RED row is the right test or its mutant the right one; the RED and
# GREEN runs, the planted mutants and the zone script's self-test (they run at build time, one
# per step); the Studio window walk; the CI jobs (clippy, windows, regtest, recovery, xvfb) and
# class B review; the spec sentences the coverage map's author did not list (the stage prints how
# many spec lines of SP-1..SP-9 hold no quote of the map, as information, not as a failure); the
# literal counts measured with Studio's index (spec-gate header); the engine/script agreement.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/.." && pwd)
usage() { sed -n '2,10p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//' >&2; exit 2; }

[ $# -ge 1 ] || usage
stage=$1
case "$stage" in
  spec|coverage|cites|rows|phases|vectors|lists|readme|filters|suite|all|--self-test) ;;
  *) echo "unknown stage: $stage" >&2; usage ;;
esac
[ $# -ge 3 ] || usage
plan=$2
spec=$3
[ -f "$plan" ] || { echo "no such plan: $plan" >&2; exit 2; }
[ -f "$spec" ] || { echo "no such spec: $spec" >&2; exit 2; }
cov="${plan%.md}-coverage.tsv"
command -v python3 >/dev/null || { echo "python3 missing" >&2; exit 3; }
command -v git >/dev/null || { echo "git missing" >&2; exit 3; }
export PATH="$HOME/.cargo/bin:$PATH"

wallet_wt=${WALLET_WT:-$root}
studio_wt=${STUDIO_WT:-}
scratch_base=${P0_SCRATCH:-/scratch/cache}
built=${P0_BUILT:-0}

py() { # py STAGE PLAN SPEC COV: one stage, in python
  WALLET_WT="$wallet_wt" STUDIO_WT="$studio_wt" P0_BUILT="$built" ROOT="$root" HERE="$here" \
    WALLET_LIST="${WALLET_LIST:-}" STUDIO_LIST="${STUDIO_LIST:-}" SCRATCH="$scratch_base" \
    python3 -I - "$@" <<'PY'
import hashlib, json, os, re, subprocess, sys, tomllib

stage, plan_path, spec_path, cov_path = sys.argv[1:5]
ROOT = os.environ["ROOT"]
plan = open(plan_path, encoding="utf-8").read()
spec = open(spec_path, encoding="utf-8").read()
fails = []
norm = lambda t: re.sub(r"\s+", " ", t).strip()

def fail(msg):
    fails.append(msg)

def tables(text):
    """Every markdown table: header cells -> list of row dicts (cells stripped)."""
    out, cur = [], None
    for line in text.split("\n"):
        if line.startswith("|"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            # a pipe inside backticks is not a separator: rejoin
            fixed, buf = [], None
            for c in line.strip()[1:-1].split("|"):
                if buf is not None:
                    buf += "|" + c
                    if buf.count("`") % 2 == 0:
                        fixed.append(buf.strip()); buf = None
                elif c.count("`") % 2 == 1:
                    buf = c
                else:
                    fixed.append(c.strip())
            cells = fixed
            if cur is None:
                cur = {"head": cells, "rows": []}
            elif set("".join(cells)) <= set("-: "):
                pass
            else:
                cur["rows"].append(dict(zip(cur["head"], cells)))
        else:
            if cur is not None:
                out.append(cur); cur = None
    if cur is not None:
        out.append(cur)
    return out

T = tables(plan)
def table(first):
    for t in T:
        if t["head"] and t["head"][0] == first:
            yield t

rows_t = [r for t in table("row") for r in t["rows"] if t["head"][1] == "line"]
tests_t = [r for t in table("test") for r in t["rows"]]
steps_t = [r for t in table("step") for r in t["rows"]]
closure_t = [r for t in table("item") for r in t["rows"] if "what" in r]
fold_t = [r for t in table("item") for r in t["rows"] if "rows that close it" in r]
ST_IDS = sorted(set(re.findall(r"^\| (ST-\d+) \|", spec, re.M)), key=lambda s: int(s[3:]))
trace = []
sec = spec.split("## SP-12 TRACE rows", 1)[1].split("## SP-13", 1)[0]
trace = re.findall(r"^\| `([a-z0-9_]+)` \|", sec, re.M)
row_names = [r["row"] for r in rows_t]
test_names = {r["test"] for r in tests_t} | {r["test"].split("::")[-1] for r in tests_t}
step_ids = [r["step"] for r in steps_t]

def split_list(cell):
    return [x.strip() for x in cell.replace("`", "").split(",") if x.strip() and x.strip() != "none"]

def do_rows():
    n = 0
    seen = {}
    for r in row_names:
        seen[r] = seen.get(r, 0) + 1
    for r, c in seen.items():
        if c > 1:
            fail(f"rows: {r} appears {c} times")
    for t in trace:
        if seen.get(t, 0) != 1:
            fail(f"rows: TRACE row {t} appears {seen.get(t, 0)} times in the rows table")
    for r in rows_t:
        n += 1
        if not r["RED reason (at the RED commit)"] or not r["mutant it catches"]:
            fail(f"rows: {r['row']} lacks a RED reason or a mutant")
        if r["line"] not in ("W", "S", "X"):
            fail(f"rows: {r['row']} has line {r['line']}")
        if "`" not in r["filter"]:
            fail(f"rows: {r['row']} has no backticked filter or command")
    in_step = set()
    for s in steps_t:
        for name in split_list(s["rows"]):
            name = re.sub(r"\s*\(.*", "", name)
            if name.startswith("none") or name.startswith("(baseline"):
                continue
            if name not in seen:
                fail(f"rows: step {s['step']} names row {name}, which is not in the rows table")
            in_step.add(name)
    for r in row_names:
        if r not in in_step:
            fail(f"rows: row {r} is in no step")
    for k in range(1, 19):
        c = sum(1 for r in closure_t if r["item"] == f"B-{k}")
        if c != 1:
            fail(f"rows: B-{k} appears {c} times in the closure table")
    for k in range(1, 10):
        c = sum(1 for r in fold_t if r["item"].startswith(f"I-{k} "))
        if c != 1:
            fail(f"rows: I-{k} appears {c} times in the fold table")
    for k in sorted(set(int(x) for x in re.findall(r"\bSTOP-(\d+)\b", plan.split("## Open STOPs", 1)[0]))):
        if not re.search(rf"^- \*\*STOP-{k}\*\*", plan, re.M):
            fail(f"rows: STOP-{k} is named but not defined under Open STOPs")
    print(f"rows: {n} rows ({len(trace)} TRACE), {len(steps_t)} steps, {len(closure_t)} B items, {len(fold_t)} I items")

def do_phases():
    order = [s["step"] for s in steps_t]
    kind = {s["step"]: s["line"] for s in steps_t}
    for i, s in enumerate(steps_t):
        for nd in split_list(s["needs"]):
            if nd not in order[:i]:
                fail(f"phases: {s['step']} needs {nd}, which is not an earlier step")
            elif kind[s["step"]] == "W" and kind[nd] != "W":
                fail(f"phases: wallet step {s['step']} needs Studio step {nd}")
        if s["line"] == "W":
            for p in split_list(s["paths"]):
                if p.startswith("studio/") or p == "studio":
                    fail(f"phases: wallet step {s['step']} touches {p}")
    firsts = [s for s in steps_t if s["line"] == "S"]
    if not firsts or "W5" not in split_list(firsts[0]["needs"]):
        fail("phases: the first Studio step does not need W5")
    w = [x for x in order if x.startswith("W")]
    if w != ["W1", "W2", "W3", "W4", "W5", "W4b", "W6"]:
        fail(f"phases: wallet steps are {w}")
    if order.index("W6") < order.index("W5") or order.index("S0") < order.index("W5"):
        fail("phases: order of W5, S0, W6 is wrong")
    print(f"phases: {len(order)} steps in order {' '.join(order)}")

def do_coverage():
    ns = norm(spec)
    tags = set(row_names) | test_names | set(step_ids) | set(ST_IDS)
    n = bad = 0
    covered_spans = []
    for line in open(cov_path, encoding="utf-8"):
        line = line.rstrip("\n")
        if not line or line.startswith("#"):
            continue
        n += 1
        cols = line.split("\t")
        if len(cols) != 3:
            fail(f"coverage: line {n} has {len(cols)} columns"); continue
        sec_, quote, rows = cols
        q = norm(quote)
        pos = ns.find(q)
        if pos < 0:
            fail(f"coverage: quote not in the spec: {q[:70]}"); continue
        covered_spans.append((pos, pos + len(q)))
        for tag in [x.strip() for x in re.split(r",\s*(?![^()]*\))", rows)]:
            base = re.sub(r"\s*\(.*", "", tag)
            if base.startswith("step:"):
                if base[5:] not in step_ids:
                    fail(f"coverage: unknown step {base}")
            elif base.startswith("owner:"):
                if not base[6:]:
                    fail("coverage: empty owner tag")
            elif base not in tags:
                fail(f"coverage: unknown row or test {base} (quote {q[:40]})")
    # information: how many blocks (paragraphs, list items, tables) of SP-1..SP-9 hold no quote
    body = spec.split("## SP-1 ", 1)[1].split("## SP-10", 1)[0]
    blocks = [b for b in re.split(r"\n\s*\n|\n(?=- \*\*|\d+\. \*\*|- B-|\d+\. )", body)]
    unq = []
    for b in blocks:
        t = norm(b)
        if len(t) < 40 or t.startswith("#"):
            continue
        p = ns.find(t)
        if p < 0:
            continue
        if not any(a < p + len(t) and p < e for a, e in covered_spans):
            unq.append(t[:90])
    if os.environ.get("P0_LIST_UNCOVERED"):
        print("\n".join(unq))
    print(f"coverage: {n} quotes checked; INFO {len(unq)} blocks of SP-1..SP-9 hold no quote of the map (reviewer reads these)")

def do_vectors():
    sec = plan.split("## Vectors", 1)[1].split("\n## ", 1)[0]
    n = 0
    for t in tables(sec):
        for r in t["rows"]:
            js = r["compact JSON"].strip("`")
            n += 1
            h = hashlib.sha256(js.encode("utf-8")).hexdigest()
            if json.dumps(json.loads(js), ensure_ascii=False, separators=(",", ":")) != js:
                fail(f"vectors: {js} is not in compact form")
            if h != r["after"]:
                fail(f"vectors: {js}: sha256 is {h}, the plan says {r['after']}")
    print(f"vectors: {n} checked")

def sp5_lists():
    def ids(label):
        m = re.search(r"\*\*" + re.escape(label) + r"[^*]*\*\*\s*(.*?)\.\s*\n\n", spec, re.S)
        return [x.strip() for x in norm(m.group(1)).split(",") if x.strip()]
    funds = ids("Funds (37):")
    notf = ids("Not funds (29):")
    m = re.search(r"every file whose components show only on funds\s+screens \(measured: (.*?)\) plus ([^.]*)\.", spec, re.S)
    files = []
    for part in re.findall(r"([a-z]+)/\{([^}]*)\}", norm(m.group(1))):
        files += [f"{part[0]}/{x.strip()}.slint" for x in part[1].split(",")]
    files += ["wallet.slint"] if "wallet.slint" in m.group(1) else []
    files += re.findall(r"[a-z_]+/[a-z_]+\.slint", norm(spec[m.start(2):]).split("(", 1)[0])
    # The original engine snapshot and the current manifest have separate totals.
    def additions(kind, original):
        m = re.search(rf"^- Additional funds {kind} \((\d+) funds {kind}\) — (.*)$", spec, re.M)
        if not m:
            fail(f"lists: missing additional funds {kind}")
            return original
        names = re.findall(r"`([a-z0-9_./-]+)`", m[2])
        result = original + names
        if len(set(result)) != len(result) or int(m[1]) != len(result):
            fail(f"lists: duplicate or wrong total in funds {kind}")
        return result
    return additions("screens", funds), notf, additions("files", sorted(set(files)))

def do_lists():
    funds, notf, files = sp5_lists()
    if (len(funds), len(notf), len(files)) != (40, 29, 19):
        fail(f"lists: the spec lists give {len(funds)}, {len(notf)}, {len(files)} (want 40, 29, 19)")
    p = os.path.join(os.environ["WALLET_WT"], "studio-base.toml")
    if not os.path.exists(p):
        if os.environ["P0_BUILT"] == "1":
            fail("lists: studio-base.toml missing")
        else:
            print("lists: PENDING (studio-base.toml is built in step W5); spec lists parse as 40, 29, 19")
        return
    d = tomllib.load(open(p, "rb"))["funds"]
    for key, want in (("screens", funds), ("not_screens", notf), ("files", files)):
        if sorted(d[key]) != sorted(want):
            fail(f"lists: [funds] {key}: {len(d[key])} vs spec {len(want)}; differ: {sorted(set(d[key]) ^ set(want))[:4]}")
    print("lists: studio-base.toml [funds] equals SP-5" if not fails else "lists: mismatch")

def do_readme():
    verbs = ["zone", "overrides", "confirm", "revert-path", "promote-screen", "--override"]
    p = os.path.join(os.environ["STUDIO_WT"] or ".", "studio", "README" + ".md") if os.environ["STUDIO_WT"] else ""
    if not p or not os.path.exists(p) or os.environ["P0_BUILT"] != "1":
        if os.environ["P0_BUILT"] == "1":
            fail("readme: no Studio README to read (set STUDIO_WT)")
        else:
            print("readme: PENDING (the README is written in step S10)")
        return
    t = open(p, encoding="utf-8").read()
    for v in verbs:
        named = v in t if v == "--override" else re.search(r"(mr-studio\s+|`)" + re.escape(v) + r"(?=[\s`])", t)
        if not named:
            fail(f"readme: names no {v}")
    for code in ("exit 2", "exit 3"):
        if not re.search(r"\bexit(s|\s+codes?:?)?\s+`?" + code[-1] + r"\b|\bexit\s+codes?:?[^.\n]*[\s,]`?" + code[-1] + r"`?\s|^\|\s*`?" + code[-1] + r"`?\s*\|", t, re.I | re.M):
            fail(f"readme: does not say {code}")
    print("readme: checked" if not fails else "readme: mismatch")

ATOM = re.compile(r"^(package|binary|test)\((=|/)?(.*?)/?\)$")
def matches(expr, suites):
    atoms = [a.strip() for a in expr.split(" & ")]
    parsed = []
    for a in atoms:
        m = ATOM.match(a)
        if not m:
            raise ValueError(f"unsupported atom: {a}")
        kind, op, val = m.groups()
        parsed.append((kind, op, val))
    n = 0
    for key, v in suites.items():
        pkg = key.split("::")[0]
        binary = key.split("::")[1] if "::" in key else pkg
        for t in v["testcases"]:
            ok = True
            for kind, op, val in parsed:
                s = {"package": pkg, "binary": binary, "test": t}[kind]
                if kind == "test":
                    ok &= (s == val) if op == "=" else bool(re.search(val, s)) if op == "/" else (val in s)
                else:
                    ok &= s == val
            n += ok
    return n

def load_list(env_name, wt, sub):
    path = os.environ.get(env_name, "")
    if path:
        return json.load(open(path))["rust-suites"]
    scratch = os.environ["SCRATCH"]
    cwd = os.path.join(wt, sub) if sub else wt
    cmd = ["cargo", "nextest", "list", "--locked", "--message-format", "json"] + (["-p", "studio-engine"] if sub else ["--workspace", "--exclude", "mr-gui-ui"])
    env = dict(os.environ)
    env.setdefault("CARGO_TARGET_DIR", os.path.join(scratch, "plan-studio-p0-target-st" if sub else "plan-studio-p0-target"))
    r = subprocess.run(cmd, cwd=cwd, capture_output=True, env=env)
    if r.returncode != 0:
        print(r.stderr.decode()[-600:])
        fail(f"filters: cargo nextest list failed in {cwd}"); return None
    return json.loads(r.stdout)["rust-suites"]

def do_filters():
    built = os.environ["P0_BUILT"] == "1"
    wl = load_list("WALLET_LIST", os.environ["WALLET_WT"], "")
    sl = None
    need_s = any(r.get("line") == "S" for r in rows_t + tests_t)
    if need_s:
        if os.environ.get("STUDIO_LIST") or os.environ["STUDIO_WT"]:
            sl = load_list("STUDIO_LIST", os.environ["STUDIO_WT"], "studio")
        else:
            fail("filters: Studio rows exist but neither STUDIO_WT nor STUDIO_LIST is set")
    n = 0
    sample = {}
    for r in rows_t + tests_t:
        if r["line"] == "X":
            continue
        suites = wl if r["line"] == "W" else sl
        if suites is None:
            continue
        expr = re.search(r"`([^`]*)`", r["filter"]).group(1)
        want = int(r["after" if built else "before"])
        try:
            got = matches(expr, suites)
        except ValueError as e:
            fail(f"filters: {r.get('row') or r.get('test')}: {e}"); continue
        n += 1
        if got != want:
            fail(f"filters: {r.get('row') or r.get('test')}: {got} matches, plan says {want}: {expr}")
        if want == 1 and got == 1:
            sample.setdefault(r["line"], (expr, r.get("row") or r.get("test")))
    # the evaluator is checked against real nextest on one existing test per workspace
    for line, (expr, name) in sample.items():
        wt = os.environ["WALLET_WT"] if line == "W" else os.path.join(os.environ["STUDIO_WT"] or "", "studio")
        if line == "S" and not os.environ["STUDIO_WT"]:
            continue
        cmd = ["cargo", "nextest", "list", "--locked", "--message-format", "oneline", "-E", expr] + (["-p", "studio-engine"] if line == "S" else ["--workspace", "--exclude", "mr-gui-ui"])
        env = dict(os.environ)
        env.setdefault("CARGO_TARGET_DIR", os.path.join(os.environ["SCRATCH"], "plan-studio-p0-target-st" if line == "S" else "plan-studio-p0-target"))
        r = subprocess.run(cmd, cwd=wt, capture_output=True, env=env)
        out = [l for l in r.stdout.decode().split("\n") if l.strip()]
        if r.returncode != 0 or len(out) != 1:
            fail(f"filters: real nextest on {name}: rc {r.returncode}, {len(out)} lines")
    print(f"filters: {n} filtersets checked ({'after' if built else 'before'} counts), evaluator cross-checked on {len(sample)} real runs")

def do_cites():
    for st in ("cites", "tests"):
        r = subprocess.run([os.path.join(os.environ["HERE"], "spec-gate-studio-p0.sh"), st, plan_path], capture_output=True)
        out = (r.stdout + r.stderr).decode().strip()
        print(out.split("\n")[-1] if out else f"{st}: no output")
        if r.returncode != 0:
            fail(f"cites: spec gate stage {st} exit {r.returncode}: {out[-300:]}")

def do_spec():
    r = subprocess.run([os.path.join(os.environ["HERE"], "spec-gate-studio-p0.sh"), "all", spec_path], capture_output=True)
    out = (r.stdout + r.stderr).decode().strip()
    print("spec: " + (out.split("\n")[-1] if out else "no output"))
    if r.returncode != 0:
        fail(f"spec: spec gate exit {r.returncode}: {out[-300:]}")

def do_suite():
    scratch = os.environ["SCRATCH"]
    jobs = [("wallet", os.environ["WALLET_WT"], ["--workspace", "--exclude", "mr-gui-ui"], "plan-studio-p0-target")]
    if os.environ["STUDIO_WT"]:
        jobs.append(("studio", os.path.join(os.environ["STUDIO_WT"], "studio"), ["-p", "studio-engine"], "plan-studio-p0-target-st"))
    else:
        print("suite: SKIP studio (STUDIO_WT not set)")
    for name, cwd, args, tgt in jobs:
        env = dict(os.environ); env.setdefault("CARGO_TARGET_DIR", os.path.join(scratch, tgt))
        outp = os.path.join(scratch, f"plan-studio-p0-suite-{name}.txt")
        with open(outp, "w") as f:
            r = subprocess.run(["cargo", "nextest", "run", "--locked", "--no-fail-fast"] + args, cwd=cwd, stdout=f, stderr=subprocess.STDOUT, env=env)
        tail = [l for l in open(outp, errors="replace").read().split("\n") if l.startswith("     Summary")]
        print(f"suite {name}: exit {r.returncode}; {tail[-1].strip() if tail else 'no summary'} (output {outp})")
        if r.returncode != 0:
            fail(f"suite {name}: exit {r.returncode}")

{"rows": do_rows, "phases": do_phases, "coverage": do_coverage, "vectors": do_vectors, "lists": do_lists,
 "readme": do_readme, "filters": do_filters, "cites": do_cites, "spec": do_spec, "suite": do_suite}[stage]()
for f in fails:
    print("FAIL " + f)
sys.exit(1 if fails else 0)
PY
}

run_stage() { echo "== stage $1"; py "$1" "$plan" "$spec" "$cov"; }

if [ "$stage" = all ]; then
  rc=0
  for s in spec coverage cites rows phases vectors lists readme filters suite; do
    run_stage "$s" || rc=1
  done
  [ "$rc" = 0 ] && echo "plan gate: PASS" || echo "plan gate: FAIL"
  exit "$rc"
elif [ "$stage" = --self-test ]; then
  d=$(mktemp -d "$scratch_base/plan-gate-selftest.XXXXXX")
  trap 'rm -rf "$d"' EXIT
  fails=0
  plant() { # plant NAME STAGE SED-EXPR FILE(plan|cov|spec)
    local name=$1 st=$2 expr=$3 which=$4
    cp "$plan" "$d/plan.md"; cp "$cov" "$d/plan-coverage.tsv"; cp "$spec" "$d/spec.md"
    case "$which" in plan) sed -i "$expr" "$d/plan.md" ;; cov) sed -i "$expr" "$d/plan-coverage.tsv" ;; spec) sed -i "$expr" "$d/spec.md" ;; esac
    if WALLET_LIST="${WALLET_LIST:-}" STUDIO_LIST="${STUDIO_LIST:-}" py "$st" "$d/plan.md" "$d/spec.md" "$d/plan-coverage.tsv" >"$d/out" 2>&1; then
      echo "FAIL self-test $name: stage $st passed on the planted fault"; fails=$((fails + 1))
    else
      echo "ok self-test $name: stage $st failed as it should ($(grep -m1 '^FAIL' "$d/out" | cut -c1-90))"
    fi
  }
  plant quote-gone coverage '0,/^SP-1\t/s/the same screens/the same SCREENS/' cov
  plant row-gone coverage 's/\tp0_goldens_untouched, p0_literals_unchanged, step:W1/\tp0_goldens_untouchedX, step:W1/' cov
  plant trace-row-renamed rows 's/^| p0_route_lives_in_bridge |/| p0_route_lives_in_bridge2 |/' plan
  plant mutant-empty rows 's/| a copy of `Route` in the bridge (two types), or `ALL` of another length |$/|  |/' plan
  plant wallet-needs-studio phases 's/^| W3 | W | W2 |/| W3 | W | W2, S1 |/' plan
  plant wallet-touches-studio phases 's#^| W2 | W | W1 | `crates/refugium-words`#| W2 | W | W1 | `studio/engine`, `crates/refugium-words`#' plan
  plant vector-wrong vectors 's/055539df4a0b804c58caf46c0cd2941af10d64c1395ddd8e50b5f55d945841e6/055539df4a0b804c58caf46c0cd2941af10d64c1395ddd8e50b5f55d945841e7/' plan
  plant b-item-missing rows 's/^| B-12 |/| B-12x |/' plan
  plant filter-count filters 's#^\(| p0_skin_ui_lives_in_mr_gui_ui | W | [^|]*| \)0 | 1 |#\11 | 1 |#' plan
  plant cite-bad cites 's#common/mod.rs:156@bc15dcf5#common/mod.rs:999999@bc15dcf5#' plan
  [ "$fails" = 0 ] && { echo "self-test: PASS"; exit 0; } || { echo "self-test: FAIL ($fails)"; exit 1; }
else
  run_stage "$stage"
fi
