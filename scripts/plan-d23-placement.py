import re, sys, subprocess
# Plan draft 9, lane D23 (review r2 fold): every place the lane names a test with a
# phase agrees with the phase tables. Checked: "`<test>` (D23-n)", "`<test>`, D23-n",
# "in D23-n (`<test>`, …)" anywhere in the lane, and each row of "D23 follow-up
# reconciliation" (each named test's phase is in the row's Phase cell).
# usage: python3 scripts/plan-d23-placement.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md
# Not covered: whether a row's Expected asserts only what its phase builds (a reader
# checks that; the r2 fold record lists the moves).
plan = sys.argv[1]
full = open(plan).read()
lane = full[full.index('### Lane D23:'):full.index('## 6. Order and critical path')]
rows = subprocess.run([sys.executable, 'scripts/plan-d23-coverage.py', plan], capture_output=True, text=True, check=True).stdout
phase = {}
for t, ph in re.findall(r'`([a-z0-9_]+)` \((D23-\d)\)', rows):
    phase[t] = ph
cov = lane[lane.index('#### D23 coverage'):lane.index('#### D23 follow-up reconciliation')]
body = lane.replace(cov, '')
bad = []; n = 0
def chk(t, ph, where):
    global n
    if t not in phase: return
    n += 1
    if phase[t] not in ph: bad.append(f'{where}: `{t}` is {phase[t]}, text says {ph}')
for m in re.finditer(r'`([a-z0-9_]+)` \((D23-\d)\)', body): chk(m.group(1), m.group(2), 'paren')
for m in re.finditer(r'`([a-z0-9_]+)`,\s+(D23-\d)\b', body): chk(m.group(1), m.group(2), 'comma')
for m in re.finditer(r'in (D23-\d) \(([^)]*)\)', body):
    for t in re.findall(r'`([a-z0-9_]+)`', m.group(2)): chk(t, m.group(1), 'in-phase')
rec = lane[lane.index('#### D23 follow-up reconciliation'):lane.index('#### D23 rulings')]
for line in rec.split('\n'):
    c = [x.strip() for x in line.strip().strip('|').split('|')]
    if len(c) == 4 and c[2].startswith('D23-'):
        for t in re.findall(r'`([a-z0-9_]+)`', c[3]): chk(t, c[2], 'reconciliation ' + c[0][:40])
for b in bad: print('plan-d23-placement: MISPLACED', b)
print(f'plan-d23-placement: {n} phase references checked, {len(bad)} misplaced')
sys.exit(1 if bad else 0)
