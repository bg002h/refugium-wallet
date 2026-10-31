# Refugium Wallet implementation reconnaissance

## Baseline and evidence limits

Inspected `refugium-wallet` at `f081c7bea12c9328c118575b8fe0ecdfcf054997`, branch `docs/refugium-architecture`, initially clean. This is the explicitly assigned wallet slice; it does not change products or author the shared onboarding guide. Applicable ancestor `/scratch/code/CLAUDE.md`, workspace `AGENTS.md`, and the shared architecture README, WORKFLOW and Refugium source-map section were read. No repository-local AGENTS, CLAUDE or STANDARD_WORKFLOW files were found outside third-party content.

All implementation statements below are source-observed at that baseline. Test names identify assertions available for independent review, **not executed results**. No builds, runtime suites, application launches, node traffic, real wallets, credentials, installations, commits or pushes were used. MR codec internals and external protocol definitions are deliberately excluded. This report is independent reconnaissance for the parent; it does not claim that its own artifact has passed independent review.

## Ownership and execution boundaries

The workspace contains three packages: `mr-gui`, `refugium-view`, and `refugium-node` (root and crate Cargo manifests).

- **Process supervision:** `crates/mr-gui/src/main.rs` delegates to `args::main_with`. `launcher.rs::run` checks system libraries, starts another instance of its own executable as the UI child, and supervises its stdout records. It tries femtovg then software, unless software was selected or GL is unavailable. A pre-frame failure or 20-second first-frame timeout permits fallback; once a child reports its first frame, a later failure is reported without restarting the wallet UI. `protocol.rs` carries first-frame/panic records; `child.rs::install_panic_hook` reports version/location without the panic payload. Failure presentation uses platform/message-window helpers and stderr.
- **UI process:** `child.rs::run_ui_child` selects winit, creates `AppWindow`, installs controllers through `shell::install_round`, configures persistence, and invokes one startup Connect. Slint bindings use shared `Rc<RefCell<…>>` controller/model state. `shell.rs` converts routes and view data into bridge properties and forwards callbacks.
- **Workers:** `worker.rs::spawn_blocking` runs a closure on a new thread and schedules completion with `slint::invoke_from_event_loop`. `mr_call` additionally uses `mr_codec::par::STACK_BYTES`, maintains the working indicator, and upgrades a weak component reference on return. These are threads inside the UI process, not isolated worker processes. A vanished window/event loop can discard results; MR calls are not cancellable through this helper.
- **Rules and effects:** `refugium-view` owns model gates, text, request construction, result interpretation and sequencing. `refugium-node` owns HTTP, connection checks, reply classification, job exclusion and cookie-path storage. “GUI-free” does not mean side-effect-free: view modules contain RPC runners, filesystem persistence and explicit saves.

Worker boundaries have direct assertions in `crates/mr-gui/tests/worker.rs::work_runs_off_the_ui_thread_and_returns_on_it` and `mr_call_uses_stack_bytes`. Launcher fallback/timeout anchors are `tests/launcher.rs::femtovg_failure_falls_back_to_software` and `a_hang_before_the_first_frame_times_out_and_falls_back`.

## State map: implemented round versus stand-ins

`refugium-view/src/app.rs::AppView` owns profile selection and routing, not a persistent wallet database. `route.rs` distinguishes the profile routes from the connected round: `CreateSetup`, `Restore`, `Balance`, `RoundReceive`, and `Send`. Do not conflate `CreateWizard` with `CreateSetup`, or sidebar `Receive` with `RoundReceive`.

Production startup still supplies `fixtures::profiles()`. `mr-gui/src/dashboard.rs::view_for` builds fixture dashboards; `wizard.rs::Controller::for_profile` uses fixture drafts/stores. The dashboard action callbacks can display future-plan notices. `wizard/store.rs::DraftStore` computes unfinished-plate guidance but explicitly awaits encrypted persistence. `app.rs::select_profile` still has an unlock TODO. Thus rendered mainnet profiles and wizard lifecycle states are not evidence of working mainnet wallet management.

The connected round uses `CreateModel`, `RestoreModel`, `BalanceModel` and `SendModel`, with real codec/API and HTTP adapters. The normal node network is signet; regtest is a test feature. `Node::results_epoch`, Restore input generations and `WatchStamp` tie results to the relevant connection/check/watch state. A reconnect, certain RPC failures, changed Restore inputs or a new watch run can invalidate downstream results. Details belong in `restore/watch.rs`, `balance/mod.rs` and `send/mod.rs`, rather than inferred from route names.

`field_guard.rs::GuardedText` clears/refuses six consecutive English BIP-39 words or an ms1-prefixed token, and normalizes accepted values before MR intake. `round_fields.rs` also handles rejected pastes. This is an input policy, not a secret-memory-erasure guarantee.

## Three concrete flows

### 1. Create public setup material

`ui/round/create.slint` callbacks enter `mr-gui/src/create_round.rs`; `CreateModel` manages presets, participant roles, seat mappings, public key entries, consents and saved-card state. The real round enables steps 1–5; steps 6–9 are disabled.

Entering step 3 can schedule `create/run.rs::run_path_call`: it calls `RealApi::create` with the session tip and no key material, without a new Core request. Mint takes a node job ticket, runs `run_mint` through `worker::mr_call`, reads `getblockchaininfo`, and calls `api::create` only after the job accepts that tip. The request supplies the selected public inputs and consents; its network is signet. `ScriptedIo::new("")` captures the codec interaction, and `mr_panel` converts outcomes into displayed panels.

The resulting card, identifiers, warnings and kit guidance are retained by the model. Saving writes the kept panel lines as UTF-8, with a default `kit-notes-<set id>.txt` name. This is not an encrypted profile or an engraving operation. `CreateModel::save` checks consent gates and replacement choice, then calls `std::fs::write`. Its GUI callback invokes it synchronously.

Strong anchors: `crates/refugium-view/tests/create_round.rs::create_request_fields_exhaustive`, `create_network_signet`, `create_consent_tick_is_a_mint`, `create_remint_failure_keeps_card`, and `create_steps_6_to_9_disabled`; the last asserts that engraving, closing sitting, signer registration and first-address steps cannot open. GUI wiring is covered by `crates/mr-gui/tests/create_round_behaviour.rs`.

### 2. Restore → watch wallet → balance → receive

Restore takes card strings, optional digest, public plates/keys and seat-check entries. `restore/check.rs::run_check` calls `api::verify` first. Only code zero advances to a fresh Core tip and `api::export`. Export produces ordered `WatchDescriptor` values; the model distinguishes checked, not-every-seat-tied, nothing-to-watch and refusal states. The not-every-seat-tied state can still be watchable and carries warnings forward.

`restore/run.rs::run_watch` names the Core wallet `watch-` plus the set ID’s first eight characters. It lists loaded/disk wallets, loads an existing wallet or reaches the create-wallet choice, and checks that private keys are disabled and descriptors enabled. Creation supplies `disable_private_keys=true`, `blank=true`, `descriptors=true`, and `load_on_startup=false`. The run compares exported descriptor strings against `listdescriptors`, importing missing entries in batches of at most 1,000 using the codec’s import-object helper.

Before import/rescan, it records a pending scan marker. Subsequent wallet information, transaction-count stabilization, rescan stop heights when applicable, and a final cookie check determine scan-completion evidence. Existing descriptors alone do not trigger an automatic rescan: the model can offer “Rescan the chain.” A recent recorded completion can satisfy the earlier-session condition. The run preserves its job ticket while waiting at the wallet-file choice.

Once Watching permits it, `balance/read.rs::run_read` performs tip → wallet scanning status → `listunspent` at minimum confirmation zero → `getbalances`. Outputs count through exact exported `parent_descs` membership, grouped into member receive/change pairs. Decimal text is parsed into whole satoshis; confirmed/unconfirmed sums and a Core-total discrepancy line are model outputs.

Receive uses `balance/receive.rs::run_receive`. It selects member (0,0)’s receive descriptor, searches indices 0–999 using Core address derivation and received totals including unconfirmed payments, then invokes `api::address` at that read’s tip. The address is exposed only when the successful codec result equals Core’s address. Reads occur on opening/Refresh, not background node polling.

Strong anchors: `tests/restore_check.rs::check_export_after_verify_only` asserts ordering and refusal short-circuiting; `tests/restore_run.rs::run_e07_create_the_wallet`, `run_e11_offer_no_rescan`, and `run_e13_end_without_error` cover watch transitions. `tests/balance.rs::balance_filter_and_split` and `amounts_from_decimal_text` cover accounting. `tests/receive.rs::receive_addresses_disagree` explicitly asserts no displayed address on mismatch or a successful outcome without a value. These paths are under `crates/refugium-view/`.

### 3. Build and save an unsigned send

`ui/round/send.slint` is wired by `mr-gui/src/balance_round.rs`, which also owns Balance/Receive integration. Send’s source list comes from the latest Balance read; opening Send does not itself query Core. `SendModel::listed` permits members with confirmed outputs whose receive descriptor starts with `wsh(` and whose label contains an “any time” part. Taproot and unavailable paths are disabled.

Build runs `send/build.rs::run_build` on the MR-sized worker stack. It reads the tip, validates the destination, obtains wallet address information, and derives/cross-checks an unused **member (0,0) change address**. Change is therefore not necessarily returned to the selected source member.

It rereads confirmed UTXOs and selects those whose parent descriptors belong to the chosen member. `walletcreatefundedpsbt` receives those explicit inputs, `add_inputs=false`, an explicit change address, fee rate, replacement enabled, zero locktime and derivation inclusion. “Send everything” subtracts the fee from output zero. The returned base64 is decoded to bytes; `decodepsbt` supplies review outputs and input totals. Review includes the fee and unsigned status.

`SendModel::save` writes binary PSBT bytes after the replacement choice, again directly from the GUI save callback. There is no signing/finalization/broadcast method in `refugium-node/src/core.rs::Method`. Changed fields or watch-state invalidation affect retained results; details are in `send/mod.rs`.

Strong anchors: `crates/refugium-view/tests/send.rs::send_call_arguments` asserts the exact named request; `send_save_binary` covers the file form; `stop_1_new_watching_drops_psbt` covers invalidation. `crates/mr-gui/tests/send_behaviour.rs::send_screen_builds_and_saves` exercises UI integration. Feature-gated, ignored `regtest_send.rs::regtest_send_psbt_member_inputs_only` checks saved PSBT input membership and change against Core; its presence is not a result from this reconnaissance.

## RPC, writes and persistence

`refugium-node/src/http.rs::HttpCore` implements HTTP/1.1 JSON-RPC 1.0 over loopback TCP, default port 38332. It has a ten-second connect timeout and no read timeout, with 64 MiB body and 64 KiB line caps. Connect reads a cookie once; later jobs reread it before requests and refuse missing/unreadable/changed credentials. JSON-RPC bodies are classified even at non-success HTTP statuses.

`checks.rs::connect` stops at the first failed check: cookie, reachability/authentication, Core version floor 260000, chain, sync, tip age, wallet availability, pruning. The signet challenge is displayed, not compared against a fixed challenge. `JobLock`, `Ticket` and `JobRun` serialize Core jobs and route failure/tip results through `reply.rs`. Local timers redraw elapsed time, clear copied addresses after 60 seconds, or pace file-lock waits; they do not poll Core.

Persistence has three distinct owners:

- Core owns created/loaded watch wallets, descriptor imports and scan effects.
- `remembered.rs::FileStore` stores cookie **paths**, not cookie contents, using `cookie-paths.tmp` then rename, without a lock.
- `restore/scan_record.rs::FileRecords` stores pending/end markers keyed by port, cookie path and wallet. A separate `scan-records.lock` protects updates; pending writes are read back before scanning. `lock_diag.rs` supplies holder/wait diagnostics. Completion records are recent for at most 24 hours; Core’s debug log is not consulted.

`config_dir` chooses XDG/home config on Unix, Application Support on macOS, and APPDATA on Windows. These stores are installed for the real node in `child.rs`; scripted tests use seams. User-selected kit-note/PSBT saves and screenshot PNG output are additional writes. Do not describe the app as read-only or assume all disk writes run on workers.

## Dependency, UI assets and build map

The workspace pins `mr-codec` to `eddde265af1b68d3d1e3b463c0ce004537af01d1`, default features disabled; no member enables `sitting`. This consumer pin is separate from any sibling MR checkout. `Cargo.lock` resolves md-codec 0.48.4 at `6cf6599ab71eb37adef836641095fb3c8756784f`; the root repeats the miniscript patch at `ff4732e5f75aa555682343cb180fa72ee3e8e9d5`. No mnemonic-engrave dependency appears in the inspected manifests/lock. Describe shared-pin coordination without inventing a runtime me edge.

`build.rs` compiles `ui/app.slint` with embedded images/fonts and debug introspection only in debug builds. The entry exports shell, dashboard, wizard and round bridges. `theme.slint`, `widgets.slint` and `round/parts.slint` supply shared presentation; `ui/fonts/` includes IBM Plex/Cinzel and licenses, and `ui/img/logo.png` is the logo. Rust/Slint are pinned to 1.92.0/1.18.1; enabled rendering is winit with femtovg/software, without Qt/Skia. The local accesskit patch addresses disabled-button accessibility state; it is not another product.

`libcheck.rs` maps X11/Wayland libraries and GL fallback. `flake.nix` plus `flake.lock` define filtered sources, vendored locked/offline compilation, path remapping and deterministic-link measures. Outputs are Linux portable with glibc 2.28 baseline, Windows GNU/mingw, and Linux Nix-native intended for a future Sitting image. `scripts/g13-repro.sh` compares two clean stores under different build conditions; `g8-portable-check.sh` checks the portable binary. These are reproducibility mechanisms, not a reproducibility result here.

## Documentation corrections and handoff

1. Update README’s “Status: design,” M1-only framing and “no settings” wording: connected implementation and local state now exist.
2. Mark fixture dashboard/wizard descriptions separately from the connected signet round. Broad mainnet/final-product claims must not inherit apparent functionality from sample profiles.
3. Treat `design/SPEC_ui_refugium_wallet.md`, `SPEC_framework_slint.md` and `IMPLEMENTATION_PLAN_mr_gui_v1.md` as intended contracts/plans. Encrypted profiles, secret arena/crash hardening, hardware signer/engraver integration and Sitting workflows remain future work in inspected TODOs/disabled routes. A Nix-native package is not a completed offline image.
4. Qualify “pure model” and blanket worker-thread language: explicit saves and scan-record storage reside in view code, and saves run synchronously.
5. Explain test layers separately: model/scripted-Core assertions, Slint integration/goldens, Xvfb/native Windows launcher tests, and opt-in regtest. Current CI definitions and scripts are navigation anchors; historical PASS counts and review history are not current validation.

Parent ownership remains inventory, worktrees, shared workflow/guide authorship and independent review. No product defect fix or release-readiness conclusion is implied.

