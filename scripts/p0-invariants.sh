#!/usr/bin/env bash
# p0-invariants.sh: the SP-1 invariants of Studio factory phase 0 (the P0 spec's SP-1 item 3, SP-2.1 and SP-2.7; the P0
# plan's "Plan-decided tool details"; the files are not named here, ci/code-docs-check.sh forbids code naming a docs file).
#
# usage: scripts/p0-invariants.sh STAGE | --self-test | words --list DIR
#   STAGE: goldens | literals | rename | names | words | all
#   exit 0 pass; 1 a check failed; 2 bad usage (also words --list DIR when DIR is not a directory); 3 cannot run (git, python3 or P0_BASE missing).
#
# goldens   no file under crates/mr-gui/tests/goldens differs from P0_BASE        (row p0_goldens_untouched)
# literals  the multiset of Rust string literal values under refugium-view/src, refugium-words/src and
#           refugium-bridge/src equals that of refugium-view/src at P0_BASE         (row p0_literals_unchanged)
#           A line "FAIL literals: <n> differ, first: <value>": <n> counts the literal occurrences in the symmetric
#           difference, <value> is the smallest differing value in code point order, source text, escapes unprocessed.
# rename    the 55 files of the skin are R100 to crates/mr-gui-ui/ui (shell.slint and app.slint may instead be R with
#           exactly the lines SP-6 adds, in every step)                             (row skin_move_is_pure_rename)
# names     each public const/static/fn name of the ten texts.rs files and BUTTON_LABEL at P0_BASE is in exactly one of
#           the old file and its refugium-words file                                (row words_names_survive)
# words     SP-2.7's words test over crates/refugium-words/src                      (row words_moved_are_words)
#           The last marker, `record`, keeps a text the program writes and reads back; the prefix of a `strip_prefix(` or
#           `starts_with(` is trimmed as the literal is, so that `"wallet birth: {c} {h}"` is kept by `"wallet birth: "`.
#           A "FAIL words: <path>:<line> <marker> <literal>" line prints the literal as it stands in the source, with
#           its prefix and delimiters (the plan's example: path "m/86h/1h/0h"); a self-test line "FAIL words-self-test:
#           <value>" prints the bare value. `words --list DIR` prints <path>\t<line>\t<marker or words>\t<literal>
#           (the literal in the FAIL form) for every literal under DIR.
# --self-test  the lexer fixtures, the words fixtures and the SP-6 diff fixtures      (row literal_lexer_handles_rust_edge_cases)
#
# Not covered: that a literal is the right word (the marker list decides), anything outside the named directories,
# and files other than *.rs for the literal stages. Reads git objects and the working tree only: no network.
set -u
command -v git >/dev/null 2>&1 || { echo "p0-invariants: cannot run: git not found" >&2; exit 3; }
command -v python3 >/dev/null 2>&1 || { echo "p0-invariants: cannot run: python3 not found" >&2; exit 3; }
top=$(git rev-parse --show-toplevel 2>/dev/null) || { echo "p0-invariants: cannot run: not in a git worktree" >&2; exit 3; }
cd "$top" || exit 3
exec python3 -I - "$@" <<'PY'
import bisect
import collections
import difflib
import os
import re
import subprocess
import sys

P0_BASE = "bc15dcf5"
OLD_UI = "crates/mr-gui/ui"
NEW_UI = "crates/mr-gui-ui/ui"
GOLDENS = "crates/mr-gui/tests/goldens"
LIT_BASE_DIRS = ["crates/refugium-view/src"]
LIT_HEAD_DIRS = ["crates/refugium-view/src", "crates/refugium-words/src", "crates/refugium-bridge/src"]
WORDS_DIR = "crates/refugium-words/src"
V = "crates/refugium-view/src/"
W = "crates/refugium-words/src/"
# the ten texts.rs files and their words files (SP-2.2), and variants.rs (BUTTON_LABEL only)
TEXTS = [
    (V + "texts.rs", W + "shell.rs"),
    (V + "balance/texts.rs", W + "balance.rs"),
    (V + "create/texts.rs", W + "create.rs"),
    (V + "dashboard/texts.rs", W + "dashboard.rs"),
    (V + "dashboard/grid/texts.rs", W + "grid.rs"),
    (V + "restore/texts.rs", W + "restore.rs"),
    (V + "saveload/texts.rs", W + "saveload.rs"),
    (V + "send/texts.rs", W + "send.rs"),
    (V + "wallet/texts.rs", W + "wallet.rs"),
    (V + "wizard/texts.rs", W + "wizard.rs"),
]
VARIANTS = (V + "variants.rs", W + "variants.rs", "BUTTON_LABEL")
# SP-6: the lines W4 adds to the two files it edits, stripped
SP6 = {
    "shell.slint": [
        'import { YourScreens, YourScreensHost } from "yours/host.slint";',
        'if YourScreens.current != "": YourScreensHost { }',
    ],
    "app.slint": ['export { YourScreens } from "yours/host.slint";'],
}


class CannotRun(Exception):
    pass


def git(*args, check=True):
    try:
        p = subprocess.run(["git", *args], capture_output=True, text=True, errors="replace")
    except OSError as e:
        raise CannotRun(str(e))
    if check and p.returncode != 0:
        raise CannotRun("git %s failed: %s" % (" ".join(args), p.stderr.strip()))
    return p.stdout


def need_base():
    p = subprocess.run(["git", "cat-file", "-e", P0_BASE + "^{commit}"], capture_output=True)
    if p.returncode != 0:
        raise CannotRun("P0_BASE %s is not in this repository" % P0_BASE)


def show(path):
    return git("show", "%s:%s" % (P0_BASE, path))


def base_files(d):
    return [f for f in git("ls-tree", "-r", "--name-only", P0_BASE, "--", d).splitlines() if f.endswith(".rs")]


def head_files(d):
    out = []
    for root, dirs, files in os.walk(d):
        dirs.sort()
        for f in sorted(files):
            if f.endswith(".rs"):
                out.append(os.path.join(root, f))
    return out


def read(path):
    with open(path, encoding="utf-8", errors="replace") as fh:
        return fh.read()


# ---------------------------------------------------------------- the lexer

def lex(src):
    """Every string literal of Rust source: a list of (start, end, value). start..end is the whole token (prefix and
    delimiters), value the text between the delimiters, escapes unprocessed. Comments, char literals, lifetimes and raw
    identifiers are not literals."""
    out = []
    n = len(src)
    i = 0

    def normal(start, q):
        k = q + 1
        while k < n:
            if src[k] == "\\":
                k += 2
            elif src[k] == '"':
                break
            else:
                k += 1
        out.append((start, min(k + 1, n), src[q + 1:k]))
        return min(k + 1, n)

    def raw(start, q, hashes):
        close = '"' + "#" * hashes
        k = src.find(close, q + 1)
        if k < 0:
            out.append((start, n, src[q + 1:]))
            return n
        out.append((start, k + len(close), src[q + 1:k]))
        return k + len(close)

    def char(q):
        # q is the opening quote of a char literal
        if src[q + 1:q + 2] == "\\":
            k = q + 3
            while k < n and src[k] != "'":
                k += 1
            return k + 1
        return q + 3

    while i < n:
        c = src[i]
        if c == "/" and src.startswith("//", i):
            j = src.find("\n", i)
            i = n if j < 0 else j
        elif c == "/" and src.startswith("/*", i):
            depth = 1
            i += 2
            while i < n and depth:
                if src.startswith("/*", i):
                    depth += 1
                    i += 2
                elif src.startswith("*/", i):
                    depth -= 1
                    i += 2
                else:
                    i += 1
        elif c == '"':
            i = normal(i, i)
        elif c == "'":
            if src[i + 1:i + 2] == "\\" or src[i + 2:i + 3] == "'":
                i = char(i)
            else:
                i += 1  # a lifetime or a label: the identifier after it is read next
        elif c == "_" or c.isalpha():
            j = i + 1
            while j < n and (src[j] == "_" or src[j].isalnum()):
                j += 1
            word = src[i:j]
            if word in ("r", "br", "cr"):
                k = j
                while k < n and src[k] == "#":
                    k += 1
                if k < n and src[k] == '"':
                    i = raw(i, k, k - j)
                    continue
            elif word in ("b", "c") and src[j:j + 1] == '"':
                i = normal(i, j)
                continue
            elif word == "b" and src[j:j + 1] == "'":
                i = char(j)
                continue
            i = j
        else:
            i += 1
    return out


LIST_NOT_TUPLE = ("return", "in", "match", "if", "while", "break")


def list_members(src, spans):
    """The start offsets of the literals that are direct elements of an array `[...]` (not an attribute `#[`) or a
    tuple `(...)` (a `(` that follows no identifier other than LIST_NOT_TUPLE, no `!`, `)`, `]` and no `>` other than
    that of `=>`) holding two or more literals at its own depth, read across lines with literals, comments and char
    literals skipped."""
    starts = {s: e for s, e, _ in spans}
    stack = []  # [is a list frame, literal starts at this depth]
    out = set()
    n = len(src)
    i = 0
    prev = pprev = ""  # the last two significant tokens before i (an identifier, or one character)
    while i < n:
        c = src[i]
        if i in starts:
            if stack:
                stack[-1][1].append(i)
            i, prev, pprev = starts[i], '"', prev
        elif src.startswith("//", i):
            j = src.find("\n", i)
            i = n if j < 0 else j
        elif src.startswith("/*", i):
            depth, i = 1, i + 2
            while i < n and depth:
                if src.startswith("/*", i):
                    depth, i = depth + 1, i + 2
                elif src.startswith("*/", i):
                    depth, i = depth - 1, i + 2
                else:
                    i += 1
        elif c == "'" and (src[i + 1:i + 2] == "\\" or src[i + 2:i + 3] == "'"):
            k = i + 3 if src[i + 1:i + 2] != "\\" else src.find("'", i + 3) + 1 or n
            i, prev, pprev = k, "'", prev
        elif c == "_" or c.isalnum():
            j = i + 1
            while j < n and (src[j] == "_" or src[j].isalnum()):
                j += 1
            i, prev, pprev = j, src[i:j], prev
        elif c in "[({":
            if c == "[":
                is_list = prev != "#" and (prev, pprev) != ("!", "#")
            elif c == "(":
                ident = prev[:1] == "_" or prev[:1].isalnum()
                is_list = not (ident and prev not in LIST_NOT_TUPLE) and prev not in ("!", ")", "]") and (
                    prev != ">" or pprev == "=")
            else:
                is_list = False
            stack.append([is_list, []])
            i, prev, pprev = i + 1, c, prev
        elif c in "])}":
            if stack:
                is_list, members = stack.pop()
                if is_list and len(members) >= 2:
                    out.update(members)
            i, prev, pprev = i + 1, c, prev
        else:
            if not c.isspace():
                prev, pprev = c, prev
            i += 1
    return out


class Lit:
    __slots__ = ("start", "end", "value", "line", "before", "after", "pos", "linetext", "prevline", "raw", "v",
                 "inlist", "src")


def literals(src):
    """lex() with the line context the words stage needs."""
    nl = [m.start() for m in re.finditer("\n", src)]
    lines = src.split("\n")
    res = []
    spans = lex(src)
    members = list_members(src, spans)
    for start, end, value in spans:
        ln = bisect.bisect_left(nl, start)  # 0-based line index of the token start
        ls = nl[ln - 1] + 1 if ln else 0
        le = nl[ln] if ln < len(nl) else len(src)
        lit = Lit()
        lit.start, lit.end, lit.value = start, end, value
        lit.line = ln + 1
        lit.before = src[ls:start]
        lit.after = src[end:le] if end <= le else ""
        lit.pos = start - ls
        lit.linetext = src[ls:le]
        lit.prevline = lines[ln - 1] if ln else ""
        lit.raw = src[start:end]
        lit.v = re.sub(r"\{[^{}]*\}", "", value)
        lit.src = src
        lit.inlist = start in members
        res.append(lit)
    return res


# ---------------------------------------------------------------- the words test (SP-2.7)

PATH_RE = re.compile(r"(^|[^A-Za-z])m/|[0-9]+[h']/|/[0-9]+[h']")
SCRIPT_RE = re.compile(
    r"\b(wsh|wpkh|tr|sh|pkh|pk|pk_k|pk_h|multi|sortedmulti|multi_a|sortedmulti_a|and_v|and_b|and_n|or_b|or_c|or_d|or_i"
    r"|andor|thresh|after|older|sha256|hash256|ripemd160|hash160|addr|raw|rawtr|combo)\(")
CHAIN_RE = re.compile(r"(?i)^(?:bitcoin|main|mainnet|test|testnet|testnet3|testnet4|signet|regtest)$")
COMMAND_RE = re.compile(
    r"(^|[\s(\[])--?[a-z]"
    r"|\b(mnemonic|mr|md|mk|mr-gui|mr-studio|bitcoin-cli|bitcoind) ([a-z][a-z0-9-]* )?--?[a-z]"
    r"|^[a-z]+(-[a-z0-9]+)+( |$)")
FILE_RE = re.compile(
    r"://|\.(json|toml|psbt|txt|md|rs|slint|png|svg|csv|tsv|conf|log|dat|sqlite|lock)\b|<!DOCTYPE"
    r"|</?(html|head|body|meta|title|p|div|span|br|hr|table|tr|td|th|ul|ol|li|a|img|style|pre|code|h[1-6])\b[^>]*>")
KEY_RE = re.compile(r"^\s*<[^<>]+>\s*$|\b[a-z][a-z0-9]*_[a-z0-9_]+\b")
ID_RE = re.compile(r"^\s*([A-Z]{1,6}(-[A-Z0-9]+)+|§[0-9][0-9.]*( step [0-9]+)?)\s*$")
WORDY_RE = re.compile(r"^[A-Z][a-z’']+[.!?…:]?$")
LIST_PAIR_RE = re.compile(r'"\s*,\s*"')
CMP_FUNCS = ("starts_with ends_with contains strip_prefix strip_suffix find rfind split split_once splitn rsplit "
             "rsplit_once rsplitn replace replacen trim_matches trim_start_matches trim_end_matches get eq matches var "
             "var_os new arg args join from with_extension set_extension env").split()
CMP_EQ_RE = re.compile(r"(==|!=)\s*&?\s*$")
CMP_ATTR_RE = re.compile(r"#\[[^\]]*$")
CMP_MATCHES_RE = re.compile(r"matches!\([^,]*,\s*$")
CMP_FUNC_RE = re.compile(r"\b(?:%s)\(\s*$" % "|".join(CMP_FUNCS))
CMP_AFTER_RE = re.compile(r"\s*(=>|\||==|!=)")
CONST_DEF_RE = re.compile(r"\b(?:const|static)\s+(?:mut\s+)?(\w+)\s*:[^=]*=\s*$")
IDENT_RE = re.compile(r"[A-Za-z_]\w*")


def compared_at(before, after, pos, linetext):
    if CMP_EQ_RE.search(before) or CMP_ATTR_RE.search(before) or CMP_MATCHES_RE.search(before):
        return True
    if CMP_FUNC_RE.search(before) or CMP_AFTER_RE.match(after):
        return True
    arrow = linetext.find("=>")
    return 0 <= arrow and pos < arrow


def compared_lit(lit):
    # rustfmt moves a long first argument or right-hand side to its own line: read the line before as its context
    wrapped = not lit.before.strip() and compared_at(lit.prevline.rstrip() + " ", "", len(lit.prevline) + 1, "")
    return wrapped or compared_at(lit.before, lit.after, lit.pos, lit.linetext)


RECORD_FMT_RE = re.compile(
    r"(?:==|!=|\b(?:%s)\()\s*&?\s*(?:format|concat)!\(\s*\Z" % "|".join(CMP_FUNCS))
PREFIX_ARG_RE = re.compile(r'\b(?:strip_prefix|starts_with)\(\s*&?\s*(?:"((?:[^"\\]|\\.)*)"|(?:\w+::)*([A-Z_][A-Z0-9_]*)\b)')
LETTER_RE = re.compile(r"[^\W\d_]")
NOT_WORDS_RE = re.compile(r"//\s*not words: \S")


class Index:
    """What `compared` needs from every crates/*/src file: the values of the literals compared by direct context or
    by a constant's name, and the names of the constants compared somewhere."""

    def __init__(self, sources):
        self.values = set()
        lits = []
        names = set()
        for path, src in sources:
            for lit in literals(src):
                m = CONST_DEF_RE.search(lit.before) or (not lit.before.strip() and CONST_DEF_RE.search(lit.prevline))
                lit_const = m.group(1) if m and re.match(r"\s*;", lit.after) else None
                if lit_const:
                    names.add(lit_const)
                lits.append((lit, lit_const))
        consts = {}
        for lit, c in lits:
            if c:
                consts.setdefault(c, set()).add(lit.value)
        taken = set()
        for path, src in sources:
            for text in src.split("\n"):
                for m in PREFIX_ARG_RE.finditer(text):
                    taken |= {m.group(1)} if m.group(1) is not None else consts.get(m.group(2), set())
        self.prefixes = tuple(p for p in taken if len(p) >= 6 and re.search(r"[a-z]", p))
        used = set()
        for path, src in sources:
            for text in src.split("\n"):
                for m in IDENT_RE.finditer(text):
                    if m.group(0) in names and not re.search(r"\b(const|static)\s+(mut\s+)?$", text[:m.start()]):
                        pre = re.sub(r"(?:\b(?:crate|super|self|[A-Za-z_]\w*)::)+$", "", text[:m.start()])
                        if compared_at(pre, text[m.end():], m.start(), text):
                            used.add(m.group(0))
        for lit, c in lits:
            if compared_lit(lit) or (c and c in used):
                self.values.add(lit.v)
        self.used = used

    def record(self, lit):
        # a comment on the literal's line, or alone on the line before, says who reads it
        if NOT_WORDS_RE.search(lit.after) or NOT_WORDS_RE.match(lit.prevline.strip()):
            return True
        if self.prefixes and lit.v.strip().startswith(tuple(p.strip() for p in self.prefixes)):
            return True
        if RECORD_FMT_RE.search(lit.src, max(0, lit.start - 200), lit.start):
            return True
        return not LETTER_RE.search(lit.v)

    def compared(self, lit):
        if compared_lit(lit):
            return True
        m = CONST_DEF_RE.search(lit.before) or (not lit.before.strip() and CONST_DEF_RE.search(lit.prevline))
        if m and re.match(r"\s*;", lit.after) and m.group(1) in self.used:
            return True
        return lit.v in self.values


# the markers, in the order of the plan: the first that applies
def _token(lit, idx):
    t = lit.v.strip()
    return " " not in t and not WORDY_RE.match(t)


def _list(lit, idx):
    return bool(LIST_PAIR_RE.search(lit.linetext)) or lit.inlist


MARKERS = [
    ("path", lambda lit, idx: bool(PATH_RE.search(lit.v))),
    ("script", lambda lit, idx: bool(SCRIPT_RE.search(lit.v))),
    ("chain", lambda lit, idx: bool(CHAIN_RE.match(lit.v))),
    ("command", lambda lit, idx: bool(COMMAND_RE.search(lit.v))),
    ("file", lambda lit, idx: bool(FILE_RE.search(lit.v))),
    ("key", lambda lit, idx: bool(KEY_RE.search(lit.v))),
    ("id", lambda lit, idx: bool(ID_RE.match(lit.v))),
    ("token", _token),
    ("list", _list),
    ("compared", lambda lit, idx: idx.compared(lit)),
    ("record", lambda lit, idx: idx.record(lit)),
]


def marker(lit, idx):
    for name, test in MARKERS:
        if test(lit, idx):
            return name
    return None


def one_line(s):
    return s.replace("\n", "\\n")


def workspace_sources():
    out = []
    for crate in sorted(os.listdir("crates")):
        d = os.path.join("crates", crate, "src")
        if os.path.isdir(d):
            for f in head_files(d):
                out.append((f, read(f)))
    return out


def words_files(d):
    return head_files(d) if os.path.isdir(d) else []


def stage_words_list(d):
    idx = Index(workspace_sources())
    for f in words_files(d):
        for lit in literals(read(f)):
            print("%s\t%d\t%s\t%s" % (f, lit.line, marker(lit, idx) or "words", one_line(lit.raw)))
    return 0


def stage_words():
    files = words_files(WORDS_DIR)
    idx = Index(workspace_sources()) if files else None
    total = 0
    bad = 0
    for f in files:
        for lit in literals(read(f)):
            total += 1
            m = marker(lit, idx)
            if m:
                bad += 1
                print("FAIL words: %s:%d %s %s" % (f, lit.line, m, one_line(lit.raw)))
    if bad:
        print("words: %d literals, %d not words" % (total, bad))
        return 1
    print("words: %d literals, all words" % total)
    return 0


# ---------------------------------------------------------------- the stages

def stage_goldens():
    need_base()
    names = git("diff", "--name-only", P0_BASE, "--", GOLDENS).splitlines()
    for p in names:
        print("FAIL goldens: " + p)
    if names:
        return 1
    n = len(git("ls-tree", "-r", "--name-only", P0_BASE, "--", GOLDENS).splitlines())
    print("goldens: %d files at the base, none differs" % n)
    return 0


def multiset(files, reader):
    c = collections.Counter()
    for f in files:
        for _, _, v in lex(reader(f)):
            c[v] += 1
    return c


def stage_literals():
    need_base()
    base = collections.Counter()
    for d in LIT_BASE_DIRS:
        base += multiset(base_files(d), show)
    head = collections.Counter()
    for d in LIT_HEAD_DIRS:
        if os.path.isdir(d):
            head += multiset(head_files(d), read)
    gone = base - head
    new = head - base
    n = sum(gone.values()) + sum(new.values())
    if n:
        first = sorted(set(gone) | set(new))[0]
        print("FAIL literals: %d differ, first: %s" % (n, one_line(first)))
        return 1
    print("literals: %d equal" % sum(base.values()))
    return 0


def sp6_ok(name, old_text, new_text):
    """True when new_text is old_text plus exactly the SP-6 lines of that file (inserted, nothing else changed)."""
    want = SP6.get(name)
    if want is None:
        return False
    a = old_text.split("\n")
    b = new_text.split("\n")
    added = []
    for op, a0, a1, b0, b1 in difflib.SequenceMatcher(None, a, b, autojunk=False).get_opcodes():
        if op == "equal":
            continue
        if op != "insert":
            return False
        added.extend(x.strip() for x in b[b0:b1])
    return added == want


def stage_rename():
    need_base()
    olds = [f for f in git("ls-tree", "-r", "--name-only", P0_BASE, "--", OLD_UI).splitlines()]
    moved = {}
    for line in git("diff", "-M", "--name-status", P0_BASE, "HEAD").splitlines():
        parts = line.split("\t")
        if parts[0].startswith("R") and len(parts) == 3:
            moved[parts[1]] = (parts[0], parts[2])
    ok = 0
    notes = []
    for old in olds:
        want = NEW_UI + old[len(OLD_UI):]
        st = moved.get(old)
        if st is None or st[1] != want:
            notes.append("%s is not renamed to %s" % (old, want))
        elif st[0] == "R100":
            ok += 1
        elif os.path.basename(old) in SP6 and old == OLD_UI + "/" + os.path.basename(old) and sp6_ok(
                os.path.basename(old), show(old), git("show", "HEAD:" + want)):
            ok += 1
        else:
            notes.append("%s is %s, not R100 and not exactly SP-6's lines" % (old, st[0]))
    if ok != len(olds):
        print("FAIL rename: %d of %d files renamed" % (ok, len(olds)))
        for note in notes[:5]:
            print("FAIL rename: " + note)
        return 1
    print("rename: %d of %d files renamed" % (ok, len(olds)))
    return 0


NAME_RE = re.compile(
    r'^(?:pub(?:\([^)]*\))?\s+)?(?:(?:const|async|unsafe|extern\s+"[^"]*")\s+)*(?:const|static|fn)\s+(?:mut\s+)?(\w+)',
    re.M)
PUB_NAME_RE = re.compile(
    r'^pub(?:\([^)]*\))?\s+(?:(?:const|async|unsafe|extern\s+"[^"]*")\s+)*(?:const|static|fn)\s+(?:mut\s+)?(\w+)',
    re.M)


def stage_names():
    need_base()
    lost = 0
    dup = 0
    total = 0
    notes = []
    pairs = [(o, n, None) for o, n in TEXTS] + [VARIANTS]
    for old, new, only in pairs:
        text = show(old)
        base = set(PUB_NAME_RE.findall(text))
        if only:
            base = base & {only}
        now_old = set(NAME_RE.findall(read(old))) if os.path.isfile(old) else set()
        now_new = set(NAME_RE.findall(read(new))) if os.path.isfile(new) else set()
        for name in sorted(base):
            total += 1
            c = (name in now_old) + (name in now_new)
            if c == 0:
                lost += 1
                notes.append("%s %s lost" % (old, name))
            elif c == 2:
                dup += 1
                notes.append("%s %s duplicated" % (old, name))
    if lost or dup:
        print("FAIL names: %d lost, %d duplicated" % (lost, dup))
        for note in notes[:10]:
            print("FAIL names: " + note)
        return 1
    print("names: %d names, each in one file" % total)
    return 0


def stage_all():
    worst = 0
    for st in (stage_goldens, stage_literals, stage_rename, stage_names, stage_words):
        try:
            rc = st()
        except CannotRun as e:
            print("p0-invariants: cannot run: %s" % e)
            rc = 3
        worst = 3 if (rc == 3 or worst == 3) else max(worst, rc)
    return worst


# ---------------------------------------------------------------- the self-test

LEXER_CASES = [
    ("lifetime is not a char literal", "fn f<'a>(x: &'a str) -> &'a str { let s = \"after\"; x }\nlet v: Vec<&'a str> = vec![\"hit\"]; let w: &'a str = \"x\";", ["after", "hit", "x"]),
    ("raw strings", 'let a = r"p"; let b = r#"q "inner" q"#; let c = r##"z"#y"##;', ["p", 'q "inner" q', 'z"#y']),
    ("strings in comments are not literals",
     '// "no"\n/* "no" /* "nested" */ "no" */ let a = "yes"; /// "doc"\n', ["yes"]),
    ("byte and C strings", 'let a = b"x"; let b = br"y"; let c = br#"z"#; let d = c"w";', ["x", "y", "z", "w"]),
    ("char literals", "let a = '\"'; let b = '\\''; let c = '\\u{1F600}'; let d = 'a'; let e = \"s\";", ["s"]),
    ("escapes stay unprocessed", 'let a = "a\\"b"; let b = "c\\\\"; let c = "d";', ['a\\"b', "c\\\\", "d"]),
    ("raw identifier", 'let r#type = 1; let a = "t";', ["t"]),
    ("multi-line string", 'let a = "one\ntwo"; let b = "three";', ["one\ntwo", "three"]),
    ("byte char literal", "let a = b'\"'; let b = \"k\";", ["k"]),
]

# (case value, snippet, the literal's value as lexed, the marker it must get)
WORDS_CASES = [
    ("m/86h/1h/0h", 'pub const P: &str = "m/86h/1h/0h";', "m/86h/1h/0h", "path"),
    ("wsh(sortedmulti({},{}))", 'pub const S: &str = "wsh(sortedmulti({},{}))";', "wsh(sortedmulti({},{}))", "script"),
    ("testnet4", 'pub const C: &str = "testnet4";', "testnet4", "chain"),
    ("Try starting it with --software-render.", 'pub const H: &str = "Try starting it with --software-render.";',
     "Try starting it with --software-render.", "command"),
    ("delta-blocks 52560", 'pub const D: &str = "delta-blocks 52560";', "delta-blocks 52560", "command"),
    ("<!DOCTYPE html>", 'pub const F: &str = "<!DOCTYPE html>";', "<!DOCTYPE html>", "file"),
    ("<row title>", 'let k = ("<row title>", x);', "<row title>", "key"),
    ("T-GR-01", 'pub const I: &str = "T-GR-01";', "T-GR-01", "id"),
    ("§8 step 2", 'let k = ("§8 step 2", X);', "§8 step 2", "id"),
    ("libX11", 'pub const T: &str = "libX11";', "libX11", "token"),
    ("Vpub", 'let k = ["Vpub", "Upub"];', "Vpub", "list"),
    ("Heir", 'fn f(k: &str) -> u8 { match k { "Heir" => 1, _ => 0 } }', "Heir", "compared"),
    ("mr repair", 'match x {\n    ("mr repair", _) => {}\n}', "mr repair", "compared"),
    ("Done", 'pub const D: &str = "Done";\nfn f(x: &str) -> bool { x == texts::D }', "Done", "compared"),
    ("Run it", 'pub const R: &str =\n    "Run it";\nfn f(x: &str) -> bool { x == R }', "Run it", "compared"),
    ("warning: tip height ", 'pub const P: [&str; 2] = [\n    "warning: tip height ",\n    "warning: the tip",\n];',
     "warning: tip height ", "list"),
    ("Ready now", 'fn f(k: u8) -> (&str, &str) {\n    match k {\n        1 => (\n            "Ready now",\n            "Go on",\n        ),\n        _ => ("", ""),\n    }\n}', "Ready now", "list"),
    ("Send it", 'fn f() {\n    g(\n        "Send it",\n        "Wait here",\n    );\n}', "Send it", None),
    ("Ready", 'fn f(l: &str) -> String {\n    l.replace(\n        "Ready",\n        "x",\n    )\n}', "Ready", "compared"),
    ("wallet birth: {c} {h}", 'fn f(c: &str, h: &str) -> String { format!("wallet birth: {c} {h}") }\nfn g(x: &str) -> bool { x.strip_prefix("wallet birth: ").is_some() }',
     "wallet birth: {c} {h}", "record"),
    ("set id {s}", 'fn f(l: &str, s: &str) -> bool { l == format!("set id {s}") }', "set id {s}", "record"),
    ("payload {x} of {y}", 'fn f(x: u8, y: u8) -> String {\n    // not words: a line of a file format.\n    format!("payload {x} of {y}")\n}',
     "payload {x} of {y}", "record"),
    ("Recheck balance", 'pub const R: &str = "Recheck balance";', "Recheck balance", None),
    ("Send", 'pub const S: &str = "Send";', "Send", None),
    ("{e_title} opens to your heirs on {date}.", 'pub fn t(e_title: &str, date: &str) -> String { format!("{e_title} opens to your heirs on {date}.") }',
     "{e_title} opens to your heirs on {date}.", None),
]

SP6_OLD = "import { A } from \"a.slint\";\n\nexport component C {\n    Foo { }\n}\n"
SP6_NEW = ("import { A } from \"a.slint\";\nimport { YourScreens, YourScreensHost } from \"yours/host.slint\";\n\n"
           "export component C {\n    Foo { }\n    if YourScreens.current != \"\": YourScreensHost { }\n}\n")


def self_test():
    bad = 0
    for name, src, want in LEXER_CASES:
        got = [v for _, _, v in lex(src)]
        if got != want:
            print("FAIL lexer: %s" % name)
            bad += 1
    for value, snippet, lit_value, want in WORDS_CASES:
        idx = Index([("snippet.rs", snippet)])
        hit = [lit for lit in literals(snippet) if lit.value == lit_value]
        got = marker(hit[0], idx) if hit else "no such literal"
        if got != want:
            print("FAIL words-self-test: %s" % value)
            bad += 1
    if not sp6_ok("shell.slint", SP6_OLD, SP6_NEW):
        print("FAIL rename-self-test: SP-6 lines accepted")
        bad += 1
    if sp6_ok("shell.slint", SP6_OLD, SP6_NEW.replace("Foo { }", "Bar { }")):
        print("FAIL rename-self-test: a changed line refused")
        bad += 1
    if sp6_ok("shell.slint", SP6_OLD, SP6_NEW + "// more\n"):
        print("FAIL rename-self-test: an extra line refused")
        bad += 1
    if bad:
        return 1
    print("self-test: %d lexer, %d words, 3 rename cases ok" % (len(LEXER_CASES), len(WORDS_CASES)))
    return 0


STAGES = {
    "goldens": stage_goldens, "literals": stage_literals, "rename": stage_rename, "names": stage_names,
    "words": stage_words, "all": stage_all,
}


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) == 3 and argv[0] == "words" and argv[1] == "--list":
        if not os.path.isdir(argv[2]):
            sys.stderr.write("usage: scripts/p0-invariants.sh words --list DIR (DIR must be an existing directory)\n")
            return 2
        return stage_words_list(argv[2])
    if len(argv) == 1 and argv[0] in STAGES:
        return STAGES[argv[0]]()
    sys.stderr.write("usage: scripts/p0-invariants.sh goldens|literals|rename|names|words|all | --self-test | words --list DIR\n")
    return 2


try:
    sys.exit(main(sys.argv[1:]))
except CannotRun as e:
    print("p0-invariants: cannot run: %s" % e)
    sys.exit(3)
PY
