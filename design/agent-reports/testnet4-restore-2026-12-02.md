# Alice and Bob recover a watch wallet

The installed GUI recognized a real Testnet4 node and refused the connection. Public wallet reconstruction on that same Testnet4 node succeeded with mr and Bitcoin Core. The desktop recovery succeeded on a separate private signet with the same card and plates. [Illustrated walkthrough](http://localhost:27028/journeys/testnet4-restore/index.html)

## What ran

- Installed executable `/scratch/code/codex-tmp/mr-gui-codex`, version `0.1.0-alpha.1 (1c662922-dirty)`, SHA-256 `fadffbe4bff417c579341c6cb99f41f815a43ce792cf71a8b558524f948ec773`. Branch `design/gui-concepts`, reported revision `1c66292243ae901d387205d854cba6ba63b045e5`.
- Bitcoin Core 31.1.0 used separate loopback RPC ports and private data directories for `-testnet4` and a custom signet. Testnet4 reported height 0 and initial block download. Signet had two local blocks. Both nodes logged a clean shutdown.
- mr CLI `0.1.0-alpha.2 (a1a7ce13)` uses `--network testnet` for the public codec. Core’s explicit chain selection was `-testnet4`. The GUI reached Testnet4 by RPC and printed “This node is on testnet4, not signet.” The node controller in this build initializes signet.
- Inputs were Alice’s public creator key, Bob’s public heir key from the earlier disposable sitting, two chunked mk1 plates and two seat checks. The new Testnet4 exercise re-minted the public test card from those public records. It obtained set `d89471a047258c76`, digest `12a481d8f8cb8b8c`. No seed or private key entered either node or the GUI.

## Partial, mismatched and complete input

| Bob’s seat check | mr testnet verification | Installed desktop on private signet |
| --- | --- | --- |
| Omitted | Exit 0, with seat @1 filled but untied | Amber warning. Watch remained available. Receive might refuse until the seat is tied. |
| Final hex digit changed | Exit 1, seat @1 mismatch | Refusal identified seat @1. Watch disabled. |
| Correct value restored | Exit 0, both seats tied, verification passed | Check confirmed both public plates and every seat. Confirming wallet creation produced a watch wallet and opened the dashboard. |

## Independent Core evidence

Testnet4 Core created the blank public descriptor wallet `alice-bob-t4-d89471a0` with private keys disabled. All 34 descriptor imports returned success. `listdescriptors` matched the complete canonicalized mr export byte-for-byte as a set. The private signet GUI’s wallet `watch-d89471a0` also disabled private keys and held the same descriptor set.

The first external receive descriptor had checksum `r0v9cjdk`. `mr address` for epoch 0, slot 0, index 0 and Testnet4 Core’s `deriveaddresses` independently returned `tb1qxrkgpw6j5yfyncdjydqpm48k4g025q3fvkhpgspm68dyqc77ct8qhvetyw`. Testnet4 Core’s `getaddressinfo` recognized it as wallet-owned. The genesis-only node had zero transactions. This exercise establishes wallet and address reconstruction, without establishing public-chain history, confirmations or spendability.

## Actionable finding

The desktop can identify a Testnet4 node but offers no way to select it for plate recovery. Connecting with the Testnet4 cookie and port directs the user to restart Core with signet. If Testnet4 is an intended recovery target, the network selection needs to reach both the node checks and the mr-codec calls. If this preview intentionally supports only signet, identifying that scope on Start would spare a Testnet4 user from configuring a connection that must be refused.

Fourteen annotated pages, their screenshots and navigation are local files. The terminal pages show the actual Testnet4 verification and RPC results. The final nine pages identify the private signet explicitly.
