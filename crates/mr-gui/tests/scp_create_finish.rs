//! FIX-D1 (architect D1 ruling, SPEC_screens_plan SP-4 item 3): Create's finish opens the
//! Refugium wallet. Each row's test is named exactly as the row. The file helpers are copied
//! from `screens_plan_behaviour.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use crate::common;

use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::{has_label, press_id, shows_line};
use i_slint_backend_testing::{AccessibleRole, ElementHandle, mock_elapsed_time};
use mr_codec::api::{CreateRequest, Io, MintedCard, Network as MrNetwork, Outcome};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::CreateBridge;
use mr_gui::ui::{
    AppWindow, BalanceBridge, NodeBridge, RestoreBridge, RoundBridge, Route, SaveLoadBridge,
    ShellBridge,
};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock as NodeClock, SystemClock};
use refugium_view::create::{CreateApi, RealApi};
use refugium_view::fixtures;
use refugium_view::restore::scan_record::ConfigEnv;
use refugium_view::saveload::file::{
    Clock, FileOps, LockError, LockGuard, OpenFile, OsRandom, SaveServices, StdOps, WriteFile,
};
use refugium_view::saveload::format::{Item, KdfParams, Password};
use refugium_view::saveload::texts;
use serde_json::json;
use slint::ComponentHandle;
use slint::Model;
use slint::platform::WindowEvent;

const TIP_TIME: u64 = 1_790_985_704;
const PW: &str = "correct horse";

fn now() -> u64 {
    SystemClock.now()
}

/// A Connect that gives Synced, then one Mint tip read that passes.
fn script() -> ScriptedCore {
    let sc = ScriptedCore::new().synced(now());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    sc
}

/// Slint's testing backend with mock time, once per test binary.
fn init() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_mock_time);
}

// ---- the file system the rows inject ------------------------------------------------

/// What a row can break or slow in the file system.
#[derive(Default)]
struct Knobs {
    fail_write: AtomicBool,
    delay_ms: AtomicU64,
    /// While set, a write waits (at most 30 s): a gate, not a clock.
    hold: AtomicBool,
}

struct NoLock;
impl LockGuard for NoLock {}

/// The real file system, with a write that can fail or take time, and a lock
/// that can be left out (the rows' reader opens a file a window holds).
struct TestOps {
    knobs: Arc<Knobs>,
    locks: bool,
}

impl FileOps for TestOps {
    fn len(&self, path: &Path) -> io::Result<u64> {
        StdOps.len(path)
    }
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        StdOps.read(path)
    }
    fn create(&self, path: &Path) -> io::Result<Box<dyn WriteFile>> {
        if self.knobs.fail_write.load(Ordering::SeqCst) {
            return Err(io::Error::other("disk full"));
        }
        let gate = Instant::now();
        while self.knobs.hold.load(Ordering::SeqCst) && gate.elapsed() < Duration::from_secs(30) {
            std::thread::sleep(Duration::from_millis(2));
        }
        let ms = self.knobs.delay_ms.load(Ordering::SeqCst);
        if ms > 0 {
            std::thread::sleep(Duration::from_millis(ms));
        }
        StdOps.create(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        StdOps.rename(from, to)
    }
    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        StdOps.sync_dir(dir)
    }
    fn remove(&self, path: &Path) -> io::Result<()> {
        StdOps.remove(path)
    }
    fn lock(&self, path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
        if self.locks {
            StdOps.lock(path)
        } else {
            Ok(Box::new(NoLock))
        }
    }
}

struct FixedClock;
impl Clock for FixedClock {
    fn now_secs(&self) -> u64 {
        1_000
    }
}

fn root(name: &str) -> PathBuf {
    // One folder per test (the harness names the test's thread): two tests
    // that share a `name` must not empty each other's folder.
    let test = std::thread::current()
        .name()
        .unwrap_or("main")
        .replace("::", "_");
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("screens_plan_behaviour")
        .join(test)
        .join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("home")).unwrap();
    std::fs::create_dir_all(d.join("cfg")).unwrap();
    d
}

fn services(dir: &Path, knobs: &Arc<Knobs>, locks: bool) -> SaveServices {
    let home = dir.join("home").to_string_lossy().into_owned();
    let cfg = dir.join("cfg").to_string_lossy().into_owned();
    SaveServices {
        clock: Arc::new(FixedClock),
        ops: Arc::new(TestOps {
            knobs: knobs.clone(),
            locks,
        }),
        kdf: KdfParams::TEST,
        random: Arc::new(OsRandom),
        env: ConfigEnv {
            xdg_config_home: Some(cfg.clone()),
            home: Some(home),
            appdata: Some(cfg),
        },
    }
}

// ---- the window -----------------------------------------------------------------------

/// Seat @0's and @1's key records (the API spec §8.2's `REC0`, `REC1`).
const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const REC1: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";
/// T-EN-04 (SPEC_screens_plan SP-14, D1b).
const T_EN_04: &str = "These are the card, the key plates and the seat checks this card was minted with. To check your engraved plates, close this Refugium and open Restore from Start.";
/// T-EN-05 (SPEC_screens_plan SP-14, D1b).
const T_EN_05: &str = "mr could not tie every seat's key to this card with the seat checks its Mint printed, so nothing is watched. Open Restore from Start with your plates and kit notes.";
/// The wrong-key seat check of the architect's probe M (D1b Q2).
const WRONG_CHECK: &str = "sc:179a-220f-5dad-e053-60b7-b8cb-8ce3-a65d";

/// What the fake does to the Mint's printed lines.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Print {
    #[default]
    Real,
    /// Seat @0's printed `--seat-check` value is `WRONG_CHECK`.
    WrongSeat0,
    /// Every line with a `--seat-check` value is dropped.
    NoChecks,
    /// One more printed line: a seat check whose set id is another card's.
    Foreign,
}

/// The set id of the extra printed seat check (not the card's).
const FOREIGN_ID: &str = "deadbeef";

/// A `CreateApi` that keeps each Mint's keys and printed lines, calls the real `api::create`,
/// and can give the card a wrong digest (so Restore's verify refuses it) or change what mr
/// printed.
#[derive(Default)]
struct KeySpy {
    keys: Mutex<Vec<Vec<String>>>,
    stdout: Mutex<Vec<String>>,
    wrong_digest: bool,
    print: Print,
    /// A Mint after the first is refused by mr.
    refuse_second: bool,
}

impl KeySpy {
    fn last_keys(&self) -> Vec<String> {
        self.keys
            .lock()
            .unwrap()
            .last()
            .cloned()
            .unwrap_or_default()
    }

    /// The Mint's printed lines, as the fake handed them back.
    fn last_stdout(&self) -> Vec<String> {
        self.stdout.lock().unwrap().clone()
    }

    /// The `--seat-check` values of the Mint's output, in order, each once.
    fn seat_checks(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for l in self.last_stdout() {
            let mut rest = l.as_str();
            while let Some((_, after)) = rest.split_once("`--seat-check ") {
                let v = after.split('`').next().unwrap_or(after);
                if mr_codec::seatcheck::parse(v).is_ok()
                    && !v.starts_with(FOREIGN_ID)
                    && !out.iter().any(|o| o == v)
                {
                    out.push(v.to_owned());
                }
                rest = &after[v.len()..];
            }
        }
        out
    }
}

impl CreateApi for KeySpy {
    fn create(
        &self,
        req: CreateRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        let minting = !req.keys.keys.is_empty();
        if minting {
            self.keys.lock().unwrap().push(req.keys.keys.clone());
        }
        if self.refuse_second && self.keys.lock().unwrap().len() >= 2 {
            return Outcome {
                report: mr_codec::api::Report::default(),
                result: Err(mr_codec::api::Failure {
                    code: 1,
                    message: "a later Mint mr refuses".to_owned(),
                    keep: None,
                }),
            };
        }
        let mut o = RealApi.create(req, network, io);
        match self.print {
            Print::Real => {}
            Print::Foreign => o
                .report
                .out
                .push(format!("`--seat-check {FOREIGN_ID}:@0={WRONG_CHECK}`")),
            Print::NoChecks => {
                for l in &mut o.report.out {
                    *l = l
                        .split('\n')
                        .filter(|x| !x.contains("--seat-check"))
                        .collect::<Vec<_>>()
                        .join("\n");
                }
            }
            Print::WrongSeat0 => {
                for l in &mut o.report.out {
                    if let Some(at) = l.find("@0=sc:") {
                        let from = at + "@0=".len();
                        let to = from + WRONG_CHECK.len();
                        l.replace_range(from..to, WRONG_CHECK);
                    }
                }
            }
        }
        if minting {
            *self.stdout.lock().unwrap() = o.stdout().lines().map(str::to_owned).collect();
        }
        if self.wrong_digest
            && let Ok((_, Some(card))) = &mut o.result
        {
            card.digest = "0000000000000000".to_owned();
        }
        o
    }
}

/// The window over a scripted Core, its Create on `api`; `svc` as the row gives them.
fn app_with_api(
    sc: &ScriptedCore,
    svc: Option<SaveServices>,
    api: Arc<dyn CreateApi>,
) -> (AppWindow, shell::Installed) {
    init();
    let app = AppWindow::new().unwrap();
    common::quiet_settings();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let installed = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    );
    installed.create.set_api(api);
    if let Some(svc) = svc {
        installed.create.set_services(svc);
    }
    app.show().unwrap();
    (app, installed)
}

fn route(app: &AppWindow) -> Route {
    app.global::<ShellBridge>().get_route()
}

/// Process the window's queued events until `cond` holds (the testing
/// backend's mock time runs no timer by itself).
fn pump_until(app: &AppWindow, what: &str, cond: impl Fn(&AppWindow) -> bool) {
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        if cond(app) {
            return;
        }
        assert!(Instant::now() < until, "timed out: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn idle(a: &AppWindow) -> bool {
    !a.global::<NodeBridge>().get_job_running()
        && a.global::<RoundBridge>().get_mr_running() == 0
        && !a.global::<SaveLoadBridge>().get_running()
}

fn settle(app: &AppWindow) {
    pump_until(app, "a job did not end", idle);
}

fn by_role(app: &AppWindow, role: AccessibleRole, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label).find(|e| e.accessible_role() == Some(role))
}

fn press(app: &AppWindow, label: &str) {
    by_role(app, AccessibleRole::Button, label)
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .invoke_accessible_default_action();
}

fn enabled(app: &AppWindow, label: &str) -> bool {
    by_role(app, AccessibleRole::Button, label)
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .accessible_enabled()
        .unwrap_or(false)
}

fn field(app: &AppWindow, label: &str) -> ElementHandle {
    by_role(app, AccessibleRole::TextInput, label).unwrap_or_else(|| panic!("no field {label:?}"))
}

fn has_field(app: &AppWindow, label: &str) -> bool {
    by_role(app, AccessibleRole::TextInput, label).is_some()
}

fn request_close(app: &AppWindow) {
    app.window().dispatch_event(WindowEvent::CloseRequested);
}

fn first_save(app: &AppWindow, path: &Path) {
    press_id(app, "StartFlowHeader::header-save");
    field(app, "Save to").set_accessible_value(path.display().to_string());
    field(app, "Password, hidden").set_accessible_value(PW);
    field(app, "Password again, hidden").set_accessible_value(PW);
    press_id(app, "SlSaveDialog::save-button");
    settle(app);
    assert!(!has_field(app, "Save to"), "the Save dialog stays open");
}

fn items_in(dir: &Path, path: &Path) -> Vec<Item> {
    let svc = services(dir, &Arc::new(Knobs::default()), false);
    OpenFile::open(&svc, path, Password::new(PW))
        .expect("the reader opens the file")
        .body()
        .items
        .clone()
}

fn tip() -> serde_json::Value {
    json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
        "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
    })
}

/// The example (UI §8.3), minted through the screens' callbacks: step 5 is open.
fn minted_preset(app: &AppWindow) {
    minted_preset_under(app, None);
}

/// `minted_preset`; with `Some(flag)` the Mint is made by ticking that consent (the card is
/// minted under it), not by pressing Mint.
fn minted_preset_under(app: &AppWindow, consent: Option<&str>) {
    by_role(app, AccessibleRole::Button, "Create a Refugium")
        .or_else(|| ElementHandle::find_by_accessible_label(app, "Create a Refugium").next())
        .expect("the Create entry")
        .invoke_accessible_default_action();
    assert_eq!(route(app), Route::CreateSetup);
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    let a = slint::Model::row_data(&b.get_rows(), 0).unwrap().id;
    b.invoke_tick_row_role(a, common::role_index("creator"), true);
    b.invoke_set_name(a, "Ann".into());
    b.invoke_toggle_row_letter(a, common::role_index("creator"), "B".into());
    let h = slint::Model::row_data(&b.get_rows(), 1).unwrap().id;
    b.invoke_tick_row_role(h, common::role_index("heir"), true);
    b.invoke_set_name(h, "Ben".into());
    b.invoke_toggle_row_letter(h, common::role_index("heir"), "P".into());
    b.invoke_choose_seed(0, "B".into());
    b.invoke_choose_seed(1, "P".into());
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
    assert!(b.invoke_open_step(3));
    settle(app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(4));
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
    match consent {
        Some(flag) => b.invoke_toggle_consent(flag.into()),
        None => press(app, "Mint"),
    }
    settle(app);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    assert!(b.invoke_open_step(5), "step 5 opens");
}

fn card_lines(app: &AppWindow) -> Vec<String> {
    app.global::<CreateBridge>()
        .get_card()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

/// `api::record_plates` of `card` and `keys`.
fn plates_of(card: &[String], keys: &[String]) -> Vec<String> {
    let (card, keys) = (card.to_vec(), keys.to_vec());
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || mr_codec::api::record_plates(card, keys, MrNetwork::Signet).unwrap())
        .unwrap()
        .join()
        .unwrap()
}

/// The descriptors `api::export` gives for `card`, the Mint's keys as plates, and its seat
/// checks, at the scripted tip.
fn descriptors_of(card: Vec<String>, spy: &KeySpy) -> Vec<serde_json::Value> {
    use mr_codec::api::{ExportRequest, KeyRequest, ScriptedIo};
    let keys = plates_of(&card, &spy.last_keys());
    let checks: Vec<_> = spy
        .seat_checks()
        .iter()
        .map(|v| mr_codec::seatcheck::parse(v).unwrap())
        .collect();
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            let req = ExportRequest {
                card,
                keys: KeyRequest {
                    keys,
                    ..Default::default()
                },
                seat_checks: mr_codec::api::SeatCheckRequest { seat_check: checks },
                height: Some(324_700),
                time: Some(u32::try_from(TIP_TIME).unwrap()),
                ..Default::default()
            };
            let mut io = ScriptedIo::new("");
            let o = mr_codec::api::export(req, MrNetwork::Signet, &mut io);
            o.result
                .unwrap()
                .1
                .into_iter()
                .map(|w| json!({ "desc": w.descriptor }))
                .collect()
        })
        .unwrap()
        .join()
        .unwrap()
}

fn usable(rn: &str) -> serde_json::Value {
    json!({ "walletname": rn, "private_keys_enabled": false, "descriptors": true,
            "scanning": false, "txcount": 0,
            "lastprocessedblock": { "hash": "000000078a2f0617a4569f13ea7fe7ea9f0259e4371a037baf75773a420dd514", "height": 324_700 } })
}

/// The wallet name of the Minted card (`watch-<first eight of the set id>`).
fn wallet_of(app: &AppWindow) -> String {
    let id = app.global::<CreateBridge>().get_set_id().to_string();
    format!("watch-{}", &id[..8])
}

/// A Check's tip reply, then the calls of a run that finds every descriptor present.
fn script_check_and_run(sc: &ScriptedCore, rn: &str, descs: &[serde_json::Value]) {
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::ListWallets, json!([rn]));
    sc.reply(Method::GetWalletInfo, usable(rn));
    sc.reply(Method::GetWalletInfo, usable(rn));
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": rn, "descriptors": descs }),
    );
}

/// One Balance read that finds `trusted` sBTC (text amounts) on the receive descriptor.
fn script_read(sc: &ScriptedCore, rn: &str, descs: &[serde_json::Value]) {
    let d0 = descs[0]["desc"].as_str().unwrap();
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::GetWalletInfo, usable(rn));
    sc.reply_text(
        Method::ListUnspent,
        &format!(
            "[{{\"txid\": \"{:064x}\", \"vout\": 0, \"address\": \"tb1qx\", \"amount\": 0.00150000, \
             \"confirmations\": 2, \"spendable\": false, \"solvable\": true, \
             \"scriptPubKey\": \"00200707070707070707070707070707070707070707070707070707070707070707\", \"parent_descs\": [{}], \"safe\": true}}]",
            1,
            json!(d0)
        ),
    );
    sc.reply_text(
        Method::GetBalances,
        "{\"mine\": {\"trusted\": 0.00150000, \"untrusted_pending\": 0.00000000, \"immature\": 0.00000000}}",
    );
}

// ---- the rows -------------------------------------------------------------------------

/// SP-4 item 3: a preset minted; T-EN-01 on step 5; the fake Core runs to Watching; the route
/// is the dashboard, a Recheck read started, and the VerifyRequest's keys are the Mint's.
#[test]
fn scp_create_finish_opens_dashboard() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    let card = card_lines(&app);
    let keys = spy.last_keys();
    assert_eq!(keys.len(), 2, "the Mint's keys");
    let descs = descriptors_of(card.clone(), &spy);
    let rn = wallet_of(&app);
    script_check_and_run(&sc, &rn, &descs);
    script_read(&sc, &rn, &descs);
    assert!(
        !enabled(&app, "Open your Refugium"),
        "off until the run stands at Watching"
    );
    let before = sc.calls().len();
    common::c69_tick_first_address(&app);
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    press(&app, "Open your Refugium");
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    pump_until(&app, "the read", |a| idle(a) && has_label(a, "Confirmed"));
    assert!(
        sc.calls()[before..].contains(&Method::ListUnspent),
        "a Recheck read started: {:?}",
        sc.calls()
    );
    let req = installed
        .restore
        .with_model(|m| m.verify_request())
        .expect("Restore holds the finish's inputs");
    assert_eq!(
        req.keys.keys,
        plates_of(&card, &keys),
        "api::record_plates of the Mint request's keys"
    );
    assert_eq!(spy.seat_checks().len(), 2, "one printed value per seat");
    let want: Vec<_> = spy
        .seat_checks()
        .iter()
        .map(|v| mr_codec::seatcheck::parse(v).unwrap())
        .collect();
    assert_eq!(req.seat_checks.seat_check, want, "the Mint's seat checks");
    assert_eq!(req.card, card, "the Minted card");
    assert_eq!(
        req.digest.as_deref(),
        Some(app.global::<CreateBridge>().get_digest().as_str()),
        "the digest"
    );
}

/// SP-4 item 3: nothing is written for Restore, no Restore question counts it, and Restore's
/// steps 2 to 4 show it read-only with T-EN-04.
#[test]
fn scp_create_finish_not_restore_input() {
    let dir = root("finish_not_restore_input");
    let knobs = Arc::new(Knobs::default());
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, Some(services(&dir, &knobs, true)), spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    assert_eq!(items_in(&dir, &path)[0].kind, 3, "a finished setup");
    let card = card_lines(&app);
    let descs = descriptors_of(card.clone(), &spy);
    let rn = wallet_of(&app);
    script_check_and_run(&sc, &rn, &descs);
    script_read(&sc, &rn, &descs);
    common::c69_tick_first_address(&app);
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    press(&app, "Open your Refugium");
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    pump_until(&app, "the read", |a| idle(a) && has_label(a, "Confirmed"));
    mock_elapsed_time(Duration::from_millis(3000));
    settle(&app);
    for item in items_in(&dir, &path) {
        for r in &item.records {
            assert!(
                ![0x0006, 0x0007, 0x0008].contains(&r.kind),
                "a Restore record {:#06x} was written",
                r.kind
            );
        }
    }
    // Restore's steps 2 to 4 hold the inputs read-only, with T-EN-04.
    app.global::<ShellBridge>().invoke_navigate(Route::Restore);
    let rb = app.global::<RestoreBridge>();
    assert!(!rb.get_inputs_enabled(), "read-only");
    assert_eq!(rb.get_inputs_reason().as_str(), T_EN_04);
    assert_eq!(rb.get_card_text().to_string(), card.join("\n"));
    drop(rb);
    // No Restore question: the card and the setup are saved, and Restore holds no work.
    request_close(&app);
    assert!(
        !has_label(&app, texts::T15_RESTORE) && !has_label(&app, texts::T16_RESTORE),
        "a Restore close question"
    );
    assert!(!app.window().is_visible(), "the window closes");
}

/// SP-4 item 3: a refused verify, or a run that ends Import failed, leaves Create on its step
/// with Restore's text for that state.
#[test]
fn scp_create_finish_stays_on_failure() {
    // Verify refused: the card's digest is wrong.
    let sc = script();
    let spy = Arc::new(KeySpy {
        wrong_digest: true,
        ..Default::default()
    });
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    let step = app.global::<CreateBridge>().get_step();
    sc.reply(Method::GetBlockchainInfo, tip());
    common::c69_tick_first_address(&app);
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s5_kind() == 3
    });
    assert_eq!(route(&app), Route::CreateSetup, "stays on Create");
    assert_eq!(app.global::<CreateBridge>().get_step(), step, "on its step");
    let rb = app.global::<RestoreBridge>();
    let lead = rb
        .get_s5_lead()
        .iter()
        .next()
        .expect("Restore's text")
        .to_string();
    assert!(
        shows_line(&app, &lead),
        "Restore's text shows on Create: {lead}"
    );
    drop(rb);
    assert!(
        enabled(&app, "Check"),
        "the action: Check again from Create"
    );
    drop(installed);
    drop(app);

    // Import failed: the wallet lacks the descriptors and Core refuses them.
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    let card = card_lines(&app);
    let descs = descriptors_of(card, &spy);
    let rn = wallet_of(&app);
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::ListWallets, json!([rn]));
    sc.reply(Method::GetWalletInfo, usable(&rn));
    sc.reply(Method::GetWalletInfo, usable(&rn));
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": rn, "descriptors": [] }),
    );
    sc.reply(Method::GetWalletInfo, usable(&rn));
    sc.reply(
        Method::ImportDescriptors,
        serde_json::Value::Array(
            descs
                .iter()
                .map(|_| json!({ "success": false, "error": { "code": -4, "message": "no" } }))
                .collect(),
        ),
    );
    common::c69_tick_first_address(&app);
    pump_until(&app, "the run ends", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s6_kind() == 3
    });
    assert_eq!(route(&app), Route::CreateSetup, "stays on Create");
    assert!(enabled(&app, "Try again"), "Restore's action: Try again");
}

/// D1b Q2: a Mint whose printed seat check for seat @0 is the wrong key's value: Restore's Check
/// is refused, the route stays and no wallet call is made.
#[test]
fn scp_create_finish_refuses_unmatched_seat_check() {
    let sc = script();
    let spy = Arc::new(KeySpy {
        print: Print::WrongSeat0,
        ..Default::default()
    });
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    // Step 9's job refuses the unmatched seat check before any address shows, so no run starts.
    let shown = common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    assert!(shown.is_empty(), "no address shown: {shown:?}");
    assert!(
        spy.seat_checks().iter().any(|v| v.ends_with(WRONG_CHECK)),
        "the fake printed the wrong value: {:?}",
        spy.seat_checks()
    );
    assert_eq!(route(&app), Route::CreateSetup, "stays on Create");
    let calls = sc.calls();
    assert!(
        !calls.contains(&Method::ImportDescriptors),
        "no import: {calls:?}"
    );
}

/// D1b Q2: a Mint that printed no seat checks: Checked, not every seat tied: T-EN-05, no run.
#[test]
fn scp_create_finish_not_tied_stays() {
    let sc = script();
    let spy = Arc::new(KeySpy {
        print: Print::NoChecks,
        ..Default::default()
    });
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    assert!(spy.seat_checks().is_empty(), "the fake printed no checks");
    sc.reply(Method::GetBlockchainInfo, tip());
    let before = sc.calls().len();
    common::c69_tick_first_address(&app);
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s5_kind() == 2
    });
    assert_eq!(route(&app), Route::CreateSetup, "stays on Create");
    assert!(shows_line(&app, T_EN_05), "T-EN-05 shows");
    let calls = sc.calls();
    assert!(
        !calls[before..].contains(&Method::ImportDescriptors)
            && !calls[before..].contains(&Method::ListWallets),
        "no run: {calls:?}"
    );
}

/// D1b Q2: the finish's plates are `record_plates` of the keys of the Mint that gave the card.
/// A later Mint that mr refuses leaves the card and the Mint's keys as they were. A key edited
/// after the Mint clears the card (`CreateModel::changed` calls `clear_card`), so no card is
/// shown with other keys and the button is gone. Build my own's re-export after the Mint does
/// change the key fields while the card shows (it empties them): that path is the row
/// `scp_create_finish_bmo_keys_survive_export`.
#[test]
fn scp_create_finish_keys_pinned_at_mint() {
    let sc = script();
    let spy = Arc::new(KeySpy {
        refuse_second: true,
        ..Default::default()
    });
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset_under(&app, Some("--same-seed"));
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    let card = card_lines(&app);
    let first = spy.last_keys();
    let descs = descriptors_of(card.clone(), &spy);
    let rn = wallet_of(&app);
    script_check_and_run(&sc, &rn, &descs);
    script_read(&sc, &rn, &descs);
    common::c69_tick_first_address(&app);
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    press(&app, "Open your Refugium");
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    let req = installed
        .restore
        .with_model(|m| m.verify_request())
        .expect("Restore holds the finish's inputs");
    assert_eq!(
        req.keys.keys,
        plates_of(&card, &first),
        "the first Mint's keys"
    );
    // A later Mint that mr refuses: the card and the finish's keys stay the first Mint's.
    app.global::<ShellBridge>()
        .invoke_navigate(Route::CreateSetup);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4));
    settle(&app);
    sc.reply(Method::GetBlockchainInfo, tip());
    // C9-12: once registered (live) the setup cannot change, so a later Mint is off and an
    // edit of a key is refused: the card and the finish's keys stay the first Mint's.
    assert!(!b.get_mint_enabled(), "Mint is off while the setup is live");
    b.invoke_edit_key(0, REC1.replace("@1=", "@0=").into());
    assert!(b.get_minted(), "the live setup keeps the card");
    assert_eq!(card_lines(&app), card, "the card is the first Mint's");
    let src = installed
        .create
        .with_model(&app, |m| m.finish_source())
        .expect("the finish has a source");
    assert_eq!(
        src.keys,
        spy.keys.lock().unwrap()[0],
        "the finish's keys are still the first Mint's"
    );
}

/// D1b Q2 (review s1 I-1): after T-EN-05 the held inputs are watched by no button: Create's
/// finish block offers no enabled "Watch this Refugium", and neither Restore's step 5 watch nor
/// step 6's first action starts a run.
#[test]
fn scp_create_finish_not_tied_offers_no_watch() {
    let sc = script();
    let spy = Arc::new(KeySpy {
        print: Print::NoChecks,
        ..Default::default()
    });
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    let card = card_lines(&app);
    let descs = descriptors_of(card, &spy);
    let rn = wallet_of(&app);
    script_check_and_run(&sc, &rn, &descs);
    common::c69_tick_first_address(&app);
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s5_kind() == 2
    });
    assert!(shows_line(&app, T_EN_05), "T-EN-05 shows");
    let before = sc.calls().len();
    let watch = by_role(&app, AccessibleRole::Button, "Watch this Refugium");
    assert!(
        watch
            .as_ref()
            .is_none_or(|w| w.accessible_enabled() != Some(true)),
        "'Watch this Refugium' is offered after T-EN-05"
    );
    let rb = app.global::<RestoreBridge>();
    rb.invoke_s6_action(0);
    rb.invoke_watch();
    drop(rb);
    settle(&app);
    let calls = sc.calls();
    assert!(
        !calls[before..].contains(&Method::ListWallets),
        "a run on 'Checked, not every seat tied': {calls:?}"
    );
}

/// SP-4 item 3: a seat check the Mint printed for another card's set id is not given to Restore
/// ("whose set id is the card's"): the finish still reaches Watching.
#[test]
fn scp_create_finish_drops_foreign_seat_check() {
    let sc = script();
    let spy = Arc::new(KeySpy {
        print: Print::Foreign,
        ..Default::default()
    });
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    assert!(
        spy.last_stdout()
            .iter()
            .any(|l| l.contains(&format!("--seat-check {FOREIGN_ID}:"))),
        "the fake printed a foreign seat check"
    );
    let card = card_lines(&app);
    let descs = descriptors_of(card.clone(), &spy);
    let rn = wallet_of(&app);
    script_check_and_run(&sc, &rn, &descs);
    script_read(&sc, &rn, &descs);
    common::c69_tick_first_address(&app);
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    press(&app, "Open your Refugium");
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    let req = installed
        .restore
        .with_model(|m| m.verify_request())
        .expect("Restore holds the finish's inputs");
    assert_eq!(
        req.seat_checks.seat_check.len(),
        2,
        "the card's own, one per seat"
    );
}

// ---- the journey's loop: Back to Start, a second Refugium (build-journey-closure) -----

/// The window with a preset minted, finished (T-EN-01) to the dashboard, the read settled.
fn finished_dashboard(sc: &ScriptedCore, spy: &Arc<KeySpy>) -> (AppWindow, shell::Installed) {
    let (app, installed) = app_with_api(sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    common::c69_reach_step9(&app, &installed.create, sc, &|a| settle(a));
    let descs = descriptors_of(card_lines(&app), spy);
    let rn = wallet_of(&app);
    script_check_and_run(sc, &rn, &descs);
    script_read(sc, &rn, &descs);
    common::c69_tick_first_address(&app);
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    press(&app, "Open your Refugium");
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    pump_until(&app, "the read", |a| idle(a) && has_label(a, "Confirmed"));
    (app, installed)
}

/// SP-4 item 4, from the dashboard: "Back to start" shows Start with Create's work and the
/// minted card still held, so the built close question asks (Save / Not now), and no dashboard
/// chrome shows.
#[test]
fn journey_back_to_start_from_dashboard() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, _installed) = finished_dashboard(&sc, &spy);
    press(&app, "Back to start");
    settle(&app);
    assert_eq!(route(&app), Route::Start);
    assert!(has_label(&app, "Create a Refugium"), "Start's entries");
    assert!(
        has_label(&app, "Return to your work"),
        "the unsaved work is offered back"
    );
    assert!(
        has_label(
            &app,
            "Save this Refugium? It records your plates. Losing it never loses funds."
        ),
        "the minted question asks"
    );
    assert!(!has_label(&app, "Confirmed"), "no dashboard left on screen");
}

/// A second Refugium: after Back to start, Create a Refugium asks the New question, "Close
/// without saving" opens Create on step 1 with every input, the card, Restore's finish inputs, the
/// kept results and the hand-back and phone state of the first Refugium gone.
#[test]
fn journey_second_refugium_is_fresh() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = finished_dashboard(&sc, &spy);
    let first_set_id = app.global::<CreateBridge>().get_set_id().to_string();
    assert!(!first_set_id.is_empty());
    assert!(
        installed
            .restore
            .with_model(|m| m.verify_request())
            .is_some(),
        "the first Refugium's inputs sit in Restore"
    );
    press(&app, "Back to start");
    settle(&app);
    press(&app, "Create a Refugium");
    settle(&app);
    assert!(has_label(&app, "Close without saving"), "the New question");
    press(&app, "Close without saving");
    settle(&app);
    assert_eq!(route(&app), Route::CreateSetup);
    let b = app.global::<CreateBridge>();
    assert_eq!(b.get_step(), 1, "step 1");
    assert!(!b.get_minted(), "no Minted card");
    assert_eq!(b.get_card().row_count(), 0, "no card lines");
    assert!(b.get_set_id().is_empty(), "no set id");
    assert!(b.get_digest().is_empty(), "no digest");
    assert!(
        b.get_rows().iter().all(|r| r.name.is_empty()),
        "no typed names (a fresh Create shows one empty row)"
    );
    assert!(b.get_summary_preset().is_empty(), "no preset chosen");
    assert!(!b.get_phone_on(), "no phone wallet");
    assert_eq!(
        b.get_handback_notice().row_count(),
        0,
        "no hand-back notice"
    );
    assert!(!b.get_sitting_exported(), "no sitting exported");
    assert!(
        installed
            .restore
            .with_model(|m| m.verify_request())
            .is_none(),
        "Restore holds nothing of the first Refugium"
    );
    let bl = app.global::<BalanceBridge>();
    assert!(!bl.get_has_sums(), "no kept results");
    assert!(!has_label(&app, "Confirmed"), "no sums on screen");
    assert!(bl.get_address().is_empty(), "no hand-out address");
    assert!(
        !app.global::<mr_gui::ui::GridBridge>().get_shown(),
        "no grid of the first Refugium"
    );
    // The preset starts a second Refugium that is the first's equal, not its leftovers.
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    assert_eq!(b.get_rows().row_count(), 2, "the preset's two rows");
    assert!(
        b.get_rows().iter().all(|r| r.name.is_empty()),
        "no name of the first Refugium (Ann, Ben)"
    );
}

fn open_saved_work(app: &AppWindow, path: &Path) {
    press(app, "Open saved work");
    field(app, "Open from").set_accessible_value(path.display().to_string());
    field(app, "Password, hidden").set_accessible_value(PW);
    press_id(app, "SlOpenDialog::open-button");
    settle(app);
}

/// SL-10, "Continuing a minted setup", on this build's own file: a preset is minted and saved,
/// the window dropped; Open saved work asks T30, Continue (the working pulse shows while it runs)
/// reaches Create's step 5 with the same card, never T31.
#[test]
fn journey_reopen_minted_save() {
    let dir = root("journey_reopen");
    let knobs = Arc::new(Knobs::default());
    let sc = script();
    let (app, _i) = app_with_api(
        &sc,
        Some(services(&dir, &knobs, true)),
        Arc::new(KeySpy::default()),
    );
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    let card = card_lines(&app);
    let path = dir.join("home").join("work.dat");
    press_id(&app, "SlMintQuestion::mint-save");
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    request_close(&app);
    assert!(!app.window().is_visible(), "the window closes");
    drop(app);

    let (app, _i) = app_with_api(
        &script(),
        Some(services(&dir, &knobs, true)),
        Arc::new(KeySpy::default()),
    );
    shell::start_up_connect(&app);
    settle(&app);
    open_saved_work(&app, &path);
    let cont = ElementHandle::find_by_element_id(&app, "SlReopenQuestion::reopen-continue")
        .next()
        .expect("the file's question (T30)");
    // Nothing ticked yet, step 5's card check included: Continue opens step 5 (C9-3 item 7).
    assert!(has_label(&app, "Continue at Plate plan"));
    let idle_dots = ElementHandle::find_by_element_type_name(&app, "PulseDot").count();
    drop(cont);
    press_id(&app, "SlReopenQuestion::reopen-continue");
    pump_until(&app, "Continue started", |a| {
        a.global::<SaveLoadBridge>().get_running() || route(a) == Route::CreateSetup
    });
    if app.global::<SaveLoadBridge>().get_running() {
        assert_eq!(
            ElementHandle::find_by_element_type_name(&app, "PulseDot").count(),
            idle_dots + 1,
            "the working pulse while Continue runs"
        );
    }
    pump_until(&app, "Create's step 5", |a| {
        idle(a) && route(a) == Route::CreateSetup
    });
    let b = app.global::<CreateBridge>();
    assert_eq!(
        b.get_step(),
        5,
        "SL-10: Plate plan, for the card check (C9-3 item 7)"
    );
    assert!(b.get_minted(), "the card shows");
    assert_eq!(card_lines(&app), card, "the same card");
    assert!(
        !has_label(
            &app,
            "This version of Refugium Wallet cannot rebuild this Refugium from the inputs saved in this file, so it cannot be continued in Create. Nothing in the file has changed: open it in Restore to watch its wallet."
        ),
        "no T31 refusal"
    );
}

/// The scenario of C9-8 items 2 to 4 up to `stage`: it starts with step 9 showing an address and
/// not done (no run, T-EN-01 off); 1 it is ticked and the run has started and stands at Watching; 2 the order of the blocks;
/// 3 the tick taken back.
fn finish_scenario(stage: u8) {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    let card = card_lines(&app);
    let descs = descriptors_of(card, &spy);
    let rn = wallet_of(&app);
    script_check_and_run(&sc, &rn, &descs);
    script_read(&sc, &rn, &descs);
    {
        // Not done: no run, T-EN-01 off with T-CE-40, no ready note.
        assert!(
            !sc.calls().contains(&Method::ImportDescriptors),
            "no run before step 9 is done"
        );
        assert!(!enabled(&app, "Open your Refugium"));
        assert!(!has_label(&app, "Your Refugium is ready"));
        assert_eq!(
            app.global::<CreateBridge>().get_bar_reason().as_str(),
            "Finish First address first."
        );
    }
    let before = sc.calls().len();
    common::c69_tick_first_address(&app);
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    if stage == 1 {
        assert!(
            sc.calls()[before..].contains(&Method::ListDescriptors),
            "the run started by itself"
        );
        assert!(enabled(&app, "Open your Refugium"));
        return;
    }
    if stage == 2 {
        let y = |label: &str| {
            ElementHandle::find_by_accessible_label(&app, label)
                .next()
                .unwrap_or_else(|| panic!("no {label}"))
                .absolute_position()
                .y
        };
        assert!(
            y("Your Refugium is ready") < y("Watching"),
            "the ready note stands above the Watching block"
        );
        return;
    }
    if stage == 4 {
        // rw#170-review G5-8 (SPEC_create_6_9 C9-8 items 1 to 3): at Watching the run is started and
        // only its own actions start it again, so no plain "Check"; the ready note is a bordered
        // notice with the check icon.
        assert!(
            by_role(&app, AccessibleRole::Button, "Check").is_none(),
            "no Check button once the run stands at Watching"
        );
        let texts = common::text_items(app.window());
        let title = texts
            .iter()
            .find(|t| t.text == "Your Refugium is ready")
            .expect("the ready note's title");
        let boxed = common::boxes(app.window()).into_iter().any(|b| {
            b.within("FinishBlock")
                && b.border_width >= 1.0
                && b.rect.0 <= title.rect.0
                && b.rect.1 <= title.rect.1
                && b.rect.0 + b.rect.2 >= title.rect.0 + title.rect.2
                && b.rect.1 + b.rect.3 >= title.rect.1 + title.rect.3
        });
        assert!(boxed, "the ready note sits in a bordered notice");
        return;
    }
    app.global::<CreateBridge>()
        .invoke_first_address_tick(false);
    settle(&app);
    assert!(
        !enabled(&app, "Open your Refugium"),
        "unticked: T-EN-01 off again"
    );
    assert!(!has_label(&app, "Your Refugium is ready"));
    if stage == 5 {
        assert!(
            by_role(&app, AccessibleRole::Button, "Check").is_none(),
            "no Check button after the tick is withdrawn at Watching"
        );
    }
}

/// G5-8: a step becoming not done does not bring the plain Check back while the run stands at Watching.
#[test]
fn canvas_g5_8_no_check_after_untick() {
    finish_scenario(5);
}

/// G5-8: no Check button at Watching; the ready note is a bordered notice.
#[test]
fn canvas_g5_8_finish_block() {
    finish_scenario(4);
}

#[test]
fn c69_finish_runs_when_done() {
    finish_scenario(1);
}

#[test]
fn c69_ready_only_at_watching() {
    finish_scenario(3);
}

#[test]
fn c69_finish_order() {
    finish_scenario(2);
}

/// C9-8 item 2: an item saved with step 9 done, reopened with the node Synced: the run starts
/// with no press; a failed run does not start again by itself.
#[test]
fn c69_finish_runs_on_reopen() {
    let dir = root("finish_runs_on_reopen");
    let knobs = Arc::new(Knobs::default());
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, Some(services(&dir, &knobs, true)), spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    // The tick is saved with the item; this window's own run ends at Watching.
    let descs = descriptors_of(card_lines(&app), &spy);
    let rn = wallet_of(&app);
    script_check_and_run(&sc, &rn, &descs);
    script_read(&sc, &rn, &descs);
    common::c69_tick_first_address(&app);
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    request_close(&app);
    settle(&app);
    assert!(!app.window().is_visible(), "the window closes");
    drop(installed);
    drop(app);

    // Reopened with the node Synced and no reply scripted for the run's Check: the run starts
    // by itself and fails.
    let sc = script();
    let (app, _i) = app_with_api(
        &sc,
        Some(services(&dir, &knobs, true)),
        Arc::new(KeySpy::default()),
    );
    shell::start_up_connect(&app);
    settle(&app);
    let before = sc.calls().len();
    open_saved_work(&app, &path);
    press_id(&app, "SlReopenQuestion::reopen-continue");
    pump_until(&app, "Create's step 9", |a| {
        idle(a) && route(a) == Route::CreateSetup
    });
    pump_until(&app, "the run started with no press", |a| {
        idle(a) && sc.calls().len() > before
    });
    let after = sc.calls().len();
    assert_eq!(route(&app), Route::CreateSetup, "stays on Create");
    // A failed run does not start again by itself.
    mock_elapsed_time(Duration::from_millis(5000));
    settle(&app);
    assert_eq!(sc.calls().len(), after, "no second run");
}

/// The preset's whole journey (C9-1): Mint, step 5 Continue to Engrave, steps 6 to 9 done, the
/// finish run, "Open your Refugium", and at the end the dashboard, with no explainer over it
/// (the three-panel intro shows once, on Start).
#[test]
fn c69_journey_preset() {
    mr_gui::grid_round::set_settings_dir(Some(root("journey_preset").join("cfg")));
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    let b = app.global::<CreateBridge>();
    assert_eq!(b.get_step(), 5, "Minted, step 5");
    // Step 5's card check, before any engraving (C9-3 item 7).
    b.invoke_toggle_card_check(true);
    press(&app, "Continue to Engrave");
    assert_eq!(b.get_step(), 6, "Engrave follows step 5");
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    assert_eq!(b.get_step(), 9, "First address is the last step");
    let card = card_lines(&app);
    let descs = descriptors_of(card, &spy);
    let rn = wallet_of(&app);
    script_check_and_run(&sc, &rn, &descs);
    script_read(&sc, &rn, &descs);
    common::c69_tick_first_address(&app);
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    press(&app, "Open your Refugium");
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    pump_until(&app, "the read", |a| idle(a) && has_label(a, "Confirmed"));
    assert!(
        !app.global::<mr_gui::ui::HelpBridge>().get_explainer_open(),
        "no explainer at the end of the journey (the intro shows once, on Start)"
    );
}

/// C9-8 item 2, "once per opening of the item in this window".
/// The same window closes the file and opens it again: the run must start again.
#[test]
fn c69_finish_runs_on_reopen_same_window() {
    let dir = root("c69_reopen_same_window");
    let knobs = Arc::new(Knobs::default());
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, Some(services(&dir, &knobs, true)), spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    let descs = descriptors_of(card_lines(&app), &spy);
    let rn = wallet_of(&app);
    script_check_and_run(&sc, &rn, &descs);
    script_read(&sc, &rn, &descs);
    common::c69_tick_first_address(&app);
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    // Same window: Back to start, Open saved work, Close and open, the same file, Continue.
    press(&app, "Back to start");
    settle(&app);
    press(&app, "Open saved work");
    settle(&app);
    let saved_q = ElementHandle::find_by_element_id(&app, "SlOpenQuestionSaved::oq-close").count();
    let unsaved_q =
        ElementHandle::find_by_element_id(&app, "SlOpenQuestionUnsaved::oq-close").count();
    let save_q = ElementHandle::find_by_element_id(&app, "SlOpenQuestionUnsaved::oq-save").count();
    eprintln!(
        "S1PROBE question: saved={saved_q} unsaved={unsaved_q} unsaved_save={save_q} open_from={}",
        has_field(&app, "Open from")
    );
    if save_q > 0 {
        press_id(&app, "SlOpenQuestionUnsaved::oq-save");
    } else if saved_q > 0 {
        press_id(&app, "SlOpenQuestionSaved::oq-close");
    }
    settle(&app);
    field(&app, "Open from").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    press_id(&app, "SlOpenDialog::open-button");
    settle(&app);
    let before = sc.calls().len();
    press_id(&app, "SlReopenQuestion::reopen-continue");
    pump_until(&app, "Create's step 9", |a| {
        idle(a) && route(a) == Route::CreateSetup
    });
    mock_elapsed_time(Duration::from_millis(3000));
    settle(&app);
    let after = sc.calls().len();
    let held = installed.restore.with_model(|m| m.held());
    eprintln!(
        "S1PROBE reopen-same-window: step={} core calls before={before} after={after} restore_held={held} ready_note={} open_enabled={}",
        app.global::<CreateBridge>().get_step(),
        has_label(&app, "Your Refugium is ready"),
        enabled(&app, "Open your Refugium")
    );
    assert!(after > before, "the run starts again on this opening");
}

// ---- walk fixes 1122, cluster create -------------------------------------------------

/// Create's finish at item 3's screen: the node has no watch wallet, so the run waits for the
/// holder's answer about Bitcoin Core's wallet file.
fn finish_at_wallet_question() -> (AppWindow, shell::Installed, ScriptedCore) {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::ListWallets, json!([]));
    sc.reply(Method::ListWalletDir, json!({ "wallets": [] }));
    common::c69_tick_first_address(&app);
    pump_until(&app, "the wallet-file question", |a| {
        a.global::<RestoreBridge>().get_s6_kind() == 2
    });
    (app, installed, sc)
}

/// The number of drawn texts that contain `part`.
fn texts_with(app: &AppWindow, part: &str) -> usize {
    common::texts(app.window())
        .iter()
        .filter(|(t, _, _)| t.contains(part))
        .count()
}

/// W-A4 (walk A, walk E): while item 3's question waits on Create's finish, the waiting line shows
/// once, and says where the two buttons are (below), not "open Restore, step 6".
#[test]
fn w_a4_wallet_question_line_once_and_below() {
    let (app, _installed, _sc) = finish_at_wallet_question();
    assert_eq!(
        texts_with(
            &app,
            "waiting for your answer about Bitcoin Core's wallet file"
        ),
        1,
        "the waiting line shows once"
    );
    assert_eq!(
        texts_with(&app, "open Restore, step 6"),
        0,
        "it points away"
    );
    assert_eq!(
        texts_with(&app, "press 'Create the wallet' or 'Back' below."),
        1,
        "it names the buttons below"
    );
    assert!(
        has_label(&app, "Create the wallet"),
        "the buttons are on this page"
    );
}

/// Fold rw181 M-1 (review-walk-create-1122): while the question waits on Create's finish, the
/// Check button's reason (its accessible description) is the one line the page shows, the Create
/// wording, not Restore's "open Restore, step 6".
#[test]
fn fold_rw181_m1_check_button_reason_matches_page() {
    let (app, _installed, _sc) = finish_at_wallet_question();
    let b = by_role(&app, AccessibleRole::Button, "Check").expect("no button Check");
    let d = b.accessible_description().unwrap_or_default().to_string();
    assert!(
        d.contains("press 'Create the wallet' or 'Back' below."),
        "Check's reason: {d:?}"
    );
    assert!(!d.contains("open Restore, step 6"), "Check's reason: {d:?}");
}

/// W-A3 (walk A, walk E): after "Create the wallet" the run reaches Watching and the ready note
/// shows with "Open your Refugium" enabled; the route stays on Create (SPEC_create_6_9 C9-8 item 4:
/// T-EN-01 opens the dashboard). Holds on the base too: it pins the decided behaviour, since the
/// SP-4 item 3 sentence that said the run itself opens the dashboard is stale (corrected in the
/// spec by this change).
#[test]
fn w_a3_answered_question_ends_at_ready_note() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    let descs = descriptors_of(card_lines(&app), &spy);
    let rn = wallet_of(&app);
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::ListWallets, json!([]));
    sc.reply(Method::ListWalletDir, json!({ "wallets": [] }));
    sc.reply(Method::CreateWallet, json!({ "name": rn, "warning": "" }));
    sc.reply(Method::GetWalletInfo, usable(&rn));
    sc.reply(Method::GetWalletInfo, usable(&rn));
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": rn, "descriptors": [] }),
    );
    sc.reply(Method::GetWalletInfo, usable(&rn));
    sc.reply(
        Method::ImportDescriptors,
        serde_json::Value::Array(descs.iter().map(|_| json!({ "success": true })).collect()),
    );
    sc.reply(Method::GetWalletInfo, usable(&rn));
    common::c69_tick_first_address(&app);
    pump_until(&app, "the wallet-file question", |a| {
        a.global::<RestoreBridge>().get_s6_kind() == 2
    });
    assert!(!enabled(&app, "Open your Refugium"), "off while it waits");
    press(&app, "Create the wallet");
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    assert_eq!(
        route(&app),
        Route::CreateSetup,
        "C9-8: T-EN-01 opens the dashboard"
    );
    assert!(enabled(&app, "Open your Refugium"));
}

/// W-A2-4 (b) (walk A2): after a Check from Create's step 9 the ready note is gone and "Open your
/// Refugium" is off; the bar says why, with Restore's own line for the same state. Board D7 frame
/// 3 draws the finish at Watching with no Check button (C2 G5-8), so the Check is pressed on its
/// other home, Restore's step 5 page, and Create is then shown again.
#[test]
fn w_a2_4_open_reason_after_check() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    let descs = descriptors_of(card_lines(&app), &spy);
    let rn = wallet_of(&app);
    script_check_and_run(&sc, &rn, &descs);
    common::c69_tick_first_address(&app);
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    assert!(
        by_role(&app, AccessibleRole::Button, "Check").is_none(),
        "G5-8: no Check at Watching"
    );
    app.global::<ShellBridge>().invoke_navigate(Route::Restore);
    assert!(app.global::<RestoreBridge>().invoke_open_step(5));
    sc.reply(Method::GetBlockchainInfo, tip());
    press(&app, "Check");
    app.global::<ShellBridge>()
        .invoke_navigate(Route::CreateSetup);
    pump_until(&app, "the Check ends", |a| {
        idle(a) && !has_label(a, "Your Refugium is ready")
    });
    assert!(!enabled(&app, "Open your Refugium"), "off after the Check");
    assert_eq!(
        app.global::<CreateBridge>().get_bar_reason().as_str(),
        "Open your Refugium works once Bitcoin Core is watching this Refugium.",
        "the off button says why"
    );
}

/// G5-N2 (board D7 frame 3): on Create's step 9 with the ready note (step 9 current and done) its
/// disc holds the numeral "9" and the discs of steps 1 to 8 hold the check.
#[test]
fn g5_n2_create_step9_current_numeral() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    let descs = descriptors_of(card_lines(&app), &spy);
    let rn = wallet_of(&app);
    script_check_and_run(&sc, &rn, &descs);
    common::c69_tick_first_address(&app);
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    let mut discs: Vec<_> = common::text_items(app.window())
        .into_iter()
        .filter(|t| t.within("Disc"))
        .collect();
    discs.sort_by(|a, b| a.rect.1.total_cmp(&b.rect.1));
    let got: Vec<&str> = discs.iter().map(|t| t.text.as_str()).collect();
    assert_eq!(got, ["9"], "the numerals on step 9");
    let ticks = common::paths(app.window())
        .into_iter()
        .filter(|p| p.commands == "M5 12l5 5 9-10" && p.within("RailStep") && p.within("Disc"))
        .count();
    assert_eq!(ticks, 8, "the discs of steps 1 to 8 hold the check");
}

/// W-E1 (walk E): on step 1's cards each bullet dot stands level with the first line of its text,
/// within 8 px (the base drew them about 35 px below it).
#[test]
fn w_e1_card_dots_level_with_first_line() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, _installed) = app_with_api(&sc, None, spy);
    shell::start_up_connect(&app);
    settle(&app);
    by_role(&app, AccessibleRole::Button, "Create a Refugium")
        .or_else(|| ElementHandle::find_by_accessible_label(&app, "Create a Refugium").next())
        .expect("the Create entry")
        .invoke_accessible_default_action();
    settle(&app);
    let items = common::text_items(app.window());
    let dots: Vec<(f32, f32)> = common::boxes(app.window())
        .into_iter()
        .filter(|b| (b.rect.2 - 8.0).abs() < 0.6 && (b.rect.3 - 8.0).abs() < 0.6 && b.radius > 3.0)
        .map(|b| (b.rect.0, b.rect.1 + 4.0))
        .collect();
    assert!(!dots.is_empty(), "the cards' dots are drawn");
    let mut bad = Vec::new();
    for (dx, dy) in &dots {
        // The text drawn right of the dot, the nearest one at or above its centre.
        let first = items
            .iter()
            .filter(|t| t.rect.0 > dx + 14.0 && t.rect.0 < dx + 22.0 && t.rect.1 <= dy + 8.0)
            .map(|t| t.rect.1)
            .fold(f32::MIN, f32::max);
        if first == f32::MIN || (dy - (first + 9.0)).abs() > 8.0 {
            bad.push((*dx, *dy, first));
        }
    }
    assert!(bad.is_empty(), "dots off their first line: {bad:?}");
}

/// Canvas C3e (G5-8, board D7 frame 3): at the finish, Back and "Open your Refugium" stand in
/// the page right under the Watching lines (with "Show details" on the same row), not in the
/// window-foot action bar. The window is 40000 px tall, so a foot bar would be thousands of px down.
#[test]
fn c3e_g5_8_finish_back_open_inline() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    let card = card_lines(&app);
    let descs = descriptors_of(card, &spy);
    let rn = wallet_of(&app);
    script_check_and_run(&sc, &rn, &descs);
    script_read(&sc, &rn, &descs);
    common::c69_tick_first_address(&app);
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    let nodes = common::dump(&app);
    let find = |label: &str| -> Vec<&common::Node> {
        nodes
            .iter()
            .filter(|n| n.role == AccessibleRole::Button && n.label == label)
            .collect()
    };
    let open = find("Open your Refugium");
    assert_eq!(open.len(), 1, "one Open your Refugium button: {open:?}");
    let back: Vec<_> = nodes
        .iter()
        .filter(|n| {
            n.role == AccessibleRole::Button
                && n.label.starts_with("Back to ")
                && n.label != "Back to start"
        })
        .collect();
    assert_eq!(back.len(), 1, "one Back button: {back:?}");
    let details = find("Show details");
    assert_eq!(details.len(), 1, "one Show details: {details:?}");
    assert!(
        open[0].y < 3000.0,
        "Open at y {} is in the window-foot bar, not inline",
        open[0].y
    );
    assert!(
        (back[0].y - open[0].y).abs() < 2.0 && (details[0].y - open[0].y).abs() < 2.0,
        "Back y {}, Open y {}, Show details y {}: one row",
        back[0].y,
        open[0].y,
        details[0].y
    );
    assert!(
        back[0].x < open[0].x && open[0].x < details[0].x,
        "order Back, Open, Show details"
    );
    // The narrow layout draws the bar outside the page: it is absent there too.
    app.window()
        .set_size(slint::LogicalSize::new(900.0, 40000.0));
    settle(&app);
    let narrow = common::dump(&app);
    let opens = narrow
        .iter()
        .filter(|n| n.role == AccessibleRole::Button && n.label == "Open your Refugium")
        .count();
    assert_eq!(opens, 1, "narrow: one Open your Refugium button");
}
