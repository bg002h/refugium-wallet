# mnemonic-gui operator recovery drill

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Backward compatibility and availability are not guaranteed.

Run `utility_surface/run.sh` with a Linux host supporting unprivileged Bubblewrap, a Rust toolchain capable of building mnemonic-gui, and these environment variables.

| Variable | Value |
| --- | --- |
| `MNEMONIC_GUI_SRC` | GUI Git checkout. The runner archives its current commit and prints the revision. |
| `MNEMONIC`, `MS` | Exact toolkit and ms executables under test. |
| `CORE_BIN` | Directory containing Bitcoin Core's `bitcoind` and `bitcoin-cli`. |
| `TOOLKIT_SRC` | Checkout containing the vendored English BIP39 wordlist. The runner verifies its digest. |
| `UTILITY_GUI_TARGET` | Optional reusable Cargo build directory. |
| `FRESH_UTILITY_BYTES` | Optional entropy length in bytes, one of 16, 20, 24, 28 or 32. Default 16. |

The test extends the checkout's whole-window AccessKit driver in a disposable source tree. It types entropy, clicks Run and the secret confirmation, replaces the input in the same window, tests a refusal, and closes the window through the production persistence path. A standalone CLI restores the first GUI kit. A fresh GUI restores both a CLI-issued kit and the first GUI kit in separate processes. Each recovery receives only its own ms1 and md1 cards.

The public zero vector pins the ms1 result. For the fresh wallets, an independent BIP39 and BIP32 implementation supplies master keys to Bitcoin Core. Core funds receive index 2 and change index 3 for each wallet. Each backup-only signer must spend its two outputs. Core must refuse each attempt with the other signer. The node, GUI profiles and child processes run in disposable namespaces. The test returns the success status and public stage identifiers.

Canary checks cover masked GUI output, child argv and stderr, Clear result, the saved profile, and the GUI driver's output outside its designated private reply. The test does not operate a native desktop clipboard, crash the GUI, or exercise GPU compositing. The separate spending signer decodes the recovered ms1 material and uses Core to sign, matching mnemonic-gui’s role as a wallet export interface.
