import re, sys
# Plan draft 10, lane D23 (the re-fold onto UI spec draft 24): every spec reference the
# lane makes resolves in the spec, and no lane text names a rule draft 24 deleted.
#
# usage (from the repo root):
#   python3 scripts/plan-d23-refs.py <plan> <spec>              check
#   python3 scripts/plan-d23-refs.py <plan> <spec> --journeys   print the journey-id table
#
# Checks, each failing with a STALE, MISSING or JOURNEY line:
#   1. stale names: no line of the lane names a deleted draft 23 rule (Reconnecting,
#      give-up, the Rescan button (Core's "Rescan aborted" texts excepted), "Watching,
#      earlier scan" and 5a's amber text, the
#      2-, 5- and 60-second timers, check 10, per-wallet-N facts, the second set, the
#      paused flag, PMD-7l/7m/7n), except in an exempt place: a line holding
#      "removed", "superseded" or "settled by draft 24"; the section "D23 rows removed
#      by draft 24"; and the Catches cell of a table row (it names wrong
#      implementations, draft 23's among them, on purpose);
#   2. ids: every U, R, N and E id (and range "R1 to R4") and every CHK-n the lane
#      cites outside those places exists in the spec: E as a row of §12.1's table
#      "Step 6's run state", R, N and U as rows of §4.2.1's tables, CHK-n as a row of
#      the checks table (and CHK-NE, Node error). An id right after "plan ", "ruling ",
#      "rulings " or a review slice word ("restore ", "create ", "send ", "build ",
#      "tests ") is another document's and not checked;
#   3. journeys: the table "D23 journey ids" lists, for JC (§8.3), JR (§12.1) and JS
#      (§12.3), every row of that section's "Journey decisions" table in order, its At
#      and "The holder…" cells verbatim, and nothing else; and every JC/JR/JS id the
#      lane cites is in it.
# Not covered: whether a reference is the right one for its row (a reader checks that).
plan_f, spec_f = sys.argv[1], sys.argv[2]
full = open(plan_f).read(); spec = open(spec_f).read()
lane = full[full.index('### Lane D23:'):full.index('## 6. Order and critical path')]

def section(text, start, end):
    i = text.index(start); j = text.index(end, i + len(start)); return text[i:j]

s421 = section(spec, '#### 4.2.1 ', '### 4.3 ')
s121 = section(spec, '### 12.1 ', '### 12.2 ')
s83 = section(spec, '### 8.3 ', '### 8.4 ')
s123 = section(spec, '### 12.3 ', '## 13. ')
runtab = section(s121, "**Step 6's run state.**", '**Journey decisions**')
have = {'E': set(re.findall(r'^\| (E\d+) \|', runtab, re.M)),
        'R': set(re.findall(r'^\| (R\d+) \|', s421, re.M)),
        'N': set(re.findall(r'^\| (N\d+) \|', s421, re.M)),
        'U': set(re.findall(r'^\| (U\d+) \|', s421, re.M))}
checks = section(s421, '| # | Check |', '\n\n')
have_chk = set('CHK-' + c for c in re.findall(r'^\| (\d+a?) \|', checks, re.M)) | {'CHK-NE'}

def journeys(sec):
    t = sec[sec.index('**Journey decisions**'):]
    t = t[t.index('| At |'):]
    t = t[:t.index('\n\n')] if '\n\n' in t else t
    rows = []
    for line in t.split('\n')[2:]:
        c = [x.strip() for x in line.strip().strip('|').split('|')]
        if len(c) >= 4: rows.append((c[0], c[1]))
    return rows
J = {'JC': journeys(s83), 'JR': journeys(s121), 'JS': journeys(s123)}

if '--journeys' in sys.argv:
    print('| Id | At | The holder… (spec, verbatim) |')
    print('|---|---|---|')
    for k in ('JC', 'JR', 'JS'):
        for i, (at, who) in enumerate(J[k], 1):
            print(f'| {k}-{i} | {at} | {who} |')
    sys.exit(0)

bad = []
# exempt places
removed_sec = ''
if '#### D23 rows removed by draft 24' in lane:
    a = lane.index('#### D23 rows removed by draft 24'); b = lane.index('\n#### ', a + 5)
    removed_sec = lane[a:b]
body = lane.replace(removed_sec, '')
EXEMPT = re.compile(r'removed|superseded|settled by draft 24', re.I)
kept = []
header_has_catches = False
for line in body.split('\n'):
    if line.startswith('| Test |') or line.startswith('| Test (') :
        header_has_catches = line.rstrip().rstrip('|').strip().endswith('Catches')
    elif not line.startswith('|'):
        header_has_catches = False
    if EXEMPT.search(line): continue
    if header_has_catches and line.startswith('| `'):
        cells = line.rstrip().rstrip('|').split('|')
        line = '|'.join(cells[:-1])  # drop the Catches cell
    kept.append(line)
text = '\n'.join(kept)

STALE = [r'Reconnecting', r'[Gg]ive-?up', r'\bRescan\b(?! aborted)', r'earlier scan', r"5a'?s? amber",
         r'amber wait', r'60-second refresh|refresh every 60|every 60 seconds',
         r'\b2-second\b|every 2 seconds|\b5-second\b|every 5 seconds', r'\bcheck 10\b',
         r"per[- ]wallet|N's facts|N import unfinished|\bN scanned\b", r'second set\b|two sets\b',
         r'paused flag', r'PMD-7[lmn]\b']
for pat in STALE:
    for m in re.finditer(pat, text):
        ln = text[:m.start()].count('\n')
        bad.append(f'STALE "{m.group(0)}": {kept[ln].strip()[:110]}')

SKIP = re.compile(r'(plan|ruling|rulings|Ruling|restore|create|send|build|tests) $')
cited = []
for m in re.finditer(r'(?<![\w-])([EURN])(\d{1,2}) to \1(\d{1,2})(?!\d)', text):
    if SKIP.search(text[max(0, m.start() - 9):m.start()]): continue
    cited += [(m.group(1), f'{m.group(1)}{i}') for i in range(int(m.group(2)), int(m.group(3)) + 1)]
for m in re.finditer(r'(?<![\w-])([EURN])(\d{1,2})(?![\d\w-])', text):
    if SKIP.search(text[max(0, m.start() - 9):m.start()]): continue
    cited.append((m.group(1), m.group(0)))
for k, i in dict.fromkeys(cited):
    if i not in have[k]: bad.append(f'MISSING {i}: not a row of draft 24\'s {dict(E="run-state", R="replies", N="node states", U="reasons")[k]} table')
for c in dict.fromkeys(re.findall(r'\bCHK-(?:\d+a?|NE)\b', text)):
    if c not in have_chk: bad.append(f'MISSING {c}: not a row of draft 24\'s checks table')

# journeys
jt = []
if '#### D23 journey ids' in lane:
    a = lane.index('#### D23 journey ids'); b = lane.index('\n#### ', a + 5)
    for line in lane[a:b].split('\n'):
        c = [x.strip() for x in line.strip().strip('|').split('|')]
        if len(c) == 3 and re.match(r'J[CRS]-\d+$', c[0]): jt.append(tuple(c))
else:
    bad.append('JOURNEY: no table "D23 journey ids"')
want = [(f'{k}-{i}', at, who) for k in ('JC', 'JR', 'JS') for i, (at, who) in enumerate(J[k], 1)]
if jt != want:
    for w, g in zip(want + [None] * len(jt), jt + [None] * len(want)):
        if w != g: bad.append(f'JOURNEY {w[0] if w else g[0]}: plan has {g!r}, the spec gives {w!r}'[:220]); break
ids = {w[0] for w in want}
for j in dict.fromkeys(re.findall(r'\bJ[CRS]-\d+\b', lane)):
    if j not in ids: bad.append(f'MISSING {j}: not a journey row of draft 24')

for b in bad: print('plan-d23-refs:', b)
n_ids = len(dict.fromkeys(cited)) + len(set(re.findall(r'\bCHK-(?:\d+a?|NE)\b', text)))
print(f'plan-d23-refs: {n_ids} spec ids checked against draft 24 (E {len(have["E"])}, R {len(have["R"])}, '
      f'N {len(have["N"])}, U {len(have["U"])}, CHK {len(have_chk)} rows), {len(want)} journey rows '
      f'(JC {len(J["JC"])}, JR {len(J["JR"])}, JS {len(J["JS"])}), {len(STALE)} stale-name patterns; {len(bad)} problems')
sys.exit(1 if bad else 0)
