# Bob restores Alice’s Refugium on live Testnet4

On December 2, 2026, Bob restored Alice’s public practice kit through the native Linux GUI. Bitcoin Core finished watching the wallet, and the first receiving address copied from the GUI matched independent derivations by Core and the `mr` CLI. The earlier Signet-only restore failure is resolved on this build.

## What Bob saw

1. **Choose the network.** Open Testnet4 window launched a separate window titled “Refugium Wallet · Testnet4.” A fresh profile offered port 48332 and explained how to start Core with `-testnet4 -server` and find `testnet4/.cookie`. Direct launch of the installed executable with `--network testnet4` reached the same network screen.
2. **Connect.** A real regtest node elicited a refusal naming both chains. Entering port 45377 and the practice Testnet4 node’s cookie path connected successfully at block 164,509.
3. **Read the plates.** Bob entered the card, its digest and the two public key plates. With only Alice’s seat check, the app identified the unverified seat and allowed watching with a warning. An incorrect digit in Bob’s seat check disabled Watch. Correcting it verified both seats and displayed set ID `d89471a047258c76` and digest `12a481d8f8cb8b8c`.
4. **Watch and receive.** Confirming Create the wallet produced `watch-d89471a0` on the previously empty node. The dashboard showed zero tBTC. Receive opened the Origin wallet. Copy returned `tb1qxrkgpw6j5yfyncdjydqpm48k4g025q3fvkhpgspm68dyqc77ct8qhvetyw`.
5. **Repeat from a fresh profile.** The polished build restored the same cards and checks and opened the existing Core wallet. It offered an optional rescan because the fresh GUI profile had no record of the earlier scan. The first profile’s scan had already finished.

## Independent checks

| Check | Observed |
| --- | --- |
| Public chain | Bitcoin Core 31.1, `testnet4`, genesis `00000000da84f2bafbbc53dee25a72ae507ff4914b867c565be350b0da8bf043` |
| Scan | Unpruned, initial block download complete. Blocks and headers both 164,509. Wallet reported scanning finished and its processed block hash matched the node tip. |
| Wallet | Private keys disabled, zero transactions |
| Descriptors | All 34 Core descriptors matched the canonicalized `mr --network testnet` export. |
| Addresses | Receive and change at indices 0 and 1 matched in Core and `mr`; Core recognized all four as belonging to the wallet. The GUI clipboard also matched receive index 0. |

This covered public plate recovery and watch-only use. The kit was disposable and unfunded. The run exercised neither signing nor transaction broadcast.

## Build and evidence

Branch `design/gui-concepts`. Both candidates identified themselves as `mr-gui 0.1.0-alpha.1 (c9e14c90-dirty)`. The first creation used candidate SHA-256 `7f7776f8079890d7111b81102643397eeb44a2d38cdb47e34039bd3fdeb2b21b`. The polished candidate used for the fresh-profile repeat was byte-identical to the installed `/scratch/code/codex-tmp/mr-gui-codex`, SHA-256 `a4ad3f3415acc94c0a28d68022a7d01a243d65a1f79eac4bda35f47d7f5697bd`.

The [nine annotated screenshots and step descriptions](../../../.build/restore-move-fixes/live-restore/evidence/publish/journey.json) are safe to publish as practice material. The [machine-readable Core and mr comparison](../../../.build/restore-move-fixes/live-restore/evidence/core-proof.json) and [GUI clipboard capture](../../../.build/restore-move-fixes/live-restore/evidence/gui-receive.txt) are stored with them in the local workspace.
