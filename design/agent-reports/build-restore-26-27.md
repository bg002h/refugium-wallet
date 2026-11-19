# Build: Restore items 26 (interim refusal text) and 27 (step 4 seat-check intro)

Implementer: Claude Sonnet 5.5 (claude-sonnet-5-5). Branch fix/restore-26-27 on rw main b4cd8744 (+ r1 report 628d85f).
Sources: coordinator agent-reports/architect-restore-26-27.md lines 37-182; design/agent-reports/fix-review-restore-26-27-r1.md (I-1, I-2 applied).
STOPs: none.

## Commits
- 83d3980 RED (tests only).
- 2b8f2b5 GREEN (code, slint, spec). Full gate and the install ran on this commit.
- ad0f32d FOLLOWUPS (doc only). Then this report (last commit).

## RED (base code, test edits first; each seen failing)
- restore_plate_entries: restore_check.rs:574 `assertion left == right failed`, left = old "Entry 2 is a key record. Restore needs each seat's mk1 plate: ...", right = new text.
- restore_seat_check_entries: restore_check.rs:599, left `Some("it takes the card's set id and a colon ... as your kit notes give them")`, right `None` (first new row, the whole kit-note line).
- restore_seat_check_many: restore_check.rs:640, left = the same FORM text, right `Some("This entry holds more than one seat check: ...")`.
- restore_screens_render_model: restore_behaviour.rs:190 `assertion failed: has_label(&app, "Entry 1 is a key record, not an mk1 plate: ...`.
- restore_step4_says_what_a_seat_check_is: restore_behaviour.rs:965 "step 4 shows no seat-check intro".
- create_page_heads_on_screen: round_screens.rs:6623 "Restore step 4: the intro None" (I-2, written against a literal until the const existed; GREEN uses refugium_view::restore::SEAT_CHECK_INTRO as the r1 block says).
- I-1's two open-backtick rows in `typed` pass on the base (accepted today, as the review found); they pin the no-regression.

## Sites
- crates/refugium-view/src/restore/texts.rs:26 SEAT_CHECK_INTRO, :28 SEAT_CHECK_MANY, :57 record_refusal (new text); consts carry `///` docs (r1 N-3 text).
- crates/refugium-view/src/restore/mod.rs `seat_check_check` (:230-): MARK "`--seat-check "; more than once -> SEAT_CHECK_MANY (:239); once -> text after it up to the next "`" or to the end of the entry (I-1), then seatcheck::parse; else the old strip.
- crates/mr-gui/src/restore_round.rs:511 set_seat_check_intro; crates/mr-gui/ui/round/restore.slint:48 property, :209 Step4 StepHead `intro:`.
- design/SPEC_ui_refugium_wallet.md: ~5551 (no-intro sentence), step 4 table cell, ~5587 refusal text with error.rs:2043-2047 at pin 3815bb4e, ~5599 step-4 intro + cut rule (with the I-1 wording) + kits.rs:3874; 5251 row re-cited kits.rs:3874.
- Tests: restore_check.rs (restore_plate_entries text; 3 new `typed` rows plus the document's row; new restore_seat_check_many), restore_behaviour.rs (restore_screens_render_model text; new restore_step4_says_what_a_seat_check_is), round_screens.rs create_page_heads_on_screen (I-2 block).

## r1 Minors/Nits
- Anchor-only fixes applied: M-2's kits.rs:3598 -> 3874 (spec 5251 row); M-3 anchors used as given.
- Applied as the r1 fix text itself: N-3 doc comments.
- Filed as deferred-minor (owner restore-26-27-followups) in design/FOLLOWUPS.md: M-1, M-2 (the spec "no intro" 26 px sentence near 3897), N-1. N-2 concerns the document's RED anchor only; nothing to file.

## Gate (on 2b8f2b5, log /scratch/cache/wt-rw-restore-2627-logs/gate.txt)
- fmt --check: exit 0
- nextest --workspace --all-targets: 1160 tests run: 1160 passed (1 slow), 20 skipped
- nextest -p mr-gui --features sitting: 390 tests run: 390 passed (2 slow), 19 skipped
- doc tests: exit 0
- clippy workspace -D warnings; mr-gui --features sitting; x86_64-pc-windows-gnu: all exit 0
- xvfb-tests.sh: 13 tests run: 13 passed
- check-unwrap-deny.sh, ci/code-docs-check.sh: exit 0
Not run locally: regtest job (no Restore-text path), g13/windows nextest (CI-only runner).

## Install
`OK: mr-gui 0.1.0-alpha.1 (2b8f2b53)`; `~/.cargo/bin/mr-gui-restore --version` -> `mr-gui 0.1.0-alpha.1 (2b8f2b53)`.

## PR
Draft PR, see the return message (number and head sha). Class B: the coordinator runs the mutation gate.

0 Critical / 0 Important / 0 Minor / 0 Nit
