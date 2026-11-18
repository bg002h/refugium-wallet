**⚠ r1: 0C/2I/3M/3N**
# FIX review r1: Restore items 26-interim and 27 (reviewer: Claude Opus 5.5, claude-opus-5-5)

Reviewed: coordinator agent-reports/architect-restore-26-27.md lines 37-182, on rw b4cd8744 (mr-codec pin 3815bb4e).
Scratch build: /scratch/cache/rev-2627-r1/rw (git archive of b4cd8744, own target dir) -- kept off /tmp (tmpfs build rule).
Re-review attribution: first round (r1); no previous fix commit.

## Findings (appended as found)

### I-1 (Important): "up to the next backtick" is undecided when no backtick follows; one reading regresses an input accepted today
- Where: architect-restore-26-27.md, item 27 "Texts" 3 (Parse rule, `seat_check_check`, rw crates/refugium-view/src/restore/mod.rs:230-241), and the spec prefix in 4 (third bullet, for design/SPEC_ui_refugium_wallet.md:5598-5602).
- The rule says the value "becomes the text after it up to the next "`"". It does not say what happens when the entry
  holds "`--seat-check " once and no "`" follows. That is an "implementer must choose" gap, and the two readings differ:
  `find('`')` -> None -> refuse (or fall through to the old strip), or take the rest of the entry.
- Concrete failure: today `` `--seat-check 2137a84b584e5429:@0=sc:c400-b6d1-75c8-f0f0-9bec-abd1-8fe8-c6f5 `` (opening
  backtick, no closing one: a drag selection that stops at the value's end) is ACCEPTED, because `trim_matches('`')`
  strips the lone leading backtick. Under the refuse reading it now gets the FORM refusal, and none of the
  `restore_seat_check_entries` rows catches the regression (every backticked row there is closed). The same goes for a
  kit-note line copied up to the value's end: "set 2137a84b584e5429, seat @0's seat check: `--seat-check <value>"
  (accepted under the rest-of-entry reading, refused under the other). The intro's "Paste that line" reaches both.
- Fails closed either way (FORM refusal, Continue off). It is Important because the brief's rule makes an
  implementer-must-choose gap Important, and because one reading silently drops an accepted input.
- Fix text (document, Texts 3): replace "the value becomes the text after it up to the next "`"" with "the value
  becomes the text after it, up to the next "`" or, when no "`" follows, to the end of the entry". Spec prefix (4,
  third bullet): replace "is first cut to the text after it, up to the next backtick;" with "is first cut to the text
  after it, up to the next backtick or, when none follows, to the end of the entry;". Tests: add to the `typed` list of
  `restore_seat_check_entries` the rows `format!("`--seat-check {SC0}")` and
  `format!("set 2137a84b584e5429, seat @0's seat check: `--seat-check {SC0}")`. (Run in scratch: see "GREEN check" below.)
- GREEN check of this fix text (scratch, nix develop, cargo 1.92.0, `--locked`): with the document's code changes and the
  "or to the end of the entry" reading, `cargo nextest run --locked -j 8 -p refugium-view --test restore_check` ->
  "30 tests run: 30 passed" (both new rows included); `-p mr-gui --test restore_behaviour` -> "10 tests run: 10 passed"
  (`restore_every_step_last_control_reachable` included). Base proof: a probe on b4cd8744 with
  `` `--seat-check {SC0} `` (no closing backtick) -> PASS (accepted today).

## Mandatory checks

### 1. Case table, step 4 entry rule (item 27), b4cd8744 + document's rule
mr's printer at the rw pin 3815bb4e: `crates/mr-codec/src/kits.rs:3874` (also printed with the prefix "  sheet in the
bag: " in heir sheets, mr-cli/tests/pr31_heir_cards.rs:160). A single-line Slint TextInput turns a pasted newline into a
space (i-slint-core 1.18.1 items/text.rs:1962), then `field_guard::value` collapses runs: a multi-line paste reaches the
rule as one line.
| Input | Result (source) |
|---|---|
| bare `2137a84b584e5429:@0=sc:c400-…-c6f5` | accepted (unchanged code; existing test row) |
| backticked span `` `--seat-check <v>` `` / without backticks | accepted (Probe; existing rows) |
| full kit-note line as kits.rs:3874 prints it | accepted: cut to <v> (Texts 3; new typed row) |
| the line with surrounding whitespace | accepted: whitespace rule trims first (spec §12.1 "What each field accepts") |
| the line plus a trailing comment after the closing backtick | accepted: cut stops at the next backtick (Texts 3) |
| line cut before its closing backtick / `` `--seat-check <v> `` | UNDECIDED in the document -> I-1 |
| two kit-note lines in one entry | refused, SEAT_CHECK_MANY, Continue off (Texts 3; new test) |
| two values `--seat-check A --seat-check B`, no backticks (a printed command's tail, member.rs:631) | refused, FORM (unchanged code; not MANY) -> M-1 |
| a line for another set id | accepted at step 4; at Check mr warns "`--seat-check` value <p> names no card given here, so it checks nothing" (seatcheck.rs:226-230) and the amber not-tied note shows: unchanged code decides, nothing for the implementer to choose |
| junk / bare `sc:…` / `--seat-check sc:…` | refused, FORM (unchanged; Probe) |

### 2. RED rows run as printed (scratch copy of b4cd8744, test edits first)
- `-p refugium-view --test restore_check -E 'test(restore_plate_entries)'` -> FAIL restore_check.rs:573 (571 in my copy:
  I folded the 3-line literal into 1), left = old text, right = new text. As stated.
- `-E 'test(restore_seat_check_entries)'` -> FAIL, left Some(FORM text), right None. As stated.
- `-E 'test(restore_seat_check_many)'` (literal) -> FAIL, left Some(FORM), right Some(new text). As stated.
- `-p mr-gui --test restore_behaviour -E 'test(restore_screens_render_model)'` -> FAIL restore_behaviour.rs:190. As stated.
- `-E 'test(restore_step4_says_what_a_seat_check_is)'` -> FAIL "step 4 shows no seat-check intro". As stated.
- All five pass with the fix (GREEN check above). `seatcheck::parse` accepts the cut value (SC0) and the example's shape
  (8-hex prefix: seatcheck.rs:68 `matches!(id.len(), 8 | 16)`).

### 3. Advice lens
- record_refusal: "Type the mk1 strings engraved on the same key plate in its place": a plate entry takes a plate's
  strings on one line or several (spec 5560; `plate_check` keeps the whole collapsed value); the fallback names
  mr's real line ("kit mk1 plate for seat {}", mr-codec app/create/kitrun.rs:593). No wrong plate or seat binding: the
  holder types the same seat's mk1, and mr seats it by its stub.
- SEAT_CHECK_INTRO: "Paste that line, or only its value": every form accepted under I-1's fix (rows above). The "…"
  example cannot be pasted (intros are not selectable, spec §5.5 / 4374). The optional/amber/Receive claims match
  NOT_TIED_TEXT and `continue_enabled(4)`.
- SEAT_CHECK_MANY: "give one per entry, with Add another": each line in its own entry is accepted.

### 4. Spec delta vs code
The quoted refusal, SEAT_CHECK_INTRO and SEAT_CHECK_MANY are the same strings in the code and spec deltas (I built
them from the document verbatim; GREEN pins the literals). The one gap is I-1's wording, in both places.

### 5. Manual lockstep: no
`grep -rln 'is a key record\|Restore needs each seat\|A seat check is a value\|more than one seat check'
/scratch/code/shibboleth/mnemonic-toolkit/docs/manual/src <mr checkout at 3815bb4>` -> no match (exit 1). All the
changed texts are rw GUI strings; no mr or md-cli flag or printed text changes.

## Minors and Nits
- M-1: two `--seat-check` values with no backticks in one entry (a printed `mr verify … --seat-check A --seat-check B` tail)
  get FORM ("as your kit notes give them"), not SEAT_CHECK_MANY. Fails closed; needs a holder to paste a command tail
  instead of the kit-note line. The design line at the end proposes counting "--seat-check " as well.
- M-2: spec 3897-3898 "On a step page with no intro (Restore, §12.1), 26 px stand under the page title" and the
  5251 row "The seat-check line of the kit notes | `crates/mr-codec/src/kits.rs:3598`" are not in the delta. Use
  "(Restore's steps but step 4, §12.1)" and re-cite as kits.rs:3874.
- M-3: corrected anchors at b4cd8744: spec refusal 5586-5590 (not 5589); texts.rs NOT_TIED_TEXT at :70 (not :69);
  ratify_item_36 at restore_behaviour.rs:883-899; the 8-hex rule is in seatcheck.rs:68 (doc comment :55), not :56.
- N-1: the intro's example has an 8-hex set id, while the kit-note line prints 16. It parses, and the text is ratified.
- N-2: the restore_check.rs:573 RED anchor moves if the implementer folds the literal onto fewer lines. Cite the assert
  (`assert_eq!(m.plate_refusal(1), Some(want.clone()), …)`), not the line.

Design (ungraded): one could count "--seat-check " (no backtick) occurrences for SEAT_CHECK_MANY, so that a pasted
command tail gets the specific refusal.

### I-2 (Important): the fix turns an existing test red; the document's "Tests that change" omits it
- Where: architect-restore-26-27.md item 27, "Tests that change / are added", against rw
  crates/mr-gui/tests/round_screens.rs:6584-6591 (`create_page_heads_on_screen`, Restore branch). That branch asserts
  that no Restore step page has a `PageIntro` ("an intro") and that 26 px stand under the title.
- Concrete failure: with the document's code applied exactly (scratch GREEN), the full
  `cargo nextest run --locked -j 8 -p refugium-view -p mr-gui --no-fail-fast` gives "1081 tests run: 1080 passed,
  1 failed". The failure is `mr-gui::round_screens create_page_heads_on_screen`, panicked at round_screens.rs:6607
  with "Restore step 4: an intro". The document names only #124's `restore_every_step_last_control_reachable` as the
  test to rerun. An implementer meets a red suite and must decide alone what step 4's head should satisfy (the
  intro's text? 8 px title-to-intro? 26 px under the intro?). That is an implementer-must-choose gap, and also the
  spec's D24-E33 (6) layout rule changing without a test.
- Fix text (add to "Tests that change"): "mr-gui/tests/round_screens.rs `create_page_heads_on_screen`, Restore
  branch (:6584-6591): for `n == 4`, require the intro and Create's head geometry; the other steps keep the no-intro
  check. Replace the block from `if ElementHandle::find_by_element_type_name(app, "PageIntro")` through
  `near(next - bottom(&title), 26.0, "under the title")?;` with:
  ```
  if n == 4 {
      if text("PageIntro").as_deref() != Some(refugium_view::restore::SEAT_CHECK_INTRO) {
          return Err(format!("the intro {:?}", text("PageIntro")));
      }
      let intro = one(app, "PageIntro")?;
      near(intro.absolute_position().y - bottom(&title), 8.0, "title to intro")?;
      let next = next_top(&page, bottom(&intro)).ok_or("nothing under the intro")?;
      near(next - bottom(&intro), 26.0, "under the intro")?;
  } else {
      <the existing no-intro block, unchanged>
  }
  ```
  RED row: `cargo nextest run --locked -p mr-gui --test round_screens -E 'test(create_page_heads_on_screen)'` -> FAIL
  "Restore step 4: the intro None" (written against the literal intro text until the const exists)."
- Run: GREEN (fix applied) -> "1 test run: 1 passed". RED on base code with this test edit: see below.
- RED run (base code b4cd8744, the test edit with the intro as a literal):
  `cargo nextest run --locked -j 8 -p mr-gui --test round_screens -E 'test(create_page_heads_on_screen)'` -> FAIL,
  "Restore step 4: the intro None", "1 test run: 0 passed, 1 failed". With the fix -> PASS.

## More Nits
- N-3: the document gives no `///` doc comment for the new consts `SEAT_CHECK_INTRO` / `SEAT_CHECK_MANY`, and the crate
  warns under `-W missing-docs` (seen in the scratch build). Suggest "/// §12.1 Step 4's intro (walk item 27)." and
  "/// §12.1 "What each field accepts": a seat-check entry holding more than one value."

## Suite run
Full `-p refugium-view -p mr-gui` with the document's fix plus I-1's wording: 1081 run, 1080 passed, 1 failed (I-2's
test). After I-2's edit, that test passes. I did not rerun the full suite after I-2's edit; only the one test.

C / I / M / N: 0 / 2 / 3 / 3
