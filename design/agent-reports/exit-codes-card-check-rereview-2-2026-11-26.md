# Scoped re-review 2: card check before engraving (0902150c, 46509782), 2026-11-26

Scope: the six questions in the brief only. Source not edited.

## Critical

None.

## Important

None.

## Minor

**M1. On a live setup, or one whose record does not parse, the tick can be unchecked, and it can be required.** `mod.rs:5177` (`set_card_checked`) and `create.slint` Step5 `TickBox` ignore `is_live()`. Every other step 1 to 5 input is gated off by `LIVE_NOTE` (`inputs_gate`/`mint_gate`, `mod.rs:4081`, `4177`).
- **Scenario A:** on a live setup, the user opens step 5 and unticks. `step_done(5)` becomes false, so steps 6 to 9 lock on the rail, the record's `done` flags drop, and T-EN-01 is disabled for a wallet that is already live. Ticking again recovers it, so no funds are at risk.
- **Scenario B:** a damaged step record (`register.rs:255`, read as live with nothing done, and `card_checked` false) or two step records (`items.rs:238-243`, the same result). Continue opens step 5 (`sl5`-style). To reach steps 6 to 9 of a live wallet, the user has to tick "I did this check before engraving", a statement made after the fact.
- **Fix:** make the tick read-only on a live setup. Either let `card_check_done` return true when `late.live`, or have `set_card_checked` ignore the call when live and show the tick as ticked and disabled. Add a row for the damaged-record leg.

**M2. The legacy rule counts a Part 1 (`seeds`) tick alone.** `late.rs:892-895`. An older record (no key) with only seed-plate ticks, and no mr1 card-string plate ticked, reads as checked. The card-string plates then get engraved without the check ever being shown first. This matches the spec's own wording (C9-20 item 6: "engraved" or "seeds"), and engraving had begun. It is a named compromise, not a bypass: the closing step's row still repeats the check before Register. Keep it or narrow it to `engraved` only, but record the choice. See Q3 for why it cannot be used to skip the check.

## Nit

- **N1. The Save reason can hide T-CE-56.** At `mod.rs:3873`, while Save has a reason, the bar shows Save's reason, not T-CE-56, even though Save does not gate Continue. After saving, the user sees T-CE-56. This is as specified ("Save's own reason first"). The step-5 card section itself still shows the tick, so the cost is a little friction only.
- **N2. T-CE-53 at step 5 does not say where to type MR1_CARD from.** At step 5 it says "MR1_CARD this Mint's card (from the steel at the closing step)", but not where that card comes from before any steel exists (the card on screen or in the saved file). Consider "(on screen now; from the steel at the closing step)".
- **N3. No Build my own test of the disabled "Continue to Engrave" bar.** Neither T-CE-56 nor the disabled button is tested on Build my own step 6. Preset step 5 covers the same branch (`n + 1 == first_late`), and BMO rail gating is asserted in `c69p_a_rail_open_lock`.
- **N4. Preview and real Continue can disagree.** When there is no card, the question's preview in `register.rs:220-231` reads `card_checked` from the record only. The real Continue also passes when mr printed no card-check line. These can disagree only for a card without the line, and mr-codec 9131377b prints it on every run (`guard.rs:3346`, unconditional in `unengraved_lines_chain`). So this is unreachable today.

## Answers

### 1. Can Engrave or the plate ticks be reached with the tick unset after a fresh Mint?

No path found.
- **The gate:** `step_done(first_late-1)` requires `card_check_done()` (`mod.rs:3617`). Every later step chains through it: `step_open(n>first) = step_done(n-1)`, and `step_done(n>=first) = late_done && step_done(n-1)`. So the rail, the record's `done` flags and T-EN-01 all follow it.
- **Navigation:** `open_step` (`mod.rs:3646`) is the only model write to `current` apart from draft load (`draft.rs:484`, steps 1..=6 with no Minted card, then `fall_back()`). The mr-gui `on_open_step` goes through `open_step`.
- **Reopen:** `model.rs:1796-1797` opens `continue_step`, which returns `first_late-1` while unticked (`register.rs:233`).
- **Build my own:** `first_late()` is 7, and step 6 is gated (`step_open` match arm `_ => n>6 && step_done(n-1)`).
- **Plate ticks:** `set_engraved` and `set_seed_ticked` are not step-gated in the model (that was already so). They are reachable only from step 6's page, and ticks set while unchecked do not mark step 6 done (asserted in `c69_step5_card_check`).
- **No card-check line:** `card_check_done` is true, `set_card_checked` is ignored and the section is hidden. The gate does not apply and does not block forever. mr prints the line on every run today, `--root` included in its role-table form.

### 2. Is the tick cleared whenever the card or Mint output changes? Can a stale tick survive?

Yes, it is cleared, and no stale tick from an earlier Mint survives.
- **New Mint:** `take_result` builds `Late::default()` on every successful Mint, the same card included (`mod.rs:4419`). Every input change runs the shared hook, `clear_card()` (`mod.rs:948`), and the phone-card export runs `clear_card()` too (`sitting.rs:1526`).
- **Reopen:** `apply_step_record` replaces `late` wholesale. The replay must reproduce the stored card text, digest and kit notes (`replay.rs:183`, `199`), so the record's tick binds to that card.
- **The one in-place change:** "Add the label plate" (`sitting.rs:1672`) replaces `stdout` and keeps `late`, so the tick survives it. It is accepted only when the set id and every card string are equal (`sitting.rs:1657-1669`), so the card the check refers to is unchanged. This is sound, but note it if the role table could ever differ between those two runs.

### 3. Can the legacy rule be used to skip the check? Is it fail-closed otherwise?

It cannot be used to skip the check.
- **A crafted record:** the record sits in the password-encrypted file. Anyone able to write it can just as well write `"card_checked": true`, so the rule adds no capability.
- **An honest older record with no step-6 tick:** reads as unchecked.
- **A non-bool value:** the whole record fails to parse. That gives "live, nothing done" and unchecked, the pre-existing unparsable semantics (see M1).
- **Missing record or duplicate records:** unchecked.

So it is fail-closed apart from M2's named compromise.

### 4. Does the format change break loading? Is `card_checked` written and read symmetrically?

Loading is not broken, and the key is symmetric.
- **Symmetry:** it is written at `late.rs:773` and read at `late.rs:892`, and the round trip is asserted equal in `c69_step5_card_check`. `step_record()` takes it from `late` (`late.rs:1981`), and `apply_step_record` restores it (`register.rs:274`).
- **Older records:** they parse, with the default rule above.
- **No false "work due":** a reopened older item is not flagged as having unsaved work, because `setup_work` is recomputed from the model after apply (`model.rs:1798`, used as the written stamp). Its bytes gain the key without a false "work due"; the save-tests leg `sl5_continue_opens_plate_plan` asserts "nothing due" and an unchanged file after reopen.

### 5. Do the new tests fail without the gate? Did the re-blessed tests change only the label?

**The new tests are not vacuous.** Removing the gate fails `c69_step5_card_check` on `!m.step_open(6)`, `!m.open_step(6)`, the disabled primary, `!done[0]`, and the post-re-Mint `!step_open(6)`. It also fails `c69_step5_card_check_shown` on `!invoke_open_step(6)` before the tick, `c69p_a_rail_open_lock` (BMO `!rail[6].open`), `create_gating_order` and `create_action_bar`. `c69_step_record_card_checked_legacy` covers all four key states.

**The re-blessed reopen tests changed more than the label, consistently.**
- **What changed:**
  - `sl5_gui_reopen_question`: the step goes from 6 to 5, and the positive `step6.open` check becomes `!step6.open`, plus `card_check_shown`.
  - `journey_reopen_minted_save`: the step goes from 6 to 5.
  - `sl5_reopen_list_row`, `g2_modal_keyboard_t30`: label only.
  - `sl5_continue_opens_plate_plan`: the expected steps go 6→5 and 7→6.
  - `sl5_continue_consented`: the step goes from 6 to 5.
- **Why it is fine:** each change is exactly the new rule. No assertion was dropped without a replacement. The "step 6 opens after tick" half moved to `c69_step5_card_check_shown`.

### 6. Is 0902150c's text still accurate against mr's line at mr-codec 9131377b?

Yes. Against `guard.rs:3160-3181`:
- "if you made this card again because one was lost" matches mr's "if this run re-mints a lost card".
- "KIT_DIGEST from the kit sheet of the lost card, made before this Mint, never the digest this Mint printed" matches "the card digest your kit notes give, never {digest}, the one this run prints".
- "otherwise, read mr's role table" matches mr's "otherwise, {CARD_CHECK_PLAN}".
- The root form has no `mr verify` command, so it gets no note (`late.rs:575`).

46509782's rewording ("before you engrave any plate … engrave nothing") matches mr's "So, before engraving … engrave nothing". See N2 for the MR1_CARD source.

## Checked and sound

**Measured:** four refugium-view tests, `c69_step5_card_check`, `c69_step_record_card_checked_legacy`, `c69p_c_continue_first_undone` and `c69p_a_rail_open_lock`, at 46509782. All 4 passed (`cargo test --locked -p refugium-view --test create_6_9`, debug info off, not `--release`; nextest is not installed here). The mr-gui tests were not run.

**Read only:**
- the gating chain, the action bar, `continue_step` (both branches) and `apply_step_record`;
- the invalidation sites (`take_result`, `clear_card`, `take_label`, replay identity checks);
- the step-record write and read, and the stamp logic;
- the Slint bridge and callback;
- the spec diffs (C9-3 items 2, 3, 7; C9-20 item 6; T-CE-53 to T-CE-56; the TRACE rows) and the UI spec gating text;
- mr's `card_check_line` and its unconditional push;
- all re-blessed test diffs.
