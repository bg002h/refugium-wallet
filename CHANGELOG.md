# Changelog

## refugium-wallet [0.1.0-alpha.1] — 2026-11-04

Pre-release; not v0.1.0. The workspace crates (`mr-gui`, `refugium-node`,
`refugium-view`) take version 0.1.0-alpha.1.

- The wallet links `mr-codec` at `93643997` (pinned in `Cargo.lock`), not at the
  mr 0.1.0-alpha.1 release of mnemonic-refugium.
- The connected signet round supports public setup creation, restore/watch,
  balance, receive and unsigned PSBT export (see README status).
