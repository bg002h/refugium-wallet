import re, subprocess, sys
# Plan draft 10, lane D23 (the re-fold onto UI spec draft 24; author-brief rule): every
# RED row new or changed since plan draft 9 names, in its Catches cell, the wrong
# implementation its values are chosen to fail on; this script runs that wrong
# implementation (a "mutant") against the row's values and shows the row failing.
#
# usage (from the repo root):
#   python3 scripts/plan-d23-mutants.py <plan> [--spec <spec>] [--base <git rev>] [-v] [--draft9-fee]
#
# For each row of a lane D23 phase table (header "| Test |") that is new, or whose
# Expected (or Cases) cell differs from the plan at <base> (default 21fd767, plan draft
# 9 merged with UI spec draft 24), it fails unless: the row has a non-empty Catches
# cell; an entry below is keyed by the row's test name; each of the entry's quotes is
# text of the row (so the values here are the plan's); the reference model gives every
# case's expected value (the row's Expected, as the spec says it); and each mutant of
# the entry gives a different value for at least one case (the row can fail). Every
# text constant below is checked to be the spec's own words (its fixed parts occur in
# the spec). An entry whose row is gone, or unchanged, is reported as stale.
#
# What it does NOT cover: the models are small hand-written readings of the spec, one
# per row, not the build; a mutant shows that the row's VALUES can tell the wrong
# implementation from the right one, not that the implementer's test asserts them (the
# phase's whole-diff review reads that). Rows unchanged since draft 9 are not run.

args = sys.argv[1:]
PLAN = args[0]
SPEC = args[args.index('--spec') + 1] if '--spec' in args else 'design/SPEC_ui_refugium_wallet.md'
BASE = args[args.index('--base') + 1] if '--base' in args else '21fd767'

def table_rows(text):
    lane = text[text.index('### Lane D23:'):]
    lane = lane[:lane.index('#### D23 gates')]
    out = {}; catches_col = False; intable = False
    for line in lane.split('\n'):
        if line.startswith('| Test |'):
            intable = True; catches_col = line.rstrip().rstrip('|').strip().endswith('Catches'); continue
        if not line.startswith('|'):
            intable = False; continue
        if intable and line.startswith('| `'):
            c = [x.strip() for x in line.strip().strip('|').split('|')]
            name = re.findall(r'`([^`]+)`', c[0])[0]
            out[name] = (c, catches_col, line)
    return out

new = table_rows(open(PLAN).read())
base_text = subprocess.run(['git', 'show', f'{BASE}:design/IMPLEMENTATION_PLAN_mr_gui_v1.md'],
                           capture_output=True, text=True, check=True).stdout
old = table_rows(base_text)
spec = ' '.join(open(SPEC).read().split())

def cell(c, i): return c[i] if len(c) > i else ''
changed = [t for t, (c, _, _) in new.items() if t not in old or cell(old[t][0], 2) != cell(c, 2)]

# ---------------------------------------------------------------- spec texts -----
NR = "Refugium cannot reach Bitcoin Core: {}. Press Retry when Bitcoin Core is running."
U = {1: "it cannot read the cookie file {path}. Bitcoin Core writes it when it starts with `-signet` and removes it when it stops; Refugium signs in with the cookie file only in this version",
     2: "no node answers at 127.0.0.1:{port}. Start Bitcoin Core with `-signet` and `-server`, or correct the port",
     3: "Bitcoin Core is shutting down",
     4: "Bitcoin Core is starting: {msg}",
     5: "Bitcoin Core refused the sign-in from the cookie file {path}",
     6: "Bitcoin Core has not loaded this setup's wallet: it has restarted",
     7: "Bitcoin Core has restarted since Refugium connected"}
T_OLD = "Your node is Core {maj}.{min}. Refugium needs Core 26.0 or newer."
T_NET = "This node is on {chain}, not signet. Start it with `-signet`, then press {b}."
T_SYNC = "Your node is still syncing (block {blocks} of {headers}). Press {b} when it has caught up."
T_TIP = "Your node's newest block is more than 2 hours old. Check its connection to peers, then press {b}."
T_WAL = "Your node runs with wallets disabled. Restart it without `-disablewallet`, then press Retry."
T_NE = "The node at 127.0.0.1:{port} answered with an error: {what}."
T_R10 = "Bitcoin Core answered {method} with an error: {what}."
T_R8 = "Bitcoin Core refused {method}: {msg}"
T_R9 = "Bitcoin Core refused: {msg}"
T_CHAL = "Signet challenge: {hex}"
T_CHAL_OLD = "Signet challenge: not shown for Core before 29.0"
T_NOTUSED = "Not used until you press Connect."
T_SCAN5 = "Bitcoin Core is already scanning the chain for this setup's wallet (not started by this run): {p} %. Press Check again when it has finished."
T_BSCAN = "Bitcoin Core is scanning this setup's wallet: {p} %. Press Refresh when it has finished."
T_AGAIN = "Refugium needs this setup checked and watched again: press Check (Restore, step 5), then 'Watch this setup'."
T_ONE = "Refugium watches one setup per session, and this session watches setup {id}. To open another setup, close Refugium and open it again."
T_ELAP1 = "Core is scanning; this can take hours; keep Refugium open."
T_ELAP2 = "Elapsed: {h} h {mm} min"
T_PRESS = "Press Refresh to read this setup's amounts."
T_READ = "Read from Bitcoin Core at {hhmm}, block {blocks}. Press Refresh to read again."
T_AMOUNT = "Amount: digits with \".\" as the decimal point, more than 0, at most {sum} sBTC, with at most 8 decimals."
T_MINTW = "Mint waits for a key record for every seat and a synced node (Node: {state})."
T_PATHW = "The path for each seat's key shows once your node is synced (Node: {state})."
T_CHECKW = "Check waits for a synced node (Node: {state})."
T_IMPORT = "Bitcoin Core is importing this setup's descriptors and scanning the chain for them."
T_CODE2 = "Refugium built a request that mr refuses as a usage error. This is a bug in Refugium; nothing was saved."
T_REFUSED = "This Mint was refused"
T_DOUBT = "Refugium cannot be sure Bitcoin Core has found every payment to this setup:"
T_PASS7 = "Bitcoin Core is scanning again: it found transactions."
LINES = {'Connect': "Refugium is connecting to Bitcoin Core.",
         'Check': "mr is checking this setup. The card, plates and seat checks can change when it ends.",
         'Run': "Bitcoin Core is setting up this setup's wallet. The card, plates and seat checks can change when it ends.",
         'Mint': "Refugium is minting the card.",
         'Balance': "Refugium is reading this setup's amounts from Bitcoin Core.",
         'Receive': "Refugium is finding an unused address.",
         'Build': "Refugium is building the PSBT."}
JOBS = list(LINES)
TEXTS = [NR, T_OLD, T_NET, T_SYNC, T_TIP, T_WAL, T_NE, T_R10, T_R8, T_R9, T_CHAL, T_CHAL_OLD,
         T_NOTUSED, T_SCAN5, T_BSCAN, T_AGAIN, T_ONE, T_ELAP1, T_ELAP2, T_PRESS, T_READ, T_AMOUNT,
         T_MINTW, T_PATHW, T_CHECKW, T_IMPORT, T_CODE2, T_REFUSED, T_DOUBT, T_PASS7] + list(U.values()) + list(LINES.values())

def nr(u, **k): return NR.format(U[u].format(**k))
PATH = '/home/h/.bitcoin/signet/.cookie'

# ---------------------------------------------------------------- models ---------
def connect(env, m=None):
    """A Connect: checks 1 to 9 in order (§4.2.1); returns (state, text)."""
    if not env.get('cookie', True):
        if m == 'no-cookie-send': return ('Node not reachable', nr(5, path=PATH))
        return ('Node not reachable', nr(1, path=PATH))
    net = env.get('net', 'ok')
    if net in ('refused', 'closed'):
        if m == 'closed-node-error' and net == 'closed': return ('Node error', T_NE.format(port=38332, what='closed'))
        return ('Node not reachable', nr(2, port=38332))
    if net == '503':
        if m == '503-node-error': return ('Node error', T_NE.format(port=38332, what='HTTP 503'))
        return ('Node not reachable', nr(3))
    g = env.get('gni', ('ok', 310100))
    if g[:2] == ('rpc', -28): return ('Node not reachable', nr(4, msg=g[2]))
    if g == ('http', 401):
        if m == 'd23-credentials': return ('Wrong credentials', 'The node refused these credentials.')
        return ('Node not reachable', nr(5, path=PATH))
    if g[0] != 'ok':
        if m == 'nr-for-any': return ('Node not reachable', nr(2, port=38332))
        return ('Node error', T_NE.format(port=38332, what=g[1]))
    v = g[1]
    if v < 260000: return ('Node too old', T_OLD.format(maj=v // 10000, min=v // 100 % 100))
    chain = env.get('chain', 'signet')
    if chain != 'signet':
        t = T_NET.format(chain=chain, b='Retry')
        return ('Wrong network', t.replace(', then press Retry', '') if m == 'd23-text' else t)
    ibd, h, b = env.get('ibd', False), env.get('headers', 10), env.get('blocks', 10)
    if ibd or (h != b and m != 'ibd-only'):
        return ('Syncing', T_SYNC.format(blocks=b, headers=h, b='Retry'))
    age = env.get('age', 60)
    if (age > 7200) or (m == 'strict-2h' and age >= 7200):
        return ('Tip old', T_TIP.format(b='Retry'))
    if env.get('lw') == -32601:
        return ('Wallets disabled', T_WAL.replace(', then press Retry', '') if m == 'd23-text' else T_WAL)
    if env.get('pruned'): return ('Pruned', 'mr-line')
    return ('Synced', None)

RUN_CALLS = {'listwallets', 'listwalletdir', 'loadwallet', 'createwallet', 'getwalletinfo',
             'listdescriptors', 'importdescriptors', 'rescanblockchain'}

def tipfail(r, b):
    if r.get('chain', 'signet') != 'signet': return T_NET.format(chain=r['chain'], b=b)
    if r.get('ibd') or r.get('headers', 10) != r.get('blocks', 10):
        return T_SYNC.format(blocks=r.get('blocks', 10), headers=r.get('headers', 10), b=b)
    if r.get('age', 60) > 7200: return T_TIP.format(b=b)
    return None

BUTTON = {'Check': 'Check', 'Mint': 'Mint', 'Balance': 'Refresh', 'Receive': 'Refresh', 'Build': 'Build PSBT'}

def classify(job, method, reply, file_cookie='A', first=False, m=None):
    """Replies after Connect (§4.2.1): the first matching row decides. Returns (row, extra)."""
    if m != 'send-whatever' and m != 'never-reread':
        if file_cookie is None: return ('R12', 'U1')
        if file_cookie != 'A': return ('R13', 'U7')
    k = reply[0]
    def err(): return k in ('rpc', 'text')
    if m == 'r9-first' and err() and method == 'walletcreatefundedpsbt': return ('R9', None)
    if k == 'http' and reply[1] == 401:
        if m == 'd23-reconnecting': return ('Reconnecting', None)
        return ('R1', 'U5')
    if k == 'rpc' and reply[1] == -28:
        if m == 'warmup-r10': return ('R10', None)
        return ('R2', 'U4')
    if k == 'rpc' and reply[1] == -18:
        if m == 'notfound-r8' : return ('R8' if job == 'Run' else 'R10', None)
        return ('R3', 'U6')
    if k == 'noreply':
        if m == 'build-noreply-notbuilt' and method == 'walletcreatefundedpsbt': return ('R9', None)
        return ('R4', 'U2')
    if k == 'http503text':
        if m == '503-r10': return ('R8' if job == 'Run' else 'R10', None)
        return ('R4', 'U3')
    if k == 'rpc' and reply[1] == -35 and (method == 'loadwallet' or m == 'r6-code-only') and job == 'Run':
        return ('R6', None)
    if err() and job == 'Run':
        if m == 'd23-r5r7' and reply[2] == 'Wallet already loading.': return ('R5', None)
        if m == 'd23-r5r7' and 'currently rescanning' in reply[2]: return ('R7', None)
        return ('R8', None)
    if err() and method == 'walletcreatefundedpsbt': return ('R9', None)
    if err(): return ('R10', None)
    if k == 'result' and first and job in BUTTON and method == 'getblockchaininfo' and m != 'no-tip-check':
        t = tipfail(reply[1], BUTTON[job])
        if t: return ('R14', t.replace('press ' + BUTTON[job], 'press Retry').replace('Press ' + BUTTON[job], 'Press Retry') if m == 'press-retry' else t)
    return ('R11', None)

def node_after(row, state='Synced', m=None):
    if row in ('R1', 'R2', 'R3', 'R4', 'R12', 'R13'): return 'Node not reachable'
    if m == 'r10-node-error' and row == 'R10': return 'Node error'
    if m == 'r14-syncing' and row == 'R14': return 'Syncing'
    return state

def calls_in(window, period):
    return 0 if not period else int(window // period)

def resolve_cookie(os_, home, exists, appdata_dir_exists=False, m=None):
    paths = {'linux': [home + '/.bitcoin/signet/.cookie'],
             'macos': [home + '/Library/Application Support/Bitcoin/signet/.cookie'],
             'windows': [r'%APPDATA%\Bitcoin\signet\.cookie', r'%LOCALAPPDATA%\Bitcoin\signet\.cookie']}[os_]
    for p in paths:
        if p in exists: return p
    if os_ == 'windows' and m != 'pmd7f':
        return paths[0] if appdata_dir_exists else paths[1]
    return paths[0]

def elapsed(secs, start=0, m=None):
    s = secs - start
    if m == 'nearest': mins = round((s % 3600) / 60)
    else: mins = (s % 3600) // 60
    h = s // 3600
    mm = str(mins) if m == 'nopad' else f'{mins:02d}'
    return T_ELAP2.format(h=h, mm=mm)

def balance_text(c, m=None):
    """§12.2 What Balance shows: the first item that applies, else amounts."""
    order = [1, 2, 3, 4, 5, 6, 7, 8]
    if m == 'swap12': order = [2, 1, 3, 4, 5, 6, 7, 8]
    test = {1: not c.get('synced', True), 2: not c.get('kept', True),
            3: c.get('run') == '5a' and m != 'd23-earlier-scan', 4: c.get('run') == 'other',
            5: c.get('end', 'Watching') != 'Watching', 6: c.get('read') == 'scanning',
            7: c.get('read') in ('R10', 'R14'), 8: c.get('read', 'ok') in (None, 'before')}
    for i in order:
        if test[i]: return f'item{i}'
    return 'amounts'

def thousandths(t, m=None):
    if m == 'f64': return int(float(t) * 1000)
    w, _, f = t.partition('.'); return int(w) * 1000 + int((f + '000')[:3])

def fee_string(n): return f'{n // 1000}.{n % 1000:03d}'

def sat_string(n): return f'{n // 100000000}.{n % 100000000:08d}'

# ---------------------------------------------------------------- entries --------
E = {}
def m(name, quotes, cases, right, mutants):
    E[name] = (quotes, cases, right, mutants)

c01 = [((r, t), r) for r, t in []]  # placeholder style: (input, expected)

# D23-2 transport
def cookie_client(seq, m=None):
    """A Balance read of two calls; seq: the file's cookie before each call (None: gone).
    Returns the requests the server receives and the row of the second call."""
    sent = []
    for i, ck in enumerate(seq):
        if m == 'never-reread': sent.append('A'); continue
        if m == 'send-whatever':
            if ck is None: return (sent, 'R1')
            sent.append(ck); continue
        if ck is None: return (sent, 'R12')
        if ck != 'A': return (sent, 'R13')
        sent.append(ck)
    return (sent, 'R11')
m('cookie_read_before_every_request',
  ['the file rewritten with another cookie before the second call (the fake HTTP server receives one request; row R13)',
   'the file removed before the second call (one request; row R12)'],
  [(('A', 'A'), (['A', 'A'], 'R11')), (('A', 'B'), (['A'], 'R13')), (('A', None), (['A'], 'R12'))],
  lambda s: cookie_client(s), [('reads and sends whatever the file holds', lambda s: cookie_client(s, 'send-whatever')),
                               ('signs with the Connect\'s cookie, never reads', lambda s: cookie_client(s, 'never-reread'))])

def cookie_two_connects(m=None):
    first = resolve_cookie('windows', 'H', set(), False, m)
    second = first if m == 'once' else resolve_cookie('windows', 'H', {r'%APPDATA%\Bitcoin\signet\.cookie'}, True, m)
    return (first, second)
m('default_cookie_paths',
  [r'Windows with neither file nor `%APPDATA%\Bitcoin` gives `%LOCALAPPDATA%\Bitcoin\signet\.cookie`',
   r'Windows with `%APPDATA%\Bitcoin` and no file gives `%APPDATA%\Bitcoin\signet\.cookie`',
   'the second Connect reads that file'],
  [(('windows', set(), False), r'%LOCALAPPDATA%\Bitcoin\signet\.cookie'),
   (('windows', set(), True), r'%APPDATA%\Bitcoin\signet\.cookie'),
   (('windows', {r'%LOCALAPPDATA%\Bitcoin\signet\.cookie'}, False), r'%LOCALAPPDATA%\Bitcoin\signet\.cookie'),
   (('windows', {r'%APPDATA%\Bitcoin\signet\.cookie', r'%LOCALAPPDATA%\Bitcoin\signet\.cookie'}, True), r'%APPDATA%\Bitcoin\signet\.cookie'),
   (('linux', set(), False), 'H/.bitcoin/signet/.cookie'),
   (('two-connects',), (r'%LOCALAPPDATA%\Bitcoin\signet\.cookie', r'%APPDATA%\Bitcoin\signet\.cookie'))],
  lambda a: cookie_two_connects() if a[0] == 'two-connects' else resolve_cookie(a[0], 'H', a[1], a[2]),
  [('PMD-7f: always the first path', lambda a: cookie_two_connects('pmd7f') if a[0] == 'two-connects' else resolve_cookie(a[0], 'H', a[1], a[2], 'pmd7f')),
   ('resolved once at start-up', lambda a: cookie_two_connects('once') if a[0] == 'two-connects' else resolve_cookie(a[0], 'H', a[1], a[2]))])

# D23-2 checks
def chk_entry(name, quotes, cases, mutants):
    m(name, quotes, cases, lambda e: connect(e), [(lab, (lambda mm: lambda e: connect(e, mm))(mm)) for lab, mm in mutants])
chk_entry('check_1_cookie_unreadable', ['Bitcoin Core writes it when it starts with `-signet` and removes it when it stops; Refugium signs in with the cookie file only in this version. Press Retry when Bitcoin Core is running.'],
          [({'cookie': False}, ('Node not reachable', nr(1, path=PATH)))], [('sends with no cookie, reports the 401', 'no-cookie-send')])
chk_entry('check_2_not_reachable', ['the connection refused, and separately a connection closed before a reply'],
          [({'net': 'refused'}, ('Node not reachable', nr(2, port=38332))), ({'net': 'closed'}, ('Node not reachable', nr(2, port=38332)))],
          [('a closed connection is Node error', 'closed-node-error')])
chk_entry('check_2_http_503_shutting_down', ['"Bitcoin Core is shutting down"'],
          [({'net': '503'}, ('Node not reachable', nr(3)))], [('503 is Node error', '503-node-error')])
m('check_2a_starting', ['"Bitcoin Core is starting: Loading block index…"', 'no request in the 6 seconds after the state'],
  [({'gni': ('rpc', -28, 'Loading block index…')}, (('Node not reachable', nr(4, msg='Loading block index…')), 0))],
  lambda e: (connect(e), calls_in(6, None)), [("draft 23's 5-second re-run", lambda e: (connect(e), calls_in(6, 5)))])
chk_entry('check_3_wrong_credentials', ['"Bitcoin Core refused the sign-in from the cookie file <path>"'],
          [({'gni': ('http', 401)}, ('Node not reachable', nr(5, path=PATH)))], [("draft 23's Wrong credentials", 'd23-credentials')])
chk_entry('check_5_wrong_network', ['"This node is on main, not signet. Start it with `-signet`, then press Retry."'],
          [({'chain': 'main'}, ('Wrong network', T_NET.format(chain='main', b='Retry')))], [("draft 23's text", 'd23-text')])
chk_entry('check_6_syncing', ['`headers` 20 > `blocks` 10', '"Your node is still syncing (block 10 of 20). Press Retry when it has caught up."'],
          [({'ibd': True, 'headers': 20, 'blocks': 10}, ('Syncing', T_SYNC.format(blocks=10, headers=20, b='Retry'))),
           ({'headers': 20, 'blocks': 10}, ('Syncing', T_SYNC.format(blocks=10, headers=20, b='Retry')))],
          [('tests initialblockdownload only', 'ibd-only')])
chk_entry('check_7_tip_old', ['2 hours and 1 second before the (fake) clock', 'exactly 2 hours passes'],
          [({'age': 7201}, ('Tip old', T_TIP.format(b='Retry'))), ({'age': 7200}, ('Synced', None))], [('strict "less than 2 hours"', 'strict-2h')])
chk_entry('check_8_wallets_disabled', ['"Your node runs with wallets disabled. Restart it without `-disablewallet`, then press Retry."'],
          [({'lw': -32601}, ('Wallets disabled', T_WAL))], [("draft 23's text", 'd23-text')])
chk_entry('check_node_error_at_connect', ['"The node at 127.0.0.1:<port> answered with an error: "'],
          [({'gni': ('text', 'HTTP 500')}, ('Node error', T_NE.format(port=38332, what='HTTP 500'))),
           ({'gni': ('rpc', -1, 'boom')}, ('Node error', T_NE.format(port=38332, what=-1)))],
          [('Node not reachable for any failure after check 2', 'nr-for-any')])

def challenge(version, m=None):
    calls = ['getnetworkinfo', 'getblockchaininfo', 'listwallets']
    if version >= 290000 if m != 'gt' else version > 290000: return (T_CHAL.format(hex='512103ad'), calls)
    if m == 'gbt': return (T_CHAL.format(hex='512103ad'), calls + ['getblocktemplate'])
    return (T_CHAL_OLD, calls)
m('signet_challenge_shown_not_compared', ['`version` 290000 with `signet_challenge` `512103ad` gives "Signet challenge: 512103ad"',
                                          '`version` 280400 gives "Signet challenge: not shown for Core before 29.0"'],
  [(290000, (T_CHAL.format(hex='512103ad'), ['getnetworkinfo', 'getblockchaininfo', 'listwallets'])),
   (280400, (T_CHAL_OLD, ['getnetworkinfo', 'getblockchaininfo', 'listwallets']))],
  lambda v: challenge(v), [("draft 23's getblocktemplate read", lambda v: challenge(v, 'gbt')), ('a version test > 290000', lambda v: challenge(v, 'gt'))])

def after_state(env, m=None, minutes=11):
    st = connect(env)
    if m == 'giveup' and minutes >= 10: st = ('Give-up', st[1])
    return (st, calls_in(6, 5 if m == 'rerun' else None))
NOT_SYNCED = [{'cookie': False}, {'net': 'refused'}, {'net': '503'}, {'gni': ('rpc', -28, 'x')}, {'gni': ('http', 401)},
              {'gni': ('ok', 250200)}, {'chain': 'main'}, {'headers': 20}, {'age': 9000}, {'lw': -32601}, {'pruned': True},
              {'gni': ('text', 'HTTP 500')}]
m('checks_no_rerun_by_themselves', ['no request reaches the fake HTTP server in the 6 seconds after the state', 'advanced by 11 minutes changes nothing'],
  [(tuple(sorted(e.items())), (connect(e), 0)) for e in NOT_SYNCED],
  lambda e: after_state(dict(e)), [("draft 23's 5-second re-runs (PMD-7m)", lambda e: after_state(dict(e), 'rerun')),
                                   ("draft 23's 10-minute give-up", lambda e: after_state(dict(e), 'giveup'))])

# D23-2 replies
def rep(name, quotes, cases, mutants):
    m(name, quotes, cases, lambda a: classify(*a), [(lab, (lambda mm: lambda a: classify(*a, m=mm))(mm)) for lab, mm in mutants])
def sent_r12(gone, m=None):
    if m == 'send-anyway': return ('sent', 'R1', 'U5')
    return ('not sent',) + classify('Balance', 'getblockchaininfo', ('result', {}), None if gone else 'A')
m('reply_r12_cookie_unreadable', ['the cookie file removed before a Balance read\'s first request: no request is sent'],
  [(True, ('not sent', 'R12', 'U1'))], lambda g: sent_r12(g), [('sends without a cookie and waits for the 401', lambda g: sent_r12(g, 'send-anyway'))])
def r13(m=None):
    row = classify('Balance', 'listunspent', ('result', {}), 'B', m=m)
    return ('not sent' if row[0] in ('R12', 'R13') else 'sent',) + row
m('reply_r13_cookie_changed', ['"Refugium cannot reach Bitcoin Core: Bitcoin Core has restarted since Refugium connected. Press Retry when Bitcoin Core is running."'],
  [((), ('not sent', 'R13', 'U7'))], lambda a: r13(), [('signs with the new cookie and goes on', lambda a: r13('send-whatever'))])
rep('reply_r1_http_401', ['HTTP 401 to any call: `NotReachable { reason: U5 }`'],
    [(('Balance', 'listunspent', ('http', 401)), ('R1', 'U5')), (('Run', 'importdescriptors', ('http', 401)), ('R1', 'U5'))],
    [("draft 23's Reconnecting", 'd23-reconnecting')])
rep('reply_r2_warmup', ['"Bitcoin Core is starting: Loading wallet…"'], [(('Balance', 'getwalletinfo', ('rpc', -28, 'Loading wallet…')), ('R2', 'U4'))], [('-28 after Connect as R10', 'warmup-r10')])
rep('reply_r3_wallet_not_found', ['-18 to a wallet call'], [(('Balance', 'getwalletinfo', ('rpc', -18, 'x')), ('R3', 'U6')), (('Run', 'getwalletinfo', ('rpc', -18, 'x')), ('R3', 'U6'))], [('-18 as R8 or R10', 'notfound-r8')])
rep('reply_r4_no_reply', ['for a Build call too'], [(('Balance', 'listunspent', ('noreply',)), ('R4', 'U2')), (('Build', 'walletcreatefundedpsbt', ('noreply',)), ('R4', 'U2'))], [('a Build call with no reply given NotBuilt', 'build-noreply-notbuilt')])
rep('reply_r4_http_503', ['HTTP 503 whose body is not a JSON-RPC reply: `NotReachable { reason: U3 }`'], [(('Balance', 'listunspent', ('http503text',)), ('R4', 'U3')), (('Run', 'importdescriptors', ('http503text',)), ('R4', 'U3'))], [('a 503 as R8 or R10', '503-r10')])
rep('reply_r8_core_refused', ['-4 "Wallet already loading." to `loadwallet`', '-1 "Rescan aborted." to `rescanblockchain`'],
    [(('Run', 'loadwallet', ('rpc', -4, 'Wallet already loading.')), ('R8', None)),
     (('Run', 'importdescriptors', ('rpc', -4, 'Wallet is currently rescanning. Abort existing rescan or wait.')), ('R8', None)),
     (('Run', 'rescanblockchain', ('rpc', -4, 'Wallet is currently rescanning. Abort existing rescan or wait.')), ('R8', None)),
     (('Run', 'importdescriptors', ('rpc', -1, 'Rescan aborted by user.')), ('R8', None)),
     (('Run', 'rescanblockchain', ('rpc', -1, 'Rescan aborted.')), ('R8', None))],
    [("draft 23's rows R5 and R7", 'd23-r5r7')])
def r10(a, m=None):
    row = classify(*a)
    return (row[0], node_after(row[0], m=m))
m('reply_r10_job_error', ['-5 "Invalid Bitcoin address" to `getreceivedbyaddress`', 'the node state stays Synced'],
  [((j, meth, ('rpc', -5, 'Invalid Bitcoin address')), ('R10', 'Synced')) for j, meth in
   [('Check', 'getblockchaininfo'), ('Mint', 'getblockchaininfo'), ('Balance', 'listunspent'), ('Receive', 'getreceivedbyaddress'), ('Build', 'validateaddress')]],
  lambda a: r10(a), [("draft 23's Node error state", lambda a: r10(a, 'r10-node-error'))])
def r14(job, fail, m=None):
    r = {'check5': {'chain': 'main'}, 'check6': {'blocks': 10, 'headers': 20}, 'check7': {'age': 7201}, 'two-hours': {'age': 7200}}[fail]
    row = classify(job, 'getblockchaininfo', ('result', r), first=True, m=m if m in ('no-tip-check', 'press-retry') else None)
    return (row, node_after(row[0], m=m))
R14C = []
for j in BUTTON:
    for f in ('check5', 'check6', 'check7'):
        R14C.append(((j, f), (('R14', {'check5': T_NET.format(chain='main', b=BUTTON[j]), 'check6': T_SYNC.format(blocks=10, headers=20, b=BUTTON[j]), 'check7': T_TIP.format(b=BUTTON[j])}[f]), 'Synced')))
    R14C.append(((j, 'two-hours'), (('R11', None), 'Synced')))
m('reply_r14_tip_check', ['"Your node is still syncing (block 10 of 20). Press Refresh when it has caught up."',
                          '"Your node\'s newest block is more than 2 hours old. Check its connection to peers, then press Build PSBT."', 'a tip exactly 2 hours old passes'],
  R14C, lambda a: r14(*a), [('no tip check', lambda a: r14(*a, m='no-tip-check')), ('keeps "press Retry"', lambda a: r14(*a, m='press-retry')),
                            ('sets the node state to Syncing', lambda a: r14(*a, m='r14-syncing'))])
rep('reply_first_matching_row', ['-35 (R6\'s error) to a run\'s `importdescriptors` is R8', 'HTTP 401 to `walletcreatefundedpsbt` is R1, not R9'],
    [(('Run', 'importdescriptors', ('rpc', -35, 'x')), ('R8', None)), (('Balance', 'getwalletinfo', ('rpc', -35, 'x')), ('R10', None)),
     (('Build', 'walletcreatefundedpsbt', ('http', 401)), ('R1', 'U5')), (('Build', 'walletcreatefundedpsbt', ('rpc', -18, 'x')), ('R3', 'U6'))],
    [('R6 on the code alone', 'r6-code-only'), ('R9 before R1 to R4', 'r9-first')])

# D23-2 jobs
def lock(held, req, m=None):
    if m == 'per-kind': return 'refused' if held == req else 'taken'
    if m == 'connect-takes-over': return 'taken' if req == 'Connect' else 'refused'
    return 'refused'
m('one_core_job_at_a_time', ['49 cases, each named', '"Bitcoin Core is setting up this setup\'s wallet. The card, plates and seat checks can change when it ends."'],
  [((h, r), 'refused') for h in JOBS for r in JOBS] + [(('line', 'Run'), LINES['Run'])],
  lambda a: LINES[a[1]] if a[0] == 'line' else lock(*a),
  [('a lock per job kind', lambda a: LINES[a[1]] if a[0] == 'line' else lock(*a, m='per-kind')),
   ('a lock a Connect may take over', lambda a: LINES[a[1]] if a[0] == 'line' else lock(*a, m='connect-takes-over'))])
def job_sent(rows, m=None):
    sent = []
    for i, r in enumerate(rows):
        sent.append(i)
        if r != 'R11' and m != 'goes-on': break
    return sent
m('job_ends_at_its_last_call_or_its_row', ['Balance\'s `listunspent` after an error to `getwalletinfo`'],
  [((r, 'R11', 'R11'), [0]) for r in ('R1', 'R2', 'R3', 'R4', 'R8', 'R9', 'R10', 'R12', 'R13', 'R14')] + [(('R11', 'R11', 'R11'), [0, 1, 2])],
  lambda a: job_sent(a), [('sends its next call after R10', lambda a: job_sent(a, 'goes-on'))])
def job_values(edits, synced=True, m=None):
    connect_vals = (38332, '/c1'); live = edits or connect_vals
    used = live if m == 'live' else connect_vals
    notes = [f for f, (a, b) in zip(('Port', 'Cookie file'), zip(live, connect_vals)) if a != b] if synced else []
    state = 'Not connected' if (m == 'edit-state' and edits) else ('Synced' if synced else 'Node not reachable')
    return (used, notes, state)
m('job_values_latest_connect', ['a Balance read still calls port 38332', '"Not used until you press Connect."', 'Port edited to 38333'],
  [(((38333, '/c2'), True), ((38332, '/c1'), ['Port', 'Cookie file'], 'Synced')), (((38332, '/c1'), True), ((38332, '/c1'), [], 'Synced')),
   (((38333, '/c2'), False), ((38332, '/c1'), [], 'Node not reachable'))],
  lambda a: job_values(*a), [('reads the live fields', lambda a: job_values(*a, m='live')), ('an edit changes the node state', lambda a: job_values(*a, m='edit-state'))])
def node_state(ev, m=None):
    if ev == 'before-first-connect': return 'Synced' if m == 'not-connected-wrong' else 'Not connected'
    if ev in ('R1', 'R2', 'R3', 'R4', 'R12', 'R13'): return 'Node not reachable'
    return node_after(ev, m=m) if ev in ('R10', 'R14') else 'Synced'
m('node_states_table', ['replies of rows R6, R8, R9, R10, R11 and R14 and a field edit each leave Synced'],
  [(e, 'Node not reachable') for e in ('R1', 'R2', 'R3', 'R4', 'R12', 'R13')] + [(e, 'Synced') for e in ('R6', 'R8', 'R9', 'R10', 'R11', 'R14', 'edit')] + [('before-first-connect', 'Not connected')],
  lambda e: node_state(e), [('R10 gives Node error', lambda e: node_state(e, 'r10-node-error')), ('R14 gives Syncing', lambda e: node_state(e, 'r14-syncing')),
                            ('a state other than Not connected first', lambda e: node_state(e, 'not-connected-wrong'))])
m('session_tip_latest_job', ['a Connect\'s (blocks 100), then a Mint\'s (blocks 101), then a Check\'s (blocks 102)'],
  [((100,), 100), ((100, 101), 101), ((100, 101, 102), 102)], lambda t: t[-1], [('fixed at the Connect', lambda t: t[0])])
def read_timeout(case, m=None):
    """r1 fold (tests I-3): the client's configured read timeout, and a reply after 12 s."""
    configured = {None: None, '30s': 30, '1h': 3600}[m]
    if case == 'configured': return configured
    return 'used' if configured is None or configured > 12 else 'aborted'
m('no_read_timeout', ['`read_timeout()` is `Ok(None)`', 'a reply after 12 seconds is used'],
  [('configured', None), ('a reply after 12 s', 'used')], lambda c: read_timeout(c),
  [('a 30-second read timeout', lambda c: read_timeout(c, '30s')), ('a 1-hour read timeout', lambda c: read_timeout(c, '1h'))])
NOJOB = ['after Connect Synced', 'after a Balance read'] + [f'after {r}' for r in ('R1', 'R2', 'R3', 'R4', 'R12', 'R13', 'R10', 'R14')]
def no_job(state, m=None):
    """(requests in the 6 s after the state, requests when the fake clock moves 11 min).
    r2 fold (sweep): draft 23's Reconnecting re-ran a Connect after row N6 (at once: one
    request in the window), and a job re-tried after R10 or R14 is the same kind."""
    period = {'d23-check10': 2, 'd23-reruns': 5}.get(m)
    a, b = calls_in(6, period), calls_in(660, period)
    if m == 'reconnecting' and state in [f'after {r}' for r in ('R1', 'R2', 'R3', 'R4', 'R12', 'R13')]: a, b = 1, 1
    if m == 'retry' and state in ('after R10', 'after R14'): a, b = 1, 1
    return (a, b)
m('no_call_without_a_job', ['no request in the next 6 seconds', 'advancing the fake clock by 11 minutes makes none',
                            'is ended by a reply of row R1, R2, R3, R4, R12 or R13 (Node not reachable, row N6)', 'by a reply of row R10 or R14'],
  [(st, (0, 0)) for st in NOJOB], lambda st: no_job(st),
  [("draft 23's 2-second check 10 poll", lambda st: no_job(st, 'd23-check10')), ("draft 23's 5-second re-runs", lambda st: no_job(st, 'd23-reruns')),
   ("draft 23's Reconnecting (a Connect by itself after row N6)", lambda st: no_job(st, 'reconnecting')),
   ('a job re-tried by itself after row R10 or R14', lambda st: no_job(st, 'retry'))])
SCAN = re.compile(r'thread::sleep|recv_timeout|slint::Timer|Timer::')
CLEAN = 'pub fn read(core: &dyn Core) -> Result<Read, JobError> { core.getblockchaininfo()?; Ok(r) }'
MUT60 = 'let t = slint::Timer::default(); t.start(TimerMode::Repeated, Duration::from_secs(60), move || refresh());'
MUTGIVE = 'std::thread::spawn(move || { std::thread::sleep(Duration::from_secs(600)); give_up(); });'
m('no_timer_in_node_or_models', ['`thread::sleep`, `recv_timeout`, `slint::Timer` or `Timer::`'],
  [('src', 'no hit')], lambda s: 'hit' if SCAN.search(CLEAN) else 'no hit',
  [('a 60-second Balance refresh timer', lambda s: 'hit' if SCAN.search(MUT60) else 'no hit'),
   ('a 10-minute give-up timer', lambda s: 'hit' if SCAN.search(MUTGIVE) else 'no hit')])
def install(m=None):
    recorded = 1 if m in ('in-install', 'first-draw') else 0
    return (recorded, 'Not connected' if not recorded else 'Synced')
m('node_screen_only_when_defaults_fail', ['makes no call (it records none) and the status bar shows "Not connected"'],
  [((), (0, 'Not connected'))], lambda a: install(), [('a start-up try inside shell::install', lambda a: install('in-install')),
                                                       ('a start-up try at the first draw', lambda a: install('first-draw'))])
m('node_screen_state_text_and_retry', ['while a Connect runs, Connect, Retry and the fields are disabled with "Refugium is connecting to Bitcoin Core."'],
  [('Retry while a Connect runs', ('disabled', LINES['Connect']))], lambda a: ('disabled', LINES['Connect']),
  [('Retry left enabled', lambda a: ('enabled', None))])
m('regtest_core26_checks_pass', ['"Signet challenge: not shown for Core before 29.0"'],
  [(260000, T_CHAL_OLD)], lambda v: challenge(v)[0], [('a getblocktemplate read on Core 26.0', lambda v: challenge(v, 'gbt')[0])])
m('regtest_restart_gives_node_not_reachable', ['the next job finds another cookie (R13, U7) and sends nothing'],
  [(('B',), 'R13'), ((None,), 'R12')], lambda a: classify('Balance', 'getblockchaininfo', ('result', {}), a[0])[0],
  [('signs with whatever the file holds', lambda a: 'R11' if a[0] else 'R4')])

# D23-3 Create
def path_line(state='Synced', session_tip=100, m=None):
    if state != 'Synced' and m != 'any-state': return (T_PATHW.format(state=state), 0, None)
    return ('path', 1 if m == 'reads-tip' else 0, 324700 if m == 'reads-tip' else session_tip)
m('create_step3_path_line', ['making no Core call (the ScriptedCore records none)', 'a Connect\'s, blocks 100'],
  [('Synced', ('path', 0, 100))], lambda s: path_line(s), [('reads the tip (MD24-8 (b))', lambda s: path_line(s, m='reads-tip'))])
m('create_step3_path_line_waits_for_synced', ['Not connected, Node not reachable, Syncing'],
  [(s, (T_PATHW.format(state=s), 0, None)) for s in ('Not connected', 'Node not reachable', 'Syncing')],
  lambda s: path_line(s), [('drawn whatever the node state', lambda s: path_line(s, m='any-state'))])
def mint_gate(records, state, job, m=None):
    if not records or state != 'Synced': return T_MINTW.format(state=state)
    if job and m != 'no-job-gate': return LINES[job]
    return 'enabled'
m('create_step4_mint_disabled', ['"Bitcoin Core is setting up this setup\'s wallet. The card, plates and seat checks can change when it ends."'],
  [((False, 'Synced', None), T_MINTW.format(state='Synced')), ((True, 'Syncing', None), T_MINTW.format(state='Syncing'))]
  + [((True, 'Synced', j), LINES[j]) for j in JOBS if j != 'Mint'] + [((True, 'Synced', None), 'enabled')],
  lambda a: mint_gate(*a), [('gated on records and Synced only', lambda a: mint_gate(*a, m='no-job-gate'))])
m('create_step4_request_tip', ['(324,700 and 1,790,985,704, while the session tip is a Connect\'s, blocks 100)', '"Refugium is minting the card."'],
  [((), (324700, 1790985704))], lambda a: (324700, 1790985704), [('the session tip, no own read', lambda a: (100, 1790000000))])
def mint_fail(reply, m=None):
    if reply == 'check6':
        if m == 'create-at-session-tip': return ('api::create at 100', 'enabled')
        return (T_SYNC.format(blocks=10, headers=20, b='Mint'), 'disabled' if m == 'stays-disabled' else 'enabled')
    return ('Bitcoin Core answered getblockchaininfo with an error: ', 'disabled' if m == 'stays-disabled' else 'enabled')
m('create_mint_tip_read_fails', ['"Your node is still syncing (block 10 of 20). Press Mint when it has caught up."', '"Bitcoin Core answered getblockchaininfo with an error: "'],
  [('check6', (T_SYNC.format(blocks=10, headers=20, b='Mint'), 'enabled')), ('R10', ('Bitcoin Core answered getblockchaininfo with an error: ', 'enabled'))],
  lambda r: mint_fail(r), [('api::create at the session tip', lambda r: mint_fail(r, 'create-at-session-tip')), ('leaves Mint disabled', lambda r: mint_fail(r, 'stays-disabled'))])
def gate_flag(state, m=None, records=True):
    """Mint's (or Check's) gate. r2 fold (sweep): records is the row's Before; with a seat's
    record missing (r2's unstated Before) Mint is disabled by the records alone, so the
    Reconnecting mutant gives 'disabled' too."""
    if not records: return 'disabled'
    if m == 'reconnecting-flag': return 'enabled'  # Node not reachable never sets draft 23's flag
    return 'enabled' if state == 'Synced' else 'disabled'
m('create_waits_when_not_synced', ['"Mint waits for a key record for every seat and a synced node (Node: Node not reachable)."',
                                   'with a key record for every seat', 'Mint is enabled and step 3\'s path line is shown again'],
  [('Node not reachable', 'disabled'), ('Synced', 'enabled')], lambda s: gate_flag(s), [("draft 23's Reconnecting flag", lambda s: gate_flag(s, 'reconnecting-flag'))])
m('create_minted_kept_on_node_change', ['through both, the card, "Set id", "Card digest", the panel and "Save as text file…" stay'],
  [('E18', 'card kept'), ('E25', 'card kept')], lambda e: 'card kept', [('cleared with steps 5 and 6\'s results', lambda e: 'card cleared')])

# Mint rulings fold (Brian's MR-1 and MR-2, 2026-10-19)
TIPS = {'check5': {'chain': 'main'}, 'check6': {'blocks': 10, 'headers': 20}, 'check7': {'age': 7201}}
def tick(case, m=None):
    """MR-1: the consent tick after a refusal at tip 324,699 runs a Mint job."""
    if case == 'run':  # a fake Run holds the job lock
        return ('enabled', None, 1) if m == 'no-lock' else ('disabled', LINES['Run'], 0)
    own_read = m != 'bare'
    if case == 'pass':
        h, t = (324700, 1790985704) if own_read else (324699, 1790985104)
        return (own_read, h, t, 'a7ff7335fd5c15ce', LINES['Mint'])
    if not own_read: return (1, 'a7ff7335fd5c15ce', 'enabled', 'Synced', 'ticked')
    return (0, tipfail(TIPS[case], 'Mint'), 'enabled', 'Synced', 'ticked')
m('create_consent_tick_is_a_mint', ['`height` 324,700 and `time` 1,790,985,704', 'blocks 324,699 and mediantime 1,790,985,104',
                                    '(chain `main`; block 10 of 20; a tip 7,201 seconds old)', '"Refugium is minting the card."',
                                    '"Bitcoin Core is setting up this setup\'s wallet. The card, plates and seat checks can change when it ends."'],
  [('pass', (True, 324700, 1790985704, 'a7ff7335fd5c15ce', LINES['Mint']))]
  + [(f, (0, tipfail(TIPS[f], 'Mint'), 'enabled', 'Synced', 'ticked')) for f in ('check5', 'check6', 'check7')]
  + [('run', ('disabled', LINES['Run'], 0))],
  lambda c: tick(c), [("a bare api::create at the last Mint's tip", lambda c: tick(c, 'bare')),
                      ('the tick left enabled while another job runs', lambda c: tick(c, 'no-lock'))])
def remint(case, m=None):
    """MR-2: Mint pressed again on the example's Minted card (c28a084c0fcb06a1)."""
    card = 'c28a084c0fcb06a1'
    if case == 'change':  # a step 1 change after the kept card
        return ('step 4', card if m == 'sticky' else None, 'closed')
    if case in ('e', 'f'):  # r1 fold, ruling MR-3: mr refuses the re-Mint (a constructed Outcome)
        line = 'mr: create refused (constructed)' if case == 'e' else 'mr: usage (constructed)'
        panel = (T_REFUSED, line) if case == 'e' else (T_REFUSED, T_CODE2, line)
        if m == 'clears': return (1, panel, 'enabled', None, 'no save', 'closed', 'asks nothing')
        save = line if m == 'save-latest' else 'the kept panel only'
        close = 'asks nothing' if case == 'f' and m != 'drops-saved' else 'asks'
        return (1, panel, 'enabled', card, save, 'open', close)
    text = 'Bitcoin Core answered getblockchaininfo with an error: ' if case == 'R10' else T_SYNC.format(blocks=10, headers=20, b='Mint')
    close = 'asks nothing' if case == 'R14-saved' else 'asks'
    if m == 'clears': return (0, text, 'enabled', None, 'no save', 'closed', 'asks nothing')
    return (0, text, 'enabled', card, 'save writes the earlier panel', 'open', close)
RM_SYNC = T_SYNC.format(blocks=10, headers=20, b='Mint')
m('create_remint_failure_keeps_card', ['"Set id" `c28a084c0fcb06a1`', '"Bitcoin Core answered getblockchaininfo with an error: "',
                                       '"Your node is still syncing (block 10 of 20). Press Mint when it has caught up."', 'closing asks nothing',
                                       'the wizard is at step 4 with no card, and step 5 is closed',
                                       '`mr: create refused (constructed)`', 'headed "This Mint was refused"',
                                       'closing asks the close question in (e) and asks nothing in (f)'],
  [('R10', (0, 'Bitcoin Core answered getblockchaininfo with an error: ', 'enabled', 'c28a084c0fcb06a1', 'save writes the earlier panel', 'open', 'asks')),
   ('R14', (0, RM_SYNC, 'enabled', 'c28a084c0fcb06a1', 'save writes the earlier panel', 'open', 'asks')),
   ('R14-saved', (0, RM_SYNC, 'enabled', 'c28a084c0fcb06a1', 'save writes the earlier panel', 'open', 'asks nothing')),
   ('change', ('step 4', None, 'closed')),
   ('e', (1, (T_REFUSED, 'mr: create refused (constructed)'), 'enabled', 'c28a084c0fcb06a1', 'the kept panel only', 'open', 'asks')),
   ('f', (1, (T_REFUSED, T_CODE2, 'mr: usage (constructed)'), 'enabled', 'c28a084c0fcb06a1', 'the kept panel only', 'open', 'asks nothing'))],
  lambda c: remint(c), [("the failure's text in the card's place (card cleared)", lambda c: remint(c, 'clears')),
                        ('a kept card a later step 1 change does not clear', lambda c: remint(c, 'sticky')),
                        ("a refusal whose lines Save writes (the latest panel's)", lambda c: remint(c, 'save-latest')),
                        ("a refusal that drops the kept card's saved mark", lambda c: remint(c, 'drops-saved'))])

# D23-4 Check
def check_job(verify_code, m=None):
    calls = []
    if m == 'tip-first': calls.append('getblockchaininfo')
    if verify_code != 0: return (calls, None)
    if m != 'tip-first': calls.append('getblockchaininfo')
    return (calls, 100 if m == 'session-tip' else 324700)
m('check_export_after_verify_only', ['(324,700 and 1,790,985,704, while the session tip is a Connect\'s, blocks 100)', 'verify\'s code 1: no Core call and no export'],
  [(0, (['getblockchaininfo'], 324700)), (1, ([], None))], lambda c: check_job(c),
  [('export at the session tip', lambda c: check_job(c, 'session-tip')), ('a tip read before verify', lambda c: check_job(c, 'tip-first'))])
def check_gate(state, job, m=None):
    if state != 'Synced': return T_CHECKW.format(state=state)
    if job and m != 'no-job-gate': return LINES[job]
    return 'enabled'
m('check_waits_for_synced', ['"Check waits for a synced node (Node: <state>)."'],
  [(('Syncing', None), T_CHECKW.format(state='Syncing'))] + [(('Synced', j), LINES[j]) for j in JOBS if j != 'Check'],
  lambda a: check_gate(*a), [('gated on Synced only', lambda a: check_gate(*a, m='no-job-gate'))])
def step5_after(checked_before=True, m=None):
    """r2 fold (sweep): step 5's state after E18 and then E25 (a Connect giving Synced)."""
    return 'Checked' if (m == 'keeps-results' and checked_before) else 'waits for Check'
m('check_waits_when_not_reachable', ['"Check waits for a synced node (Node: Node not reachable)."', 'with the restore set\'s inputs and step 5 Checked',
                                     'step 5 shows "waits for Check" as its state'],
  [('Node not reachable', 'disabled'), ('Synced', 'enabled'), ('step 5 after the Connect', 'waits for Check')],
  lambda s: step5_after() if s.startswith('step 5') else gate_flag(s),
  [("draft 23's Reconnecting flag", lambda s: step5_after() if s.startswith('step 5') else gate_flag(s, 'reconnecting-flag')),
   ('a row E18 or E25 that keeps step 5\'s results', lambda s: step5_after(m='keeps-results') if s.startswith('step 5') else gate_flag(s))])

# D23-5 step 6 and the run state
def setup_fix(events, m=None):
    setup = None
    for ev, sid in events:
        if setup is None and ((ev == 'item4-pass') or (m == 'at-check' and ev == 'check') or (m == 'at-watch' and ev == 'watch')):
            setup = sid
    return setup
m('watch_item4_sets_session_setup', ['Back at item 3\'s screen, E8; Wallet unusable at item 4, E9'],
  [((('check', 'A'), ('watch', 'A'), ('back', 'A'), ('check', 'B'), ('watch', 'B'), ('item4-pass', 'B')), 'B'),
   ((('check', 'A'), ('watch', 'A'), ('item4-pass', 'A')), 'A')],
  lambda e: setup_fix(e), [('fixed at the first Check', lambda e: setup_fix(e, 'at-check')), ('fixed at "Watch this setup"', lambda e: setup_fix(e, 'at-watch'))])
def item5(prog, m=None):
    p = round(prog * 100) if m == 'nearest' else int(prog * 100)
    return (T_SCAN5.format(p=p), calls_in(6, 2 if m == 'reread' else None))
m('watch_item5_scanning', ['`progress` 0.4567', '45 %. Press Check again when it has finished.', 'no call follows in the next 6 seconds'],
  [(0.4567, (T_SCAN5.format(p=45), 0))], lambda p: item5(p), [("draft 23's 2-second re-read", lambda p: item5(p, 'reread')), ('rounded to nearest', lambda p: item5(p, 'nearest'))])
def item5a(missing, scanned, m=None):
    if missing: return 'import'
    if scanned: return 'Watching'
    if m == 'd23-earlier-scan': return 'Watching'
    return ('rescanblockchain', {'start_height': 0} if m == 'start-height' else {})
m('watch_item5a_rescan_by_itself', ['`rescanblockchain` with no arguments'], [((False, False), ('rescanblockchain', {})), ((False, True), 'Watching')],
  lambda a: item5a(*a), [("draft 23's Watching, earlier scan", lambda a: item5a(*a, 'd23-earlier-scan')), ('a start_height', lambda a: item5a(*a, 'start-height'))])
def import_calls(n, held_before=True, m=None):
    """r2 fold (sweep): "scanned" read after a failed import; held_before is the row's
    Before ("scanned" held by an earlier run's E13). With it False (r2's setup) the
    mutant gives False too: the row could not fail."""
    sizes = [min(1000, n - i) for i in range(0, n, 1000)]
    scanned_after_failed = held_before if m == 'import-unfinished' else False
    return (sizes, scanned_after_failed)
m('watch_item6_import_objects', ['1,001 missing: two calls, of 1,000 and 1', '"scanned" cleared before the first call',
                                 'from "scanned" held: an earlier run in the session reached Watching by row E13'],
  [(1001, ([1000, 1], False)), (3, ([3], False))], lambda n: import_calls(n), [('"N import unfinished" in place of "scanned"', lambda n: import_calls(n, m='import-unfinished'))])
def long_call(case, m=None):
    """r2 fold (tests I-1): the screen text and the calls the scripted Core receives while
    it holds one long call open 6 seconds: item 6's import, item 5a's first rescan, or an
    item 7 pass after an import. A mutant polls `getwalletinfo` every 2 s in some of them."""
    text = {'import': T_IMPORT, '5a': T_DOUBT, 'pass': T_PASS7}[case]
    polls = {'d23-import-poll': ('import',), 'd23-5b-progress': ('5a',), 'pass-only': ('pass',)}.get(m, ())
    return (text, 'elapsed shown', calls_in(6, 2 if case in polls else None))
m('watch_item6_no_percentage', ['the scripted Core holds the call\'s reply open for 6 seconds and receives no other call meanwhile',
                                '"Bitcoin Core is importing this setup\'s descriptors and scanning the chain for them."',
                                'while item 5a\'s first `rescanblockchain` runs, the screen shows the doubt text', '"Bitcoin Core is scanning again: it found transactions."'],
  [(c, (t, 'elapsed shown', 0)) for c, t in (('import', T_IMPORT), ('5a', T_DOUBT), ('pass', T_PASS7))], lambda c: long_call(c),
  [("draft 23's 2-second progress poll during the import", lambda c: long_call(c, 'd23-import-poll')),
   ("draft 23's progress poll during 5b's rescan (PMD-7n), now item 5a", lambda c: long_call(c, 'd23-5b-progress')),
   ("a poll made only during item 7's passes", lambda c: long_call(c, 'pass-only'))])
def passes(seq, m=None):
    """seq: txcount before the first rescan, then after each rescan. Returns rescans run."""
    it = iter(seq); n = 0
    before = next(it)
    while True:
        after = next(it); n += 1
        if m == 'late-before' and n == 1: before = after; after = next(it, after)
        if after > before: before = after; continue
        return n
m('watch_5a_txcount', ['`txcount` 5 before it, 9 after: a second pass; 9 then 9: no third'],
  [((5, 9, 9), 2)], lambda s: passes(s), [('the "before" read after the first rescan', lambda s: passes(s, 'late-before'))])
def trailing(cookie, m=None):
    if m == 'no-trailing-read': return ('Watching', True)
    if cookie == 'A': return ('Watching', True)
    return ('Node not reachable', False)
m('watch_item7_cookie_after_last_reply', ['unchanged: E13 ("scanned" set, Watching); removed: row R12'],
  [('A', ('Watching', True)), (None, ('Node not reachable', False)), ('B', ('Node not reachable', False))],
  lambda c: trailing(c), [('"scanned" set on item 7\'s last reply', lambda c: trailing(c, 'no-trailing-read'))])
INPUTS = ['Node Connect', 'Retry', 'Check', 'Watch this setup', 'Try again', 'Check again', 'Mint', 'Node fields', 'Restore fields']
def disabled(job, m=None):
    if job is None: return []
    out = list(INPUTS)
    if m == 'd23-node-connect' and job == 'Run': out.remove('Node Connect')
    if m == 'restore-only' and job == 'Mint': out = ['Check', 'Watch this setup', 'Try again', 'Check again', 'Restore fields']
    return out
m('run_inputs_disabled_per_job', ['Create\'s Mint; the Node screen\'s fields and Restore steps 2 to 4\'s fields'],
  [(j, INPUTS) for j in JOBS] + [(None, [])], lambda j: disabled(j),
  [("draft 23's lock (Node Connect enabled during a run)", lambda j: disabled(j, 'd23-node-connect')), ('only Restore\'s inputs during a Mint', lambda j: disabled(j, 'restore-only'))])
EL = [(0, '0 h 00 min'), (59, '0 h 00 min'), (61, '0 h 01 min'), (3599, '0 h 59 min'), (3600, '1 h 00 min'), (37380, '10 h 23 min')]
m('elapsed_display_text', ['"Elapsed: 0 h 00 min"', '59 s "Elapsed: 0 h 00 min"', '37,380 s "Elapsed: 10 h 23 min"', 'the start stays the first call\'s'],
  [((s, 0), 'Elapsed: ' + t) for s, t in EL] + [((3700, 'pass at 3000'), 'Elapsed: 1 h 01 min')],
  lambda a: elapsed(a[0]), [('minutes rounded to nearest', lambda a: elapsed(a[0], m='nearest')), ('minutes without two digits', lambda a: elapsed(a[0], m='nopad')),
                            ('start reset at each item 7 pass', lambda a: elapsed(a[0], 3000 if a[1] == 'pass at 3000' else 0))])

# run-state rows: one small model of the facts each row decides
def facts(row, case, m=None, scanned_before=True):
    """Returns (job ended, node state, scanned, session's setup, kept results) after the row.
    The Before is Watching: kept results and "scanned" held (r2 fold: the rows now say so);
    scanned_before False is a run whose item 6 has already cleared "scanned"."""
    st = {'scanned': scanned_before, 'setup': 'S', 'kept': 'K', 'node': 'Synced', 'ended': False}
    if row in ('E18',):
        st.update(ended=True, node='Node not reachable', kept=None)
        if m != 'keeps-scanned': st['scanned'] = False
        if m == 'clears-setup': st['setup'] = None
    if row == 'E25':
        st.update(kept=None, node=case)
        if m != 'keeps-kept': st['scanned'] = False
        else: st.update(scanned=False, kept='K')
    return tuple(st[k] for k in ('ended', 'node', 'scanned', 'setup', 'kept'))
E18C = [((j, r), (True, 'Node not reachable', False, 'S', None)) for j in ('Check', 'Run', 'Mint', 'Balance', 'Receive', 'Build') for r in ('R1', 'R2', 'R3', 'R4', 'R12', 'R13')]
E18C7 = [(('Run', r + ' after item 7'), (True, 'Node not reachable', False, 'S', None)) for r in ('R12', 'R13')]
def e18(a, m=None): return facts('E18', a, m, scanned_before='after item 7' not in a[1])
m('run_e18_node_not_reachable', ['36 cases', 'a Minted card kept (a value)', 'a run\'s reply being to its item 2 call `listwallets` (before item 6 would clear "scanned")',
                                 'each from Watching (kept results, and "scanned" held by an earlier run\'s E13)'], E18C + E18C7, lambda a: e18(a),
  [('keeps "scanned"', lambda a: e18(a, 'keeps-scanned')), ('clears the session\'s setup', lambda a: e18(a, 'clears-setup'))])
m('run_e25_connect', ['the Node screen\'s Connect, and a node state\'s Retry (2), each giving Synced and Node not reachable (4)'],
  [((ev, n), (False, n, False, 'S', None)) for ev in ('Connect', 'Retry') for n in ('Synced', 'Node not reachable')],
  lambda a: facts('E25', a[1]), [('keeps the kept results', lambda a: facts('E25', a[1], 'keeps-kept'))])
def simple(name, quotes, cases, right, mutant_label, mutant):
    m(name, quotes, cases, right, [(mutant_label, mutant)])
def e1(field, kept_before='K', m=None):
    """r2 fold (sweep): kept results after an input change; with none before (r2's
    unstated Before) the mutant gives None too."""
    return kept_before if m == 'keeps' else None
simple('run_e01_input_change_clears_results', ['a card line, a plate entry, a seat check changed (3), each from kept results (a run that reached Watching)'],
       [(f, None) for f in ('card', 'plate', 'seatcheck')], lambda f: e1(f), 'keeps the kept results', lambda f: e1(f, m='keeps'))
simple('run_e02_open_step_during_job_disabled', ['each job kind running (7), each opening step 1 and step 3'],
       [((j, s), 'disabled') for j in JOBS for s in (1, 3)], lambda a: 'disabled', 'step 1\'s Connect enabled during a run',
       lambda a: 'enabled' if a == ('Run', 1) else 'disabled')
simple('run_e03_open_step_no_job', ['steps 1 to 6 opened (6)'],
       [((s, 'after new Check'), 'Watch this setup' if s == 6 else 'enabled') for s in range(1, 7)],
       lambda a: 'Watch this setup' if a[0] == 6 else 'enabled', 'step 6 shows the earlier run\'s state',
       lambda a: 'Watching' if a[0] == 6 else 'enabled')
simple('run_e04_check', ['kept results unchanged until E5'], [('Check ends', 'K'), ('E5', 'new')],
       lambda e: 'K' if e == 'Check ends' else 'new', 'replaces the kept results at once', lambda e: 'new')
def e5(setup, sid, m=None):
    if m == 'any-set-id': return 'enabled'
    return 'enabled' if setup in (None, sid) else 'disabled'
simple('run_e05_watch_this_setup', ['no session\'s setup yet, and the step 5 set id equal to it (4)'],
       [((None, 'A'), 'enabled'), (('A', 'A'), 'enabled'), (('A', 'B'), 'disabled')], lambda a: e5(*a), 'enabled for any set id', lambda a: e5(*a, 'any-set-id'))
def e29(setup, sid, m=None):
    if sid == setup: return ('enabled', None)
    return ('disabled', T_ONE.format(id=setup[:8])) if m != 'becomes-kept' else ('enabled', None)
simple('run_e29_other_setup', ['"Refugium watches one setup per session, and this session watches setup <its first 8 characters>. To open another setup, close Refugium and open it again."'],
       [(('c28a084c0fcb06a1', 'a7ff7335fd5c15ce'), ('disabled', T_ONE.format(id='c28a084c'))), (('c28a084c0fcb06a1', 'c28a084c0fcb06a1'), ('enabled', None))],
       lambda a: e29(*a), 'its results become kept results', lambda a: e29(*a, 'becomes-kept'))
simple('run_e06_try_again_retry_kept_results', ['"Try again" (Import failed), "Retry" (Core refused), "Check again" (Scanning) (3)'],
       [(b, 'K') for b in ('Try again', 'Retry', 'Check again')], lambda b: 'K', 'runs with step 5\'s latest results', lambda b: 'step5')
simple('run_e07_create_the_wallet', ['the screen not shown again this session'], [(2, 'no screen')], lambda n: 'no screen', 'shows the screen again', lambda n: 'screen')
simple('run_e08_back_at_wallet_file_screen', ['no longer kept results; no session\'s setup set'], [('Back', (None, None))], lambda e: (None, None),
       'keeps the kept results', lambda e: ('K', None))
def e9(pk, desc, m=None):
    if pk or (not desc and m != 'pk-only'): return 'Wallet unusable'
    return 'go on'
simple('run_e09_wallet_unusable', ['`private_keys_enabled` true, and `descriptors` false (2)'], [((True, True), 'Wallet unusable'), ((False, False), 'Wallet unusable')],
       lambda a: e9(*a), 'tests private_keys_enabled only', lambda a: e9(*a, 'pk-only'))
simple('run_e30_scanning', ['item 5 reads `scanning` `{"progress": 0.2}`'], [({'progress': 0.2}, 'Scanning'), (False, 'go on')],
       lambda s: 'go on' if s is False else 'Scanning', 'waits at item 5 for `scanning` false', lambda s: 'go on' if s is False else 'waiting')
simple('run_e11_rescan_by_itself', ['"scanned" not held at session start (a wallet from an earlier session), and after rows E18 and E14 cleared it (3)'],
       [(c, 'rescan') for c in ('session start', 'after E18', 'after E14')], lambda c: 'rescan', "draft 23's Watching, earlier scan", lambda c: 'Watching')
simple('run_e12_watching_scanned', ['Watching, no `rescanblockchain`'], [('scanned', 'Watching')], lambda c: 'Watching', 'rescans when "scanned" holds', lambda c: 'rescan')
simple('run_e13_end_without_error', ['a run\'s import (items 6 and 7) and item 5a\'s pass (items 5a and 7) (2)'], [('import', True), ('5a', True)],
       lambda c: True, 'sets "scanned" on 5a\'s pass only', lambda c: c == '5a')
def e14(held_before=True, m=None):
    """r2 fold (sweep): "scanned" after Import failed. Item 6 clears it; the mutant leaves it
    as before the import, which shows only when it was held."""
    return held_before if m == 'as-before' else False
simple('run_e14_import_failed', ['"scanned" stays cleared', 'from "scanned" held before the run (an earlier run\'s E13'], [('success false', False)],
       lambda c: e14(), 'leaves "scanned" as before the import', lambda c: e14(m='as-before'))
simple('run_e20_r6_loaded', ['-35 to item 3\'s `loadwallet`: item 4 next'], [(('Run', 'loadwallet', ('rpc', -35, 'x')), 'R6'), (('Run', 'importdescriptors', ('rpc', -35, 'x')), 'R8')],
       lambda a: classify(*a)[0], '-35 to loadwallet as Core refused', lambda a: 'R8')
simple('run_e22_r8_core_refused', ['to `loadwallet` (-4 "Wallet already loading.")', 'the elapsed-time display stops'],
       [(('Run', meth, ('rpc', code, msg)), 'R8') for meth, code, msg in [('listwallets', -1, 'x'), ('loadwallet', -4, 'Wallet already loading.'),
        ('importdescriptors', -4, 'Wallet is currently rescanning. Abort existing rescan or wait.'), ('rescanblockchain', -1, 'Rescan aborted.')]],
       lambda a: classify(*a)[0], "draft 23's R5 retry and R7 wait", lambda a: classify(*a, m='d23-r5r7')[0])
simple('run_e23_r11_result_used', ['each item\'s reply used, the next item runs'], [(('listwallets', 'listwalletdir'), 2)], lambda a: len(a),
       'sends an item\'s call again', lambda a: len(a) + 1)
def e24(job, earlier, m=None):
    st = ('Synced', 'enabled')
    if m == 'node-error': st = ('Node error', 'disabled')
    if job == 'Check':
        return st + (earlier if m != 'keeps-own' else 'this Check', 'set id lines not shown')
    return st
E24C = [((j, None), ('Synced', 'enabled')) for j in ('Mint', 'Balance', 'Receive', 'Build')] + [(('Check', e), ('Synced', 'enabled', e, 'set id lines not shown')) for e in ('earlier', None)]
simple('run_e24_r10_job_error', ['step 5\'s state and results from before this Check was pressed, with and without earlier results (2)'],
       E24C, lambda a: e24(*a), "draft 23's Node error state", lambda a: e24(*a, 'node-error'))
E34C = [((j, f), (('R14', {'check5': T_NET.format(chain='main', b=BUTTON[j]), 'check6': T_SYNC.format(blocks=10, headers=20, b=BUTTON[j]), 'check7': T_TIP.format(b=BUTTON[j])}[f]), 'Synced'))
        for j in BUTTON for f in ('check5', 'check6', 'check7')]
simple('run_e34_r14_tip_check', ['each with check 5, 6 and 7 failing (3): 15 cases'], E34C, lambda a: r14(*a), 'uses a stale tip as current', lambda a: r14(*a, m='no-tip-check'))
simple('run_e33_r9_not_built', ['the Build ends, Not built, "Build PSBT" enabled again'], [('R9', ('Not built', 'enabled'))], lambda r: ('Not built', 'enabled'),
       'Build PSBT left disabled', lambda r: ('Not built', 'disabled'))
simple('run_e26_r11_no_run', ['R11 to each non-run job\'s call (5)'], [(j, True) for j in BUTTON], lambda j: True, 'clears "scanned"', lambda j: False)
def facts_session(ev, m=None):
    scanned = {'E13': True, 'item6': False, 'E18': False, 'E25': False, 'start': False}[ev]
    setup = None if (m == 'connect-clears' and ev == 'E25') else 'S'
    if m == 'per-wallet' and ev == 'item6': scanned = True  # another wallet's import leaves this one's
    return (scanned, setup)
simple('run_facts_session', ['"scanned" set by E13, cleared at item 6\'s first call, by E18 and by E25, not held at session start'],
       [(ev, (s, 'S')) for ev, s in (('E13', True), ('item6', False), ('E18', False), ('E25', False), ('start', False))],
       lambda e: facts_session(e), 'a session\'s setup cleared by a Connect', lambda e: facts_session(e, 'connect-clears'))
def mint_free(m=None):
    setup = 'A' if m == 'mint-sets' else None
    b = 'allowed' if setup in (None, 'B') else 'refused'
    return (b, 'B' if b == 'allowed' else setup)
simple('run_one_setup_mint_free', ['a Mint (set id A) before any run, then a Check and "Watch this setup" of set id B: allowed'], [((), ('allowed', 'B'))],
       lambda a: mint_free(), 'a Mint sets the session\'s setup', lambda a: mint_free('mint-sets'))
def journey(events, m=None):
    """r2 fold (sweep): "scanned" through the journey's rows; the next run rescans (5a) when
    it does not hold. Without Watching first (r2's setup) "scanned" never holds, so a
    restart that keeps it rescans anyway and the row cannot fail."""
    scanned = False
    for ev in events:
        if ev == 'E13': scanned = True
        if ev in ('E18', 'E25') and m != 'restart-keeps': scanned = False
    return ('no rescan' if scanned else 'rescan', 'Watching')
simple('run_journey_seat_checks_then_restart', ['Check\'s tip read meets row R13 (E18)', '"Watch this setup" and Watching (E13: "scanned" set; JR-21 is "after 6")'],
       [(('E13', 'E1', 'E18', 'E25'), ('rescan', 'Watching'))], lambda e: journey(e),
       'a restart that keeps "scanned"', lambda e: journey(e, 'restart-keeps'))
simple('run_journey_seat_checks_same_setup', ['Watching with no `rescanblockchain` (rows E5, E12)'], [((), 'no rescan')], lambda a: 'no rescan',
       'a Check clears "scanned"', lambda a: 'rescan')
simple('regtest_restore_second_session_rescans', ['`rescanblockchain` with no arguments, then Watching'], [((False, False), ('rescanblockchain', {}))],
       lambda a: item5a(*a), 'Watching with no rescan', lambda a: item5a(*a, 'd23-earlier-scan'))
simple('regtest_restore_loading_and_loaded', ['-4 "Wallet already loading." (row R8: Core refused)'], [(('Run', 'loadwallet', ('rpc', -4, 'Wallet already loading.')), 'R8'), (('Run', 'loadwallet', ('rpc', -35, 'x')), 'R6')],
       lambda a: classify(*a)[0], "draft 23's R5 retry", lambda a: classify(*a, m='d23-r5r7')[0])
simple('regtest_scanning_ends_run', ['the run ends in Scanning'], [({'progress': 0.1}, 'Scanning')], lambda s: 'Scanning', 'waits for the scan to end', lambda s: 'waiting')
STOP = {'import closed': ('R4', 'U2'), 'item 7 read: no cookie': ('R12', 'U1'), 'item 7 read: HTTP 503': ('R4', 'U3'),
        'item 7 read: refused': ('R4', 'U2')}
def restart_import(case, m=None):
    """r2 fold (tests I-3): Core 31.1 stopped during the import. Either the import call gets
    no reply, or it returns `success` true (USER_ABORT ignored) and item 7's next request
    meets the stop: the cookie gone (R12), HTTP 503 from Interrupt to StopRPC (R4, U3), or
    no server (R4, U2). Returns (row, reason, state, "scanned", next run)."""
    row, reason = STOP[case]
    if m == 'ends-on-success' and case != 'import closed': return (None, None, 'Watching', True, 'no rescan')
    return (row, reason, 'Node not reachable', False, '5a rescan, then Watching')
m('regtest_restart_during_import', ['item 5a rescans by itself, then Watching', 'the run ends by row R4 (reason U2, or U3', 'R12 (U1) or R13 (U7)', 'never Watching'],
  [(c, STOP[c] + ('Node not reachable', False, '5a rescan, then Watching')) for c in STOP], lambda c: restart_import(c),
  [('Watching on the import\'s success true, without item 7\'s read and the cookie read', lambda c: restart_import(c, 'ends-on-success'))])
simple('restore_rail_six_steps', ['step 1 skipped when Synced'], [('Synced', [2, 3, 4, 5, 6]), ('Not connected', [1, 2, 3, 4, 5, 6])],
       lambda s: [2, 3, 4, 5, 6] if s == 'Synced' else [1, 2, 3, 4, 5, 6], 'shows step 1 while Synced', lambda s: [1, 2, 3, 4, 5, 6])
def redraw(case, m=None, after_s=61):
    """r1 fold (tests I-1), a mutant in mr-gui: the test clock advanced by after_s, then
    the mock time by after_s; the once-a-minute timer fires on the mock time and reads
    "now" from the clock it is given (std::time::Instant does not move on mock time).
    r2 fold (tests I-1): the three long calls the display runs over, each a case."""
    test_clock, mock = after_s, after_s
    fired = mock >= 60 and m != 'never'
    now = 0 if m == 'instant' else test_clock
    core = 1 if m == 'reads-core' or (m == 'reads-core-in-5a' and case == '5a') else 0
    return (elapsed(now if fired else 0), core)
simple('elapsed_display_redraw_no_call', ['from "Elapsed: 0 h 00 min" to "Elapsed: 0 h 01 min"',
                                          'the test clock advanced by 61 seconds and then the Slint testing backend\'s mock time',
                                          'during a run\'s import, during item 5a\'s rescan, and during an item 7 pass after an import'],
       [(c, ('Elapsed: 0 h 01 min', 0)) for c in ('import', '5a', 'pass')], lambda c: redraw(c), 'a redraw that reads Core', lambda c: redraw(c, 'reads-core'))
E['elapsed_display_redraw_no_call'][3].append(("a redraw that reads progress only while item 5a's rescan runs (watch_5b_progress, PMD-7n)", lambda c: redraw(c, 'reads-core-in-5a')))
E['elapsed_display_redraw_no_call'][3].append(('a display never redrawn', lambda c: redraw(c, 'never')))
E['elapsed_display_redraw_no_call'][3].append(('a redraw that reads std::time::Instant, not the clock it is given', lambda c: redraw(c, 'instant')))

# D23-6 Balance and Receive
BAL = [({'synced': False}, 'item1'), ({'kept': False}, 'item2'), ({'run': '5a'}, 'item3'), ({'run': 'other'}, 'item4'),
       ({'end': 'Import failed'}, 'item5'), ({'read': 'scanning'}, 'item6'), ({'read': 'R10'}, 'item7'), ({'read': 'R14'}, 'item7'),
       ({'read': None}, 'item8'), ({}, 'amounts'),
       ({'synced': False, 'kept': False}, 'item1'), ({'kept': False, 'end': 'Import failed'}, 'item2'), ({'run': 'other', 'read': 'scanning'}, 'item4')]
m('balance_shown_only_when', ['Node not reachable with no kept results (1)', '"Bitcoin Core is scanning this setup\'s wallet: 45 %. Press Refresh when it has finished."', '"Press Refresh to read this setup\'s amounts."'],
  [(tuple(sorted(c.items(), key=str)), e) for c, e in BAL], lambda c: balance_text(dict(c)),
  [('another order (items 1 and 2 swapped)', lambda c: balance_text(dict(c), 'swap12')), ("draft 23's amounts during Watching, earlier scan", lambda c: balance_text(dict(c), 'd23-earlier-scan'))])
def bal_read(case, m=None):
    if case == 'scanning': return ['getblockchaininfo', 'getwalletinfo'] + (['listunspent', 'getbalances'] if m == 'skip-scanning' else [])
    if case == 'ok': return ['getblockchaininfo', 'getwalletinfo', 'listunspent', 'getbalances']
    if case == 'after 61 minutes': return calls_in(61 * 60, 60 if m == 'refresh60' else None)
    if case == 'Refresh during a Mint': return 'enabled' if m == 'refresh-during-job' else LINES['Mint']
    if case == 'read line': return T_READ.format(hhmm='14:05', blocks=324700)
m('balance_reads', ['`scanning` `{"progress": 0.4567}`: no `listunspent` call', 'advanced by 61 minutes', '"Read from Bitcoin Core at 14:05, block 324700. Press Refresh to read again."'],
  [('ok', ['getblockchaininfo', 'getwalletinfo', 'listunspent', 'getbalances']), ('scanning', ['getblockchaininfo', 'getwalletinfo']), ('after 61 minutes', 0),
   ('Refresh during a Mint', LINES['Mint']), ('read line', T_READ.format(hhmm='14:05', blocks=324700))],
  lambda c: bal_read(c), [("draft 23's 60-second refresh", lambda c: bal_read(c, 'refresh60')), ('skips the scanning test', lambda c: bal_read(c, 'skip-scanning')),
                          ('Refresh enabled while a Mint runs', lambda c: bal_read(c, 'refresh-during-job'))])
simple('balance_no_amount_read_before_watching', ['Balance shows "Press Refresh to read this setup\'s amounts." and not A'],
       [('E13', 'item8'), ('E12', 'item8')], lambda e: balance_text({'read': 'before'}), 'keeps the latest read\'s amounts', lambda e: 'amounts A')
def bal_nr(row, m=None, before='amounts'):
    """r2 fold (sweep): before is the row's Before (amounts from an earlier read, Receive at
    Address ready); with nothing on screen (r2's first read) there is nothing to keep."""
    if row in ('R1', 'R2', 'R3', 'R4', 'R12', 'R13'):
        if m == 'd23-reconnecting': return 'Reconnecting to Bitcoin Core… Amounts and addresses wait until it answers again.'
        if m == 'keeps-amounts' and before == 'amounts': return 'amounts'
        return 'Node not reachable text'
    return {'R10': 'R10 text', 'R14': T_SYNC.format(blocks=10, headers=20, b='Refresh')}[row]
m('balance_node_not_reachable', ['"Your node is still syncing (block 10 of 20). Press Refresh when it has caught up."',
                                  'Balance showing amounts from an earlier read and Receive at Address ready, then Balance\'s Refresh'],
  [(r, 'Node not reachable text') for r in ('R1', 'R2', 'R3', 'R4', 'R12', 'R13')] + [('R10', 'R10 text'), ('R14', T_SYNC.format(blocks=10, headers=20, b='Refresh'))],
  lambda r: bal_nr(r), [("draft 23's Reconnecting text", lambda r: bal_nr(r, 'd23-reconnecting')), ('amounts kept after E18', lambda r: bal_nr(r, 'keeps-amounts'))])
simple('receive_api_address_request', ['(blocks 324,700, while the session tip is a Connect\'s, blocks 100)'], [((), 324700)], lambda a: 324700, 'at the session tip', lambda a: 100)
simple('receive_same_until_payment', ['none when the fake clock is advanced by 61 minutes'], [((6, 3660), (0, 0))],
       lambda a: (calls_in(a[0], None), calls_in(a[1], None)), "draft 23's 60-second refresh", lambda a: (calls_in(a[0], 60), calls_in(a[1], 60)))
def recv_gate(c, m=None):
    if m == 'check10-only': return 'address' if c.get('synced', True) else 'text'
    return 'address' if balance_text(c) == 'amounts' else 'text'
m('receive_shown_only_when', ['(items 1 to 8, each named)'], [(tuple(sorted(c.items(), key=str)), 'address' if e == 'amounts' else 'text') for c, e in BAL[:10]],
  lambda c: recv_gate(dict(c)), [("draft 23's check 10 gate", lambda c: recv_gate(dict(c), 'check10-only'))])
def next_index(paid_seen, m=None):
    if m == 'always-next': return 1
    return 1 if paid_seen else 0
simple('regtest_receive_pay_next_index', ['a Refresh before Core sees the payment gives the same address'], [(False, 0), (True, 1)], lambda p: next_index(p),
       'the next index before the payment is seen', lambda p: next_index(p, 'always-next'))
UTXO = [(1, 1000, False), (0, 500, True)]  # (confirmations, sat, own change)
simple('regtest_balance_split', ['one unconfirmed and one confirmed payment'], [(tuple(UTXO), 1000)], lambda u: sum(s for c, s, _ in u if c >= 1),
       'Confirmed from mine.trusted', lambda u: sum(s for c, s, own in u if c >= 1 or own))

# D23-7 Send
def send_gate(c, m=None):
    if m == 'check10-only': return 'enabled' if c.get('synced', True) else 'disabled'
    return 'enabled' if balance_text(c) == 'amounts' else 'disabled'
m('send_disabled_states', ['(the doubt text while item 5a rescans, among them)'], [(tuple(sorted(c.items(), key=str)), 'enabled' if e == 'amounts' else 'disabled') for c, e in BAL[:10]],
  lambda c: send_gate(dict(c)), [("draft 23's check 10 and Reconnecting gate", lambda c: send_gate(dict(c), 'check10-only'))])
OUTS = [('recv', 150000), ('change', 50000)]
def from_sum(outs, m=None):
    calls = ['listunspent'] if m == 'reads-on-open' else []
    return (sum(s for d, s in outs if d in ('recv', 'change') and (m != 'receive-only' or d == 'recv')), calls)
m('send_from_list', ['`parent_descs` hold only the member\'s change descriptor', 'opening Send makes no Core call'],
  [(tuple(OUTS), (200000, []))], lambda o: from_sum(o), [('the receive descriptor alone', lambda o: from_sum(o, 'receive-only')), ('reads listunspent on open', lambda o: from_sum(o, 'reads-on-open'))])
def build_calls(isvalid=True, m=None):
    c = ['getblockchaininfo', 'validateaddress']
    if not isvalid and m != 'goes-on': return c
    if m == 'no-tip': c = c[1:]
    c += ['getaddressinfo']
    if not isvalid: return c
    if m == 'second-tip': c += ['getblockchaininfo']
    return c + ['deriveaddresses', 'getreceivedbyaddress', 'listunspent', 'walletcreatefundedpsbt', 'decodepsbt']
simple('send_payto_invalid', ['the scripted Core\'s calls are `getblockchaininfo` and `validateaddress` only'], [(False, ['getblockchaininfo', 'validateaddress'])],
       lambda v: build_calls(v), 'goes on to getaddressinfo', lambda v: build_calls(v, 'goes-on'))
simple('send_payto_checked_by_build_only', ['Pay to losing focus makes no call'], [('blur', 0)], lambda e: 0, "draft 23's validateaddress on focus loss", lambda e: 1)
m('send_fee_field', ['typed `1.001` holds 1,001 thousandths and is sent as `"1.001"`', 'typed `2.01` holds 2,010 and is sent as `"2.010"`'],
  [('1.001', (1001, '1.001')), ('2.01', (2010, '2.010')), ('7', (7000, '7.000')), ('1.5', (1500, '1.500'))],
  lambda t: (thousandths(t), fee_string(thousandths(t))), [('f64, truncated', lambda t: (thousandths(t, 'f64'), fee_string(thousandths(t, 'f64'))))])
simple('send_everything', ['the change-chain output of `send_from_list` included'], [(tuple(OUTS), 200000)], lambda o: from_sum(o)[0],
       'the receive descriptor alone', lambda o: from_sum(o, 'receive-only')[0])
def build_gate(job, payto_checked=False, m=None):
    if m == 'needs-checked' and not payto_checked: return 'disabled'
    if job and m != 'no-job-gate': return LINES[job]
    return 'enabled'
m('send_build_enabled', ['Pay to is not empty'], [(j, LINES[j]) for j in JOBS if j != 'Build'] + [(None, 'enabled')], lambda j: build_gate(j),
  [('enabled during a Restore run', lambda j: build_gate(j, m='no-job-gate')), ('needs Pay to checked before Build', lambda j: build_gate(j, m='needs-checked'))])
m('send_build_order', ['no second `getblockchaininfo`', '"Refugium is building the PSBT."'],
  [((), ['getblockchaininfo', 'validateaddress', 'getaddressinfo', 'deriveaddresses', 'getreceivedbyaddress', 'listunspent', 'walletcreatefundedpsbt', 'decodepsbt'])],
  lambda a: build_calls(), [('the change address reads its own tip', lambda a: build_calls(m='second-tip')), ("draft 23's order without the tip read", lambda a: build_calls(m='no-tip'))])
simple('send_fields_after_error', ['"Your node\'s newest block is more than 2 hours old. Check its connection to peers, then press Build PSBT."'],
       [(r, 'enabled') for r in ('R9', 'R10', 'R14')], lambda r: 'enabled', 'Build left disabled after R14', lambda r: 'disabled' if r == 'R14' else 'enabled')
def sum_check(amount, build_sum, balance_sum, m=None):
    ref = balance_sum if m == 'balance-only' else build_sum
    if ref < amount: return ('ends before walletcreatefundedpsbt', T_AMOUNT.format(sum=sat_string(build_sum)))
    return ('walletcreatefundedpsbt', None)
simple('send_build_sum_changed', ['sum to 100,000 sat, below Amount 150,000 sat (Balance\'s latest read showed 200,000)', 'at most 0.00100000 sBTC'],
       [((150000, 100000, 200000), ('ends before walletcreatefundedpsbt', T_AMOUNT.format(sum='0.00100000')))], lambda a: sum_check(*a),
       'checked against Balance\'s latest read', lambda a: sum_check(*a, m='balance-only'))
simple('send_change_address', ['(`height` 100, not Build\'s 324,700)'], [((), 324700)], lambda a: 324700, 'the change at the session tip', lambda a: 100)
def inputs(outs, m=None): return sorted(d for d, s in outs if m != 'receive-only' or d == 'recv')
simple('send_call_arguments', ['the change-chain output of `send_from_list` among them'], [(tuple(OUTS), ['change', 'recv'])], lambda o: inputs(o),
       'the receive descriptor alone', lambda o: inputs(o, 'receive-only'))
simple('send_not_built', ['"Build PSBT" enabled again'], [('R9', 'enabled')], lambda r: 'enabled', 'Build PSBT left disabled', lambda r: 'disabled')
def send_nr(job, row, setup='no change', m=None):
    """r2 fold (tests I-2): Send's state after a reply of row R1, R4, R12 or R13 to the
    first call of a Build pressed again or of a Balance read. §12.3: a field change removes
    the Review and the PSBT; pressing Build is not one. r2's setup ('changed back': two
    field changes before Build) removed the PSBT before the reply, so the mutant passed."""
    psbt = setup == 'no change'
    if m != 'keeps': psbt = False          # row E18 drops a PSBT not yet saved
    return ('disabled', 'fields kept', 'Review and Save shown' if psbt else 'Review and Save gone', 'PSBT held' if psbt else 'no PSBT')
m('send_node_not_reachable_drops_unsaved', ['its Review and "Save unsigned PSBT…" on screen; then, with no field change',
                                            '(b) Balance\'s Refresh pressed (a Balance read)', 'the Review and "Save unsigned PSBT…" gone and no PSBT held'],
  [((j, r), ('disabled', 'fields kept', 'Review and Save gone', 'no PSBT')) for j in ('Build', 'Balance') for r in ('R1', 'R4', 'R12', 'R13')],
  lambda a: send_nr(*a), [('keeps the unsaved PSBT (row E18\'s drop missing)', lambda a: send_nr(*a, m='keeps'))])
simple('regtest_send_psbt_member_inputs_only', ['its change address of index 0', 'the change-chain output among them'], [(tuple(OUTS), ['change', 'recv'])],
       lambda o: inputs(o), 'the receive descriptor alone', lambda o: inputs(o, 'receive-only'))
def everything(sub, fee=141):
    total = 200000
    return 'builds' if sub else ('builds' if total >= total + fee else 'refused')
simple('regtest_send_everything_no_change', ['one output, no change'], [((), 'builds')], lambda a: everything(True), 'no subtractFeeFromOutputs', lambda a: everything(False))
import json
simple('regtest_amount_strings_accepted', ['exactly as §12.3 "Amounts" lists them'], [((10000000, 20000000), '0.30000000')],
       lambda a: sat_string(a[0] + a[1]), 'JSON numbers through f64', lambda a: json.dumps(a[0] / 1e8 + a[1] / 1e8))

# D23-8
def node_screen_opens(state, m=None):
    if m == 'only-first' and state != 'Not connected': return 'no'
    return 'opens' if state != 'Synced' else 'no'
m('round_entry_points', ['the node in Not connected and in Node not reachable'], [('Not connected', 'opens'), ('Node not reachable', 'opens'), ('Synced', 'no')],
  lambda s: node_screen_opens(s), [('only before the first Connect', lambda s: node_screen_opens(s, 'only-first'))])
BASE_TIMERS = {'child.rs': 5, 'launcher.rs': 4}  # matching lines at b11fae88; scripts/plan-d23-timers.py recounts them
# r2 fold (tests I-1 and the sweep): r1's list held 23 resting states and no job in progress,
# so a timer active only while item 5a rescans (or only in another unlisted state) passed it.
ROUND_REST = (['Node Synced', 'Node Not connected'] + [f'Node Node not reachable (N3, U{u})' for u in range(1, 6)]
              + [f'Node Node not reachable (N6, U{u})' for u in range(1, 8)] + ['Node Node error (N5)']
              + [f'Node check {c} failing (N4)' for c in (4, 5, 6, 7, 8, 9)]
              + ['Create step 3 path line', 'Create step 3 not-Synced text', 'Create step 4 Minted', 'Create step 4 after R14',
                 'Restore step 5 Checked', 'Restore step 5 after R14', 'step 6 Watching', 'step 6 Scanning', 'step 6 Core refused',
                 'step 6 Import failed', 'step 6 Wallet unusable', 'Balance amounts'] + [f'Balance item {i}' for i in (1, 2, 5, 6, 7, 8)]
              + ['Receive Address ready', 'Receive after R14', 'Send Review', 'Send after R14'])
ROUND_PROG = (['Connect open', 'Check tip read open', 'Mint tip read open', 'Balance read open', 'Receive read open', 'Build open',
               'run at item 3 screen', 'step 6 item 5a rescan', 'step 6 import', 'step 6 item 7 pass']
              + [f'{s} item {i}' for i in (3, 4) for s in ('Balance', 'Receive', 'Send')])
ROUND_ELAPSED = {'step 6 item 5a rescan', 'step 6 import', 'step 6 item 7 pass'} | {f'{s} item {i}' for i in (3, 4) for s in ('Balance', 'Receive', 'Send')}
ROUND_STATES = ROUND_REST + ROUND_PROG
IN_5A = {'step 6 item 5a rescan', 'Balance item 3', 'Receive item 3', 'Send item 3'}
IN_IMPORT = {'step 6 import', 'Balance item 4', 'Receive item 4', 'Send item 4'}
ONE_STATE = {'5a-poll': IN_5A, 'import-poll': IN_IMPORT,
             'starting-rerun': {'Node Node not reachable (N3, U4)', 'Node Node not reachable (N6, U4)'},
             'scanning-reread': {'Balance item 6'},
             'r14-retry': {'Create step 4 after R14', 'Restore step 5 after R14', 'Balance item 7', 'Receive after R14', 'Send after R14'}}
def round_expect(st): return (0, 'elapsed line only' if st in ROUND_ELAPSED else 'unchanged')
def mrgui(case, m=None):
    """r1 fold (tests I-2), mutants in mr-gui: each timer line is (file, makes a Core call);
    in-process tests run the screens' code, not child.rs or launcher.rs (the real binary's)."""
    src = {'child.rs': [False] * 5, 'launcher.rs': [False] * 4, 'round_timers.rs': [False, False]}
    ui = []
    if m == 'in-round-timers': src['round_timers.rs'].append(True)
    if m == 'other-file': src['balance.rs'] = [True]
    if m == 'child': src['child.rs'].append(True)
    if m == 'slint-element': ui.append(True)
    if m == 'syncing-retry' and case == 'Node check 6 failing (N4)': src['round_timers.rs'].append(True)
    if case in ONE_STATE.get(m, ()): src['round_timers.rs'].append(True)
    if case == 'scan':
        ok = not ui and all(f == 'round_timers.rs' or len(v) == BASE_TIMERS.get(f, 0) for f, v in src.items())
        return 'pass' if ok else 'fail'
    calls = sum(t for f, v in src.items() if f not in BASE_TIMERS for t in v) + sum(ui)
    return (calls, round_expect(case)[1] if calls == 0 else 'changed')
m('round_no_call_on_mock_time', ['each advanced by 61 minutes make no call', '`child.rs` 5 and `launcher.rs` 4', '(`Timer {`)',
                                 'Restore step 6 while item 5a\'s rescan runs, while an import runs, and during an item 7 pass after an import',
                                 'with each of reasons U1 to U5 and after a job\'s reply (row N6) with each of reasons U1 to U7',
                                 'its "Elapsed:" line alone changes, from "Elapsed: 0 h 00 min" to "Elapsed: 1 h 01 min"'],
  [(st, round_expect(st)) for st in ROUND_STATES] + [('scan', 'pass')], lambda c: mrgui(c),
  [("a Balance refresh timer in round_timers.rs", lambda c: mrgui(c, 'in-round-timers')),
   ('a refresh timer in another file under crates/mr-gui/src/', lambda c: mrgui(c, 'other-file')),
   ('a Connect re-run timer added to child.rs', lambda c: mrgui(c, 'child')),
   ('a Slint Timer element in a .slint file', lambda c: mrgui(c, 'slint-element')),
   ('a Connect re-run timer started only while Syncing', lambda c: mrgui(c, 'syncing-retry')),
   ("a progress poll in round_timers.rs while item 5a's rescan runs (watch_5b_progress, PMD-7n)", lambda c: mrgui(c, '5a-poll')),
   ("draft 23's progress poll while an import runs", lambda c: mrgui(c, 'import-poll')),
   ("state 2a's 5-second re-run (Node not reachable, U4)", lambda c: mrgui(c, 'starting-rerun')),
   ('a Balance re-read while its read found scanning', lambda c: mrgui(c, 'scanning-reread')),
   ('a job re-tried after row R14', lambda c: mrgui(c, 'r14-retry'))])
simple('xvfb_round_restore_window', ['opens Balance, which shows the restore set\'s amounts, and opens Send, enabled'], [((), ('amounts', 'enabled'))],
       lambda a: ('amounts', 'enabled'), 'a hook with no Balance read', lambda a: (T_PRESS, 'disabled'))

# --draft9-fee (red proof of this script): send_fee_field with draft 9's value, typed
# `1.15` sent as "1.150" (plan review r3 tests I-1), which the f64 mutant passes.
if '--draft9-fee' in args:
    q, _, r, mu = E['send_fee_field']
    E['send_fee_field'] = ([], [('1.15', (1150, '1.150'))], r, mu)

# ---------------------------------------------------------------- run ------------
bad = []; nmut = 0; out = []
for t in TEXTS:
    for part in re.split(r'\{[a-z]*\}', t):
        if part and part not in spec: bad.append(f'TEXT not in the spec: {part!r}')
for t in changed:
    c, has_col, line = new[t]
    if not has_col or not c[-1]:
        bad.append(f'{t}: new or changed since draft 9 and has no Catches cell'); continue
    if t not in E:
        bad.append(f'{t}: new or changed since draft 9 and has no mutant entry here'); continue
    quotes, cases, right, mutants = E[t]
    for q in quotes:
        if q not in line: bad.append(f'{t}: quote not in the row: {q[:70]!r}')
    for inp, exp in cases:
        got = right(inp)
        if got != exp: bad.append(f'{t}: the reference model gives {got!r} for {inp!r}, the row expects {exp!r}')
    for lab, fn in mutants:
        nmut += 1
        fails = [(inp, exp, fn(inp)) for inp, exp in cases if fn(inp) != exp]
        if not fails: bad.append(f'{t}: mutant "{lab}" passes every case (the row cannot fail on it)')
        else:
            inp, exp, got = fails[0]
            out.append(f'  {t}: mutant "{lab}" fails {len(fails)} of {len(cases)} cases, e.g. {str(inp)[:40]} gives {str(got)[:50]}, the row expects {str(exp)[:50]}')
for t in E:
    if t not in changed: bad.append(f'{t}: stale entry (the row is gone, or unchanged since draft 9)')
if '-v' in args: print('\n'.join(out))
for b in bad: print('plan-d23-mutants: FAIL', b)
print(f'plan-d23-mutants: {len(changed)} rows new or changed since {BASE}, {sum(1 for t in changed if new[t][1] and new[t][0][-1])} with a Catches cell, '
      f'{nmut} mutants run against their rows\' values, {len(TEXTS)} spec texts checked; {len(bad)} problems')
sys.exit(1 if bad else 0)
