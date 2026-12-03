# Claude coordinator handoff · Refugium desktop GUI

Reviewed the installed Codex GUI at `284a7d5b` against a fresh checkout of upstream `main` at `ffb3393b`. The machine's separate `mr-gui` command identifies itself as `8012f3a1`. Results below refer to upstream main unless the older build is named explicitly.

The Codex commits cited below are local. From a coordinator worktree on this machine, `git fetch /scratch/code/codex-tmp/refugium-design design/gui-concepts` makes them available for inspection and selective integration.

## Fix first · A future heir lock appears open now

Both GUIs produce **“Open to your heirs now”** in the source panel for a coin with 10 confirmations whose heir path requires both a 52,560-block wait and the date 2033-05-18. The test tip is in October 2026. This can mislead an owner deciding whether to move coins immediately. The observed failure is in the preview. No signing or broadcast was part of this check.

The normal Move In model offered the action for a funded variant. Opening it produced the incorrect text on both branches. Calling the production picture builder separately with the same constraints also produced the amber open-now tile for Refresh and Move Forward. The native reachability of those latter two cases was not established in this pass.

In `crates/refugium-view/src/action/picture.rs`, `before_wait` maps an absent opening height to zero blocks remaining. The lock reader can legitimately return no single height when a future calendar floor and a relative block wait must *both* expire. The resulting zero selects the open-now tile. Preserve an unknown height, show both constraints, and reserve the open-now claim for an established opening. Cover future, already-reached and independently open paths so a fix preserves real open-wallet warnings. [Upstream source](https://github.com/bg002h/refugium-wallet/blob/ffb3393be8935484429ec7d5322f6e797f9cb428/crates/refugium-view/src/action/picture.rs#L241)

The attached patch adds a focused test for a funded, reachable journey with the existing fixture infrastructure. Apply it to a disposable checkout of `ffb3393b` and run the command below. On both reviewed commits the action is available and the assertion fails on the exact displayed text. [Regression patch](codex-gui-2026-12-02-lock-regression.patch)

```sh
nix develop .# -c cargo nextest run --locked -p refugium-view \
  --test variants_move_in -E 'test(deep_review_funded_variant_has_both_locks)'
```

## Shared navigation issue · Wallet controls before opening a wallet

Start with a fresh profile and choose **How Refugium works → Finding your way → Plates**. Both native Linux builds open the wallet's Plates rail page, even though no wallet has been created, opened or restored. Codex displays its Plate check panel. Upstream displays its Plates placeholder. The buttons belong to the wallet rail and the user can keep navigating from there. Scope the rail to the context that opened Help, including when the user follows a second link. Retain rail navigation when Help is reached from an open dashboard. [Route model](https://github.com/bg002h/refugium-wallet/blob/ffb3393be8935484429ec7d5322f6e797f9cb428/crates/refugium-view/src/app.rs#L205) · [Finding page shell](https://github.com/bg002h/refugium-wallet/blob/ffb3393be8935484429ec7d5322f6e797f9cb428/crates/mr-gui/ui/shell.slint#L617)

## Existing Codex fixes that also apply to upstream

| Workflow | Comparison and integration guidance |
| --- | --- |
| Check recovery plates with one missing seat check | On the same two-seat fixture, Step 5 reports `NotEveryTied` on both branches. Upstream marks the seat-check rail step `Done`. Codex leaves it unmarked. Earlier spec text treats the rail as data-entry progress, so agree what the mark promises before folding. Preserve watch-only recovery for a partial set. See `4838c29a` and `48be946d`. |
| Review calendar-only wallets | With source date 2030-12-15 and destination date 2031-11-23, upstream returned blank captions for both Move Forward wallets. Move In also omitted the variant's source date. Codex displayed the dates. Port the calendar-caption changes from `c744629f` and `284a7d5b`. These commits address calendar-only captions. The combined-lock bug above is still present. |
| Open an empty or unconfirmed-only wallet near its heir date | The upstream screen failed the Codex regression covering whether the banner should instruct the user to move coins. Codex keeps the opening date visible and advises a move only when confirmed coins and a destination exist. Port `c1e2d112` with the test refinement in `0296d43a`. |
| Change help preferences in two open windows | One window read its settings, another marked a practice set as explained, then the first toggled definitions. After reopening, the explained-set marker was missing with the exact settings modules from `8012f3a1` and `ffb3393b`. Codex preserved both edits. Port the locked read/modify/write mechanism from `870498ac`. The appearance chooser is independent of this fix. |

## Codex-only network finding

A disposable Signet Create draft opened with its password in Signet. The same encrypted file and password in a Testnet4 process produced **“This file holds nothing this version of Refugium Wallet can open.”** Opening in Signet succeeds in the same version. Keep the network check and, after successful decryption, name the required network and direct the user to its window. Apply this when integrating multiple networks. The Signet-only coordinator build has no matching cross-network workflow.

## Coverage and evidence

The pass exercised transaction and lock interpretation, recovery verification, Start and Help navigation, multi-window preferences and saved-work network selection. All 133 selected GUI control tests passed, including accessibility, contrast, grid, restore, node and variant workflows. Three separate controls passed for wrong-network rejection, the Testnet4 profile and empty-wallet advice. The new cases above exercise gaps in that coverage. Native interaction used isolated Linux displays and disposable settings. The funded preview used scripted wallet data.

The machine-local evidence is under `/scratch/code/codex-tmp/.build/gui-deep-review/`. It contains the two funded-model failures, screenshots of both native navigation journeys, the recovery-rail comparison, the three settings-module outputs, the cross-network open-dialog output and the control-suite logs.
