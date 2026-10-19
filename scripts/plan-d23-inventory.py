import glob, os, re, subprocess, sys
# Plan draft 9, lane D23 (review r2 fold, ruling R4): the inventory of "Existing tests
# and goldens" is complete. Re-runs the plan's three greps and fails when a hit is not
# listed in the plan's inventory table, when a listed file no longer exists, or when a
# listed test file's #[test] count differs from the table's Tests cell.
# usage (from the repo root): python3 scripts/plan-d23-inventory.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md
# Not covered: whether each disposition is right (a reviewer reads those).
PAT = (r"shell::install|AppView::new|fixtures::(profiles|wizard)|Route::(Start|CreateWizard|OpenFromPlates|ReportCompromise)"
       r"|Open profile |Open a setup from its plates|Report a lost|New setup|mr_file\(")
plan = open(sys.argv[1]).read()
i = plan.index('| File or golden | Tests | Disposition | Phase |')
table = plan[i:plan.index('\n\n', i)]
if PAT not in plan:
    print('plan-d23-inventory: the plan does not print the grep pattern this script runs'); sys.exit(1)
# 1. grep -rlE PAT crates/*/tests --include='*.rs'
g = subprocess.run("grep -rlE '" + PAT + "' crates/*/tests --include='*.rs'", shell=True, capture_output=True, text=True)
hits = sorted(g.stdout.split())
# 2. the same pattern over the text after #[cfg(test)] in each crates/*/src/**/*.rs
rx = re.compile(PAT)
for f in sorted(glob.glob('crates/*/src/**/*.rs', recursive=True)):
    t = open(f).read(); k = t.find('#[cfg(test)]')
    if k >= 0 and rx.search(t[k:]): hits.append(f)
# 3. the goldens
gl = subprocess.run(['git', 'ls-files', 'crates/mr-gui/tests/goldens/*.png'], capture_output=True, text=True).stdout.split()
goldens = sorted({re.sub(r'@[0-9.]+x\.png$', '', os.path.basename(p)) for p in gl})
bad = []
rows = {}
for line in table.split('\n')[2:]:
    c = [x.strip() for x in line.strip().strip('|').split('|')]
    m = re.match(r'`([^`]+\.rs)`', c[0])
    if m: rows[m.group(1)] = c
for f in hits:
    if f not in rows: bad.append(f'{f}: a grep hit not in the inventory table')
for f, c in rows.items():
    if not os.path.exists(f): bad.append(f'{f}: listed but missing'); continue
    t = open(f).read()
    if '/src/' in f: t = t[t.find('#[cfg(test)]'):]
    n = len(re.findall(r'^\s*#\[test\]', t, re.M))
    if c[1] != str(n): bad.append(f'{f}: table says {c[1]} tests, the file has {n}')
for gname in goldens:
    if f'`{gname}`' not in table: bad.append(f'golden {gname}: not in the inventory table')
for b in bad: print('plan-d23-inventory: MISSING', b)
print(f'plan-d23-inventory: {len(hits)} test files hit, {len(rows)} listed, {len(goldens)} goldens ({len(gl)} files), {len(bad)} problems')
sys.exit(1 if bad else 0)
