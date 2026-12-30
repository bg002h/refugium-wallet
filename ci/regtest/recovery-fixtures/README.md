# Archived recovery kits

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Backward compatibility and availability are not guaranteed.

These public Bitcoin practice seeds are deterministic test vectors. Everyone can spend coins sent to their keys. The drill uses them only on a private regtest chain.

The ebb553d1 set holds the wallets first issued from wallet commit `2fd1ab5a444bb8d2a6064b6161df24224a2a8970`, library `a904ac9b` and helper `e35c6acff7abcb52bb5c23d90d30978ebfd9fd2d`. For card format version 1, `mr` of mnemonic-refugium `02e7e787` made the public kits' cards, card digests and seat checks again from the same seed words and keys; the word files and JSON receipts are unchanged. `mk` 0.24.0 of mnemonic-key `f91f77ec` cut the key plates again, of the same keys, for key card format version 1: each names the wallet that `mr` `ebb553d1` works out from all three. Both layouts ran the historical issuer's paper ceremony. An observation hook exported the three recipients' public kits and captured the real helper's numbered mnemonic screens and its completed recipient inventory. The word files transcribe the checked plates for their respective owners. Only Alice has the root and phone plates; in both layouts Carol has her own D plate. The two JSON receipts contain the issuer's receive/change addresses and the four public phone account keys.

Keep existing version directories and their SHA256SUMS unchanged. The only exceptions were the changes of card format before the first release: the Refugium card (2026-12-22) and the key card (2026-12-26). To retain a new format, add a separate directory using output observed at its exact issuer and helper revisions. The nightly script checks the digests and runs today's reader directly on every archived pair with disposable node state in private scratch.
