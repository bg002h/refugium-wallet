# Keyboard navigation at the minimum window size

The desktop appearance chooser worked at 960 × 560. Two wallet return paths need attention. One finding applies to both Codex `284a7d5b` and coordinator `ffb3393b`. The other belongs to the Codex Guided dashboard.

## Shared · returning from a wallet cuts off its grid cell

At 960 × 560, open the restored Origin wallet, Tab to Receive, then press Escape. Focus returns to the correct wallet. On both builds, the bottom of its focus ring lies at y=579 and the “Open to heir” chip occupies y=543–567, beyond the window’s bottom at 560. Four event-loop turns and a further 500 ms of simulated time preserved those coordinates. Tab then Shift+Tab brings the same cell fully into view, with the ring ending at y=552 and the chip at y=540.

The runs used the existing restored Signet fixture, its scripted node and its actual wallet body with 0.00200000 sBTC. Slint received real keyboard events. Measurements came from the focused element and rendered text geometry. GR-10.6 calls for the whole cell to be visible on returning from a wallet. A coordinator regression test can use the existing `wait_wallet(Epoch(2), Epoch(1))` helper, resize to 960 × 560, Tab to Receive, press Escape and assert the entire restored focus rectangle is inside the dashboard viewport. [Grid requirements](../SPEC_grid.md#L182) · [Wallet close handler](../../crates/mr-gui/src/shell.rs#L151)

## Codex only · Guided loses the place in the attention list

With two flagged wallets, Tab to Guided on the dashboard and press Enter. Tab to “Alpha · Epoch I · Open to heir”, then press Enter. Wallet (0, 1) opens. Escape sends keyboard focus down to Alpha’s timeline cell. The next Tab reaches Alpha’s empty Epoch II cell. The remaining flagged wallet, Gamma’s Origin, was the next button in the attention list.

The regression control opened a wallet from the Map grid and returned focus to its originating cell. Guided uses that same grid return target for its attention buttons. Remember which control opened the wallet and restore the attention button when it still exists. Falling back to the timeline cell is appropriate if a fresh read clears the flag. The Guided journey used a synthetic three-refuge grid and real Slint keyboard events. Coordinator `ffb3393b` has no Guided view. [Guided action](../../crates/mr-gui/ui/round/balance.slint#L344) · [Grid return target](../../crates/mr-gui/src/grid_round.rs#L153)

## Chooser controls

In the installed Linux `mr-gui-codex`, Start → Settings opened on a private X display with disposable preferences. At 960 × 560, clicking Map set the starting focus. Tab and Enter selected Cards, Register and Guided. Tab and Space selected Paper. The focused Paper button was fully visible, the preferences file held Guided and Paper, and Escape returned to Start. In a separate dashboard-origin run, the Settings rail tab’s accessible action opened the chooser, keyboard selection worked, and Escape correctly returned to the dashboard with both selections retained.

Local evidence is under `/scratch/code/codex-tmp/.build/uc-gui/navigation/`. The native screenshot is `codex-help-le6c_qx0/05-theme.png`. The focus traces are in `probes3.log`, `codex-wallet-final.log` and `upstream-wallet-final.log`.
