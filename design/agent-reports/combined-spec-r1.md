r1: 0C/1I/2M/2N

# Combined review r1: refugium-wallet #57 (D24-E35 r2 + D24-E31 r1), spec only

Reviewer: Opus, medium effort, 2026-10-25. Head 87a53ac (`spec/warnings-above-fold`),
base main 5699e02. Brief `coordinator/briefs/combined-57-108-review.md`. Read-only
worktree `/scratch/code/shibboleth/rw-spec-combined-r1`.

Machine checks re-run at 87a53ac: `spec-d24-e35-check.py --followups design/FOLLOWUPS.md`
rc=0; `spec-d24-e31-check.py --followups design/FOLLOWUPS.md` "PASS: 0 failed".
Combine merge c6c1810 (parents 2074f20, c5baa73): the only lines removed relative to
either parent are the two status lines, the check scripts' status-line pins and
#57-side changes to lines #58 left untouched (diffed both ways); nothing lost.

## Important

### I-1 [fold 37e8e3d, Opus medium] D24-E35 Build impact item 8 tells the builder to vendor a repo that does not vendor, and does not fix the rev

Location: `design/SPEC_ui_refugium_wallet.md` "Build impact (D24-E35)" item 8 ("runs
`cargo vendor --locked vendor/` and commits it"); `design/FOLLOWUPS.md`
`d24-e35-build-impact` item 8 ("re-vendors").

refugium-wallet has no `vendor/` directory and no source replacement
(`.cargo/config.toml` holds only `git-fetch-with-cli`); no script, CI job or README
vendors. The last mr-codec bump (0e18e8d, to 922027fe) changed `Cargo.toml`'s rev and
its comments and ran `cargo update -p mr-codec`, nothing else. A Sonnet builder
following item 8 literally commits a full vendor tree of every dependency that the
build never reads (the vendoring rule is mnemonic-refugium's, from its CLAUDE.md).
Item 8 also says only "the mnemonic-refugium rev that adds 'days' (branch
`fix/tip-warning-days`)": it does not say whether to pin the branch commit a33c4ddf
or #108's merge commit on master, while the existing pin's comment and 0e18e8d's gate
use a master rev checked with `merge-base --is-ancestor`. (922027fe..a33c4ddf touches
only `tip.rs` and `m9_tip.rs` in mr-codec, so no other rw text or `[patch]` moves.)

Fix (spec item 8, replace from "the build bumps" to the end):
"the build sets `Cargo.toml`'s mr-codec `rev` to the merge commit of mnemonic-refugium
PR #108 on master (`fix/tip-warning-days`: "…, more than 180" becomes "…, more than
180 days"; mr-codec 922027fe `tip.rs` L236-238) and the comments that name 922027fe
to that commit, runs `cargo update -p mr-codec` (in `Cargo.lock` only mr-codec's
`source` line changes), checks `git merge-base --is-ancestor <rev> origin/master` in
mnemonic-refugium, and updates any refugium-wallet test that quotes the line (none
does at 87a53ac). refugium-wallet has no `vendor/`; nothing is vendored (Brian
2026-10-25)."
FOLLOWUPS item 8: replace "re-vendors" with "runs `cargo update -p mr-codec` (no
vendoring: refugium-wallet has no `vendor/`), pinning #108's master merge commit".

## Minor

- M-1 [fold 37e8e3d] §4.1.1 "The note under a tip warning" defines tip warnings as "the `warning: ` lines of mr's tip check" and then by three prefixes; on a test chain mr's tip check also warns `TEST_CHAIN_NOTE` ("test chains do not keep 10-minute blocks: …", `tip.rs` L140), which matches no prefix. The prefix list decides it (no note; the line names no flag), but the two clauses disagree; add "(not mr's test-chain line, which names no flag)".
- M-2 [eb43405, Opus high] No D24-E31 row checks that a real Shift+Tab still goes backward with the product filter armed: the two `w38_real_x11_filter_wired_*` rows assert only `resync_record()`, and `w38_real_x11_shift_tab_on_minted` registers its own logging filter and never calls `arm_first_frame_signal`. A platform report giving Shift up before Tab would pass every row. Low risk today (x11.log L42-46: winit reports `SHIFT` after the press, before Tab; Wayland sends `wl_keyboard.modifiers` after each key); optionally also read the focused stop after shift+Tab in the wired rows.

## Nit

- N-1 [eb43405] Item 6 "takes `xdotool` from `$W38_XDOTOOL` when no argument is given (else it exits 1 …)": "else" reads as "when an argument is given"; say "when neither is given it exits 1".
- N-2 [eb43405] Item 6's `--test-threads 1` duplicates the script's existing `--no-capture` (nextest runs tests serially under it); harmless.

## Checked, no finding

- D24-E35 rulings: (a) all five places plus Minted item 5 carried in §4.1.1 and §8.3, each with an order line; the other disclosures listed as holding no warning (stderr vs stdout cited); (b) consistent with `step1_changed` (`create/mod.rs` L669-678); (c) one note per place under the LAST tip warning, at all six places, absent from panel and "Copy all", hint role, not a block; P-28 text identical in spec and FOLLOWUPS. Tip-warning prefixes match mr-codec 922027fe `check_tip_against` and `TipBelowAnchor` ("tip height N is below …"). No stale "two notes" text (check script's 8 refusals pass).
- D24-E31 against Slint 1.18.1 / winit 0.30.13 sources: one filter per window (`lib.rs` L1213-1226, `Cell::set`); filter taken out of its Cell while called, so `dispatch_event` from it does not re-enter (`winitwindowadapter.rs` L1258-1265); `state_update` maps Shift/ShiftR/Control/ControlR/Meta/MetaR/Alt and AltGr separately (`input.rs` L415-428), Alt has one Slint key (`key_codes.rs` L42), CapsLock no winit name (L44); macOS swap (Control<-Cmd/super, Meta<-Ctrl) matches L1326-1341 and item 1's apple cases; Tab with Ctrl/Alt/Meta moves nothing (`window.rs` L1351-1369), read-only `TextInput` ignores Tab; focus loss clears modifiers (L1697) and Wayland Leave sends `ModifiersChanged(empty)` first; no `key-released` handler in `crates/mr-gui/ui`; no popups in the UI. Both windows (`child.rs` L201 UI, `message_child.rs` L42) go through `arm_first_frame_signal`, and no other `on_winit_window_event` is registered in product code. Rows 1, 3, 4, 5, 6 each fail the mutants they name (traced by hand through the Tab logic).
- CI/flake change specified: script arg/env, nextest flags, `pkgs.xdotool` + `W38_XDOTOOL` in the `xvfb` shell (which already has Mesa for femtovg), CI step after `scripts/xvfb-tests.sh`.

Design concern (ungraded): on mainnet the same tip disagreement is a refusal whose failure line names `--height`/`--time`/`--accept-tip` with no note (r1 found it unreachable through Connect's checks 5-7).
