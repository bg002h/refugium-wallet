wd-walk1-im: 0C/0I/4M/2N

# Whole-diff adversarial review: PR #40 "GUI: signet walk 1 fixes (I-1, M-1..M-3)"

Reviewer: Opus, medium effort, independent. Scope: 926db85..faabb86 (code head 06a2492), read-only in
`/scratch/code/shibboleth/rw-fix-walk1-im`. Builds ran in scratch copies (`git archive`) under
`/scratch/code/shibboleth/review-walk1-im-target` inside `nix develop .#` (Rust 1.92.0). That directory was removed at the end.

## Verdict

The diff fixes all four walk findings at their cause. No spec behaviour or text is broken elsewhere, and every new row
fails at RED for the reason it states. 0 Critical and 0 Important. Four Minors and two Nits follow.

## Checks run (machine results)

- **RED 844ae35, new rows plus the two changed restore_run rows:** 10 run, 7 failed, 3 passed. Each failure is the stated one:
  - atspi: disabled Button and Tab report `Enabled | Sensitive`.
  - panel_text: 4 read-only inputs, want 1.
  - m1: "0 visible focus rings" after Space on Heir, B and Open.
  - m2: steps 2-4, Check and the Node screen show the old Run line.
  - one_stop: "169 selectable text stops for 1 panel" (Create Minted and the save dialog); "107 for 2" (Restore Checked).
  - Save and Watch reach: focus lost after Tab 119 and 85 (Create), and 95, 95 and 22 (Restore).
  - The passes were `walk1_m3_disabled_buttons_accessible_state`, which the build report says passes at RED, and the
    pre-change `run_e02`/`run_e07`, which GREEN edits.
- **GREEN 06a2492:** 18 of 18 passed (the new rows, `run_e0[27]_*`, `balance_*`, `held` rows).
  - My first GREEN run reused RED-built crates from the shared target. The cause was `git archive` mtimes, not the diff.
    After touching the sources it ran clean.
- **Mutants, on a scratch copy and restored after each run:**

  | Mutant | Rows | Result |
  |---|---|---|
  | A: `sync_rows` no longer keeps the `letters` model | `walk1_m1_pick_keeps_focus` | killed |
  | D: RoundPage's tall-text branch made `false` | `walk1_i1_*`, scroll and reach rows | killed: Watch at 720x1080, "Tab 12: the ring on [panel text] is outside the content area" |
  | C: Balance item 4 back to `JobKind::Run.line()` | every mr-gui and refugium-view test (446) | **survived**, see M-3 |

  One mutant per new row (not all run):
  - save/watch reach: RoundPage reveal returns at once.
  - one_stop: PanelRow band copy `enabled: true`.
  - panel_text: band font-size +1px.
  - m1: `sync` in place of `sync_rows`.
  - m2: drop `set_run_waits(true)`.
  - m3 atspi: remove the `[patch.crates-io]` line.
  - m3 testing-backend: `accessible-enabled` removed from WizButton.
- **Patched crate:**
  - The cached `.crate` sha256 is `023da0e5…d636`, the same as the old `Cargo.lock` checksum.
  - The re-extracted `.crate` against `third_party/accesskit_atspi_common`: `src/` differs only in `node.rs` `state()`, and
    `Cargo.toml` is byte-identical.
  - That hunk is byte-for-byte upstream 0.21.0's `src/node.rs:376-382`, downloaded from static.crates.io.
  - `Cargo.lock` drops source and checksum for the path crate and adds the two dev-deps; consistent.
  - Builds: the flake's `commonCargoSources` fileset includes `third_party/**/*.rs` and `Cargo.toml`, so crane, G-13 and
    nix portable see it; the build report's local `nix-build` passed.
  - Windows: `[patch]` changes resolution only; the crate is linux-only in the graph, and the dev-deps are under
    `cfg(target_os = "linux")`.
  - deny: path dep, `allow-wildcard-paths = true`.

## Per finding

- **I-1.**
  - Cause removed: one read-only `TextInput` per panel (`PanelLines`) and one for Send's Review.
  - Every `MrPanel` user goes through `PanelLines`: Create path, shown, minted and refused panels; Restore panels and
    interrupted panel; Send; Balance and Receive; the harness.
  - `RoundPage` wraps every round screen. Only one route is instantiated at a time (shell.slint `if route == …`), so the
    shared `PanelFocus` global cannot scroll a hidden page.
  - Copy all is unchanged: `copy_text` = `Panel::copy_all()` = the lines joined by `\n`, the same string the input shows.
  - The text is still selectable and copyable (read-only, enabled input; `accessible-value` checked).
  - The focused control scrolls into view: the reach rows check every ring.
- **M-1.** Row models keep their inner `VecModel`s when the row id is unchanged, which removes the redraw. The row covers
  role, letter and heir card, and mutant A proves the letter case is guarded.
- **M-2.**
  - Every display site reads `node.job_line()` or `Busy.line`, which use `line_of`.
  - Restore step 6 `Phase::Started` keeps the fixed Run line, correctly: something is running then.
  - E2 state unchanged: inputs disabled, asserted in the GUI and model rows.
  - `run_waits` is cleared in `end` and `abandon`, set only while `running() == Run`, and read only with `running() == Run`.
    `finish_connect` cannot release a Run's ticket.
- **M-3.**
  - Every round button component (WizButton, IceButton, TickBox, ModeTab) binds `accessible-enabled`.
  - RailStep's non-visitable state is text, not a disabled tab.
  - The patch makes the adapter drop Enabled and Sensitive for disabled nodes.
- **Advice lens (D24-E5).** "open Restore, step 6, and press 'Create the wallet' or 'Back'":
  - From Create's Mint and the Node screen: Back to start, then "Open a setup from its plates", then the rail to step 6,
    which shows the wallet-file screen again. The m3 testing-backend row walks exactly this path.
  - The step 6 flow's own "Back" is hidden when `s6-kind == 2`, so "Back" names only the E8 answer.
  - Both labels match `CREATE_WALLET_LABEL` and `WALLET_FILE_BACK_LABEL`.
  - The holder can do what it says.
- **Erratum.** D24-E5 is recorded in the errata paragraph, the jobs table row Run and row E2, marked PROVISIONAL with its
  why. Note, not a finding: open PR #39 also uses the id D24-E5.

## Minor

- M-1 `ui/round/parts.slint` RoundPage/PanelLines: the reveal fires on every `has-focus` gain. In Slint 1.18.1, TextInput
  takes `FocusIn`/`FocusOut` on window (de)activation (`items/text.rs:1228-1250`), and a first mouse click focuses too. So
  a holder scrolled into the middle of the tall kit-notes panel who switches window (to paste) and comes back, or clicks
  into it, has the page jump to the panel's top. They lose their place; nothing is wrong or lost.
- M-2 The panel is one input, and Slint scrolls a Flickable only on focus (`try_scroll_into_visible`), never to follow the
  text cursor. A keyboard-only partial selection below the first page of a tall panel (e.g. one `mk encode` line in the
  kit notes) moves off-screen. Before, each line was its own stop, scrolled into view, so this part got worse.
  - Unaffected: Copy all, Save, and Ctrl+A/Ctrl+C.
  - Likelihood test: fails closed, and needs a keyboard-only holder plus a partial selection past the first page.
- M-3 Mutant C survives the whole suite. Nothing tests `refugium-view/src/balance/mod.rs:245` (Balance item 4 showing the
  waiting line). The path looks unreachable: Balance opens only from Restore step 6's Continue, Send or Receive, and none
  is open while a run waits at the wallet-file screen. As untested code it should get a row or a comment saying it is a
  defence.
- M-4 No test ties the app's real buttons to AT-SPI states end to end:
  - `atspi_state.rs` drives synthetic AccessKit nodes.
  - The testing-backend row reads Slint's property.
  - The link between them (i-slint-backend-winit `set_disabled()`) is checked only by reading the code.

## Nit

- N-1 The RED commit message (844ae35) says the Watch row also runs at 360x560. GREEN drops that size (STOP 2), and the
  build report records it; the RED message is stale.
- N-2 The Save reach row never exercises RoundPage's tall-text branch, because forward Tab meets the kit-notes panel with
  its top already in view. Only the Watch row kills mutant D. Shift+Tab back from Save would cover it.
