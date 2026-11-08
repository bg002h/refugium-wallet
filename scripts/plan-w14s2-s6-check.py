#!/usr/bin/env python3
"""plan-w14s2-s6-check.py: machine checks of the S6 build plan (its static part).

Reads (paths from the environment):
  PLAN, SPEC, COV, FOLLOWUPS   the plan, the spec, the coverage TSV, the follow-ups file
  SPEC_UI                      SPEC_ui, read only by --want-green-docs
Usage: plan-w14s2-s6-check.py [--want-post-edits] [--want-green-docs]
Run from the repository root (the `existing:` check reads crates/*/tests/*.rs).
Exit 0 = all ok; exit 1 = at least one `FAIL` line printed.

Checks:
 1. the plan's row index equals S6-11's new tests (an `mr-gui ` prefix = gui), none twice;
 2. the plan's CHANGE lines equal S6-11's "Existing tests that change" plus the CHANGE+ lines
    the plan adds; each name is a `fn` in its binary's test file;
 3. every FILTER line names only index rows of its group; the FILTER union is the index
    minus the GREEN-only row (plan line `GREENONLY <row>`), which has its own line;
 4. the coverage TSV: every spec unit of S6-1..S6-8 (a paragraph, list item, table row or
    fenced block) has a line whose quote occurs in it; each quote occurs exactly once in the
    spec; each row is an index row, `existing:<fn>`, `GATE:<id>` (an mr-row, verify-row or
    mr-cmd id of the spec, or `walk-texts`) or `NOT:<owner>`; every S6-11 test is used;
    S6-12 items 1..8 and S6-10 errata E1..E11 each have a plan line (`ITEM n ...`,
    `ERRATUM S6-En ...`);
 5. every `## s6-` FOLLOWUPS entry has a `DISP <name> <applied|parked|closed|moot> ...` line
    in the plan, and every DISP line names an entry (or the one S0 files);
 6. S0's spec edits E1..E9: the spec holds the old text (before S0) or the new (after S0);
    with --want-post-edits only the new. Sections 1 to 4 read the spec with E7..E9 applied in
    memory when S0 has not run, so the plan's S6-11 rows and coverage lines are checked now;
 7. --want-green-docs: SPEC_ui holds the three S6-12 edits (pointer after S5's, the two-kit
    no-card bullet, section 10.3's five kinds) and not the old text.
Does not check: whether a row's expectation is what the spec means.
"""
import glob
import os
import re
import sys

fails = 0


def fail(msg):
    global fails
    fails += 1
    print("FAIL", msg)


def env(k, need=True):
    v = os.environ.get(k)
    if not v and need:
        print("FAIL missing environment variable", k)
        sys.exit(1)
    return v


post = "--want-post-edits" in sys.argv
green_docs = "--want-green-docs" in sys.argv
plan = open(env("PLAN"), encoding="utf-8").read()
spec = open(env("SPEC"), encoding="utf-8").read()
cov = open(env("COV"), encoding="utf-8").read()
fu = open(env("FOLLOWUPS"), encoding="utf-8").read()

EDITS = [
    ("E1", "mismatch the holder sees on every visit. The\n  Ruled (b).",
     "mismatch the holder sees on every visit.\n  Ruled (b)."),
    ("E2", "- **S6-E7 (W65, W66).**", "- **S6-E8 (W65, W66).**"),
    ("E3", "@8b0d8d16:L728 \"**Step 6's kit cards**", "@8b0d8d16:L725 \"**Step 6's kit cards**"),
    ("E4", "```mr-row S6-M07 an Executor who keeps no heir's card still gets a kit, unsealed\n",
     "```mr-row S6-M07 an Executor who keeps no heir's card still gets a kit (helper1, no card: none line); "
     "the Sealed heir's kit (heir1) holds the bag\n"),
    ("E5", "differs only in the re-mint line's `--height` and `--time`,",
     "differs only in the re-mint line's `--height`, `--time` and consent flags,"),
    ("E6", "(`Verify`, `Procedure` in\nat mr:crates/mr-cli/src/main.rs@e329ab29:L121",
     "(`Verify`, `Procedure` in mr:crates/mr-cli/src/main.rs\n(at mr:crates/mr-cli/src/main.rs@e329ab29:L121"),
    ("E7", "and this heir's key plates are in Carol's kit (Executor).\"\n\n## S6-4",
     "and this heir's key plates are in Carol's kit (Executor).\"\n\n"
     "A kit whose `card: none (\u2026)` line names a token with no `kit <token> (helper):` kit that\n"
     "reads so is a plain \"Kit\" card too (FOLLOWUPS `s6-spec-r2-m1`): no line then names a card\n"
     "the page does not show. Nothing is refused; mr's lines on both plain cards name the token,\n"
     "and either card's Save writes its block (\u00a7S6-6).\n\n## S6-4"),
    ("E8", "\n\nThe staging file and the walk ledger (W67's class line)",
     "\n- **S6-E10 (s6-spec-r2-m1).** SPEC_ui \u00a78.3's \"A kit whose lines do not read so (the header's token is "
     "no row's, or it lacks an `ms1 plates:` or `mk1 plates:` line of these forms)\": a kit whose "
     "`card: none (\u2026)` line names a token with no `kit <token> (helper):` kit that reads so does not read "
     "so either (\u00a7S6-3). Why: its no-card line would name \"<title>'s kit\" while that card is titled "
     "\"Kit\".\n\nThe staging file and the walk ledger (W67's class line)"),
    ("E9", "\n| s6_emergency_plate_line |",
     "\n| s6_executor_kit_plain | \u00a7S6-3: with `kit helper1 (helper):` reading (`mk1 plates: seats @0, @1`) "
     "Bob's Heir card reads, no-card line \"The card and this heir's key plates are in Carol's kit.\"; with it "
     "naming seat @7 (no such seat), Carol's Executor card and Bob's Heir card are plain \"Kit\" cards, Bob's "
     "with no tiles, no no-card line and notes starting `kit cosigner1 (heir):` then its `card: none (\u2026)` "
     "line; Alice's card and Carol's Heir card (when she has one) still read; no total; with no `(helper)` kit "
     "at all Bob's card is plain |\n| s6_emergency_plate_line |"),
]

# E7..E9 only insert text, so the old anchor stays in the new text. A spec that is not yet
# post-S0 is read with E7..E9 applied in memory (spec_eff): the coverage map, the unit list
# and the S6-11 tables are checked against the spec as S0 leaves it. Sections 1 to 4 use it.
spec_real = spec
spec_eff = spec
for eid, old, newt in EDITS:
    if eid in ("E7", "E8", "E9") and newt not in spec_eff and spec_eff.count(old) == 1:
        spec_eff = spec_eff.replace(old, newt)
spec = spec_eff

# ---- the spec's S6-11 tables -------------------------------------------------------------
s11 = spec[spec.index("## S6-11 Tests"):spec.index("## S6-12 ")]
ex_part, new_part = s11.split("**New tests**")
existing = []
for m in re.finditer(r"^\| (refugium-view|mr-gui) ([a-z_0-9]+)::([a-z_0-9]+) \|", ex_part, re.M):
    existing.append((m.group(1), m.group(2), m.group(3)))
new = []
for m in re.finditer(r"^\| (mr-gui )?(s6_[a-z_0-9]+) \|", new_part, re.M):
    new.append(("gui" if m.group(1) else "view", m.group(2)))
if len(existing) != 3:
    fail(f"spec S6-11 existing table has {len(existing)} tests, expected 3")
if len(new) != 10:
    fail(f"spec S6-11 new table has {len(new)} tests, expected 10")

# ---- 1. row index -------------------------------------------------------------------------
idx = {}
for m in re.finditer(r"^\| `(s6_[a-z_0-9]+)` \| (view|gui) \| (G\d) \|$", plan, re.M):
    if m.group(1) in idx:
        fail(f"row {m.group(1)} twice in the index")
    idx[m.group(1)] = (m.group(2), m.group(3))
want = {n: c for c, n in new}
got = {n: c for n, (c, _) in idx.items()}
if got != want:
    fail(f"index s6_ rows differ from S6-11: only in plan {sorted(set(got) - set(want))}, "
         f"only in spec {sorted(set(want) - set(got))}, crate mismatch "
         f"{sorted(n for n in got if n in want and got[n] != want[n])}")

# ---- 2. CHANGE lines ----------------------------------------------------------------------
crate_of = {"view": "refugium-view", "gui": "mr-gui"}
changes = []
for m in re.finditer(r"^(CHANGE\+?) (view|gui) ([a-z_0-9]+) ([a-z_0-9]+) (G\d)$", plan, re.M):
    changes.append(m.groups())
spec_changes = {("view" if c == "refugium-view" else "gui", b, n) for c, b, n in existing}
plan_base = {(c, b, n) for k, c, b, n, g in changes if k == "CHANGE"}
if plan_base != spec_changes:
    fail(f"CHANGE lines differ from S6-11: {sorted(plan_base ^ spec_changes)}")
if len({(c, b, n) for k, c, b, n, g in changes}) != len(changes):
    fail("a CHANGE name twice")
for k, c, b, n, g in changes:
    files = glob.glob(f"crates/{crate_of[c]}/tests/{b}.rs")
    if not files or not re.search(rf"^\s*(async )?fn {n}\(", open(files[0], encoding="utf-8").read(), re.M):
        fail(f"CHANGE test {n} is not a fn in crates/{crate_of[c]}/tests/{b}.rs")

# ---- 3. FILTER lines ----------------------------------------------------------------------
green_only = set(re.findall(r"^GREENONLY (s6_[a-z_0-9]+)$", plan, re.M))
used = []
for m in re.finditer(r"^FILTER (G\d) (view|gui) ([a-z_0-9]+) ((?:s6_[a-z_0-9]+ ?)+)$", plan, re.M):
    g, c, b, names = m.groups()
    for n in names.split():
        used.append(n)
        if n not in idx:
            fail(f"FILTER {g} names {n}, not an index row")
        elif idx[n] != (c, g):
            fail(f"FILTER {g} names {n}, whose index entry is {idx[n]}")
if sorted(used) != sorted(set(idx) - green_only) and sorted(used) != sorted(idx):
    fail(f"FILTER union differs from the index: {sorted(set(idx) ^ set(used))}")
if len(used) != len(set(used)):
    fail("a FILTER name twice")

# ---- 4. coverage map ----------------------------------------------------------------------
lines = spec.split("\n")
s = next(i for i, l in enumerate(lines) if l.startswith("## S6-1 "))
e = next(i for i, l in enumerate(lines) if l.startswith("## S6-9 "))
units, cur, fence, start = [], [], False, None


def flush():
    global cur, start
    if cur:
        units.append((start + 1, "\n".join(cur)))
    cur, start = [], None


for i in range(s, e):
    l = lines[i]
    if l.startswith("```"):
        if not fence:
            flush()
            fence, cur, start = True, [l], i
            continue
        cur.append(l)
        fence = False
        flush()
        continue
    if fence:
        cur.append(l)
        continue
    if l.startswith("#") or not l.strip():
        flush()
        continue
    if re.match(r"^\|[-| ]+\|$", l):
        continue
    if re.match(r"^(- |\d+\. |\|)", l):
        flush()
    if start is None:
        start = i
    cur.append(l)
flush()
gate_ids = set(re.findall(r"^```(?:mr-row|verify-row|mr-cmd) (\S+)", spec, re.M)) | {"walk-texts"}
test_fns = set()
for f in glob.glob("crates/*/tests/*.rs"):
    test_fns |= set(re.findall(r"^\s*fn ([a-z_0-9]+)\(", open(f, encoding="utf-8").read(), re.M))
covered = set()
rows_used = set()
for n, raw in enumerate(l for l in cov.split("\n") if l):
    parts = raw.split("\t")
    if len(parts) != 3:
        fail(f"coverage line {n + 1} does not have 3 fields")
        continue
    q, sec, rows = parts
    c = spec.count(q)
    if c != 1:
        fail(f"coverage quote on line {n + 1} occurs {c} times in the spec (need 1): {q[:50]!r}")
        continue
    hit = [i for i, (ln, t) in enumerate(units) if q in t]
    if len(hit) != 1:
        fail(f"coverage quote on line {n + 1} is in {len(hit)} units of S6-1..S6-8: {q[:50]!r}")
        continue
    covered.add(hit[0])
    for r in re.split(r",(?=[^ ])", rows):
        if r.startswith("NOT:"):
            if len(r) < 8:
                fail(f"coverage line {n + 1}: NOT: without an owner")
        elif r.startswith("existing:"):
            rows_used.add(r[9:])
            if r[9:] not in test_fns:
                fail(f"coverage line {n + 1}: {r[9:]} is not a test fn")
        elif r.startswith("GATE:"):
            if r[5:] not in gate_ids:
                fail(f"coverage line {n + 1}: {r} is not a spec gate row")
        elif r in idx:
            rows_used.add(r)
        else:
            fail(f"coverage line {n + 1}: {r!r} is not in the index")
for i, (ln, t) in enumerate(units):
    if i not in covered:
        fail(f"spec unit at line {ln} has no coverage line: {t[:60]!r}")
need = {n for _, n in new} | {n for _, _, n in existing}
for n in sorted(need - rows_used):
    fail(f"S6-11 test {n} is used by no coverage line")
for k in range(1, 9):
    if not re.search(rf"^ITEM {k} \S+", plan, re.M):
        fail(f"no `ITEM {k}` line (S6-12 item {k})")
for k in range(1, 12):
    if not re.search(rf"^ERRATUM S6-E{k} \S+", plan, re.M):
        fail(f"no `ERRATUM S6-E{k}` line (S6-10)")

# ---- 5. FOLLOWUPS dispositions ------------------------------------------------------------
heads = re.findall(r"^## (s6-[a-z0-9-]+)$", fu, re.M)
disp = dict(re.findall(r"^DISP (s6-[a-z0-9-]+) (applied|parked|closed|moot)\b", plan, re.M))
filed_by_s0 = {"s6-no-card-line-executor-kit"}
for h in heads:
    if h not in disp:
        fail(f"FOLLOWUPS entry {h} has no DISP line")
for d in disp:
    if d not in heads and d not in filed_by_s0:
        fail(f"DISP line names {d}, which is no FOLLOWUPS entry")
if post:
    for h in filed_by_s0:
        if h not in heads:
            fail(f"after S0, FOLLOWUPS must hold {h}")

# ---- 6. S0 spec edits ---------------------------------------------------------------------
for eid, old, newt in EDITS:
    has_old, has_new = old in spec_real, newt in spec_real
    if has_new and (not has_old or old in newt):
        pass
    elif has_old and not has_new and not post:
        pass
    else:
        fail(f"spec edit {eid}: old={has_old} new={has_new} (post-S0 wanted={post})")

# ---- 7. SPEC_ui after G8 ------------------------------------------------------------------
if green_docs:
    ui = re.sub(r"\s+", " ", open(env("SPEC_UI"), encoding="utf-8").read())
    p6 = "Step 6 of the Build my own entry is specified in design/SPEC_w14s2_s6_kits.md."
    p5 = "design/SPEC_w14s2_s5_seeds.md."
    if ui.count(p6) != 1:
        fail("SPEC_ui lacks the S6 pointer (S6-12 item 2)")
    elif p5 not in ui or ui.index(p5) > ui.index(p6):
        fail("SPEC_ui: the S6 pointer is not under S5's pointer (the S6 build starts after S5 lands)")
    bullet = ("The card and this heir's key plates are in <the Executor row's title>'s kit (Executor).")
    old_line = ("\"The card and this heir's key plates are in <the Executor row's title>'s kit.\" "
                "(the row whose token mr's `card: none` line names);")
    if ui.count(bullet) != 1 or old_line not in ui or ui.index(old_line) > ui.index(bullet):
        fail("SPEC_ui: the two-kit no-card bullet is not directly under the existing one (S6-12 item 7)")
    five = ("It writes exactly five kinds of file: three only to a path the holder picks in a save dialog, "
            "a minted card's \"Save as text file…\" (§8.3), a Build my own kit card's \"Save this kit's notes\" "
            "(design/SPEC_w14s2_s6_kits.md §S6-6) and \"Save unsigned PSBT…\" (§12.3); and the scan record,")
    if five not in ui or "It writes exactly four kinds of file" in ui:
        fail("SPEC_ui section 10.3 lacks the five-kinds text (S6-12 item 8)")
    if "and the text files hold role tokens, never names" not in ui or "and the text file holds role tokens" in ui:
        fail("SPEC_ui section 10.3: 'the text files hold role tokens, never names' (S6-12 item 8)")

print(f"plan check: {len(idx)} rows, {len(changes)} CHANGE, {len(units)} spec units, "
      f"{len([1 for l in cov.split(chr(10)) if l])} coverage lines, {len(heads)} follow-ups, {fails} failure(s)")
sys.exit(1 if fails else 0)
