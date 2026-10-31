# refugium-wallet: mr-gui, refugium-view and refugium-node

Paths are relative to this Git root, even inside a crate or linked worktree.
Check branch/status and preserve concurrent work. Read applicable ancestor
guidance explicitly. There is no root CLAUDE.md at this baseline; read it or
STANDARD_WORKFLOW.md if added. For coordinator-assigned work, load its current
rules, handoff and named brief. The portable process is in WORKFLOW.md below.

Use ../mnemonic-refugium/docs/architecture/{README,SOURCE_MAP,WORKFLOW,OPEN_QUESTIONS,ONBOARDING}.md
in sibling clones. Standalone fallback: [guide](https://github.com/bg002h/mnemonic-refugium/blob/cdf7649c93f27b2bb9c6d03670c960b072ae5cdc/docs/architecture/README.md)
and [WORKFLOW.md](https://github.com/bg002h/mnemonic-refugium/blob/cdf7649c93f27b2bb9c6d03670c960b072ae5cdc/docs/architecture/WORKFLOW.md).
Do not assume another agent's instruction file
or a sibling guide is automatically loaded.

- [mr-gui entry](crates/mr-gui/src/main.rs), [launcher](crates/mr-gui/src/launcher.rs)
  and [child](crates/mr-gui/src/child.rs) supervise startup and install the UI.
  [worker.rs](crates/mr-gui/src/worker.rs) keeps long calls off the event loop
  and supplies the codec's required stack. These workers are threads.
- [refugium-view](crates/refugium-view/src/lib.rs) owns state/gates, workflow
  runners and some filesystem writes. [refugium-node](crates/refugium-node/src/lib.rs)
  owns Core transport, connection checks, reply handling and job serialization.
- Separate fixture dashboard/wizard routes from the implemented signet round.
  Preserve result invalidation, descriptor membership, exact satoshi handling,
  address cross-checks and unsigned PSBT save semantics.
- Cargo.lock pins mr-codec independently of its sibling checkout. The repeated
  miniscript patch and local accessibility patch matter. The planned sitting
  feature/device integration is not implemented at this baseline.
- UI source is [app.slint](crates/mr-gui/ui/app.slint) and its imports;
  build.rs generates Rust. Use [current CI](.github/workflows/ci.yml) and
  [FOLLOWUPS](design/FOLLOWUPS.md), not historical README test counts.
  Use debug/test profiles with assertions; do not run a live wallet merely to onboard.

The source map routes to specs, tests, Nix/platform gates and persistence owners.
Refresh it with boundary changes. Follow WORKFLOW.md's pinned-guide retention
rules at integration; stage only task-owned files.
