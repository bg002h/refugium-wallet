#!/usr/bin/env python3
"""Walk-2 PR 3 spec check (UI spec errata D24-E26 to D24-E28): runs `mr` (built at
mnemonic-refugium 922027fe, on PATH) with the example's records and the 2of3-heir test
records, then checks the spec's reading rules against what mr prints:

  - D24-E27: the set-end warning pattern matches mr's set-end lines (preset `none`
    and `classic`) and no other warning line;
  - D24-E27: every capitalised placeholder in the Minted texts has a placeholder-legend
    line in the spec, and every legend word occurs in some Minted text;
  - D24-E28: each kit block reads as "Reading a kit" says (header, ms1 and mk1 lines,
    sealed, card: none), every later plate line names a kit or is "other", and the
    plate totals are the ones the spec quotes;
  - D24-E26: each refusal row's pattern matches the refusal mr prints for it;
  - r1 fold, I-1: the "Key record" column rule, run on field texts (the example's
    records, an unpathed `[FP]xpub`, a bare xpub, an mk1 plate, no record), and the
    example records' fingerprints occur in mr's Minted text; the spec holds the rule;
  - r1 fold, I-2: the example Mint's kit notes carry the request's tip (`--height 324700
    --time 1790985704`), and the spec keeps the block with the card;
  - r1 fold, I-3, I-4: step 4's order sentences put the consents before a Mint's result
    in both states, row 4's lead says "above", and the re-Mint part lists the reason line;
  - r2 fold, I-1: a kit card's plate count and count line, built by the spec's rule from
    mr's kit lines on the owner-heir runs, give the spec's examples, the executor-mode
    heir's kit "1 plate" / "1 plate: seed plate P"; the spec holds the singular and the
    widened not-selectable list and build impact 12; with `--followups <path>` (the
    follow-ups file; not named here, so ci/code-docs-check.sh keeps it a docs file),
    that file holds build impact 12 and the r2 deferred minors entry (M-1 to M-4, N-1).
    Without the flag those two checks print "not run" and do not count as passes.

Not covered: layout, focus order, rendering and the build (no code changes in this PR);
the leads' English; Restore, Balance, Receive and Send.
Exit 0 when every check passes, 1 otherwise.
"""
import os
import re
import subprocess
import sys

# Run from the repo root; SPEC= points the check at another copy (its RED test).
SPEC = os.environ.get("SPEC", "design/SPEC_ui_refugium_wallet.md")
FOLLOWUPS = sys.argv[sys.argv.index("--followups") + 1] if "--followups" in sys.argv else None
R0 = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ"
R1 = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn"
SS1 = "@1=[9a6a2580/270028h/1h/1h]tpubDCCa6we38HRkbQDvVVhC9dmXUnkV1W2NUrLw6otfULi1m1QmtPrrTDQbqUhLXc1DPBWZB8tzUJ6CeSCchtkvMNSnc2RrYBKrXCRmxVSTmkn"
SS2 = "@2=[8c7e2500/270028h/1h/2h]tpubDCMDpeEUw9snGqp9eGbtRkCX88y2TYPJRJsRusqSMPMpA2HBWqZSXL1QUJVi8C5ifeNPTid625WdoHXcUnsfY7P31t8SA7eUkRQydUaNdAG"
SS3 = "@3=[5d388376/270028h/1h/3h]tpubDCNt3mHoq5qgbtSseWrgu9NZQugzxD6ptgjnvxQBhuMuE9RwxYurwnNPVeSKgR7ua28eH1cm2XmcmFff9QCtsKKHwBGJBdzk5zenfY52vaK"
TIP = ["--network", "signet", "--height", "324700", "--time", "1790985704",
       "--no-other-cards-on-these-paths"]
OH = ["--template-preset", "owner-heir", "--role", "creator=creator:B",
      "--role", "heir1=heir:P", "--seat-map", "B,P"]

fails = 0


def check(ok, what):
    global fails
    print(("ok   " if ok else "FAIL ") + what)
    if not ok:
        fails += 1


def mr(*args):
    p = subprocess.run(["mr", "create", *TIP, *args], capture_output=True, text=True)
    return p.returncode, p.stdout.splitlines(), p.stderr.splitlines()


MINTS = {
    "example (sealed)": ["--preset", "none", *OH, "--keys", R0, "--keys", R1],
    "open": ["--preset", "none", *OH, "--heir-card", "heir1=open", "--keys", R0, "--keys", R1],
    "executor": ["--preset", "none", *OH, "--role", "helper1=helper",
                 "--heir-card", "heir1=executor:helper1", "--keys", R0, "--keys", R1],
    "taproot": ["--preset", "none", "--template-preset", "owner-heir-tr", "--role",
                "creator=creator:B", "--role", "heir1=heir:P", "--seat-map", "B,P",
                "--keys", R0, "--keys", R1],
    "classic": ["--preset", "classic", *OH, "--keys", R0, "--keys", R1],
    "2of3, co-signer": ["--preset", "none", "--template-preset", "2of3-heir", "--role",
                        "creator=creator:B", "--role", "cosigner1=cosigner:G", "--role",
                        "heir1=heir:P", "--seat-map", "B,B,G,P", "--same-seed",
                        "--keys", R0, "--keys", SS1, "--keys", SS2, "--keys", SS3],
    "2of3, two seeds in one kit": ["--preset", "none", "--template-preset", "2of3-heir",
                                   "--role", "creator=creator:B,G", "--role",
                                   "heir1=heir:P", "--seat-map", "B,B,G,P", "--same-seed",
                                   "--keys", R0, "--keys", SS1, "--keys", SS2,
                                   "--keys", SS3],
}
# The spec's quoted plate totals ("Plates to engrave") per run.
TOTALS = {"example (sealed)": 6, "executor": 7, "2of3, co-signer": 14,
          "2of3, two seeds in one kit": 9}

SET_END = re.compile(r"^warning: (slot [0-9]+ ends|slots [0-9, -]+ end) at epoch [0-9,]+ "
                     r"\(height [0-9,]+, ≈ after the year 9999\)$")
HEADER = re.compile(r"^kit (\S+) \((creator|co-signer|heir|helper)\):$")
MS1 = re.compile(r"^  ms1 plates: (none|seed [A-P](, seed [A-P])*)$")
MK1 = re.compile(r"^  mk1 plates: (none|seat @\d+|seats @\d+(, @\d+)+)$")
NOCARD = re.compile(r"^  card: none \(the card and the mk1 plates are with executor (\S+)\)$")
TOTAL = re.compile(r"^(\d+) kit mk1 plates? \+ (\d+) extra plates?$")
MK1LINE = re.compile(r"^kit mk1 plate for seat @\d+: .* \((kit (\S+)|kits ([^:]+): one plate each)\)$")

spec = open(SPEC).read()
legend = re.search(r"\*\*Placeholder legend\*\* \[D24-E27\](.*?)\(These are the", spec, re.S).group(1)
legend_words = set(re.findall(r"\b[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)+\b|\b(?:SEEDS|XPUB|FP|PATH|LANGUAGE|HEIGHT|TIME|LEAD)\b", legend))
NOT_PLACEHOLDERS = {"BIP", "PSBT", "SHA", "USB", "QR", "PIN", "NFC", "UNSPENDABLE", "X", "I"}

# r2 fold, I-1: seat names of the owner-heir runs (@0 Owner, @1 Heir).
SEAT_NAMES = {"0": "Owner", "1": "Heir"}
OWNER_HEIR_RUNS = {"example (sealed)", "open", "executor", "taproot", "classic"}


def plates(n):
    return "1 plate" if n == 1 else f"{n} plates"


def count_line(block):
    """The spec's count line for a kit, from its lines (§8.3 "What step 5 shows")."""
    ms1 = next(l for l in block if MS1.match(l))
    mk1 = next(l for l in block if MK1.match(l))
    card = not any(NOCARD.match(l) for l in block)
    seeds = [] if ms1.endswith("none") else re.findall(r"seed ([A-P])", ms1)
    keys = [] if mk1.endswith("none") else [SEAT_NAMES[j] for j in re.findall(r"@(\d+)", mk1)]
    parts = (["the card"] if card else []) + \
        ([("seed plate " if len(seeds) == 1 else "seed plates ") + ", ".join(seeds)] if seeds else []) + \
        ([("key plate for " if len(keys) == 1 else "key plates for ") + ", ".join(keys)] if keys else [])
    n = int(card) + len(seeds) + len(keys)
    return plates(n), plates(n) + ": " + "; ".join(parts)


COUNT_LINES = {}
all_caps = set()
for name, args in MINTS.items():
    code, out, err = mr(*args)
    check(code == 0, f"{name}: mint exit 0")
    warnings = [l for l in out + err if l.startswith("warning: ")]
    set_end = [l for l in warnings if SET_END.match(l)]
    check(len(set_end) == 1, f"{name}: one set-end warning matches ({set_end})")
    check(all(SET_END.match(l) is None for l in warnings if "after the year 9999" not in l),
          f"{name}: no other warning matches the set-end pattern")
    all_caps |= set(re.findall(r"\b[A-Z][A-Z0-9_]+\b", "\n".join(out + err))) - NOT_PLACEHOLDERS
    # D24-E28: read the plate lines.
    start = next(i for i, l in enumerate(out) if l.startswith("kit "))
    end = out.index("closing checklist:")
    plate = out[start:end]
    kits, i, rest = [], 0, []
    while i < len(plate):
        m = HEADER.match(plate[i])
        if m:
            block = [plate[i]]
            i += 1
            while i < len(plate) and plate[i].startswith("  "):
                block.append(plate[i])
                i += 1
            kits.append((m.group(1), block))
        else:
            rest.append(plate[i])
            i += 1
    tokens = [t for t, _ in kits]
    count = 0
    for token, block in kits:
        ms1 = [l for l in block if MS1.match(l)]
        mk1 = [l for l in block if MK1.match(l)]
        check(len(ms1) == 1 and len(mk1) == 1, f"{name}: kit {token} reads (ms1, mk1 lines)")
        nocard = any(NOCARD.match(l) for l in block)
        seeds = 0 if ms1[0].endswith("none") else ms1[0].count("seed ")
        keys = 0 if mk1[0].endswith("none") else mk1[0].count("@")
        n = (0 if nocard else 1) + seeds + keys
        count += n
        print(f"     kit {token}: card {0 if nocard else 1}, seeds {seeds}, keys {keys}, sealed "
              f"{any(l.startswith('  sealed in a tamper-evident bag: ') for l in block)}: {plates(n)}")
        if name in OWNER_HEIR_RUNS:
            COUNT_LINES[(name, token)] = count_line(block)
            print(f"     kit {token} card: {COUNT_LINES[(name, token)]}")
    owned, other = 0, []
    for l in rest:
        m = MK1LINE.match(l)
        named = []
        if m:
            named = [m.group(2)] if m.group(2) else m.group(3).split(", ")
        elif re.match(r"^kit (\S+)[,:] ", l):
            named = [re.match(r"^kit (\S+)[,:] ", l).group(1)]
        if named:
            check(all(t in tokens for t in named), f"{name}: later line names kits {named}")
            owned += 1
        else:
            other.append(l)
    tot = [TOTAL.match(l) for l in other if TOTAL.match(l)]
    check(len(tot) == 1, f"{name}: one '<k> kit mk1 plates + <e> extra plates' line")
    total = count + int(tot[0].group(2))
    print(f"     Plates to engrave: {total}; later lines to kits: {owned}; other lines: {len(other)}")
    if name in TOTALS:
        check(total == TOTALS[name], f"{name}: total {total} == spec's {TOTALS[name]}")

missing = sorted(all_caps - legend_words)
unused = sorted(legend_words - all_caps)
check(not missing, f"placeholder legend covers every placeholder (missing: {missing})")
check(not unused, f"every legend word occurs in mr's Minted texts (unused: {unused})")

# D24-E26: each row's pattern against the refusal mr prints for it.
ROWS = [
    ("row 1, record at another path",
     ["--preset", "none", *OH, "--keys", "@0=" + R1[3:], "--keys", "@1=" + R0[3:]],
     lambda l: l.startswith("seat @") and ", not at this seat's path " in l),
    ("row 1, one record on two seats",
     ["--preset", "none", *OH, "--keys", R0, "--keys", "@1=" + R0[3:]],
     lambda l: l.startswith("seat @") and ", not at this seat's path " in l),
    ("row 2, one seed's records, two letters",
     ["--preset", "none", "--template-preset", "2of3-heir", "--role", "creator=creator:B,C,G",
      "--role", "heir1=heir:P", "--seat-map", "B,C,G,P",
      "--keys", R0, "--keys", SS1, "--keys", SS2, "--keys", SS3],
     lambda l: re.match(r"^seats @\d+ and @\d+: equal master fingerprints need one letter, "
                        r"not [A-P] and [A-P]$", l) is not None),
    ("row 3, two seeds on one letter",
     ["--preset", "none", "--template-preset", "owner-heir", "--role", "creator=creator:B",
      "--role", "heir1=heir:B", "--seat-map", "B,B", "--keys", R0, "--keys", R1],
     lambda l: re.match(r"^seat @\d+ and seat @\d+ are two different seeds with letter [A-P]",
                        l) is not None),
    ("row 4, one seed inside a quorum",
     ["--preset", "none", "--template-preset", "2of3-heir", "--role", "creator=creator:B,G",
      "--role", "heir1=heir:P", "--seat-map", "B,B,G,P",
      "--keys", R0, "--keys", SS1, "--keys", SS2, "--keys", SS3],
     lambda l: l.startswith("seats @") and " hold one seed" in l and "--same-seed" in l),
    ("row 5, a kit letter no seat uses",
     ["--preset", "none", "--template-preset", "owner-heir", "--role", "creator=creator:B",
      "--role", "heir1=heir:P,O", "--seat-map", "B,P", "--keys", R0, "--keys", R1],
     lambda l: re.match(r"^role \S+ lists seed [A-P], which no seat of this card uses", l)
     is not None),
]
for what, args, row in ROWS:
    code, out, err = mr(*args)
    fl = [l[len("mr: "):] for l in out + err if l.startswith("mr: ")]
    check(code == 1 and len(fl) == 1 and row(fl[0]), f"D24-E26 {what}: {fl}")

# r1 fold, I-1: the Key record column, from the field's record text (after `@<j>=`).
def key_record_cell(record):
    if record is None:
        return "not yet"
    if record.startswith("["):
        m = re.match(r"\[([^/\]]*)", record)
        if re.fullmatch(r"[0-9A-Fa-f]{8}", m.group(1)):
            return m.group(1).lower()
    if record[:3].lower() == "mk1":
        return "mk1 plate"
    return "entered (mr reads it at Mint)"


XPUB0 = R0.split("]", 1)[1]
CELLS = [(R0[3:], "9a6a2580"), (R1[3:], "5d388376"), ("[9A6A2580]" + XPUB0, "9a6a2580"),
         (XPUB0, "entered (mr reads it at Mint)"), ("MK1 QXYZ", "mk1 plate"),
         ("[9a6a258/270028h]" + XPUB0, "entered (mr reads it at Mint)"), (None, "not yet")]
for text, want in CELLS:
    got = key_record_cell(text)
    check(got == want, f"I-1 Key record cell {str(text)[:24]!r}: {got!r} == {want!r}")
code, out, err = mr(*MINTS["example (sealed)"])
minted = "\n".join(out + err)
check("9a6a2580" in minted and "5d388376" in minted,
      "I-1 the example records' fingerprints occur in mr's Minted text")
check("--height 324700 --time 1790985704" in minted,
      "I-2 the example Mint's kit notes carry the request's tip")
flat = re.sub(r"\s+", " ", spec)
SPEC_TEXTS = [
    ("I-1 rule", 'the first `/` or `]` is 8 hexadecimal digits, those 8 digits in lower case'),
    ("I-1 other", '"entered (mr reads it at Mint)" (hint role)'),
    ("I-2 block kept", 'kept with the card (a later Mint that mr refuses changes neither it nor `<D>` in item 3)'),
    ("I-2 re-Mint keeps", 'as do the headline and set line, "Who can spend, and when", the to-do list, "Keep a copy" and "Saved to"'),
    ("I-3 before Minted", 'Before Minted, step 4 shows, in order: the intro, "What Mint makes", the first-word checks, the node line, the working line and the job line (as today), the consents and the Guided consent text, then a Mint\'s code 1 or 2 result'),
    ("I-3 on Minted", 'After the Minted section come, in order, the first-word checks, the node line, the working line and the job line, the consents and the Guided consent text, and "This Mint was refused"'),
    ("I-3 row 4", 'tick `--same-seed` above to accept it'),
    ("I-4 re-Mint reason", 'its lead [D24-E26], failure lines and code-1 reason line first'),
]
for what, t in SPEC_TEXTS:
    check(t in flat, f"spec text, {what}")
check("tick `--same-seed` below" not in flat, "spec text, row 4 no longer says 'below'")

# r2 fold, I-1: the kit card's plate count, singular and plural, against mr's kit lines.
WANT = [
    (("example (sealed)", "creator"), ("3 plates", "3 plates: the card; seed plate B; key plate for Heir")),
    (("example (sealed)", "heir1"), ("3 plates", "3 plates: the card; seed plate P; key plate for Owner")),
    (("executor", "heir1"), ("1 plate", "1 plate: seed plate P")),
]
for key, want in WANT:
    got = COUNT_LINES.get(key)
    check(got == want, f"r2 I-1 kit card {key}: {got} == {want}")
    check(f'"{want[1]}"' in flat, f"r2 I-1 spec quotes the count line {want[1]!r}")
check(any(t == "1 plate" for t, _ in COUNT_LINES.values()), "r2 I-1 some run has a one-plate kit")
R2_TEXTS = [
    ("title count", '"<n> plates", or "1 plate" when <n> is 1 (hint role; <n> below)'),
    ("count line", '"<n> plates: " ("1 plate: " when <n> is 1) and then'),
    ("not selectable", "its title and the plate count beside it, role line, tag, no-card line, "
                       "tiles and count line are not selectable blocks"),
    ("build impact 12", '12. D24-E28 (review r2 I-1): a kit card\'s plate count beside its title'),
]
for what, t in R2_TEXTS:
    check(t in flat, f"spec text, r2 I-1 {what}")
check("tiles and count line are not selectable" in flat and
      "its title, role line, tag, tiles and count line are not selectable" not in flat,
      "spec text, r2 I-1 the old not-selectable list is gone")
fu = open(FOLLOWUPS).read() if FOLLOWUPS else ""
if not FOLLOWUPS:
    print("not run: follow-up entries (pass --followups <path>)")
bi = re.search(r"## walk2-pr3-build-impact\n(.*?)\n## ", fu, re.S)
# Item 12 is owed to the build until its GREEN commit closes it (the build's
# S10 flips each item to "closed (<sha>)"). Closed means by that GREEN, ee08048:
# the sha is a prefix (7+ hex) of its full sha and names a commit in this repo.
ITEM12_GREEN = "ee08048b4a18468ffb763e24d63750b6aaf2ecbb"
item12 = re.search(r"- 12 \[D24-E28, review r2 I-1\] \((owed-to-build|closed \(([0-9a-f]{7,40})\))\): ",
                   bi.group(1)) if bi else None
item12_sha = item12.group(2) if item12 else None
item12_ok = item12 is not None and (
    item12_sha is None
    or (ITEM12_GREEN.startswith(item12_sha)
        and subprocess.run(["git", "cat-file", "-e", item12_sha + "^{commit}"],
                           capture_output=True).returncode == 0))
FOLLOWUPS and check(item12_ok,
      "FOLLOWUPS walk2-pr3-build-impact item 12 is owed-to-build, or closed by its GREEN "
      f"commit {ITEM12_GREEN[:7]} (a 7+ character prefix that git finds); got "
      f"{item12.group(1) if item12 else 'no item 12'}")
dm = re.search(r"## walk2-pr3-spec-r2-deferred-minors\n(.*?)(?:\n## |\Z)", fu, re.S)
FOLLOWUPS and check(dm is not None and "- Status: deferred-minor" in dm.group(1)
      and all(f"\n- {k}" in dm.group(1) for k in ("M-1", "M-2", "M-3", "M-4", "N-1"))
      and "Design concern (ungraded, r2)" in dm.group(1),
      "FOLLOWUPS walk2-pr3-spec-r2-deferred-minors lists M-1 to M-4, N-1 and the ungraded concern")

sys.exit(1 if fails else 0)
