**⚠ r1: 0C/6I/15M/4N**

# Review: save/load v0 plan, round r1 (Opus)

Head 9c48d6f7f47ba75428e852ee3913000d51482db7, read-only. Findings appended as found.

## Findings

### I-1 [pre-existing 413c9f1] `KdfParams::TEST` cannot reach refugium-view's own integration tests; the crate's own pattern makes the view suite vanish

Location: design/PLAN_gui_save_load_v0.md:52-53 (Names, `KdfParams`), with :59 (all `view` rows in `tests/save_file.rs`) and D-4 (:118).

Failure: `cfg(any(test, feature = "test-kdf"))` is false for the library when an integration test in
`tests/` links it (cfg(test) is set only on the test crate). The plan says only "the mr-gui tests enable the
feature", so every view row that uses `KdfParams::TEST` fails to compile (run in a scratch crate:
`error[E0425]: cannot find value TEST in crate fc`). The implementer must choose a mechanism. The one this
crate already uses for gated tests (refugium-view/Cargo.toml `[[test]] required-features`, the regtest rows)
makes every printed gate command refuse (`cargo test --test save_file` -> "target `save_file` in package
requires the features: `test-kdf`") and makes the workspace run (CI's nextest, the gate's `green` step)
silently skip the whole binary: run in the scratch crate, `cargo test` printed only "0 passed" for the lib
and never ran save_file. That is a false PASS of every P1a/P1b view row in CI.

Fix (add to Names after "the mr-gui tests enable the feature"): "refugium-view enables it for its own tests
with `[dev-dependencies] refugium-view = { path = \".\", features = [\"test-kdf\"] }`, and mr-gui with
`refugium-view = { workspace = true, features = [\"test-kdf\"] }` under `[dev-dependencies]`; never
`required-features` on `save_file` (it makes `--test save_file` refuse and a workspace run skip it)."
Run: the self dev-dependency variant in a scratch crate (/scratch/cache/r1-review-featcheck) gives
`test t ... ok`.

### I-2 [pre-existing 413c9f1] D-5's exhaustive destructuring cannot compile in `create/draft.rs`, and many `CreateModel` fields fit neither list

Location: design/PLAN_gui_save_load_v0.md:122-127 (D-5), :73 (rebase table: "one line `mod draft;`, nothing
else"), :210 (P1b Files).

Failure: (a) the nested input structs have private fields in other modules: `People { rows, next_id }`
(crates/refugium-view/src/create/menu/people.rs:29), `Person { id, name, ticks, numbers, heir_card }`
(people.rs:12), `Letters { held }` (menu/seeds.rs:81), `KeyField { text, refusal, cleared, record }`
(create/keys.rs:15, a private module). `create::draft` is not inside those modules, so destructuring them
"without `..`" is E0451/E0616; the plan's file list forbids touching them. (b) `CreateModel`
(create/mod.rs:507) has fields that are neither a spec input nor on D-5's not-saved list: `now`, `next_id`,
`generation`, `path_generation`, `named`, `latest_names_consent`, `mint_cleared`, `mints_minted`, `cleared`,
`plane_notices`, `refusal_tip`, `key_ids`, `shown`, `refused`, `job_text`, `path`; and the spec's words
("the seed letters", "the other-cards tick") must be mapped by hand to `seats`/`letters`/`sibling`. D-5 says
"if a field fits neither list, STOP", so P1b's first step STOPs with certainty. Worse if a Sonnet guesses:
id counters (`next_id` of People, Plane, the rows) not saved and reset on load give a new person the id of a
loaded one, and `Path.people: Vec<RowId>` then names the wrong person (a wrong policy on the next Mint).

Fix: D-5 gains the full field table, one line per field of `CreateModel` and each nested input struct
(saved key, or not saved with its class), states that ids and `next_*` counters are saved (or that
`from_draft` sets each counter to one more than the highest loaded id), and lists the files whose fields
P1b widens to `pub(in crate::create)` (create/menu/people.rs, plane.rs, seeds.rs, path.rs, create/keys.rs),
with the rebase table's "nothing else" changed to match.

### I-3 [pre-existing 413c9f1] P2 turns P1c's row `slp1_residual_writes_named` red, and the plan says "Rebase: none"

Location: design/PLAN_gui_save_load_v0.md:512 (row), :163 (D-14), :252-254 (P2), :94 (STOP rule).

Failure: the row asserts that after a save and an open "the files under the watched folders are exactly the
save file and its .lock". P2's GREEN writes `last-save-path` (and transiently its `.tmp`) in the app-data
folder after each first save and open (SL-8), which is also the folder both dialogs start in (SL-3), so the
row fails in P2's full CI. P2 lists no change to it ("Rebase: none beyond P1"), and the protocol's first STOP
("A test other than the group's rows and its CHANGE lines fails at a GREEN") fires: a certain STOP the plan
could have decided. The row also never defines "the watched folders".

Fix: row text: "After a save and an open, the files under HOME, the app-data folder and the XDG/TMPDIR
folders the launcher test watches (tests/launcher.rs Sandbox) are exactly the save file and its .lock; no
.tmp; from P2 also `last-save-path` in the app-data folder." and in P2: "GREEN edits
`slp1_residual_writes_named`'s expected set to add `last-save-path` (SL-E9); it is the one earlier row P2
changes."

### I-4 [fold 42da440] The P1d benchmark command fails as printed on the reference machine as it is normally used, with no next step

Location: design/PLAN_gui_save_load_v0.md:246 (P1d step 4).

Failure: the reference machine (i7-13700K) is this coordinator box; `/proc/loadavg` read during this review
was `106.42 91.63 101.64` (24 cores busy with agent builds). The benchmark "fails if the first field of
/proc/loadavg is 2.0 or more before or after", so the printed command fails every time a P1d implementer (an
agent among others) runs it, and the plan gives no remedy (wait, retry, or STOP). Phase 1 cannot land
(D-1: the freeze is P1d's last commit) until someone decides who empties the machine.

Fix (append to step 4): "The P1d implementer does not run it while other jobs run: if the load check fails,
STOP and report; the controller runs the printed command once no agent job runs on the machine (load below
2.0 before and after), and the implementer then makes the freeze commit from its printed minimum."
The printed command parses on nextest 0.9.140 (run on main: it reaches `cargo test --no-run ... --test
save_file --profile release --locked` and stops only because `save_file` does not exist yet).

### I-5 [pre-existing 413c9f1] Eight deferred-minors are parked "spec fold before P1a/P1b/P1c" with no gate or STOP that holds the group

Location: design/PLAN_gui_save_load_v0.md:717-728 (DISP r1-m1, r1-m2, r1-m3, r1-m8, r2-m3, r2-m4, r2-m5,
r3-m1) and the STOP list :92-99.

Failure: each DISP says the architect folds the spec "before P1a" (or P1b, P1c), but the STOP list names
only the plan author's STOP-1..3, and no gate checks the fold. A P1a implementer reading the DISP lines must
choose: start anyway (and build, e.g., r1-m1's create-then-rename-over, which leaves SL-2's "Creation never
replaces an existing file" unmet in the two-window race, and r2-m4's plain create that truncates a foreign
`<name>.tmp`), or stop with no rule saying so.

Fix (STOP list, new bullet): "A DISP line `park architect: spec fold before <G>` is not yet folded into the
spec when G is due (the controller's brief for G names the fold commit; without it, STOP before RED)."

### I-6 [pre-existing 413c9f1; fold 42da440 added D-17/D-18 without catching it] P5 makes two earlier TRACE rows unreachable, and the plan routes neither

Location: design/PLAN_gui_save_load_v0.md:507 (`sl1_close_question`, P1c), :540 (`sl3_close_card_question`,
P3), :270-276 (P5, which lists no earlier row it changes); spec SL-14 rows sl1_close_question and
sl3_close_card_question, SL-11 "After a Mint, an open Create draft", SL-11 "The card's close question".

Failure: from P5 on, a Mint with a file open and the Create draft the open item writes the kit notes at once,
so the card counts as saved. Walk every route: no file -> Create has input, so T16, not the card text; file
open, Create the open item -> notes held, no card question and no T28; file open, Restore the open item
(D-17) -> Create's input is unsaved, so T16, and Close ends Restore, not Create, so no T28; a failed Mint-time
save -> "last save failed", so T16, and Close ends nothing. So after P5 the window's card-only question
("today's text") and T28 can no longer be produced. `sl1_close_question` ("T15, today's text and T16 in their
three cases") and `sl3_close_card_question` ("With a file open, Mint then Close: T28") go red in P5's full CI.
The STOP rule fires with certainty, and the fix needs a ruling, because the spec's own TRACE rows then
contradict each other. That makes it an architect point, not something the implementer decides.

Fix: send it to the architect now as a plan STOP for P5 (STOP-4): "From P5, are the card-only close question
and T28 reachable? If not, how do `sl1_close_question` and `sl3_close_card_question` change at P5 (an
erratum to their SL-14 rows), and does T28 leave SL-9?" Name both rows in P5's section as the earlier rows
P5 changes, so the build does not find this out at GREEN.

## Minors and Nits (one line each)

- M-1 [fold 42da440] The fold's open flag, graded Minor: SL-18 item 2's parenthetical (spec :606) omits SL-E16 (P1d) and SL-E17 (P3), and P1d step 2 (plan :241) also lists "SL-E1..SL-E13 and SL-E15" without SL-E16. Fails closed: the ERRATA/GONE/EDIT lines name it and `checker --after P1d` FAILs "EDIT SL-E16: quote absent". Fix: step 2 reads "SL-E1..SL-E13, SL-E15 and SL-E16"; the spec parenthetical gains "SL-E16 with phase 1, SL-E17 with phase 3 (already in this spec)".
- M-2 [pre-existing] Protocol rule 7 ("New wording is never invented") conflicts with P1d step 2: SL-E2, E3, E4, E9 (P1d clause), E11 (P1d clause), E12, E13 and E14 have a GONE line but no EDIT and no MANUAL, so the implementer writes their new SPEC_ui/plan text and no line tells the phase review to read it. Fix: mark each GONE-only erratum MANUAL as well, and add "rule 7 is about holder-facing text; an erratum's new doc text uses SL-15's own words".
- M-3 [pre-existing] Plan :97 STOP "A stub cannot be written because an item's signature is not in Names": Names gives no function signatures at all, so read literally it fires at every RED. Fix: "Names fixes the module, type and test names; function signatures are the implementer's."
- M-4 [fold 42da440] The KDF_FROZEN line's format (`KDF_FROZEN m_kib=262144 passes=<3..10> lanes=1 machine=<text>`) appears only in plan-saveload-check.py:396, not in the plan; and plan :790 says "its numbers are in the KDF_FROZEN line" when the format has no timings. Fails closed (checker message). Fix: write the format into P1d step 4.
- M-5 [pre-existing] `sl1_wrong_password`'s Catches cell (:448) asks for the same timing for a truncated file, while `slp1_open_size_check_first` (:454) wants the size check "before any read"; it is undecided whether a wrong-size open still runs the KDF. Both fail closed. Fix: state "a wrong-size file still runs the KDF and both wrap trials before T13" (or drop "or timing").
- M-6 [pre-existing] `slp1_open_size_check_first`'s "sparse 8 GiB file" is not sparse on NTFS by default (set_len allocates), which strains the Windows runner's disk; "under 1 s" is a wall-clock assertion on a loaded machine. Fix: 8 GiB on Unix only; on Windows a 5 MiB file and assert no read through the `FileOps` seam.
- M-7 [pre-existing] P1d step 2 re-points cites in the S4, S5, S6 and Preset spec files, which "What the build changes" (:35-43) does not list. Fix: list `design/SPEC_w14s2_s4_create.md`, `_s5_seeds.md`, `_s6_kits.md`, `SPEC_preset_multi_role.md` (cite lines only).
- M-8 [pre-existing] D-14 says G-4's no-write test is unchanged, where SL-18 item 7 says it "learn[s]" the new files. The reason holds (the launcher never saves), but the plan overrides the spec with no erratum. Fix: an SL-18 item 7 erratum line, or a one-sentence note in launcher.rs naming `slp1_residual_writes_named` as the save-side proof.
- M-9 [pre-existing] SPEC_ui at P1d gains "a folder that looks synced is warned", "a weak password is warned" (SL-E6, E7) and D-14's `last-save-path`, which are built only in P6, P7 and P2. For two to five phases the SPEC_ui states behaviour main does not have. Fix: fold those clauses with P6, P7 and P2, as D-12 does for E9, E11 and E14.
- M-10 [pre-existing] D-1 lets the coordinator land P1a to P1c before the freeze. A file saved on main in that window (V0 at 3 passes) does not open after the freeze raises the passes (the parameters are not in the file). Signet drafts only. Fix: "until KDF_FROZEN is set, no build of main is handed to Brian" or "P1a..P1c land behind P1d".
- M-11 [pre-existing] slp1_kdf_frozen_values reads the plan file at test time, so moving or archiving the plan breaks a production test; nothing trips "argon2 version changed in Cargo.lock" (:246). Fix: pin the frozen values in a test constant with a comment citing the plan, and add a cargo-deny/lock grep tripwire.
- M-12 [pre-existing] If a directory path is given to Open or Save, which text shows is undecided (T10, T13, T6 or T17). It fails closed. Conditions: a directory typed as the file name, and a picker that returns it. Fix: "a path that is a directory gives T10 (open) / T17 (save)".
- M-13 [pre-existing] If creating `<name>.lock` fails on permission, it is undecided whether T19 or T17 shows. It fails closed. Conditions: a folder writable for the file but not for new files, and a save into it. Fix: "a lock that cannot be created gives T17".
- M-14 [pre-existing] A test placed inside a `mod` block gets a path-qualified name, so the FILTER `test(=name)` lists 0 and the gate fails closed. No line tells the implementer this. Fix: "row tests sit at the top level of their test file".
- M-15 [pre-existing] No row asserts the item record's 25-byte layout byte for byte (only round trips), so a symmetric layout error would pass. Fix: add the field offsets to `slp1_format_layout`'s Catches cell.
- N-1 [pre-existing] Rebase table :75 "T15/T16 compose `create::CLOSE_QUESTION` by name": T16 is not a composition of that text. D-9's "returns ... `create::CLOSE_QUESTION`" is the meaning.
- N-2 [pre-existing] plan-saveload-check.py:22 docstring "every spec erratum SL-E1..E15" is stale (it now compares the full set, 17).
- N-3 [fold 42da440] `MANUAL SL-E17 P3` sends the phase review to an erratum that is already folded into this spec (SL-9 :342) and touches no other file.
- N-4 [pre-existing] Row `slp1_gui_save_label_disambiguated` tests a test helper and fails at RED only because the helper is a stub (a pin, not behaviour). Row `slp1_kdf_frozen_values` is a text pin by design.

## Mandatory checks

1. Commands run. `FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh static` gave rc 0 and 0 failures. All four spec gates (s4, s5, s6, preset) pass on the head. Build mode on unmodified main (nix develop, own CARGO_TARGET_DIR) showed 16 FILTER lines listing 0 of N, which matches the author's 16 RED. The CHANGE tests all list (behaviour 1/1, keyboard 1/1, round_screens 1/1, create_round_behaviour 3/3). RESULT: 16 failure(s), rc 1, as expected for RED. The P1d benchmark command parses on nextest 0.9.140 (`--cargo-profile release`, `--run-ignored only`, `--no-capture`) and fails only for the missing `save_file` target. It fails as printed when the reference machine is busy (load 106 to 113 during this review; I-4).
2. Case table. The undecided cells are I-1 (where KdfParams::TEST reaches the tests), I-2 (which draft fields and counters are saved), I-3 (which folders are watched; whether last-save-path is a residual write), I-5 (when the parked spec folds happen) and I-6 (the close question after P5). Smaller ones are M-5 (KDF on a wrong-size file), a directory path given to Open or Save (T10/T13/T6/T17 undecided) and lock-file creation failing on permission (T19 or T17). The last two are Minor: both fail closed with a refusal and each needs two unusual conditions (a directory typed as the file name plus a picker that allows it; a folder writable for the file but not for `.lock`).
3. Advice lens. Each T-row followed literally loses no draft and overwrites no wrong file, except where I-6 applies: after P5 a card-only draft closes with no question, so its letters are lost unprompted. That is why I-6 is Important.
4. Text-pin RED rows. `slp1_kdf_frozen_values` pins constant text by design. `slp1_gui_save_label_disambiguated` is RED only through a stubbed test helper (N-4).
5. Deferred minors. The plan edits the text of FOLLOWUPS `saveload-wording-review` (it adds the "Create draft, started <date>" label). It stays deferred-minor because the label is SL-19 wording.
6. Phase-1 order. D-1 makes P1a..P1d one phase that lands whole, and P2 is gated on P1d's `green-group`. Phase 1 is testable in mr-gui (Save and Open in create) before P2. Confirmed, subject to M-10 for the early landings.

## Grades: author decisions D-1..D-14

- D-1 (phase 1 split into four groups, landing whole) OK; see M-10.
- D-2 (stores behind a FileOps seam) OK.
- D-3 (KdfParams V0/TEST behind a feature): sound in intent, but the wiring cannot work as written (I-1).
- D-4 (the vectors are the RFC 9106 and XChaCha draft-03 ones): the vector tags check out against the raw RFC and draft text. The "same call" wording means secret and AD parameters in the wrapper (Minor, included in the I-1 fix scope).
- D-5 (draft snapshot by destructuring): not implementable as written (I-2).
- D-6..D-8 OK.
- D-9 (close question by name) OK, but N-1 applies.
- D-10, D-11 OK.
- D-12 (errata clauses split by phase) OK, but M-1 and M-9 apply.
- D-13 (getrandom 0.3.4, already in the lock) OK; it resolves.
- D-14 (last-save-path; G-4 test unchanged): the reason holds (M-8), but it breaks a P1c row (I-3).

## Fold report's open flag

SL-18 item 2's phase list omits SL-E16 and SL-E17. Graded Minor (M-1), because the checker fails closed. The same list also disagrees with D-12, which splits E9 and E11 by clause.

## Provenance

From fold 42da440 (Sonnet medium plus an Opus resume): 1 I (I-4), 2 M (M-1, M-4), 1 N (N-3). All the others are pre-existing (413c9f1/faea76d/275a24a, Sonnet medium): 5 I, 13 M, 3 N. I-6 is tagged pre-existing; the fold had the matching STOP in front of it and missed it.

## Secret-handling follow-ups (never C/I)

None found in the plan's scope.

## Design concern (ungraded)

Any record before the first item record gives T13. So a later version cannot add a header record that v0 skips, and forward compatibility is limited to a version bump.

C / I / M / N: 0 / 6 / 15 / 4
