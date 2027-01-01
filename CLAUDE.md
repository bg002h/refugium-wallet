# refugium-wallet

@AGENTS.md

## Known hazards

- **Worker threads and the codec stack (mr-gui).** Blocking or long calls run on worker threads, off the UI event loop, and an mr-codec `api` call needs a thread given the codec's required stack. The workers are threads, not processes.
- **Fixtures versus real rounds.** The dashboard and wizard routes in refugium-view show sample fixture data. Keep them apart from the implemented signet rounds, and never present fixture data as real.
- **Wallet-safety invariants (refugium-view, refugium-node).** Preserve result invalidation (a changed input must not leave a stale result showing), no amount and no address before `LocalWallet` is `ready()`, exact integer-satoshi amounts, address cross-checks (the node's derived addresses against mr-codec's, refusing on disagreement) and unsigned-PSBT save semantics.
- **No trace (refugium-view, mr-gui).** No request to `/wallet/…` leaves the app, and nothing that names a Refugium is written outside the save file and the files the holder chose (`SPEC_no_trace_v0_2`).
- **Pins and patches (workspace).** `Cargo.lock` pins mr-codec by git rev independently of the sibling mnemonic-refugium checkout. The miniscript `[patch.crates-io]` is repeated exactly from mnemonic-refugium's workspace and must stay equal to it, because a dependency's own patch does not apply to a dependent workspace. The local `accesskit_atspi_common` accessibility patch is provisional and is dropped with the Slint upgrade that fixes it.
- **Mainnet (workspace).** The Cargo feature `mainnet` is off on main and turned on only on a release branch. A place with a value for each network matches on `Network::kind()` and names every kind, without `_`. Tests never talk to a node of this computer. Every test or script that opens the program's window passes `--network signet`: a mainnet window looks for the user's own node, also among the running processes, and connects to it. A `HOME` and `XDG_CONFIG_HOME` of its own do not prevent that.
- **Profiles keep debug assertions.** `[profile.test]` and `[profile.dev]` raise `opt-level` and keep debug assertions and overflow checks. One exception, by Brian's ruling of 2026-11-24: the generated-UI crate `mr-gui-ui` compiles at `opt-level = 0` in `[profile.dev]` and `[profile.test]` (`[profile.*.package.mr-gui-ui]`), for compile time; debug assertions and overflow checks stay on and release is untouched. Never use `--release` to speed up tests.
