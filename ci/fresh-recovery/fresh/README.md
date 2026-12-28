# Fresh-input wallet recovery

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Backward compatibility and availability are not guaranteed.

The PR run tests a public vector and fresh entropy on the affected surfaces. The nightly run exercises all four surfaces. Wallet entropy and the products’ production RNGs are independent of the public scenario seed. Replaying a scenario repeats the conditions and generates new private keys.

From the drill repository, with a prepared five-tool environment and Bitcoin Core 31.1:

```bash
./run.sh fresh-pr
SCENARIO_SEED=2273 SCENARIO_CELL=19 ./run.sh fresh-nightly
```

Use `fresh-cli`, `fresh-wallet`, `fresh-utility` or `fresh-engraving` to run one surface. New manifests from `prepare.sh` contain `MT`. With an older manifest, export the absolute path to the intended mt binary. The engraving step requires the prepared `me`, `me-preview` and firmware test executable. Select `MNEMONIC_GUI_SRC` for the utility GUI. The wallet runner can reconstruct the test checkout from its included Git bundle. Each program’s inputs, hardware limits and setup are described in the [wallet](../wallet_surface/README.md) and [engraving](../engraving_surface/README.md) instructions.

| Surface | Acceptance |
| --- | --- |
| CLI | A separate English BIP39 and hardened BIP32 implementation checks the operator input against each account. Core derives and funds nonzero receive and change addresses. Two isolated holders restore the keys. Core mines the transaction decoded from the complete mt1 archive. A missing signer or missing transaction plate fails. |
| Refugium Wallet | One Slint window launches the real helper, interrupts one ceremony, then issues A and B. A clean GUI restores the public records. The isolated root holder and independent holder recover A. The root-only and unrelated-root checks use a policy whose immediate branch requires the independent seat. |
| Mnemonic GUI | The AccessKit whole-window tests enter A and B, clear visible results, and exercise both GUI-to-CLI and CLI-to-GUI recovery. Each direction has a mined spend and a wrong-signer control. |
| Engraving | A separate scanner reconstructs the cards from finished images. The private ms1 images come from the production firmware’s simulated motor motion. Public descriptor and key plates come from the production preview renderer. The recovered cards alone must restore the funded wallet. |

The CLI nightly covers all 40 pairs of five entropy lengths and thresholds 2–9, including cross-reading toolkit and standalone shares. It funds both ordered and sorted multisig scenarios. The default nightly cell advances by UTC date. The scenario seed shuffles seat and share order and chooses nonzero receive and change indices within the documented scan gap. The seed and cell printed at the start identify the scenario even if a later step fails.

The BIP39 English word list in this directory is the standard 2,048-word list. The oracle checks its SHA-256 before use. The test-only implementation supports English, empty passphrases and the hardened BIP48 regtest account path.

The suite prints public case parameters and regtest receipts. Child diagnostics carrying private material are captured in private scratch. When a tool call ends the holder's recovery, the log names the tool and its exit code, and adds the tool's text only for a call that carries no private material. Core dumps are disabled in the acceptance runner. Native GPU rendering, hardware camera/engraver acceptance and process-memory erasure have separate acceptance requirements.
