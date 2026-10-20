import re, subprocess, sys
# Plan draft 10, lane D23 (r1 fold, plan review r1 tests I-2): D23-8's row
# `round_no_call_on_mock_time` freezes the timer lines `crates/mr-gui/src/` held at the
# plan's base (refugium-wallet main b11fae88). This script recounts them there, so the
# row's numbers are not hand-counted.
#
# usage (from the repo root):
#   python3 scripts/plan-d23-timers.py <plan> [--base <git rev>]
#
# It fails unless, at <base> (default b11fae88): the lines of `crates/mr-gui/src/`
# matching the row's four patterns (`thread::sleep`, `recv_timeout`, `slint::Timer`,
# `Timer::`, as `no_timer_in_node_or_models`) are in exactly the files and counts the
# row prints ("`child.rs` 5 and `launcher.rs` 4"); `crates/mr-gui/src/round_timers.rs`
# does not exist yet (D23-5 writes it); `crates/refugium-view/src/` and
# `crates/refugium-node/src/` hold no such line (so `no_timer_in_node_or_models` passes
# at the base); and no file under `crates/mr-gui/ui/` holds a Slint `Timer` element.
# Not covered: whether the build keeps to the rule (the row's test does that), and
# timers written in a form outside the four patterns (FOLLOWUPS r1 tests N-1).
args = sys.argv[1:]
PLAN = args[0]
BASE = args[args.index('--base') + 1] if '--base' in args else 'b11fae88'
PAT = r'thread::sleep|recv_timeout|slint::Timer|Timer::'

def grep(pattern, *paths):
    r = subprocess.run(['git', 'grep', '-c', '-E', pattern, BASE, '--', *paths], capture_output=True, text=True)
    if r.returncode not in (0, 1): sys.exit(f'plan-d23-timers: git grep failed: {r.stderr.strip()}')
    out = {}
    for line in r.stdout.splitlines():
        path, n = line[len(BASE) + 1:].rsplit(':', 1)
        out[path] = int(n)
    return out

bad = []
src = grep(PAT, 'crates/mr-gui/src/')
want = ' and '.join(f'`{p.rsplit("/", 1)[1]}` {n}' for p, n in sorted(src.items()))
plan = open(PLAN).read()
row = [l for l in plan.split('\n') if l.startswith('| `round_no_call_on_mock_time` |')]
if len(row) != 1: bad.append('the row `round_no_call_on_mock_time` is not in the plan exactly once')
elif f'counts of matching lines, {want} (' not in row[0]:
    bad.append(f'the row does not print the base\'s counts: want "counts of matching lines, {want} ("')
if 'crates/mr-gui/src/round_timers.rs' in src: bad.append('round_timers.rs already holds timers at the base')
for p, n in grep(PAT, 'crates/refugium-view/src/', 'crates/refugium-node/src/').items():
    bad.append(f'{p}: {n} timer lines at the base (no_timer_in_node_or_models would fail)')
for p, n in grep(r'\bTimer\s*\{', 'crates/mr-gui/ui/').items():
    bad.append(f'{p}: {n} Slint Timer elements at the base')
for b in bad: print('plan-d23-timers: FAIL', b)
print(f'plan-d23-timers: at {BASE}, crates/mr-gui/src/ timer lines: {want or "none"}; {len(bad)} problems')
sys.exit(1 if bad else 0)
