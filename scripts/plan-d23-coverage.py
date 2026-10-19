import re,sys,collections
# Plan draft 9, lane D23: builds the coverage table (spec behaviour row -> test ->
# phase) from the phase tables, fails if a row has no test, and with --check fails
# if the table embedded in the plan differs from the generated one.
# usage: python3 scripts/plan-d23-coverage.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md [--check]
#        python3 scripts/plan-d23-coverage.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md --filters D23-<n>
# --filters prints a phase's exact-name nextest commands and expected counts (rows
# not ignored; xvfb rows; regtest rows), each row in the test file its table heading
# or its own parenthesis names.
# Not covered: whether a test can fail, or whether its Expected matches the spec;
# a reviewer reads those.
full=open(sys.argv[1]).read()
start=full.index('### Lane D23:')
s=full[start:]
sec=s.split('#### D23 coverage')[0]
PATH=r'`crates/([\w-]+)/tests/([\w]+)\.rs`'
phase=None; rows=[]; files={}; cur=None
for line in sec.split('\n'):
    m=re.match(r'#### (D23-\d)\.',line)
    if m: phase=m.group(1); cur=None; continue
    if line.startswith('#### '): phase=None; continue
    if phase and line.startswith('| `'):
        cells=[c.strip() for c in line.strip().strip('|').split('|')]
        test=re.findall(r'`([^`]+)`',cells[0])[0]
        pins=cells[1] if len(cells)>1 else ''
        rows.append((phase,test,pins))
        o=re.findall(PATH,cells[0]); files[test]=o[0] if o else cur
    elif phase:
        ps=re.findall(PATH,line)
        if ps: cur=ps[-1]
# also rows listed inline in prose: `regtest_...` or `restore_...` (Pins in
# parentheses), in the file the nearest path before them names
for m in re.finditer(r'#### (D23-\d)\.(.*?)(?=#### )',sec,re.S):
    ph=m.group(1); body=m.group(2)
    for mm in re.finditer(r'`((?:regtest|restore)_[a-z0-9_]+)`\s+\(([^)]*)\)',body):
        t,p=mm.group(1),mm.group(2)
        if not any(r[1]==t for r in rows):
            rows.append((ph,t,p))
            ps=re.findall(PATH,body[:mm.start()]); files[t]=ps[-1] if ps else None
def ids(p):
    out=[]
    for a,b in re.findall(r'\b(R|E)(\d+) to (?:R|E)(\d+)',p) and [] or []: pass
    for pre,a,b in re.findall(r'\b([RE])(\d+) to [RE](\d+)\b',p):
        out+= [f'{pre}{i}' for i in range(int(a),int(b)+1)]
    out+=re.findall(r'\b(?:CHK-(?:\d+a?|NE)|S5-\d|BAL-\d|RCV-\d|SND-\d+|JC-\d+|JR-\d+|JS-\d+|JOB-1|FACTS)\b',p)
    out+=re.findall(r'(?<![A-Za-z0-9-])([ER]\d{1,2})(?![0-9])',p)
    return out
cov=collections.defaultdict(list)
for ph,t,p in rows:
    for i in dict.fromkeys(ids(p)):
        cov[i].append((t,ph))
groups=[('Checks table (§4.2.1)',['CHK-1','CHK-2','CHK-2a','CHK-3','CHK-4','CHK-5','CHK-6','CHK-7','CHK-8','CHK-9','CHK-10','CHK-NE']),
('Replies after Connect (§4.2.1)',[f'R{i}' for i in range(12)]),
('One Core job at a time and N\'s facts (§4.2.1, §12.1)',['JOB-1','FACTS']),
('Step 6\'s run state, per wallet N (§12.1)',[f'E{i}' for i in range(1,29)]),
('Step 5 states (§12.1)',[f'S5-{i}' for i in range(1,6)]),
('Balance and Receive (§12.2)',[f'BAL-{i}' for i in range(1,7)]+[f'RCV-{i}' for i in range(0,9)]),
('Send (§12.3)',[f'SND-{i}' for i in range(1,15)]),
('Create journeys (§8.3)',[f'JC-{i}' for i in range(1,12)]),
('Restore journeys (§12.1)',[f'JR-{i}' for i in range(1,23)]),
('Send journeys (§12.3)',[f'JS-{i}' for i in range(1,15)])]
out=['| Spec table | Row | Tests (phase) |','|---|---|---|']
tot=[]; missing=[]
for g,idl in groups:
    n=0
    for i in idl:
        ts=cov.get(i,[])
        if not ts: missing.append(i)
        n+=len(ts)
        out.append(f'| {g} | {i} | '+'; '.join(f'`{t}` ({ph})' for t,ph in ts)+' |')
    tot.append((g,len(idl),n))
out.append('')
out.append('Totals: '+'; '.join(f'{g}: {r} rows, {n} row-test links' for g,r,n in tot)+'.')
alltests=[r[1] for r in rows]
dup=[t for t,c in collections.Counter(alltests).items() if c>1]
table='\n'.join(out)
nofile=[r[1] for r in rows if not files.get(r[1])]
if nofile:
    print('plan-d23-coverage: rows with no test file:',nofile,file=sys.stderr); sys.exit(1)
if '--filters' in sys.argv:
    ph=sys.argv[sys.argv.index('--filters')+1]
    sel=[r[1] for r in rows if r[0]==ph]
    if not sel: print(f'plan-d23-coverage: no rows in {ph}',file=sys.stderr); sys.exit(1)
    kind=lambda t: 'regtest' if files[t][1].startswith('regtest_') else ('xvfb' if files[t][1]=='xvfb' else 'default')
    d=[t for t in sel if kind(t)=='default']; x=[t for t in sel if kind(t)=='xvfb']; g=[t for t in sel if kind(t)=='regtest']
    if d:
        byf=collections.OrderedDict()
        for t in d: byf.setdefault(files[t][1],[]).append(t)
        expr=' | '.join(f'(binary({f}) & ('+' | '.join(f'test(={t})' for t in ts)+'))' for f,ts in byf.items())
        print(f"default {len(d)}: cargo nextest run --locked --workspace --no-fail-fast -E '{expr}'")
    if x:
        print(f"xvfb {len(x)}: nix develop .#xvfb -c scripts/xvfb-tests.sh -E '"+' | '.join(f'test(={t})' for t in x)+"'")
    if g:
        print(f"regtest {len(g)}: scripts/regtest.sh <core-bin-dir> on Core 31.1 and 26.0 (rows: "+', '.join(g)+')')
    sys.exit(0)
if missing or dup:
    print('plan-d23-coverage: rows with no test:',missing,'duplicate tests:',dup,file=sys.stderr); sys.exit(1)
if '--check' in sys.argv:
    if table not in full:
        print('plan-d23-coverage: the plan\'s coverage table is stale; regenerate it',file=sys.stderr); sys.exit(1)
    print(f'plan-d23-coverage: ok: {len(rows)} tests, '+', '.join(f'{p} {n}' for p,n in sorted(collections.Counter(r[0] for r in rows).items())))
else:
    print(table)
