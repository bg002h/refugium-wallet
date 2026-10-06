# GUI-M1 R3: independent adversarial re-check of `mr-gui` (refugium-wallet PR 15) after the round-2 folds

**Worktree:** `/home/claude/wt/r3` at `04b3c72`. I read the fold diff `d771844..04b3c72` in full and judged the whole tree. The mr library is at `/home/claude/mnemonic-refugium` (`a63892c`).

**Counts: 0 Critical / 1 Important / 6 Minor / 2 Nit**

- Round-2 Importants: **11 fixed, 1 partly fixed** (B-I4: the in-session step-8 case remains, see R3-M1).
- **New Important:** R3-I1. After a consent is withdrawn on a revisited step, the rail goes past that step's standing refusal and Continue then enters the next step. I reproduced it with a test.

## Checks run (one capture each)

`CARGO_TARGET_DIR=/home/claude/target/r3`, line-tables-only debug info, debug profile (never `--release`).

| Check | Result |
|---|---|
| `cargo fmt --all --check` | rc 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | rc 0 |
| `cargo nextest run --locked --workspace --all-targets --no-fail-fast` | **162 run, 162 passed, 4 skipped** (the ignored Xvfb tests, run below) |
| `scripts/check-unwrap-deny.sh` | rc 0: static checks pass; both planted unwraps fail clippy; the unplanted tree passes |
| `scripts/codec-check.sh` | rc 0: one copy each of mr-codec, md-codec and mk-codec; ms-codec is the A0 exception |
| `nix develop path:<wt>#xvfb -c scripts/xvfb-tests.sh` | **4/4 passed** in the flake's own shell (Nix toolchain, full rebuild, 3m39s). See note 1. |
| Pins in `ci-windows-mingw.sh`, recomputed independently | All match. See note 2. |

**Note 1 (Xvfb).** I checked the shell's `FONTCONFIG_FILE`:
- It names one `<dir>` (DejaVu in the store) and `<include>`s only `fontconfig-2.18.3/etc/fonts/conf.d`, which holds no `<dir>` or `<cachedir>` of its own.
- Its first `<cachedir>` is the store `fc-cache`, and the xdg cachedir comes last.
- So the result does not depend on the host's `/var/cache/fontconfig`, even though I ran as root.

**Note 2 (MinGW pins).** I downloaded both files and hashed them:
- The archive `bc0de432…4df1` and `7zr.exe` 25.01 `27cbe3d5…0875` match the script.
- I extracted the archive with p7zip and ran the script's exact `tree_digest` pipeline: `98470afe…adf5` over 13,506 files and no symlinks. It matches.
- `bin/dlltool.exe` (`e0873d70…`) and `libwinpthread-1.dll` (`bdc356a5…`) match.
- `as.exe`, `ar.exe`, `gcc.exe` and `x86_64-w64-mingw32-gcc.exe` are all present.

I deleted the download afterwards.

**Not run here:**
- The native Windows job and `launcher_windows.rs`: no Windows host.
- G-13: about 1.5 h, and the disk had about 6 GB free.

---

## Round-2 Importants: verification

| Id | Verdict | Evidence |
|---|---|---|
| **A-I1** Xvfb job fails in its shell (fontconfig cache writes) | **Fixed** | `flake.nix` xvfb shell: hand-written fonts.conf, store-only `<dir>`, `makeFontsCache` store cachedir first, xdg cachedir last and writable (so a stale cache still fails the no-write test). I ran it: 4/4, including `a_real_session_writes_nothing`. `REFUGIUM_XVFB_EXPECT_FEMTOVG=1` is set and `xvfb.rs:409-412` requires the femtovg AfterFrame line and the hint (A-M3), and they passed. The headless-window `OnceCell` (`xvfb.rs:279-293`) removes the "platform already initialized" race. |
| **A-I2** No mingw gcc on Windows CI | **Fixed** (verified as far as is possible off-Windows) | `scripts/ci-windows-mingw.sh` runs right after the toolchain step (`ci.yml`). Archive, 7zr and tree digest are pinned, and I reproduced all three (note 2). The dlltool and gcc smoke tests run with the toolchain on PATH. `$GITHUB_PATH` prepends the bin dir, and `CC_/AR_x86_64_pc_windows_gnu` are set through `$GITHUB_ENV`. The fold report and the R1-fold correction were updated. Only a real runner can confirm 7zr and Git-Bash behaviour. |
| **A-I3** Child AttachConsole could take the record pipe; test can't tell crash from start failure | **Fixed** | `diagnostics.rs:96-110` saves `STD_INPUT_HANDLE` and `STD_OUTPUT_HANDLE` before `AttachConsole` and restores them; `child.rs:140` calls that form, and the launcher keeps the plain one (`launcher.rs:178`). `launcher_windows.rs`: `diagnostic_from_a_terminal_and_from_explorer` now reads the box from outside the process (`read_and_close_box`) and asserts `CRASH_HEADLINE` and never `START_FAILURE_HEADLINE`, for both terminal and Explorer. The console must show `child ended: AfterFrame`. A lost frame record would now fail the test. The G-5a deviation is still flagged for the owner. (See R3-M5 for a hang mode in the new reader.) |
| **B-I1** No-node drops dates | **Fixed** | `DashboardData::stored_tip` and `dating()` (`dashboard/mod.rs:492-523`). `format::date_line`/`when` label stored-tip dates "(estimated, no node)" (`format.rs:121-143`). Every date path goes through `d.dating()`, and nothing reads `d.tip` directly any more. Tests: `dashboard_format.rs::without_a_node_dates_come_from_the_stored_tip_labelled` and the screen test `without_a_node_no_amount_and_every_date_says_estimated`, both green. With no tip ever stored (`Dating::Unknown`) only the height is shown, which is acceptable. |
| **B-I2** Step 1 shows the draft's notes, not the selected preset's; no alternative | **Fixed** | `PresetView::{notes, alternative}`. `mr-gui/src/wizard.rs` `push` renders `draft.preset_view(m.preset())`. The screen test (`wizard_behaviour.rs:217-226`) shows `MR_HEIR1_DUTY` and the alternative only for 3of5. I checked the texts against mr `a63892c`: `PRESET_PRIVACY` and the heir-1 note are verbatim (`create.rs:1313-1322`). The alternative is `current.rs:441-447`'s template filled with sample values, and the fold lists that as a spec gap. |
| **B-I3** Blurbs are the UI's words | **Fixed** | `MR_PRESET_DESCRIPTIONS` equals mr-cli `TEMPLATE_PRESETS` third fields at `a63892c` (`create.rs:358-389`); I checked all six by hand. The pin test compares two copies, though (R3-M4). |
| **B-I4** "Live" from step position | **Partly fixed** | `DraftView::live` is A9's, and the machine only reads it (`lifecycle()`, `draft_only()`). `registered_at_8_draft` and `resumed_at_8_after_a_registration_is_live_and_never_abandoned` cover the resume case, and the screen test covers it too. **Still open:** in-session, a registration recorded while the user stays on step 8 has no A9 hook, so the setup stays `Draft` (Back, edit and Abandon allowed) until Continue to step 9 (R3-M1). |
| **B-I5** Edit asks for destruction before any change | **Fixed** | `make_change` asks `a9.change(...)` first. A `Some(consequence)` waits in `Pending::Edit` and the screen shows the changed draft (`draft()`). `EditConsequence` has plates, seeds, policy sitting and registrations. "Keep everything" is primary (`safe_primary`, `create.slint` binds `primary`/`amber`), and `cancel` drops the pending change. Tests: `a_change_takes_a9s_draft_marks_and_reach_unchanged` and the screen test at `wizard_behaviour.rs:249-272`. |
| **B-I6** Confirm clears every mark | **Fixed** | `machine.rs` never writes `plates`; `apply` takes A9's draft. The test asserts that a mark A9 kept stays. |
| **B-I7** Machine makes §8.2 and consent decisions | **Fixed for the cases named** | Consent and withdraw return A9's draft (`resolve`, `withdraw`), the reach after a change is A9's (`apply` reads `draft.reached`), and plate marks are A9's. `a_consent_is_a9s_answer_and_can_expose_another_refusal` passes. **But** the fix is applied only to `change`. `consent`, `withdraw` and `entered` ignore A9's `reached`, which leaves the R3-I1 bypass. |
| **B-I8** Receive/setup model can't express A2 states | **Fixed** | `ReceiveData::{Ready{handout_lines}, ConsentLinesNeeded, OpenMemberConfirm, LongestLeadOffer, Stopped, Retired, …}` and `SetupData::state` (`dashboard/mod.rs:276-338`). The testnet4 Practice vault now asks for the consent lines first. The screen test walks every state. See R3-M2: `state` and `receive` can contradict each other. |
| **B-I9** Plate guidance not "at next start" | **Fixed** (at fixture level) | `Controller::for_profile` uses `fx::store_for(profile)`. The D-2 `NextAction::UnfinishedPlate` comes from the same store (`dashboard/fixtures.rs:594,610`), so there is one source. Test: `an_unfinished_plate_shows_on_the_overview_at_start` (banner row 0, testnet4; none on mainnet). |

---

## New findings

### Important

#### R3-I1. Withdrawing a consent on a revisited step leaves the rail open past its standing refusal, and Continue then enters the next step
`crates/refugium-view/src/wizard/machine.rs:478-485` (`withdraw`), `:460-476` (`resolve` → `a9.consent`), `:270-287` (`proceed` → `a9.entered`), `:302-304` (`can_visit`); the screen offers Withdraw on any draft step (`mr-gui/src/wizard.rs`, `can_withdraw: lifecycle == Draft && pending none`).

**What is wrong.**
- `furthest` is updated from A9's `draft.reached` only in `apply`, the path a change takes.
- `withdraw` and `consent` replace `self.draft` with A9's answer but keep `furthest`.
- `can_visit`/`go_to` allow any step `<= furthest`, and `continue_verdict` checks only the current step's refusals and the next step's entry verdict.
- So once a refusal stands again on an earlier step, nothing stops the user stepping around it.

Withdrawing a consent is a change to the plan (UI §8.2, §10.2). B-I7's fix was meant to make every such answer A9's, but here the navigation keeps a reach that A9 never confirmed.

**Reproduced.** I added a scratch test against `04b3c72`'s refugium-view (not committed; text below) and it fails:
```rust
let mut m = fx::model(fx::override_draft());
m.proceed().unwrap();                       // step 2: mr's --accept-12-word refusal
m.set_level(DetailLevel::Advanced).unwrap();
m.resolve(0).unwrap();                      // consent
m.proceed().unwrap();                       // step 3
m.go_to(Step::PeopleRoles).unwrap();
m.withdraw(0).unwrap();                     // refusal stands again on step 2
assert!(!m.continue_verdict().is_open());   // ok on step 2 itself
m.go_to(Step::SeedsKeys)                    // => Ok(()), furthest SeedsKeys
m.continue_verdict()                        // => Open
m.proceed()                                 // => Ok(()), now at CheckMint
```
Output: `go_to(3) after withdraw: Ok(()) … continue verdict at step 3: Open … proceed from 3: Ok(()), now at CheckMint`.

**Failure scenario.**
1. A user consents to `--accept-12-word E` and goes on.
2. Later they revisit step 2, think better of it and withdraw.
3. They click step 3 on the rail and continue into Check and mint.

mr's refusal ("make a 24-word seed instead") still stands on step 2, but the wizard moves forward. With a step 4 that has no device refusal, Mint opens over a plan that mr refuses. This is the "Continue passes a standing refusal" class the lane-U rules exist to prevent.

**Fix (the machine only reads A9).**
- (a) In `resolve`'s consent branch, in `withdraw`, and in `proceed` when `entered` returns a draft, recompute `furthest` from the answered `draft.reached`, exactly as `apply` does.
- And/or (b) make `can_visit(step)`/`go_to` refuse a forward move while any step in `current..step` has standing refusals, and have `continue_verdict` show that refusal as its reason.
- Better still, route withdraw (and a consent on a revisited step) through `SafetyModel::change` (an `Edit::Consent`/`Edit::Withdraw`). It then gets §8.2's consequence: after engraving, a withdrawn consent can cost plates.
- Add the test above, inverted.

### Minor

#### R3-M1. B-I4 in-session: no A9 hook makes the setup live while the user stays on step 8
`view.rs:281` (`SafetyModel::entered` is the only push-style answer), `fixtures/wizard.rs:897-904` (StandInA9 goes live on *entering step 9*), `wizard_model.rs:67-82` (asserts `Draft` and `can_visit(Setup)` on step 8).

- UI §8.2: "A setup becomes live at its first registration in step 8."
- Between the first registration and Continue, Back, edits and Abandon stay allowed. These are exactly the actions B-I4's in-session case described.
- Registration (A3b) does not exist yet, so nothing goes wrong today. But the trait shape steers A9 towards the wrong hook.

**Fix.** Add a `SafetyModel` method or controller entry for "A9's draft changed" (`WizardModel::refresh(DraftView)`, re-reading `live` and `reached`), and have the stand-in go live on a registration event, not on entering step 9.

#### R3-M2. `SetupData::state` and `SetupData::receive` can disagree; a Compromised or Retired setup can still render Receive as Ready
`dashboard/mod.rs:342-362` and `receive_view` (`:1024-1084`), which ignores `state`.

Both are A2 fields. Nothing ties `state: Compromised` to `ReceiveData::Stopped`, or `Retired` to `Retired`. A2 bug, or a stale cached receive, then shows "Show on signer" with hand-out lines on a compromised setup (UI §7 step (0)).

**Fix.** Either let `state` drive Receive (Compromised → Stopped, Retired → Retired, whatever `receive` says), or make one enum the single source. Add a test.

#### R3-M3. The step-1 preset and taproot picks never reach A9
`machine.rs:431-440` (`select_preset` before step 1 is passed only sets `self.preset`) and `set_taproot`. `SafetyModel::entered(&self.draft, …)` passes the draft, whose `preset` is still the old one.

When A9 runs `create_plan` for step 2 it cannot know the user's pick, so the plan and step content are for the draft's original preset. The stand-in hides this, since its step views are fixed.

**Fix.** Make a step-1 pick an `Edit::Preset`/`Edit::Taproot` answered by A9 (with no consequence before step 1 is passed), or pass the pick in `entered`.

#### R3-M4. `preset_descriptions_are_mrs_verbatim` compares a copy with a copy
`refugium-view/tests/wizard_texts.rs:57-80`.

The test asserts that `MR_PRESET_DESCRIPTIONS` equals a literal typed into the test. It catches local edits, not drift from mr. A bump of the `mr-codec` rev that changes `TEMPLATE_PRESETS` (mr-cli is not a dependency) goes unnoticed. The same holds for `MR_PRESET_PRIVACY` and `MR_HEIR1_DUTY`.

**Fix.** Until M0b exports the table from mr-codec, have the test read `crates/mr-cli/src/create.rs` from the pinned mr checkout, or a vendored copy keyed to the `Cargo.lock` rev, and compare. At minimum, add a comment tying the pin to the rev so the next bump re-checks it.

#### R3-M5. The new Windows message-box reader can hang the job
`launcher_windows.rs:364-373`.

It polls for 30 s (600 × 50 ms), then calls `WaitForSingleObject(pi.hProcess, INFINITE)`. If the box appears after 30 s, the launcher waits on a box nobody closes and the test never returns. That can happen when the femtovg child uses its whole 20 s frame budget (no GPU on the runner), the software child starts under Defender, and so on. There is no nextest slow-timeout (`.config/nextest.toml` is absent), so the job runs until the workflow's 6 h default.

**Fix.**
- Keep polling for the box until the process exits, with an overall deadline (for example 120 s), then `TerminateProcess` and fail.
- Add a nextest `slow-timeout` with `terminate-after` for `launcher_windows`.

#### R3-M6. The awk allow-check in `check-unwrap-deny.sh` matches single-line attributes only
`scripts/check-unwrap-deny.sh:58-75`.

`#[allow(\n    clippy::unwrap_used,\n)]`, a form rustfmt produces for long attribute lists, matches neither `(allow|expect)\([^)]*clippy::…` nor the cfg scan, so it passes unseen. The same goes for `#[cfg_attr(not(test), allow(\n clippy::expect_used))]`.

**Fix.** Join each attribute (from `#[` to its matching `]`) before matching, or grep with `-z`/PCRE over the whole file. Add a planted multi-line case to the self-check.

### Nits

- **R3-N1.** The `KnownFolders` snapshot (`launcher_windows.rs:33-95`) compares size and mtime of everything under the real `%LOCALAPPDATA%`/`%APPDATA%` across a test that runs concurrently with other nextest processes and with Windows' own background writers. A false red is likely on a real runner. The fold says so; it should be measured once (G-17) and its outcome recorded, not left as a latent flake.
- **R3-N2.** `ci-windows-mingw.sh`: the cache is verified and then used (TOCTOU within one runner-user-writable dir). That is acceptable on a dedicated VM. Worth one comment line saying the cache dir must not be shared with other jobs' users.

## Other areas checked, no finding

- **SafetyModel and StandInA9.** No rule is decided in Slint:
  - `create.slint` only binds `can-proceed`, `blocked-reason`, `safe-primary` and similar values.
  - The controller's `can_withdraw` mirrors `withdraw`'s `draft_only`.
  - While a change waits, `idle()` blocks everything else, and `continue_verdict` reports "Answer the confirmation above first."
  - On the current step, Continue cannot pass a standing refusal, a closed `action_verdict` or a closed entry gate (`continue_verdict`; `proceed` re-checks it). The only bypass found is the rail, R3-I1.
- **Preset texts.** Descriptions, the privacy note and the heir-1 duty are verbatim from mr `a63892c`. `wait_text` uses `hot::days_text` × `DATE_SECONDS_PER_BLOCK`, the same as mr's `current.rs`.
- **No-node dates and `TEST_CHAIN_NOTE`.** They use mr's `tip::height_when` and `tip::TEST_CHAIN_NOTE` directly.
- **`ci-fetch.sh`.** Unchanged since R2. `core.sshCommand` is preserved by building `GIT_SSH_COMMAND` from it. The token is only in `GIT_CONFIG_*` of that process (the `nix develop .#g13` wrapper passes the env through, which is intended).
- **`g13-repro.sh`.** It now collects every precondition failure and exits 2. The default targets are fixed (A-M1). The G-13, G-8 and fetch steps use the `g13` devShell, with host `unshare` and Nix on purpose.
- **pipefail and grep.** The two `| grep -q` uses at the end of a pipe in `check-unwrap-deny.sh` and the one in `g8-portable-check.sh` are now `grep … > /dev/null`. The remaining `grep -q` calls read files or here-strings, not pipes. `ci.yml`'s rustc host check no longer uses `grep -q`.
- **`codec-check.sh` and the unwrap plant.** Both pass `--color never` (CARGO_TERM_COLOR=always is safe).
- **`to_stderr`/`to_stdout`.** Each now formats first and writes once (no interleaving).
