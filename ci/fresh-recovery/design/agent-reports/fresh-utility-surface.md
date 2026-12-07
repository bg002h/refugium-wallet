# mnemonic-gui operator recovery

**Passed** on mnemonic-gui `f96aabc97d4f592e6c8b5021d3d993756206c309` using Bitcoin Core 31.1 and the prepared mnemonic and ms binaries. The public BIP39 zero vector and two fresh wallets ran through the actual whole-window application controls. The 128-bit run passed, and a second run with fresh 256-bit wallets passed after tightening the command-output canary checks. Both used disposable regtest nodes.

- The same operator window issued A and B. Real Run clicks and secret confirmations launched the configured CLI. CLI recovery of A, GUI recovery of a separately issued CLI kit for B and clean-profile GUI recovery of A agreed with independent BIP39/BIP32 derivation and Core for receive index 2 and change index 3.
- Each run funded four outputs. The signer recovered only from each kit spent its corresponding two outputs and Core mined both transactions. The wrong signer failed on both inputs of each transaction, and Core refused admission.
- An invalid entropy edit produced a nonzero refusal with no artifact. Canary assertions checked the GUI accessibility tree, recorded child argv and stderr, the Clear result action, the actual saved profile, and debug output outside the private reply. Rust panic dumps are withheld. Fixed and fresh values were passed through private process input. Issuer and recovery workspaces were isolated.
- The harness exercises `MnemonicGuiApp::ui`, including subprocess execution, without a native window manager. It does not measure desktop clipboard contents, operating-system crash capture or physical display behavior. The external signer uses ms and Core, since mnemonic-gui exports the restored wallet.

[Runner and prerequisites](../../utility_surface/README.md) · [128-bit run](../../../fresh-utility-work/journey.log) · [256-bit run](../../../fresh-utility-work/journey-final.log)
