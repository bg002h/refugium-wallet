//! Two independent ceremonies in the same Slint AppWindow. Only the native chooser
//! and terminal transport are automated. The helper and wallet code run normally.
use super::*;
use crate::w2_cross_repo_sitting::ceremony::{self, GuiIssuer, Sitting, drill::Layout};
use std::os::unix::net::UnixListener;

/// How the window starts the helper. `Approved` is the only route the window offers
/// (create.slint's "Approve and start sitting"); RW-2 removed the `continue-sitting` callback.
#[derive(Clone, Copy)]
enum Start {
    Approved,
}

struct WindowIssuer<'a>(&'a Rig, bool, Start);

impl GuiIssuer for WindowIssuer<'_> {
    fn launch(&self, model: &mut CreateModel, folder: &Path) -> Sitting {
        let r = self.0;
        // This directory is private tmpfs, shared only with the real helper.
        let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").unwrap());
        let sock = runtime.join("terminal.sock");
        let status = runtime.join("terminal-status");
        let _ = std::fs::remove_file(&status);
        let listener = UnixListener::bind(&sock).unwrap();
        listener.set_nonblocking(true).unwrap();
        let _sf = open_sitting(r, folder, self.2, &mut None);
        let end = Instant::now() + Duration::from_secs(15);
        let stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < end => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(_) => panic!("wallet launcher did not start the helper terminal"),
            }
        };
        std::fs::remove_file(sock).unwrap();
        *model = r.create.with_model(&r.app, |m| m.clone());
        Sitting::from_gui(stream, status)
    }

    fn cancel_after_draws(&self) -> bool {
        self.1
    }

    fn check_cancelled(&self) {
        let r = self.0;
        read_it(r);
        assert!(
            r.create
                .with_model(&r.app, |m| m.minted().is_none() && !m.backups_complete())
        );
        assert!(
            r.clip.0.borrow().is_empty(),
            "cancellation copied data to the GUI clipboard"
        );
    }

    fn read_and_mint(&self, model: &mut CreateModel) {
        let r = self.0;
        read_it(r);
        let b = r.app.global::<CreateBridge>();
        b.invoke_set_sibling(true);
        // Creation stamps the same scripted tip used by the issued-kit oracle.
        r.sc.reply(refugium_node::core::Method::GetBlockchainInfo, tip_reply());
        b.invoke_mint();
        settle(&r.app);
        *model = r.create.with_model(&r.app, |m| m.clone());
        assert!(model.minted().is_some(), "fresh hand-back did not mint");
    }

    fn read_closing(&self, model: &mut CreateModel) {
        let r = self.0;
        if !r
            .create
            .with_model(&r.app, |m| m.spend_or_watch().is_some())
        {
            r.app.global::<CreateBridge>().invoke_closing_do();
            settle(&r.app);
        }
        *model = r.create.with_model(&r.app, |m| m.clone());
        assert!(
            model.spend_or_watch().is_some(),
            "GUI did not accept the helper's closing result"
        );
    }
}

/// The window half of every sitting: the normal new-wallet flow, export, review, save and
/// "Approve and start sitting". Returns the save dialog's folder, kept alive by the caller.
fn open_sitting(
    r: &Rig,
    folder: &Path,
    start: Start,
    chain: &mut Option<(String, String)>,
) -> TempDir {
    // Use the normal new-wallet flow, so stale model state can fail the test.
    use mr_gui::ui::{Route, ShellBridge};
    if let Some(back) = button(&r.app, "Back to start") {
        back.invoke_accessible_default_action();
    }
    common::by_label(&r.app, "Create a Refugium").invoke_accessible_default_action();
    if let Some(close) = button(&r.app, "Close without saving") {
        close.invoke_accessible_default_action();
    }
    // The window still holds the earlier sitting's saved file.
    if let Some(close) = button(&r.app, "Close and start") {
        close.invoke_accessible_default_action();
    }
    assert_eq!(
        r.app.global::<ShellBridge>().get_route(),
        Route::CreateSetup
    );
    r.create.with_model(&r.app, |m| {
        assert!(m.minted().is_none() && !m.backups_complete());
        ceremony::configure_model(m, Some(Layout::Root));
    });
    r.picker.folders.borrow_mut().push(Some(folder.to_owned()));
    let b = r.app.global::<CreateBridge>();
    b.invoke_export_plan();
    assert!(b.get_sitting_guide_open());
    let _sf;
    match start {
        Start::Approved => {
            // The window fills the chain reference in from the retained approval or a synced node;
            // the first sitting's one is reused when the window has none (one chain reference).
            if b.get_offline_height().is_empty()
                && let Some((height, time)) = chain.clone()
            {
                b.set_offline_height(height.into());
                b.set_offline_time(time.into());
            }
            b.invoke_review_offline(b.get_offline_height(), b.get_offline_time());
            assert!(
                !b.get_offline_review().is_empty(),
                "{}",
                b.get_offline_message()
            );
            *chain = Some((
                b.get_offline_height().to_string(),
                b.get_offline_time().to_string(),
            ));
            _sf = save_to_file(r);
            common::by_label(&r.app, "Approve and start sitting")
                .invoke_accessible_default_action();
        }
    }
    settle(&r.app);
    assert!(b.get_sitting_exported(), "wallet did not publish its plan");
    _sf
}

/// PD-3 (route 2): the same-window two-session case. The approval route refuses a line terminal,
/// so `scripts/offline-sitting-journey.py ab` (the terminal-pty marker) types the helper's SI-1 to
/// SI-10 screens from a pty while this one window imports each result by itself and writes every
/// wallet-side file; the driver writes the seed files and presses Enter at SI-10 only after
/// `desktop-shows-wallet` appears.
#[test]
#[ignore = "requires a private runtime, the pty approval driver and actual mr-sitting"]
fn fresh_root_wallets_same_window() {
    let r = rig();
    r.create.set_api(Arc::new(refugium_view::create::RealApi));
    r.create.set_env(EnvSnapshot::from_process());
    let dir = PathBuf::from(std::env::var_os("RW_DRILL_DIR").unwrap());
    let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").unwrap());
    assert!(
        runtime.join("terminal-pty").is_file(),
        "the pty approval driver starts this case"
    );
    let status = runtime.join("terminal-status");
    let finished = |status: PathBuf| move |_: &AppWindow| status.is_file();
    // The interrupted sitting: it leaves no hand-back and the window mints nothing.
    let _ = std::fs::remove_file(&status);
    let mut chain = None;
    let folder = TempDir::new();
    let _sf = open_sitting(&r, &folder.0, Start::Approved, &mut chain);
    assert!(
        run_until(&r.app, 900, finished(status.clone())),
        "the interrupted helper did not end"
    );
    let files = plan_files(&folder.0);
    assert!(
        !files.iter().any(|f| f.starts_with("refugium-result-")
            || f.contains("handback")
            || f.contains("closing")),
        "an interrupted sitting wrote a result: {files:?}"
    );
    read_it(&r);
    assert!(
        r.create
            .with_model(&r.app, |m| m.minted().is_none() && !m.backups_complete())
    );
    assert!(
        r.clip.0.borrow().is_empty(),
        "cancellation copied data to the GUI clipboard"
    );
    let mut addresses = Vec::new();
    for kit in ["a", "b"] {
        let _ = std::fs::remove_file(&status);
        let _ = std::fs::remove_file(runtime.join("desktop-shows-wallet"));
        let folder = TempDir::new();
        let _sf = open_sitting(&r, &folder.0, Start::Approved, &mut chain);
        assert!(
            run_until(&r.app, 1800, |a| a.global::<CreateBridge>().get_minted()),
            "the window did not find the delivered wallet by itself"
        );
        let model = r.create.with_model(&r.app, |m| m.clone());
        let result = model.offline_return_path().unwrap();
        let saved = dir.join(kit);
        ceremony::drill::wallet_files(&model, &result, &saved);
        let issued: Vec<Vec<String>> =
            serde_json::from_slice(&std::fs::read(saved.join("issued.json")).unwrap()).unwrap();
        assert_eq!(issued.len(), 2);
        assert!(issued.iter().all(|branch| branch.len() == 2));
        addresses.push(issued);
        // The driver presses Enter at SI-10 only after the desktop shows the wallet.
        std::fs::write(
            runtime.join("desktop-shows-wallet"),
            folder.0.display().to_string(),
        )
        .unwrap();
        // A stray quit of the event loop can end one wait early: wait again until the deadline.
        let end = Instant::now() + Duration::from_secs(600);
        while !status.is_file() && Instant::now() < end {
            run_until(&r.app, 5, finished(status.clone()));
        }
        assert!(
            status.is_file(),
            "the helper did not end after the wallet showed"
        );
        assert_eq!(std::fs::read_to_string(&status).unwrap().trim(), "0");
    }
    assert!(
        r.clip.0.borrow().is_empty(),
        "the GUI wrote to its clipboard during issuance"
    );
    let distinct: std::collections::BTreeSet<_> = addresses.iter().flatten().flatten().collect();
    assert_eq!(
        distinct.len(),
        8,
        "wallets A and B must issue eight distinct addresses"
    );
}

/// The route the window offers: its approval reaches the real helper through the
/// production launcher, and the finalizer beside the helper accepts it (mr sit.rs reads
/// the approval and asks the finalizer before its terminal check). Over this line
/// transport the helper then refuses, before any draw, with its terminal text.
/// The approved TUI ceremony itself is driven by scripts/offline-sitting-journey.py.
#[test]
#[ignore = "requires a private runtime, test terminal and actual mr-sitting with its finalizer"]
fn fresh_approved_sitting_reaches_real_helper() {
    let r = rig();
    r.create.set_api(Arc::new(refugium_view::create::RealApi));
    r.create.set_env(EnvSnapshot::from_process());
    let folder = TempDir::new();
    let mut m = CreateModel::new();
    let mut s = WindowIssuer(&r, false, Start::Approved).launch(&mut m, &folder.0);
    let seen =
        s.wait_for("Use a terminal for approved wallet creation and creator-sheet verification.");
    assert!(
        !seen.contains("offline finalizer"),
        "finalizer refused: {seen}"
    );
    // The launcher's shell waits for Enter after a failed sitting.
    s.send("");
    assert_eq!(s.terminal_code(), "8", "mr-sitting's refusal status");
    let files = plan_files(&folder.0);
    let approvals: Vec<_> = files
        .iter()
        .filter(|f| f.starts_with("refugium-approval-"))
        .collect();
    assert_eq!(approvals.len(), 1, "{files:?}");
    let bytes = std::fs::read(folder.0.join(approvals[0])).unwrap();
    assert_eq!(
        *approvals[0],
        format!("refugium-approval-{}.json", sha_hex(&bytes))
    );
    assert!(
        !files.iter().any(|f| f.starts_with("refugium-result-")
            || f.contains("handback")
            || f.contains("closing")),
        "a refused sitting wrote a result: {files:?}"
    );
    assert!(r.create.with_model(&r.app, |m| m.minted().is_none()));
}

#[test]
#[ignore = "requires public records from the separate fresh issuer process"]
fn fresh_profile_reads_public_plates() {
    use mr_gui::ui::{RestoreBridge, Route, ShellBridge};
    let r = rig();
    let source = PathBuf::from(std::env::var_os("RW_PUBLIC_KIT_DIR").unwrap());
    let alice = std::fs::read_to_string(source.join("alice.txt")).unwrap();
    let bob = std::fs::read_to_string(source.join("bob.txt")).unwrap();
    let remaining = bob
        .lines()
        .filter(|l| l.starts_with("@0=") || l.starts_with("--seat-check ") && l.contains(":@0="))
        .collect::<Vec<_>>()
        .join("\n");
    let id = alice
        .lines()
        .find_map(|l| l.strip_prefix("--seat-check "))
        .unwrap()
        .split(':')
        .next()
        .unwrap();
    assert_eq!(id.len(), 16);
    if r.app.global::<ShellBridge>().get_route() != Route::Start {
        common::by_label(&r.app, "Back to start").invoke_accessible_default_action();
    }
    common::by_label(&r.app, "Open a Refugium from its plates").invoke_accessible_default_action();
    assert_eq!(r.app.global::<ShellBridge>().get_route(), Route::Restore);
    let b = r.app.global::<RestoreBridge>();
    b.invoke_scan_public_records(alice.clone().into());
    assert!(!b.get_scan_error(), "recipient kit scan refused");
    b.invoke_scan_public_records(remaining.into());
    assert!(!b.get_scan_error(), "missing seat scan refused");
    assert!(b.invoke_open_step(5));
    r.sc.reply(refugium_node::core::Method::GetBlockchainInfo, tip_reply());
    b.invoke_check();
    settle(&r.app);
    assert!(b.get_watch_enabled());
    assert_eq!(b.get_set_id().as_str(), id);
    // Derive the verification receipt solely from the checked Restore model.
    // The issuer's address oracle is read only by the external test driver.
    let request = r.restore.with_model(|m| {
        m.export_request(refugium_node::node::Tip {
            blocks: 324700,
            mediantime: 1790985000,
        })
        .unwrap()
    });
    let exported = mr_codec::api::export(
        request,
        mr_codec::api::Network::Signet,
        &mut mr_codec::api::ScriptedIo::new(""),
    )
    .result
    .unwrap()
    .1;
    let live: Vec<_> = exported.iter().filter(|entry| !entry.discovery).collect();
    assert_eq!(live.len(), 2);
    assert!(!live[0].change && live[1].change);
    let recovered: Vec<_> = live
        .into_iter()
        .map(|entry| {
            mr_codec::export::addresses(&entry.descriptor, [0, 1], mr_codec::api::Network::Regtest)
                .unwrap()
        })
        .collect();
    std::fs::write(
        source.join("observed.json"),
        serde_json::to_vec(&recovered).unwrap(),
    )
    .unwrap();
}
