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
    in both states, row 4's lead says "above", and the re-Mint part lists the reason line.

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
              f"{any(l.startswith('  sealed in a tamper-evident bag: ') for l in block)}: {n} plates")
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

sys.exit(1 if fails else 0)
