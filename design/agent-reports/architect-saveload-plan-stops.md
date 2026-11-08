architect saveload-plan-stops: 6 answered; 1 prior rulings changed

# Architect: save/load v0 plan STOP-1..3 (plan 413c9f1, report b33db20, branch plan/saveload-v0)

Inputs read: author report L9-25; SPEC_gui_save_load_v0.md (SL-2 L87-93, SL-4, SL-5, SL-9, SL-10,
SL-11, SL-14 L470/L497-518, SL-15, SL-18 L599-609); plan L88-175, L245-292, L600-797; checker L393-420;
gate L59-92; create/mod.rs L606-622, L905-935, L1826-1835. Spec is unchanged since origin/main 9565dc0.
The one prior ruling changed: RULES "no `--release`" is narrowed for one measurement (Q1).

## Q1. STOP-1: the machine for the KDF freeze (SL-18 item 4)

**Answer.** No list of supported hardware exists, so no machine can be named "slowest" (grep of
SPEC_ui, the v1 plan and the coordinator found none). Rule instead: measure on the **reference
machine, an Intel Core i7-13700K under Linux x86_64 (the build host), otherwise idle, in the release
profile**; keep 262,144 KiB and raise **passes only**, by one from 3, until the minimum of five
unlocks is at least 1,000 ms. Freeze those values as P1d's last commit.

**Why.** The slowest supported machine's unlock is by definition no shorter than any supported
machine's, and the reference machine is supported (SPEC_ui L1290 D1 "Linux and Windows on x86_64"),
so 1 s there proves SL-2's floor (L90-92 "at least 1 s on the slowest supported machine") without
naming that machine. Passes, not memory, because more memory can fail or swap on a small machine
and passes only cost time. Two traps would give a false PASS of the floor, and the rule closes both:
(1) the test profile (opt-level 2, no LTO, debug assertions; Cargo.toml L66-77) runs slower than the
shipped release build (flake.nix L182 `cargo zigbuild --release`), so a test-profile 1 s can be
under 1 s shipped. The RULES "no `--release`" rule exists to keep checks on in tests. This run
asserts no behaviour, so release is required here, and only here. (2) A loaded host inflates the
time: the load average is 85 to 133 now. Measured, reference C `argon2` CLI, 256 MiB, t=3, p=1, at
that load: 0.610, 0.628, 0.640 s, so expect 4 to 6 passes. The upper bound in the old plan's L330 is
dropped: there is no slow machine to measure on, and stepping by one pass from the first reaching
1 s keeps the reference time near 1 s. Option (b) as written ("proves at least 1 s on the build host
only") is this rule without the profile, idle and raise clauses; rejected as incomplete.

**Changes (fold needed; erratum SL-E16, since SL-18 item 4 says "names the slowest supported machine").**
- Spec SL-2 L90-93: replace `phase 1's build raises the memory or the passes until one unlock takes at least 1 s on`/`the slowest supported machine (plan A5a's benchmark), and the values are frozen when v0`/`ships.` with:
  `phase 1's build keeps the memory and raises the passes until one unlock of the release build takes at least 1 s on the reference machine (an Intel Core i7-13700K under Linux x86_64, otherwise idle; plan A5a's benchmark), so at least 1 s on the slowest supported machine too, and the values are frozen when v0 ships.` (sl1_kdf_params' TRACE sentence is untouched.)
- Spec SL-18 item 4 (L604): `4. \`saveload-kdf-benchmark\`: phase 1 measures one unlock of the release build on the reference machine (§SL-2), raises the passes until it takes at least 1 s there, and freezes v0's values.`
- Spec SL-15, after SL-E15: `- **SL-E16 (architect, plan STOP-1).** Plan §3a (at design/IMPLEMENTATION_PLAN_mr_gui_v1.md@origin/main:L330 "A5 names the slowest supported machine and an upper bound for one unlock there") becomes "A5a raises the passes until one unlock of the release build takes at least 1 s on the reference machine"; this spec's §SL-2 and §SL-18 item 4 (at design/SPEC_gui_save_load_v0.md@origin/main:L604 "phase 1 names the slowest supported machine") change to match. Why: no list of supported hardware names a slowest machine, and an unlock on it is never shorter than on any supported machine, so 1 s on one supported machine proves the floor.` (Both quotes checked at origin/main.)
- Spec SL-16 table: `| Architect plan STOP-1, reference machine | Yes: SL-E16 |`
- Plan ERRATA block, after SL-E15: `ERRATA SL-E16 P1d` / `GONE SL-E16 design/IMPLEMENTATION_PLAN_mr_gui_v1.md A5 names the slowest supported machine and an upper bound for one unlock there` / `EDIT SL-E16 P1d design/IMPLEMENTATION_PLAN_mr_gui_v1.md A5a raises the passes until one unlock of the release build takes at least 1 s on the reference machine`
- Plan L256-258 (P1d step 4) becomes: `4. \`slp1_kdf_benchmark\` (ignored test in \`tests/save_file.rs\`, Linux only): fails if the first field of /proc/loadavg is 2.0 or more before or after; runs one warm-up unlock and five timed ones with \`V0\`; prints each in ms, their minimum, and both load averages. Run on the reference machine (SL-E16) as \`cargo nextest run --locked --cargo-profile release -p refugium-view --test save_file --run-ignored only --no-capture slp1_kdf_benchmark\` (release, the shipped profile; this is the one run that uses it). From 3 passes and 262,144 KiB the passes rise by one until the minimum is at least 1,000 ms; above 10 passes, STOP. The freeze commit sets \`KDF_FROZEN\` in this plan and the constants in \`format.rs\` to the same values and is the last P1d commit. A change of the \`argon2\` version in Cargo.lock before v0 ships re-runs this step.`
- Plan L634: `KDF_FROZEN pending STOP-1` becomes `KDF_FROZEN pending` (the checker accepts it; `green` still fails until the freeze). At the freeze: `KDF_FROZEN m_kib=262144 passes=<p> lanes=1 machine=Intel Core i7-13700K, Linux x86_64, release profile; min of 5 <ms> ms; load <before>/<after>`.
- Plan L104-110 (the STOP-1 bullet) becomes: `- **STOP-1 ruled** (design/agent-reports/architect-saveload-plan-stops.md Q1): the reference machine and the release profile (SL-E16, P1d step 4).`
- Plan L749 cell: `P1d: BENCH and KDF_FROZEN lines; the freeze is P1d's last commit`. L787: `the slowest-machine benchmark itself (STOP-1)` becomes `the reference-machine benchmark itself (its numbers are in the KDF_FROZEN line)`. L796-797 bullet becomes `- SL-18 item 4 and three phase-3 and phase-5 points were undecided; ruled in design/agent-reports/architect-saveload-plan-stops.md (SL-E16, SL-E17, D-15 to D-18).`
- FOLLOWUPS L3380: `- Owed: Phase 1 measures one unlock of the release build on the reference machine (Intel Core i7-13700K, Linux x86_64, otherwise idle), raises the passes until it takes at least 1 s there and freezes v0's values (SL-E16).`
- Checker L396: the frozen regex becomes `r"^KDF_FROZEN m_kib=262144 passes=([3-9]|10) lanes=1 machine=.+"` (so a freeze below the spec's values cannot pass). L419 message: `KDF_FROZEN is pending: the freeze commit (P1d step 4) has not landed`. Gate part 3: add `sed 's/^KDF_FROZEN .*/KDF_FROZEN m_kib=262144 passes=2 lanes=1 machine=x/' "$PLAN" > "$w/plan-kdf"` and `prove "KDF below the floor" "KDF_FROZEN line is neither" PLAN="$w/plan-kdf"`. Gate header L22: `the slowest-machine KDF benchmark` becomes `the reference-machine KDF benchmark`.

## Q2a. STOP-2: an item of a kind this build does not open

**Answer.** Do not list it or count it. Keep its records byte for byte. A file with no item this
build opens gives T14, as in phase 1. The author's "Unknown item" row is rejected: it adds a new
text, a disabled control and a one-row case, and gives the holder nothing to do.

**Why.** SL-2 L114 already keeps unknown records on every save. SL-5 L279-280 already gives T14 when
no item can be opened, and D-8 places it. Hiding adds no printed text. Both options are equally
correct (nothing is lost; both block Delete), so this is the tie-break: smaller spec and printed
text. It contradicts SL-9 L337 "one row per item in file order", so it needs an erratum. The TRACE
sentences of sl3_list and sl3_one_item_direct (L497-498) stay verbatim; the rule is a new sentence.

**Changes (fold; erratum SL-E17).**
- Spec SL-9, after the sentence ending L343 `opens it directly").`: `Here an item is one whose item kind this build opens (a Create draft from phase 1; a Restore draft and a finished setup from phase 4); any other item is kept byte for byte (§SL-2), never listed or counted, and a file holding none this build opens gives T14 (§SL-5).`
- Spec SL-15: `- **SL-E17 (architect, plan STOP-2).** §SL-9 (at design/SPEC_gui_save_load_v0.md@origin/main:L337 "one row per item in file order") lists, and counts for "exactly one item", only items whose kind this build opens; others are kept and not shown, and a file with none is T14. Why: the format already keeps such records (§SL-2) and T14 already says the file holds nothing this version can open; a row the holder cannot act on adds text and no step.`
- Spec SL-16: `| Architect plan STOP-2, items this build cannot open | Yes: SL-E17 |` and `| Architect plan STOP-2 and STOP-3, D-15 to D-18 | No spec text affected |`
- Plan ERRATA block: `ERRATA SL-E17 P3` / `MANUAL SL-E17 P3`. Coverage TSV: a SL-9 line for the new sentence, row `slp3_unopenable_items_hidden`.
- New row, view/save_file/P3: `| \`slp3_unopenable_items_hidden\` | A Create draft and an item of item kind 9 open the draft directly, no list; two Create drafts and a kind-9 item list two rows; only kind-9 items give T14 and no file open; a save keeps the kind-9 item's records byte-identical | a row or a count for an item this build cannot open, or that item dropped at save |` (kind 9 is unknown to every v0 phase, so the row holds from P3 to P7).
- DISP L712: `... the T14 row (slp1_t14_no_create_draft); an item kind this build does not open is kept and not listed (SL-E17, row slp3_unopenable_items_hidden)`

## Q2b. STOP-2: the file after its last listed draft is deleted

**Answer.** The list stays open with no rows and its Go back. No text is added. Go back closes the
file, as SL-9 says. If the file is opened again, it gives T14 (D-8).

**Why.** SL-9 L352 "Delete removes the item's records and saves at once; the list stays." already
decides this; only the zero case was unread. Closing the file with T14 would add a second outcome
and a rule. No erratum.

**Changes (fold).** Plan, after D-14: `- **D-15 Empty list (STOP-2, r1-m4).** When Delete removes the last listed item the list stays, with no rows and its Go back (SL-9 "the list stays"); no text is added. Opened again, such a file gives T14 (D-8, SL-E17).`
New row, view/save_file/P3: `| \`slp3_empty_list_after_last_delete\` | Deleting the only listed draft leaves the list with no rows and Go back, and the file open; after Go back, opening the file gives T14 | a list that closes itself, a row left, or the file deleted |`
DISP L703 tail: `; the zero-item file keeps an empty list (D-15, row slp3_empty_list_after_last_delete)`

## Q2c. STOP-2: does a Create draft's name follow its entry?

**Answer.** Yes. Each save of the draft remakes its name from the entry chosen then, and keeps the
date. A "made once" name would be wrong data on the list. It would also have no defined value when
first made: a new Create starts as `entry: Entry::Preset` with no preset (create/mod.rs L610-614),
and the entry switches in place (`choose_build_my_own` L912-924, `choose_preset` L1826-1835). So a
draft saved at step 1 gets a name with no defined value, or a stale one. The author's "made once" is
rejected for that reason.

**Why no erratum.** SL-9 L345-346 "a Create draft is named by its entry" holds at every save. For
the no-preset case the plan reuses the list's own kind word "Create draft" (SL-9 L339), so no new
word is added. The made-name form goes on the wording list as SL-19 L623 already provides.

**Changes (fold).** Plan: `- **D-16 Names follow the entry (STOP-2, r1-n2).** Each save of a Create draft item rewrites its name record from the entry then chosen ("Build my own", the preset's name, or "Create draft" while the entry is Preset with none chosen), followed by the ", started <YYYY-MM-DD>" its record already ends with: the local date of the item's first save, never changed. A name record that does not end ", started " and a date is left as it is.` Add the "Create draft, started <date>" form to the FOLLOWUPS `saveload-wording-review` entry.
New row, view/save_file/P3: `| \`slp3_name_follows_entry\` | A draft first saved 2026-11-07 with Build my own reads "Build my own, started 2026-11-07"; after choose_preset(P) and a save it reads "<P>, started 2026-11-07"; a draft saved with no preset reads "Create draft, started <date>"; a name not ending ", started YYYY-MM-DD" is unchanged by a save | a stale entry in the name, a changed date, or a name made from nothing |`
DISP L720: `DISP saveload-spec-r1-n2 apply P3 the name follows the entry (D-16; row slp3_name_follows_entry)`

## Q3a. STOP-3: a Mint while a Restore item is open

**Answer.** Show no T23 and no T24. Create's work stays the other screen's unsaved work (SL-10):
its save line reads T8b and the close question asks T16. When Close ends the Restore item, Create's
work becomes a new item at once (SL-10 L393-394). With a Minted card it is written as SL-11's
finished setup and becomes the open item. From then on Create behaves as after SL-11 L424-435.

**Why.** The author's recommendation is unsound. T24's Save is "the first-save flow" (SL-11 L420),
a dialog that creates a new file, but the window already has its one open file (SL-6 L285). Saving
the setup as an extra item while Restore's stays open would break SL-10 L389 "Only one item is open
at a time". The ruled path adds no state and no text. It costs one Close, which T8b already asks
for; nothing is lost in the meantime (T16 asks at close). Rejected: saving the setup at Mint as an
item that is not open would add a third item state, which widens v0. No erratum: this fills in the
item kind that SL-10 L394 leaves open.

**Changes (fold).** Plan: `- **D-17 Mint while Restore's item is open (STOP-3, r3-m3).** With a file open and Restore's item open (a Restore draft or an opened finished setup), Check and mint shows no T23 and a Mint asks no T24; Create's save line reads T8b and the close question asks T16 (SL-10). When Close ends the Restore item, Create's work becomes a new item of the open file at once (SL-10); if Create shows a Minted card, that item is written as the finished setup of SL-11 "After a Mint, an open Create draft" (0x0004, 0x0005, 0x0009 and its name record, no 0x0002), becomes the open item, and from then Create behaves as that paragraph says.`
New row, gui/save_load_behaviour/P5: `| \`slp5_gui_mint_with_restore_open\` | With a file open and a Restore draft the open item: no T23 above Mint; after Mint no T24 and Create's save line reads T8b; Close then leaves the file holding a finished setup with the card, digest and kit notes and no 0x0002 record; closing the window asks no card question | T24 with a file open, the Minted work saved as a Create draft, or a card question once it is in the file |`
DISP L726: `DISP saveload-spec-r3-m3 apply P5 the Minted work is saved as a finished setup when Close ends Restore's item (D-17; row slp5_gui_mint_with_restore_open)`

## Q3b. STOP-3: the header Save after T24's "Not now"

**Answer.** While Create shows a Minted card and no file is open, the header Save is T24's Save.
It runs the first-save flow, and the new file's one item is SL-11's finished setup with no 0x0002
record. The save line then reads T2 and the card counts as saved (author's recommendation, adopted).

**Why.** The holder means "save this setup", and it is one press. Writing a Create draft (r3-m4)
would leave the card counted unsaved while the file is open. It would also leave a draft beside a
Minted card, a state that SL-11 L424-428 turns into a finished setup "after a Mint". No erratum:
SL-4 L220 makes the draft the file's one item, and SL-11 makes that draft item a finished setup;
D-18 applies both in the one write.

**Changes (fold).** Plan: `- **D-18 Header Save after Not now (STOP-3, r3-m4).** While Create shows a Minted card and no file is open, the header Save is T24's Save: the first-save flow (SL-4) whose new file's one item is the finished setup of SL-11 (no 0x0002 record); on success the save line reads T2 and the card counts as saved (SL-11 "The card's close question").`
New row, gui/save_load_behaviour/P5: `| \`slp5_gui_header_save_after_not_now\` | After a Mint with no file and Not now, the header Save opens the Save dialog; after it succeeds the file's one item is a finished setup with the card, digest and kit notes and no 0x0002 record, the save line reads T2, and closing asks no card question | a Create draft written, or the card still counted unsaved |`
DISP L727: `DISP saveload-spec-r3-m4 apply P5 the header Save after Not now is T24's Save (D-18; row slp5_gui_header_save_after_not_now)`

## Fold bookkeeping (all groups)

- Add the five new rows to both plan tables (placement and expectations) and to the FILTER lines:
  P3 view gets `slp3_unopenable_items_hidden slp3_empty_list_after_last_delete slp3_name_follows_entry`,
  and P5 gui gets `slp5_gui_mint_with_restore_open slp5_gui_header_save_after_not_now`. Then P3's
  "RED 14 rows" becomes 17 and P5's "RED 9 rows" becomes 11.
- L270 `STOP-2 must be ruled first.` becomes `STOP-2 is ruled (SL-E17, D-15, D-16).` L284
  `STOP-3 must be ruled first.` becomes `STOP-3 is ruled (D-17, D-18).` L111-119 (the STOP-2 and
  STOP-3 bullets) become `- **STOP-2 and STOP-3 ruled** (same report): SL-E17, D-15 to D-18.`
- Run `FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh static`. The spec edits move
  SL-9 and SL-15 units, so the gate's "spec units without a coverage line" check names any coverage
  lines the fold owes. Then run the spec gate and its `--self-test`. The fold commit carries both
  outputs.
- Open (not mine to change, flagged): the RULES "no `--release`" rule should name this benchmark as
  its one exception when RULES.md is next edited (coordinator).
- Not decided here, Brian's alone: nothing.

Essential files:
- /scratch/cache/wt-rw-saveload-plan/design/SPEC_gui_save_load_v0.md:87-93, 334-375, 389-435, 522-541, 599-609
- /scratch/cache/wt-rw-saveload-plan/design/PLAN_gui_save_load_v0.md:99-175, 247-288, 370-430, 535-585, 630-634, 646-730, 745-797
- /scratch/cache/wt-rw-saveload-plan/scripts/plan-saveload-check.py:393-420
- /scratch/cache/wt-rw-saveload-plan/scripts/plan-saveload-gate.sh:20-23, 59-92
- /scratch/cache/wt-rw-saveload-plan/design/FOLLOWUPS.md:3374-3381
- /scratch/cache/wt-rw-saveload-plan/crates/refugium-view/src/create/mod.rs:610-614, 905-935, 1826-1835

Counts: 6 answered (Q1, Q2a, Q2b, Q2c, Q3a, Q3b); 2 spec errata (SL-E16, SL-E17); 4 plan decisions (D-15 to D-18); 5 new rows; 1 checker change with 1 red proof; 1 prior ruling changed (no `--release`, narrowed to the KDF benchmark); 0 Brian's-alone items.
