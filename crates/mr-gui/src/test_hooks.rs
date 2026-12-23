//! Fault injection for the launcher's tests (addendum G-4 "Tests force each
//! path"; plan U1 "a provoked crash and a provoked start failure").
//!
//! Compiled in only with debug assertions (`dev` and `test` profiles). A release
//! build has none: every function here returns "off", so the shipped binary
//! reads no such variable.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::time::Duration;

/// The variable holding a comma-separated list of hook names.
pub const HOOK_VAR: &str = "REFUGIUM_TEST_HOOK";
/// Names one soname the library check must report missing.
pub const MISSING_SONAME_VAR: &str = "REFUGIUM_TEST_MISSING_SONAME";
/// Overrides the first-frame timeout, in milliseconds.
pub const TIMEOUT_VAR: &str = "REFUGIUM_TEST_FIRST_FRAME_TIMEOUT_MS";
/// A window (UI or message-only child) quits its event loop this many
/// milliseconds after its first-frame signal, as if the user closed it.
pub const CLOSE_AFTER_VAR: &str = "REFUGIUM_TEST_CLOSE_AFTER_MS";

/// The UI child signals its first frame, then panics (a crash).
pub const UI_CRASH_AFTER_FIRST_FRAME: &str = "ui-crash-after-first-frame";
/// The UI child panics before its first frame, under every renderer.
pub const UI_FAIL_BEFORE_FIRST_FRAME: &str = "ui-fail-before-first-frame";
/// The UI child signals its first frame and exits cleanly (a user's close).
pub const UI_EXIT_CLEANLY: &str = "ui-exit-cleanly";
/// The UI child never signals (a hang before the first frame).
pub const UI_HANG: &str = "ui-hang";
/// The UI child panics only under femtovg; the software child exits cleanly.
pub const UI_FEMTOVG_FAILS: &str = "ui-femtovg-fails";
/// The UI child panics inside its first draw notification, before its
/// first-frame signal, with Slint, the window and the renderer started (a real
/// start failure, for the Xvfb tests).
pub const UI_FAIL_AT_FIRST_DRAW: &str = "ui-fail-at-first-draw";
/// The UI child panics from a timer in the running event loop, 300 ms after its
/// first-frame signal (a real crash after a frame, for the Xvfb tests).
pub const UI_CRASH_AFTER_DRAWN: &str = "ui-crash-after-drawn";
/// Windows: a thread reads the real `MessageBoxW` window's caption and text
/// back, prints them to stdout and closes the box (see `launcher.rs`).
pub const MESSAGE_BOX_READBACK: &str = "message-box-readback";
/// The library check passes whatever the host has.
pub const ASSUME_WINDOW_SYSTEM: &str = "assume-window-system";
/// The library check finds no GL library.
pub const ASSUME_NO_GL: &str = "assume-no-gl";
/// The message-only child fails before its first frame.
pub const MESSAGE_CHILD_FAIL: &str = "message-child-fail";
/// The message-only child signals and exits 0, as if the user closed it.
pub const MESSAGE_CHILD_OK: &str = "message-child-ok";

/// Every save-dialog job fails to start, as if the OS refused the thread (`save_load::spawn`
/// returns false; rw-4 RW-11).
pub const SAVE_JOB_NOT_STARTED: &str = "save-job-not-started";

/// The three-panel intro shows by itself on Start (debug builds: only with this hook on, so
/// the tests that drive the real binary, which click and count files on Start, see none).
pub const INTRO_AUTO: &str = "intro-auto";

/// Whether the intro opens by itself at launch: always in a release build, with the hook in a
/// debug one.
pub fn intro_auto() -> bool {
    intro_auto_for(cfg!(debug_assertions), on(INTRO_AUTO))
}

/// The rule behind [`intro_auto`], pure so a debug build tests all four cases.
pub fn intro_auto_for(debug: bool, hook_on: bool) -> bool {
    !debug || hook_on
}

/// Whether the hook `name` is on.
pub fn on(name: &str) -> bool {
    #[cfg(debug_assertions)]
    {
        std::env::var(HOOK_VAR).is_ok_and(|v| v.split(',').any(|h| h.trim() == name))
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = name;
        false
    }
}

/// A soname the library check must report missing.
pub fn missing_soname() -> Option<String> {
    #[cfg(debug_assertions)]
    {
        std::env::var(MISSING_SONAME_VAR)
            .ok()
            .filter(|s| !s.is_empty())
    }
    #[cfg(not(debug_assertions))]
    {
        None
    }
}

/// A first-frame timeout override.
pub fn first_frame_timeout() -> Option<Duration> {
    #[cfg(debug_assertions)]
    {
        std::env::var(TIMEOUT_VAR)
            .ok()?
            .parse()
            .ok()
            .map(Duration::from_millis)
    }
    #[cfg(not(debug_assertions))]
    {
        None
    }
}

/// The close-after override (see [`CLOSE_AFTER_VAR`]).
pub fn close_after_ms() -> Option<u64> {
    #[cfg(debug_assertions)]
    {
        std::env::var(CLOSE_AFTER_VAR).ok()?.parse().ok()
    }
    #[cfg(not(debug_assertions))]
    {
        None
    }
}

/// Plan lane D23 (D23-8, "Test seams"): the UI child's node is a scripted
/// Core ([`refugium_node::fake::ScriptedCore`]) that serves checks 1 to 9, a
/// Check, step 6 and a Balance read for the restore set (the public signet
/// test wallets), and the window walks Restore to Watching, then opens
/// Balance and Send, reporting each stage on stderr (`xvfb_round_restore_window`).
pub const SCRIPTED_CORE_RESTORE_SET: &str = "scripted-core-restore-set";

/// The node factory the hook [`SCRIPTED_CORE_RESTORE_SET`] gives, when it is
/// on; `None` otherwise, and always in a release build.
pub fn scripted_node() -> Option<crate::node_screen::NodeFactory> {
    #[cfg(debug_assertions)]
    {
        on(SCRIPTED_CORE_RESTORE_SET).then(restore_set::factory)
    }
    #[cfg(not(debug_assertions))]
    {
        None
    }
}

/// With [`SCRIPTED_CORE_RESTORE_SET`] on: walk the window through Restore,
/// Balance and Send as each job ends. Call before the start-up try. A no-op
/// otherwise, and in a release build.
pub fn walk_restore_set(app: &crate::ui::AppWindow, installed: &crate::shell::Installed) {
    #[cfg(debug_assertions)]
    {
        if on(SCRIPTED_CORE_RESTORE_SET) {
            restore_set::walk(app, installed);
        }
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = (app, installed);
    }
}

#[cfg(debug_assertions)]
mod restore_set {
    //! The restore set (mnemonic-refugium `design/SPEC_mr_codec_api.md`
    //! §8.3): the card, the two plates and the two seat checks of the
    //! signet test wallets, and the Core replies a Restore of it gets.

    use std::cell::Cell;
    use std::rc::Rc;

    use refugium_node::core::Method;
    use refugium_node::fake::ScriptedCore;
    use refugium_node::node::{Clock, SystemClock};
    use slint::ComponentHandle;

    use crate::diagnostics::to_stderr;
    use crate::node_screen::NodeFactory;
    use crate::shell::Installed;
    use crate::ui::{
        AppWindow, BalanceBridge, NodeBridge, RestoreBridge, RoundBridge, Route, SendBridge,
        ShellBridge,
    };

    const CARD: &str =
        "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";
    const PLATE0: &str = "mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq";
    const PLATE1: &str = "mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq";
    const SC0: &str = "52f7710efc8c50c5:@0=sc:c0f3-5a95-fdc4-ec4b-442a-5ae6-1848-91e8";
    const SC1: &str = "52f7710efc8c50c5:@1=sc:c6f0-01a3-fdf9-223b-2add-585d-e558-1757";
    const TIP_TIME: u64 = 1_790_985_704;
    const N: &str = "watch-52f7710e";
    const PREFIX: &str = "scripted-core-restore-set";

    /// The restore set's export at the scripted tip: member (0, 0)'s
    /// receive and change descriptors and the number of descriptors, from
    /// mr, on a thread with mr's stack.
    fn export() -> Option<(String, String, usize)> {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn(|| {
                use mr_codec::api::{
                    ExportRequest, KeyRequest, Network, ScriptedIo, SeatCheckRequest,
                };
                let req = ExportRequest {
                    card: vec![CARD.to_owned()],
                    keys: KeyRequest {
                        keys: vec![format!("@0={PLATE0}"), format!("@1={PLATE1}")],
                        ..Default::default()
                    },
                    seat_checks: SeatCheckRequest {
                        seat_check: vec![
                            mr_codec::seatcheck::parse(SC0).ok()?,
                            mr_codec::seatcheck::parse(SC1).ok()?,
                        ],
                    },
                    height: Some(324_700),
                    time: u32::try_from(TIP_TIME).ok(),
                    ..Default::default()
                };
                let mut io = ScriptedIo::new("");
                let d = mr_codec::api::export(req, Network::Signet, &mut io)
                    .result
                    .ok()?
                    .1;
                Some((
                    d.first()?.descriptor.clone(),
                    d.get(1)?.descriptor.clone(),
                    d.len(),
                ))
            })
            .ok()?
            .join()
            .ok()?
    }

    fn json_str(s: &str) -> String {
        format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
    }

    /// A scripted Core: a Connect that gives Synced, a Check's tip, a run
    /// that imports every descriptor into a loaded N, and a Balance read
    /// that finds 0.00150000 sBTC on member (0, 0)'s receive chain and
    /// 0.00050000 on its change chain.
    pub(super) fn factory() -> NodeFactory {
        let now = SystemClock.now();
        let sc = ScriptedCore::new().synced(now);
        let tip = format!(
            "{{\"chain\": \"signet\", \"blocks\": 324700, \"headers\": 324700, \"time\": {now}, \
             \"mediantime\": {TIP_TIME}, \"initialblockdownload\": false, \"pruned\": false}}"
        );
        let usable = format!(
            "{{\"walletname\": \"{N}\", \"private_keys_enabled\": false, \"descriptors\": true, \
             \"scanning\": false, \"txcount\": 0}}"
        );
        let (receive, change, count) = export().unwrap_or_default();
        sc.reply_text(Method::GetBlockchainInfo, &tip);
        sc.reply_text(Method::ListWallets, &format!("[\"{N}\"]"));
        sc.reply_text(Method::GetWalletInfo, &usable);
        sc.reply_text(Method::GetWalletInfo, &usable);
        sc.reply_text(
            Method::ListDescriptors,
            &format!("{{\"wallet_name\": \"{N}\", \"descriptors\": []}}"),
        );
        // MOH R4: the first import starts at the signet floor: the block asked for its time.
        sc.reply_text(Method::GetBlockHash, &format!("\"{:064x}\"", 300_000));
        sc.reply_text(
            Method::GetBlockHeader,
            &format!(
                "{{\"height\": 300000, \"mediantime\": {}}}",
                TIP_TIME - 24_700 * 600
            ),
        );
        sc.reply_text(Method::GetWalletInfo, &usable);
        let imported = vec!["{\"success\": true}"; count].join(", ");
        sc.reply_text(Method::ImportDescriptors, &format!("[{imported}]"));
        sc.reply_text(Method::GetWalletInfo, &usable);
        // MOH 5.3: the birth observation at the end of a floor-start scan.
        sc.reply_text(
            Method::GetBlockchainInfo,
            &tip.replace('}', ", \"signet_challenge\": \"512103ad\"}"),
        );
        sc.reply_text(
            Method::ListSinceBlock,
            &format!(
                "{{\"transactions\": [], \"removed\": [], \"lastblock\": \"{:064x}\"}}",
                324_700
            ),
        );
        sc.reply_text(Method::GetBlockHash, &format!("\"{:064x}\"", 324_556));
        sc.reply_text(
            Method::GetBlockHeader,
            &format!(
                "{{\"height\": 324556, \"mediantime\": {}}}",
                TIP_TIME - 144 * 600
            ),
        );
        let utxo = |n: u64, amount: &str, parent: &str| {
            format!(
                "{{\"txid\": \"{n:064x}\", \"vout\": 0, \"address\": \"tb1qx\", \"amount\": {amount}, \
                 \"confirmations\": 2, \"spendable\": false, \"solvable\": true, \
                 \"scriptPubKey\": \"00200707070707070707070707070707070707070707070707070707070707070707\", \"parent_descs\": [{}], \"safe\": true}}",
                json_str(parent)
            )
        };
        sc.reply_text(Method::GetBlockchainInfo, &tip);
        sc.reply_text(Method::GetWalletInfo, &usable);
        sc.reply_text(
            Method::ListUnspent,
            &format!(
                "[{}, {}]",
                utxo(1, "0.00150000", &receive),
                utxo(2, "0.00050000", &change)
            ),
        );
        sc.reply_text(
            Method::GetBalances,
            "{\"mine\": {\"trusted\": 0.00200000, \"untrusted_pending\": 0.00000000, \"immature\": 0.00000000}}",
        );
        Box::new(sc.factory())
    }

    /// Where the walk is.
    #[derive(Clone, Copy, PartialEq)]
    enum Stage {
        Connecting,
        Checking,
        Running,
        Reading,
        Done,
    }

    thread_local! {
        static STAGE: Cell<Stage> = const { Cell::new(Stage::Connecting) };
    }

    fn report(line: &str) {
        to_stderr(format_args!("{PREFIX}: {line}\n"));
    }

    fn idle(app: &AppWindow) -> bool {
        !app.global::<NodeBridge>().get_job_running()
            && app.global::<RoundBridge>().get_mr_running() == 0
    }

    /// One step of the walk, as the holder would take it once the job
    /// before it has ended. Runs from the event loop's queue, after the
    /// change that queued it has been drawn.
    fn step(app: &AppWindow) {
        if !idle(app) {
            return;
        }
        let r = app.global::<RestoreBridge>();
        let b = app.global::<BalanceBridge>();
        let shell = app.global::<ShellBridge>();
        match STAGE.with(Cell::get) {
            Stage::Connecting => {
                let state = app.global::<NodeBridge>().get_state_name();
                if state != "Synced" {
                    report(&format!("Node: {state}"));
                    STAGE.with(|s| s.set(Stage::Done));
                    return;
                }
                STAGE.with(|s| s.set(Stage::Checking));
                // The start screen's "Open a setup from its plates".
                r.invoke_opened();
                shell.invoke_navigate(Route::Restore);
                r.invoke_edit_card(CARD.into());
                let i = r.invoke_add_plate();
                r.invoke_edit_plate(i, format!("@0={PLATE0}").into());
                let j = r.invoke_add_plate();
                r.invoke_edit_plate(j, format!("@1={PLATE1}").into());
                let k = r.invoke_add_seat_check();
                r.invoke_edit_seat_check(k, SC0.into());
                let l = r.invoke_add_seat_check();
                r.invoke_edit_seat_check(l, SC1.into());
                if r.invoke_open_step(5) {
                    r.invoke_check();
                }
            }
            Stage::Checking => {
                STAGE.with(|s| s.set(Stage::Running));
                if r.get_watch_enabled() {
                    r.invoke_watch_screen();
                } else {
                    report(&format!("Restore: no Watch ({})", r.get_watch_reason()));
                    STAGE.with(|s| s.set(Stage::Done));
                }
            }
            Stage::Running => {
                if r.get_s6_kind() != 4 {
                    let lines: Vec<String> = slint::Model::iter(&r.get_s6_lines())
                        .map(|l| l.to_string())
                        .collect();
                    report(&format!("Restore: {}", lines.join(" ")));
                    STAGE.with(|s| s.set(Stage::Done));
                    return;
                }
                report("Restore: Watching");
                STAGE.with(|s| s.set(Stage::Reading));
                // Step 6's Continue.
                b.invoke_opened();
                shell.invoke_navigate(Route::Dashboard);
            }
            Stage::Reading => {
                STAGE.with(|s| s.set(Stage::Done));
                if b.get_has_sums() {
                    report(&format!(
                        "Balance: {} {}, {} {}",
                        b.get_confirmed_label(),
                        b.get_confirmed(),
                        b.get_unconfirmed_label(),
                        b.get_unconfirmed()
                    ));
                } else {
                    let lines: Vec<String> = slint::Model::iter(&b.get_lines())
                        .map(|l| l.to_string())
                        .collect();
                    report(&format!("Balance: no amounts: {}", lines.join(" ")));
                }
                // Balance's Send.
                b.invoke_send_opened();
                shell.invoke_navigate(Route::RoundSend);
                let s = app.global::<SendBridge>();
                report(if s.get_enabled() {
                    "Send: enabled"
                } else {
                    "Send: disabled"
                });
            }
            Stage::Done => {}
        }
    }

    /// Queue a step: it runs once the change that called this has ended.
    fn queue(weak: &slint::Weak<AppWindow>) {
        let weak = weak.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(app) = weak.upgrade() {
                step(&app);
            }
        });
    }

    pub(super) fn walk(app: &AppWindow, installed: &Installed) {
        let weak = app.as_weak();
        let on_change: Rc<dyn Fn()> = Rc::new(move || queue(&weak));
        installed.node.on_change(on_change.clone());
        installed.restore.on_change(on_change);
    }
}
