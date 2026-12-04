# An open epoch can still contain heir-locked coins

**Confirmed on mr-gui-codex `284a7d5b` and coordinator mr-gui `ffb3393b`.** Move forward, Refresh and Move In tell the owner that heirs can spend immediately when a coin still owes a 52,560-block wait. Refresh and Move In require the owner to type that false statement to continue. An heir using this information to plan recovery could expect access roughly a year early.

The practice wallet has an always-available owner path and one heir path requiring **both** block 300,000 and 52,560 blocks after the deposit confirms. At tip 324,700 the first condition has passed. The three-confirmation deposit first becomes spendable by the heir at 377,258. A replacement confirmed in the next block first becomes spendable at 377,261.

| Enabled action | Observed | Expected |
| --- | --- | --- |
| Move forward from Origin to Epoch I | The wallet gives block 377,258. The review says “Your heirs can spend these coins now” and enables Continue. | The source remains heir-locked until 377,258. |
| Refresh in Origin | Both picture captions say “Open to your heirs now.” Details give the new wait ending at 377,261. Continue activates after typing “I know my heir can spend this immediately.” | Show 377,258 before and 377,261 after. Use an acknowledgement that reflects the actual policy if one is required. |
| Move a funded variant into Origin | The After picture gives 377,261. The review says the heir can spend on confirmation and requires the same immediate-access acknowledgement. | The After picture correctly describes the destination. The acknowledgement and lead should agree with it. |

**Positive control.** Giving the heir two independent paths, one for the passed height and one for the relative wait, permits immediate spending on the height path. The existing typed acknowledgement and the immediate-access picture are correct in that case. The existing tests `vm_open_epoch_typed_confirm` and `scp_label_parts_floor` passed in both branches.

**Diagnosis.** The review treats the epoch classification `Kind::Open` as sufficient to conclude that an heir path has opened. The wallet’s deposit view evaluates the locks on that path together. The Move forward lead is in `crates/refugium-view/src/action/mod.rs` (Codex line 841, coordinator 821). Refresh uses the epoch flag in `action/picture.rs` (Codex 250 and 393, coordinator 247 and 383) and `action/block.rs` (38 in both). Move In selects the immediate-access acknowledgement in `variants.rs` (571 in both). The GUI binds these strings and captions in `crates/mr-gui/src/balance_round.rs`. Fix the review, picture and acknowledgement together, preserving the independent-path control.

**Reproduction and scope.** Both builds ran three regression probes and two existing controls. All three regression assertions failed on both builds. The Move forward test minted a practice card with the real codec. The real epoch adapter returned first receivable and first unopened epoch 1, classified Origin as open and included the target in range. All three probes exercised the transaction model behind the desktop controls with scripted watch-only balances and descriptors. They stopped at the review. No signature, broadcast or live funds were involved.

The source snippets are [the Refresh and Move forward probes](/scratch/code/codex-tmp/.build/uc-gui/transactions/probe_screens.rs) and [the Move In probe](/scratch/code/codex-tmp/.build/uc-gui/transactions/probe_variants.rs). They were appended to `crates/refugium-view/tests/screens_plan.rs` and `variants_move_in.rs` in the respective private worktrees. [Codex results](/scratch/code/codex-tmp/.build/uc-gui/transactions/codex-final.log) and [coordinator results](/scratch/code/codex-tmp/.build/uc-gui/transactions/upstream-final.log).

The following command runs in either instrumented worktree under `/scratch/code/codex-tmp/.build/uc-gui/transactions/`.

```sh
env -u DISPLAY -u WAYLAND_DISPLAY nix develop .# -c bash -c '
  export PATH="/scratch/cache/fakebin:$PATH"
  exec cargo nextest run -p refugium-view --test screens_plan --test variants_move_in \
    -E "test(uc_tx_) | test(=vm_open_epoch_typed_confirm) | test(=scp_label_parts_floor)" \
    --no-fail-fast --success-output final
'
```
