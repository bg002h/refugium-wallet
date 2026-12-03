# Claude coordinator handoff · Refugium desktop GUI

## Fixes ready for integration

The Linux evaluation binary at `/scratch/code/codex-tmp/mr-gui-codex` contains the four Codex changes below, through `38410252`. The original observations and failing patches further down describe the reviewed revisions.

| Codex commit | Behavior to integrate |
| --- | --- |
| `e20156e7` | Create preserves both Mint seat checks for an emergency-key Vault. Manual Restore accepts the printed extra-plate labels through the same parser and validates them against the card. On Codex, the expanded Plates kit lists each extra public-key plate and the seed it belongs with. [Expanded practice kit](gui-review-fixed-emergency-kit.png) |
| `0d2f6c01` | Move Forward, Refresh and Move In use the coin’s actual heir paths. An expired height can still require a relative wait. A future calendar floor stays visible. A genuinely open alternative path keeps the immediate-access warning. Refresh rechecks that warning at Continue even when the epoch classification stays the same. |
| `38410252` | Help preserves its opener and rail visibility. Escape from a wallet reveals the full focused timeline cell at 960 × 560. Codex Guided view returns to the invoking attention shortcut when it still exists. |
| `987bab7f` | In the two-network interface, successful decryption can identify the other supported network for a Create draft, Restore draft or setup. A wrong password keeps its ordinary refusal. |

For the current Signet-only coordinator branch, `ba4cbe8f` is a separate backport based on `ffb3393b`. It checks the exact chain tag before reopening Restore or a finished setup, retains compatibility with untagged Signet saves, and explains a Testnet4 mismatch after successful decryption. Its entire save-file suite passed, 256 tests. Fetch it from the same local repository into the coordinator’s integration worktree.

```sh
git fetch /scratch/code/codex-tmp/refugium-design fix/signet-foreign-restore
git cherry-pick ba4cbe8f
git fetch /scratch/code/codex-tmp/refugium-design design/gui-concepts
```

Commit `20dcc9d4` removes redundant type conversions in the transaction regression fixture. Workspace Clippy passed with warnings treated as errors. The other commits are grouped by workflow. For an integration that keeps the coordinator interface, take the shared Create/Restore readers, transaction model, Help origin and grid focus behavior from those commits. The plate inventory presentation and Guided shortcuts belong to the Codex design. The four older shared fixes already on Codex are listed below with their original commits.

The Codex workspace passed 2,278 tests under the default nextest profile, with 21 skipped. The Bitcoin Core 31.1 regtest lane passed all 25 cases. Native Linux checks exercised Help from Start in both Signet and Testnet4, keyboard selection of Guided and Paper, and the expanded Plates component with a real practice Mint. The installed Testnet4 window rendered with the default launcher on a private X11 display that emitted the Mesa DRI3 warning. Transaction review used scripted balances and local regtest. No public-network transaction was broadcast.

One parallel native Settings run lost its window during an automated resize. The system recorded no core dump for that child. Two isolated retries and a third run against the installed executable completed the same Settings journey, including changing the design and theme and returning to Start.

## Review baseline

Reviewed the installed Codex GUI at `284a7d5b` against a fresh checkout of upstream `main` at `ffb3393b`. The machine's separate `mr-gui` command identifies itself as `8012f3a1`. Results below refer to upstream main unless the older build is named explicitly.

The Codex commits cited below are local. From a coordinator worktree on this machine, `git fetch /scratch/code/codex-tmp/refugium-design design/gui-concepts` makes them available for inspection and selective integration.

## Shared · Alice cannot finish creating an emergency-key Vault

Alice mints a Vault with her normal key, her emergency key and no other participant. Both copies of Create pass the two public key plates to Restore but drop both seat checks. The automatic final check reports `NotEveryTied` and never starts watching the Vault. The kit notes already contain the two valid checks. Pasting the printed lines into Restore is also refused. Reformatting those same values produces `Checked` in both builds. Alice and Bob’s ordinary two-person setup passes without intervention. [Recovery review and controls](uc-gui-2026-12-02-recovery.md)

The codec prints these checks on “extra plate” labels. Create reads only backticked `--seat-check` arguments, as its spec currently directs. Coordinate the Mint output and desktop reader, accept existing printed labels on manual Restore, and retain the requirement for a complete check before Create starts watching. [Create reader](../../crates/refugium-view/src/create/finish.rs#L25) · [Watch gate](../../crates/mr-gui/src/restore_round.rs#L601)

## Shared · Transaction review asks Alice to acknowledge a false claim

At tip 324,700 the tested heir path requires both height 300,000 and a wait of 52,560 blocks after confirmation. The wallet correctly dates its three-confirmation deposit to block 377,258. A new output confirmed in the next block opens at 377,261. All three actions below were enabled in the desktop models on both commits. [Transaction review and controls](uc-gui-2026-12-02-transactions.md)

| Action | What Alice sees |
| --- | --- |
| Move Forward | The source wallet shows block 377,258. The review says the heirs can spend now and enables Continue. |
| Refresh | Both picture captions say the heirs can spend now. The details give block 377,261 for the new wait. Continue requires typing “I know my heir can spend this immediately.” |
| Move In | The destination picture gives block 377,261. The warning says the heirs can spend at confirmation and requires the same acknowledgement. |

Base the lead, captions and acknowledgement on the actual spend path for the relevant coins. Keep the immediate-access warning for an heir who has an *alternative* path whose height condition has already passed. The separate future-calendar case below also needs a fix. [Wallet lock evaluation](../../crates/refugium-view/src/wallet/label.rs#L391)

### Reproduce the four new shared failures

Apply the [four-test patch](uc-gui-2026-12-02-regressions.patch) to a disposable checkout of either reviewed commit. It adds one Create case and one for each transaction action. The command also runs two existing immediate-access controls. On each branch all four new cases failed on the expected assertion, and both controls passed. The tests use public practice inputs and scripted node replies.

```sh
git apply /scratch/code/codex-tmp/refugium-design/design/agent-reports/uc-gui-2026-12-02-regressions.patch
env -u DISPLAY -u WAYLAND_DISPLAY nix develop .# -c bash -c '
  export PATH="/scratch/cache/fakebin:$PATH"
  cargo nextest run --locked -p refugium-view --test create_6_9 --test screens_plan \
    --test variants_move_in --no-fail-fast \
    -E "test(uc_regression_) | test(create_finish_preserves_seat_checks_on_extra_plate_labels) | test(scp_refresh_open_needs_sentence) | test(vm_open_epoch_typed_confirm)"
'
```

## Shared · A future calendar lock and relative wait appear open now

Both GUIs produce **“Open to your heirs now”** in the source panel for a coin with 10 confirmations whose heir path requires both a 52,560-block wait and the date 2033-05-18. The test tip is in October 2026. This can mislead an owner deciding whether to move coins immediately. The observed failure is in the preview. No signing or broadcast was part of this check.

The normal Move In model offered the action for a funded variant. Opening it produced the incorrect text on both branches. Calling the production picture builder separately with the same constraints also produced the amber open-now tile for Refresh and Move Forward. For this future-calendar fixture the Refresh and Move Forward observations come from the picture builder. The height-based cases above exercised their enabled action models.

In `crates/refugium-view/src/action/picture.rs`, `before_wait` maps an absent opening height to zero blocks remaining. The lock reader can legitimately return no single height when a future calendar floor and a relative block wait must *both* expire. The resulting zero selects the open-now tile. Preserve an unknown height, show both constraints, and reserve the open-now claim for an established opening. Cover future, already-reached and independently open paths so a fix preserves real open-wallet warnings. [Upstream source](https://github.com/bg002h/refugium-wallet/blob/ffb3393be8935484429ec7d5322f6e797f9cb428/crates/refugium-view/src/action/picture.rs#L241)

The attached patch adds a focused test for a funded, reachable journey with the existing fixture infrastructure. Apply it to a disposable checkout of `ffb3393b` and run the command below. On both reviewed commits the action is available and the assertion fails on the exact displayed text. [Regression patch](codex-gui-2026-12-02-lock-regression.patch)

```sh
nix develop .# -c cargo nextest run --locked -p refugium-view \
  --test variants_move_in -E 'test(deep_review_funded_variant_has_both_locks)'
```

## Shared navigation issue · Wallet controls before opening a wallet

Start with a fresh profile and choose **How Refugium works → Finding your way → Plates**. Both native Linux builds open the wallet's Plates rail page, even though no wallet has been created, opened or restored. Codex displays its Plate check panel. Upstream displays its Plates placeholder. The buttons belong to the wallet rail and the user can keep navigating from there. Scope the rail to the context that opened Help, including when the user follows a second link. Retain rail navigation when Help is reached from an open dashboard. [Route model](https://github.com/bg002h/refugium-wallet/blob/ffb3393be8935484429ec7d5322f6e797f9cb428/crates/refugium-view/src/app.rs#L205) · [Finding page shell](https://github.com/bg002h/refugium-wallet/blob/ffb3393be8935484429ec7d5322f6e797f9cb428/crates/mr-gui/ui/shell.slint#L617)

## Shared · Returning to the grid clips the heir status

At the minimum window size of 960 × 560, open the restored Origin wallet, Tab to Receive and press Escape. The correct grid cell regains focus, but the “Open to heir” label ends at y=567, seven pixels below the window. The focus ring ends at y=579. On both branches, Tab followed by Shift+Tab brings the same cell fully into view. Apply the normal keyboard scroll adjustment when the wallet returns focus to the grid. [Keyboard journey and measurements](uc-gui-2026-12-02-navigation.md)

## Existing Codex fixes that also apply to upstream

| Workflow | Comparison and integration guidance |
| --- | --- |
| Check recovery plates with one missing seat check | On the same two-seat fixture, Step 5 reports `NotEveryTied` on both branches. Upstream marks the seat-check rail step `Done`. Codex leaves it unmarked. Earlier spec text treats the rail as data-entry progress, so agree what the mark promises before folding. Preserve watch-only recovery for a partial set. See `4838c29a` and `48be946d`. |
| Review calendar-only wallets | With source date 2030-12-15 and destination date 2031-11-23, upstream returned blank captions for both Move Forward wallets. Move In also omitted the variant's source date. Codex displayed the dates. Port the calendar-caption changes from `c744629f` and `284a7d5b`. These commits address calendar-only captions. The combined-lock bug above is still present. |
| Open an empty or unconfirmed-only wallet near its heir date | The upstream screen failed the Codex regression covering whether the banner should instruct the user to move coins. Codex keeps the opening date visible and advises a move only when confirmed coins and a destination exist. Port `c1e2d112` with the test refinement in `0296d43a`. |
| Change help preferences in two open windows | One window read its settings, another marked a practice set as explained, then the first toggled definitions. After reopening, the explained-set marker was missing with the exact settings modules from `8012f3a1` and `ffb3393b`. Codex preserved both edits. Port the locked read/modify/write mechanism from `870498ac`. The appearance chooser is independent of this fix. |

## Interoperability · Upstream Signet opens a Codex Testnet4 Restore draft

A Testnet4 writer saved a partially entered Restore card using the desktop Save dialog model. With the same file and password, the three Open dialog results were:

| Reader | Result |
| --- | --- |
| Codex Testnet4 | Opened directly in Restore with the saved input. |
| Codex Signet | Refused. The message said the file held nothing this version could open. |
| Coordinator Signet at `ffb3393b` | Opened directly in Restore with the Testnet4 input and no network warning. |

The file checksum stayed identical through these reads. This test reached the draft editor. It did not start a scan or try to spend. Codex writes a chain marker as record `0x000E`; the upstream Restore reader currently ignores it. Teach the Signet reader to recognize a foreign chain before distributing Testnet4 files across these versions. Retain untagged legacy Signet drafts and identify the required network after a successful password check. Seven separate controls passed for node chain selection, the network-window launcher, draft isolation and profile labels. [Testnet4 writer](/scratch/code/codex-tmp/.build/gui-deep-review/uc-writer.log) · [Codex Signet reader](/scratch/code/codex-tmp/.build/gui-deep-review/uc-codex-signet-open.log) · [Upstream reader](/scratch/code/codex-tmp/.build/gui-deep-review/uc-upstream-open.log)

## Codex redesign findings

- **Plates inventory.** Alice’s emergency-key overview counts five plates but the only expanded kit shows three. The two extra public key plates have different storage instructions. The plate for seed B belongs with seed F, and vice versa. List the two extras with their placement instructions. Engrave already has them. This was verified in the native component using a real Mint. The Create blocker above prevents reaching this dashboard through that fixture’s automatic finish. [Recovery review and screenshot](uc-gui-2026-12-02-recovery.md)
- **Guided dashboard.** After opening a flagged wallet from the attention list, Escape focuses the timeline cell. Tab then skips the next flagged wallet. Return focus to the originating shortcut while it still exists. The installed Settings chooser itself correctly persisted both the Guided design and the Paper theme by keyboard. [Keyboard review](uc-gui-2026-12-02-navigation.md)

## Codex-only network message

A disposable Signet Create draft opened with its password in Signet. The same encrypted file and password in a Testnet4 process produced **“This file holds nothing this version of Refugium Wallet can open.”** Opening in Signet succeeds in the same version. Keep the network check and, after successful decryption, name the required network and direct the user to its window. Apply this when integrating multiple networks. The Signet-only coordinator build has no matching cross-network workflow.

## Coverage and evidence

The initial pass exercised transaction and lock interpretation, recovery verification, Start and Help navigation, multi-window preferences and saved-work network selection. All 133 selected GUI control tests passed, including accessibility, contrast, grid, restore, node and variant workflows. Three separate controls passed for wrong-network rejection, the Testnet4 profile and empty-wallet advice. The new cases above exercise gaps in that coverage. Native interaction used isolated Linux displays and disposable settings. The funded preview used scripted wallet data.

The follow-up used three independent reviewers, the two pinned source trees and an interoperability check. All transaction checks stopped at the review screen. The current pass changed review artifacts only. The individual reports link to their test inputs and measurements.

The initial machine-local evidence is under `/scratch/code/codex-tmp/.build/gui-deep-review/`. It contains the two funded-model failures, screenshots of both native navigation journeys, the recovery-rail comparison, the three settings-module outputs, the cross-network open-dialog output and the control-suite logs.
