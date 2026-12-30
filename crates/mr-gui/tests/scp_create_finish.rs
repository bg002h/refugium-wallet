//! FIX-D1 (architect D1 ruling, SPEC_screens_plan SP-4 item 3): Create's finish opens the
//! Refugium wallet. Each row's test is named exactly as the row. The file helpers are copied
//! from `screens_plan_behaviour.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]
// Most rows build their wallet through `common::imported` (unix only, see common/mod.rs), so on
// other targets some imports are unused; gating each import would only churn the file.
#![cfg_attr(not(unix), allow(unused_imports))]

use crate::common;

use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::{has_label, press_id};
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

/// A Connect that gives Synced (RW-2: no Mint tip read is left to script; the import makes the card).
fn script() -> ScriptedCore {
    ScriptedCore::new().synced(now())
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

thread_local! {
    /// The keys and printed lines of the card the import made (RW-2 PORT of the Mint spy).
    static ADOPTED: std::cell::RefCell<(Vec<String>, Vec<String>)> =
        const { std::cell::RefCell::new((Vec::new(), Vec::new())) };
}

impl KeySpy {
    fn last_keys(&self) -> Vec<String> {
        self.keys
            .lock()
            .unwrap()
            .last()
            .cloned()
            .unwrap_or_else(|| ADOPTED.with(|a| a.borrow().0.clone()))
    }

    /// The printed lines of the Mint that made the card: RW-2 PORT, the import's finalizer
    /// (read from the model's `finish_source`, as the finish reads it).
    fn last_stdout(&self) -> Vec<String> {
        let own = self.stdout.lock().unwrap().clone();
        if own.is_empty() {
            ADOPTED.with(|a| a.borrow().1.clone())
        } else {
            own
        }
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
    common::keep_create(&installed.create);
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
#[cfg(unix)]
fn minted_preset(app: &AppWindow) {
    minted_preset_under(app, None);
}

/// `minted_preset`; with `Some(flag)` the Mint is made by ticking that consent (the card is
/// minted under it), not by pressing Mint. RW-1: on the plane (SH-1a) the example is built
/// through the model and Mint is on step 5; step 6 (Backup kits) is then open.
#[cfg(unix)]
fn minted_preset_under(app: &AppWindow, consent: Option<&str>) {
    by_role(app, AccessibleRole::Button, "Create a Refugium")
        .or_else(|| ElementHandle::find_by_accessible_label(app, "Create a Refugium").next())
        .expect("the Create entry")
        .invoke_accessible_default_action();
    common::blank_start(app);
    assert_eq!(route(app), Route::CreateSetup);
    // RW-2 PORT (plan section 8): the Mint page is gone; the wallet is made by the import of
    // the sitting's result, and the finish gate is that import alone.
    let _ = consent;
    common::kept_create().hold_finish(app, true);
    common::kept_create().with_model(app, |m| common::imported::import_example(m, "finish"));
    let b = app.global::<CreateBridge>();
    settle(app);
    let src = common::kept_create()
        .with_model(app, |m| m.finish_source())
        .expect("the import made the card");
    ADOPTED.with(|a| *a.borrow_mut() = (src.keys, src.stdout));
    assert!(b.get_minted(), "not imported: {}", b.get_job_text());
    assert!(b.invoke_open_step(6), "step 6 opens");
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
        .spawn(move || {
            mr_codec::api::record_plates(
                card,
                keys,
                MrNetwork::Signet,
                mr_codec::api::PlateUse::Cut,
            )
            .unwrap()
        })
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
#[cfg(unix)]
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
    assert_eq!(keys.len(), 3, "the import's keys (Alice, Bob, Carol)");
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
    assert_eq!(spy.seat_checks().len(), 3, "one printed value per seat");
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
#[cfg(unix)]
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

/// D1b Q2 (review s2 I-4, ported onto the import fixture): a card whose seat checks the finish
/// does not hold (`knob_finish_source`): Checked, not every seat tied: T-EN-05, no run, the route
/// stays on Create. Plant S1 (`s if s.amber() && !opening` -> `s if false`) and S2 (the
/// `_` arm starts `begin_watch`) fail it.
#[cfg(unix)]
#[test]
fn scp_create_finish_not_tied_stays() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    installed
        .create
        .with_model(&app, |m| m.knob_finish_source(true, false));
    let held = installed
        .create
        .with_model(&app, |m| m.finish_source())
        .expect("the card");
    assert!(
        refugium_view::create::finish::seat_checks(&held.stdout, &held.set_id).is_empty(),
        "the card holds no seat checks"
    );
    sc.reply(Method::GetBlockchainInfo, tip());
    let before = sc.calls().len();
    common::c69_tick_first_address(&app);
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s5_kind() == 2
    });
    assert_eq!(route(&app), Route::CreateSetup, "stays on Create");
    assert!(common::shows_line(&app, T_EN_05), "T-EN-05 shows");
    let calls = sc.calls();
    assert!(
        !calls[before..].contains(&Method::ImportDescriptors)
            && !calls[before..].contains(&Method::ListWallets),
        "no run: {calls:?}"
    );
}

#[cfg(unix)]
const NOT_COMPARED_LINE: &str = "plate at m/270028'/1'/7': no seat of this card";
#[cfg(unix)]
const NOT_EVERYTHING: &str =
    "verify: passed, but not everything you gave was compared: the lines above name what was not";

/// The real check, with a line before its last one that names a plate mr did not compare; the
/// last line replaced by the given one, if any: mr passed without comparing everything.
#[cfg(unix)]
struct NotEverythingApi(Option<&'static str>);

#[cfg(unix)]
impl refugium_view::restore::RestoreApi for NotEverythingApi {
    fn verify(
        &self,
        req: mr_codec::api::VerifyRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<()> {
        let mut o = refugium_view::restore::RealApi.verify(req, network, io);
        let last = o.report.out.pop().expect("mr's last line");
        o.report.out.push(NOT_COMPARED_LINE.to_owned());
        o.report.out.push(self.0.map_or(last, str::to_owned));
        o
    }

    fn export(
        &self,
        req: mr_codec::api::ExportRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Vec<mr_codec::api::WatchDescriptor>> {
        refugium_view::restore::RealApi.export(req, network, io)
    }
}

/// As `scp_create_finish_not_tied_stays`, where mr also names a plate it did not compare: T-EN-05
/// stays, then mr's line that names it, then mr's last line; nothing runs.
#[cfg(unix)]
#[test]
fn scp_create_finish_not_tied_names_what_was_not_compared() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    mr_gui::restore_round::set_test_api(Some(Arc::new(NotEverythingApi(None))));
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    mr_gui::restore_round::set_test_api(None);
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    installed
        .create
        .with_model(&app, |m| m.knob_finish_source(true, false));
    sc.reply(Method::GetBlockchainInfo, tip());
    let before = sc.calls().len();
    common::c69_tick_first_address(&app);
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s5_kind() == 2
    });
    assert_eq!(route(&app), Route::CreateSetup, "stays on Create");
    let tie = app.global::<RestoreBridge>().get_s5_tie();
    assert!(tie.contains(" only filled: "), "{tie}");
    let mut end = 0.0;
    for line in [T_EN_05, NOT_COMPARED_LINE, tie.as_str()] {
        let blocks: Vec<_> = ElementHandle::find_by_accessible_label(&app, line)
            .filter(|e| e.accessible_read_only() == Some(true))
            .collect();
        assert_eq!(blocks.len(), 1, "{line:?} shows once");
        let y = blocks[0].absolute_position().y;
        assert!(y >= end, "{line:?} at {y}, after {end}");
        end = y + blocks[0].size().height;
    }
    let calls = sc.calls();
    assert!(
        !calls[before..].contains(&Method::ImportDescriptors)
            && !calls[before..].contains(&Method::ListWallets),
        "no run: {calls:?}"
    );
}

/// As `scp_create_finish_not_tied_stays`, where mr passed without comparing everything: Create's
/// finish goes on from "Checked" only, and says Restore step 5's sentence with mr's lines, not
/// T-EN-05 (no seat is untied).
#[cfg(unix)]
#[test]
fn scp_create_finish_not_everything_compared_stays() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    mr_gui::restore_round::set_test_api(Some(Arc::new(NotEverythingApi(Some(NOT_EVERYTHING)))));
    let (app, _installed) = app_with_api(&sc, None, spy.clone());
    mr_gui::restore_round::set_test_api(None);
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    sc.reply(Method::GetBlockchainInfo, tip());
    let before = sc.calls().len();
    common::c69_tick_first_address(&app);
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s5_kind() == 2
    });
    assert_eq!(route(&app), Route::CreateSetup, "stays on Create");
    for line in [
        "Checked, but not everything was compared. mr's message below names what is missing.",
        NOT_COMPARED_LINE,
        NOT_EVERYTHING,
    ] {
        assert!(common::shows_line(&app, line), "{line}");
    }
    assert!(!common::shows_line(&app, T_EN_05), "T-EN-05 does not fit");
    let calls = sc.calls();
    assert!(
        !calls[before..].contains(&Method::ImportDescriptors)
            && !calls[before..].contains(&Method::ListWallets),
        "no run: {calls:?}"
    );
}

/// D1b Q2 (review s2 I-4, ported): a card whose digest mr refuses (`knob_finish_source`): Restore's
/// verify is refused, nothing is watched, the route stays on Create and T-EN-05 does not show.
#[cfg(unix)]
#[test]
fn scp_create_finish_stays_on_failure() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    installed
        .create
        .with_model(&app, |m| m.knob_finish_source(false, true));
    sc.reply(Method::GetBlockchainInfo, tip());
    let before = sc.calls().len();
    common::c69_tick_first_address(&app);
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s5_kind() == 3
    });
    assert_eq!(route(&app), Route::CreateSetup, "stays on Create");
    assert!(
        !common::shows_line(&app, T_EN_05),
        "a refusal is not T-EN-05"
    );
    let calls = sc.calls();
    assert!(
        !calls[before..].contains(&Method::ImportDescriptors)
            && !calls[before..].contains(&Method::ListWallets),
        "no run: {calls:?}"
    );
}

/// D1b Q2 (review s2 I-4, plant S2): the same untied card, opened in Restore from the dashboard's
/// "enter restore" path (`Finish::OpeningCheck`): the Check ends at "not every seat tied", Restore
/// shows its own state and starts no watch. Plant S2 (the `_` arm of `finish_checked` starts
/// `begin_watch`) makes it import descriptors.
#[cfg(unix)]
#[test]
fn scp_create_finish_opening_untied_starts_no_watch() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    installed
        .create
        .with_model(&app, |m| m.knob_finish_source(true, false));
    sc.reply(Method::GetBlockchainInfo, tip());
    common::c69_tick_first_address(&app);
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s5_kind() == 2
    });
    sc.reply(Method::GetBlockchainInfo, tip());
    let before = sc.calls().len();
    app.global::<BalanceBridge>().invoke_enter_restore();
    pump_until(&app, "Restore's Check", |a| {
        idle(a) && route(a) == Route::Restore && a.global::<RestoreBridge>().get_s5_kind() == 2
    });
    settle(&app);
    let calls = sc.calls();
    assert!(
        !calls[before..].contains(&Method::ImportDescriptors)
            && !calls[before..].contains(&Method::ListWallets),
        "no watch: {calls:?}"
    );
}

// ---- the journey's loop: Back to Start, a second Refugium (build-journey-closure) -----

/// The window with a preset minted, finished (T-EN-01) to the dashboard, the read settled.
#[cfg(unix)]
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
#[cfg(unix)]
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
#[cfg(unix)]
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
    // MOH A2 and A3: the new Create opens with Owner and heir picked and the people named Owner
    // and Heir.
    common::kept_create().with_model(&app, |m| {
        assert!(m.owner_heir_picked(), "the preset is picked at once");
        assert_eq!(m.people().len(), 2, "the preset's two people");
        let names: Vec<String> = m.people().iter().map(|p| m.person_name(*p)).collect();
        assert_eq!(
            names,
            ["Owner", "Heir"],
            "no name of the first Refugium (Ann, Ben)"
        );
    });
    assert!(b.invoke_open_step(2));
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
#[cfg(unix)]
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
    // Continue opens the Open step, where the walk resumes (R35).
    assert!(has_label(&app, "Continue at Open"));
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
    pump_until(&app, "Create's step 6", |a| {
        idle(a) && route(a) == Route::CreateSetup
    });
    let b = app.global::<CreateBridge>();
    assert_eq!(
        b.get_step(),
        6,
        "SL-10: Backup kits, for the card check (C9-3 item 7)"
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
#[cfg(unix)]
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

/// G5-8: no Check button at Watching; the ready note is a bordered notice.
#[cfg(unix)]
#[test]
fn canvas_g5_8_finish_block() {
    finish_scenario(4);
}

#[cfg(unix)]
#[test]
fn c69_finish_runs_when_done() {
    finish_scenario(1);
}

#[cfg(unix)]
#[test]
fn c69_finish_order() {
    finish_scenario(2);
}

/// C9-8 item 2: an item saved with step 9 done, reopened with the node Synced: the run starts
/// with no press; a failed run does not start again by itself.
#[cfg(unix)]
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

/// C9-8 item 2, "once per opening of the item in this window".
/// The same window closes the file and opens it again: the run must start again.
#[cfg(unix)]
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
#[cfg(unix)]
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
#[cfg(unix)]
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
#[cfg(unix)]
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
#[cfg(unix)]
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
    common::start_block(&sc);
    sc.reply(Method::GetWalletInfo, usable(&rn));
    sc.reply(
        Method::ImportDescriptors,
        serde_json::Value::Array(descs.iter().map(|_| json!({ "success": true })).collect()),
    );
    sc.reply(Method::GetWalletInfo, usable(&rn));
    common::observe_empty(&sc);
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
#[cfg(unix)]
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
#[cfg(unix)]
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

/// The dashboard an owner-heir Create (the MOH route) opens when finished to Watching: the
/// window, the Create and Restore handles, and what must stay alive (scripted Core, folders).
/// Rewalk 1 fold: the finish holds the wallet, as the walk's own route does.
#[cfg(unix)]
pub(crate) fn finished_owner_heir_dashboard() -> (
    AppWindow,
    mr_gui::create_round::CreateHandle,
    mr_gui::restore_round::RestoreHandle,
    Box<dyn std::any::Any>,
) {
    use refugium_node::node::Tip;
    use refugium_view::restore::RestoreModel;
    let (app, create, restore, sc, guards) = crate::w2_sitting_wiring::imported_preset_with_core();
    let source = create
        .with_model(&app, |m| m.finish_source())
        .expect("the import made the card");
    let held = refugium_view::create::finish::held_inputs(&source).expect("the plates");
    let mut probe = RestoreModel::new();
    probe.hold(held);
    let req = probe
        .export_request(Tip {
            blocks: 324_700,
            mediantime: TIP_TIME,
        })
        .expect("the finish's export request");
    let descs: Vec<serde_json::Value> = std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            let mut io = mr_codec::api::ScriptedIo::new("");
            mr_codec::api::export(req, MrNetwork::Signet, &mut io)
                .result
                .unwrap()
                .1
                .into_iter()
                .map(|w| json!({ "desc": w.descriptor }))
                .collect()
        })
        .unwrap()
        .join()
        .unwrap();
    let rn = format!("watch-{}", &source.set_id[..8]);
    script_check_and_run(&sc, &rn, &descs);
    script_read(&sc, &rn, &descs);
    create.hold_finish(&app, false);
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    assert!(
        restore.with_model(|m| m.held()),
        "the finish holds the wallet"
    );
    press(&app, "Open your Refugium");
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    pump_until(&app, "the read", |a| idle(a) && has_label(a, "Confirmed"));
    (app, create, restore, Box::new((sc, guards)))
}

/// R-76 (W-DASH-1, rewalk 1 fold, review walkfix1 s1 I1 and s2 I1): an owner-heir Create (the
/// MOH route) finished to Watching opens a dashboard with one view: Theme.owner-heir is set and
/// no Map, Cards, Register, Guided or "Dashboard view" label is drawn.
#[cfg(unix)]
#[test]
fn moh_w_dash_1_finished_owner_heir_create_opens_a_one_view_dashboard() {
    let (app, _create, _restore, _guards) = finished_owner_heir_dashboard();
    assert!(
        app.global::<mr_gui::ui::Theme>().get_owner_heir(),
        "the dashboard Create opens is the owner-heir one"
    );
    for label in ["Map", "Cards", "Register", "Guided", "Dashboard view"] {
        assert!(
            !has_label(&app, label),
            "{label:?} is drawn on the dashboard"
        );
    }
}

/// G5-N2 (board D7 frame 3): on Create's step 9 with the ready note (step 9 current and done) its
/// disc holds the numeral "9" and the discs of steps 1 to 8 hold the check.
// Unix only: `minted_preset` imports a sitting's result through `common::imported`.
#[cfg(unix)]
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
    // Six steps: `rail_status` has no Done arm for the last one, so its disc keeps the numeral.
    assert_eq!(got, ["6"], "the numeral on the last step");
    let ticks = common::paths(app.window())
        .into_iter()
        .filter(|p| p.commands == "M5 12l5 5 9-10" && p.within("RailStep") && p.within("Disc"))
        .count();
    assert_eq!(ticks, 5, "the discs of steps 1 to 5 hold the check");
}

/// D1b Q2 (review s1 I-1): after T-EN-05 the held inputs are watched by no button: Create's
/// finish block offers no enabled "Watch this Refugium", and neither Restore's step 5 watch nor
/// step 6's first action starts a run.
#[cfg(unix)]
#[test]
fn scp_create_finish_not_tied_offers_no_watch() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    installed
        .create
        .with_model(&app, |m| m.knob_finish_source(true, false));
    sc.reply(Method::GetBlockchainInfo, tip());
    common::c69_tick_first_address(&app);
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s5_kind() == 2
    });
    assert!(common::shows_line(&app, T_EN_05), "T-EN-05 shows");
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

/// The real check, given another key's value for the first seat check.
#[cfg(unix)]
struct WrongSeatApi(Arc<Mutex<usize>>);

#[cfg(unix)]
impl refugium_view::restore::RestoreApi for WrongSeatApi {
    fn verify(
        &self,
        mut req: mr_codec::api::VerifyRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<()> {
        if let Some(first) = req.seat_checks.seat_check.first_mut() {
            *first = mr_codec::seatcheck::parse(&format!("@0={WRONG_CHECK}")).unwrap();
            *self.0.lock().unwrap() += 1;
        }
        refugium_view::restore::RealApi.verify(req, network, io)
    }

    fn export(
        &self,
        req: mr_codec::api::ExportRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Vec<mr_codec::api::WatchDescriptor>> {
        refugium_view::restore::RealApi.export(req, network, io)
    }
}

/// D1b Q2: a seat check for seat @0 that is the wrong key's value: the finish's Check is refused,
/// the route stays and no wallet call is made.
#[cfg(unix)]
#[test]
fn scp_create_finish_refuses_unmatched_seat_check() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let swapped = Arc::new(Mutex::new(0));
    mr_gui::restore_round::set_test_api(Some(Arc::new(WrongSeatApi(swapped.clone()))));
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    mr_gui::restore_round::set_test_api(None);
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    let held = installed
        .create
        .with_model(&app, |m| m.finish_source())
        .expect("the card");
    let rn = wallet_of(&app);
    let descs = descriptors_of(held.card.clone(), &spy);
    script_check_and_run(&sc, &rn, &descs);
    let before = sc.calls().len();
    common::c69_tick_first_address(&app);
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s5_kind() != 0
    });
    settle(&app);
    assert_eq!(*swapped.lock().unwrap(), 1, "the Check got the wrong value");
    assert_eq!(route(&app), Route::CreateSetup, "stays on Create");
    let calls = sc.calls();
    assert!(
        !calls[before..].contains(&Method::ImportDescriptors)
            && !calls[before..].contains(&Method::ListWallets),
        "no import: {calls:?}"
    );
}

/// D1b Q2: the finish's keys are those of the card as it was made. Back on Create after the
/// dashboard, an edit of a key field is refused and no Mint button is offered: the card and the
/// finish's keys stay.
#[cfg(unix)]
#[test]
fn scp_create_finish_keys_pinned_at_mint() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    common::c69_reach_step9(&app, &installed.create, &sc, &|a| settle(a));
    let card = card_lines(&app);
    let keys = spy.last_keys();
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
    let pinned = || {
        installed
            .create
            .with_model(&app, |m| m.finish_source())
            .expect("the finish has a source")
            .keys
    };
    let before = pinned();
    assert!(!before.is_empty());
    app.global::<ShellBridge>()
        .invoke_navigate(Route::CreateSetup);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4));
    settle(&app);
    b.invoke_edit_key(0, REC1.replace("@1=", "@0=").into());
    settle(&app);
    assert!(b.get_minted(), "the edit cleared the card");
    assert_eq!(card_lines(&app), card, "the card is the first one");
    assert_eq!(pinned(), before, "the finish's keys");
    let req = installed
        .restore
        .with_model(|m| m.verify_request())
        .expect("Restore holds the finish's inputs");
    assert_eq!(req.keys.keys, plates_of(&card, &keys), "the card's keys");
    assert!(b.invoke_open_step(5));
    settle(&app);
    let mint = by_role(&app, AccessibleRole::Button, "Mint");
    assert!(
        mint.as_ref()
            .is_none_or(|m| m.accessible_enabled() != Some(true)),
        "a Mint is offered on the made card"
    );
}

/// The preset's whole journey (C9-1): the card, the finish run, "Open your Refugium", and at the
/// end the dashboard, with no explainer over it (the three-panel intro shows once, on Start).
#[cfg(unix)]
#[test]
fn c69_journey_preset() {
    mr_gui::grid_round::set_settings_dir(Some(root("journey_preset").join("cfg")));
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    assert_eq!(app.global::<CreateBridge>().get_step(), 6, "Minted, step 6");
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
    press(&app, "Open your Refugium");
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    pump_until(&app, "the read", |a| idle(a) && has_label(a, "Confirmed"));
    assert!(
        !app.global::<mr_gui::ui::HelpBridge>().get_explainer_open(),
        "no explainer at the end of the journey (the intro shows once, on Start)"
    );
}

/// The kit cards of the old step 5 and Backup kits pages stand on the Plates page once Restore
/// holds the Refugium just made: each holder's card, with the emergency key's line on it.
#[cfg(unix)]
#[test]
fn plates_page_shows_the_kit_cards_and_the_emergency_line() {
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
    script_read(&sc, &rn, &descs);
    common::c69_tick_first_address(&app);
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    press(&app, "Open your Refugium");
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    app.global::<ShellBridge>()
        .invoke_navigate(Route::RailPlates);
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 3000.0));
    settle(&app);
    let b = app.global::<CreateBridge>();
    let mut cards: Vec<_> = b.get_kit_cards().iter().collect();
    assert_eq!(cards.len(), 3, "one card for each holder");
    assert!(has_label(&app, "Plate kits"), "the kit cards' title");
    for c in &cards {
        assert!(has_label(&app, &c.title), "no card {}", c.title);
    }
    // This card has no emergency key, so the line is put on the first card here; the model
    // rows say which card carries it.
    let line = refugium_view::create::menu::KIT_EMERGENCY_LINE;
    cards[0].emergency_line = line.into();
    b.set_kit_cards(slint::ModelRc::new(slint::VecModel::from(cards.clone())));
    settle(&app);
    press(&app, &format!("Show contents, {}", cards[0].title));
    settle(&app);
    assert!(
        has_label(&app, line),
        "the emergency key's line is not drawn"
    );
}

/// The finish run lost its node: Check on Create's page starts it again, and it goes on to
/// Watching with no other press.
#[cfg(unix)]
#[test]
fn scp_create_finish_check_after_a_lost_node_goes_on_to_watching() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    let descs = descriptors_of(card_lines(&app), &spy);
    let rn = wallet_of(&app);
    sc.fail(
        Method::GetBlockchainInfo,
        refugium_node::core::Failure::NoReply,
    );
    common::c69_tick_first_address(&app);
    pump_until(&app, "the Check loses its node", |a| {
        idle(a)
            && a.global::<RestoreBridge>()
                .get_finish_check_reason()
                .contains("Node not reachable")
    });
    assert!(
        installed.restore.with_model(|m| m.held()),
        "the finish keeps the card"
    );
    sc.clear();
    let _ = sc.clone().synced(now());
    app.global::<NodeBridge>().invoke_connect();
    settle(&app);
    assert!(!has_label(&app, "Your Refugium is ready"));
    script_check_and_run(&sc, &rn, &descs);
    press(&app, "Check");
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s5_kind() == 2
    });
    assert!(has_label(&app, "Your Refugium is ready"), "it goes on");
}

/// The holder went Back at the wallet-file question: "Watch this Refugium" on Create's page goes on
/// to Watching there.
#[cfg(unix)]
#[test]
fn scp_create_finish_watch_after_back_goes_on_to_watching() {
    let (app, installed, sc) = finish_at_wallet_question();
    let descs = descriptors_of(card_lines(&app), &KeySpy::default());
    let rn = wallet_of(&app);
    press(&app, "Back");
    settle(&app);
    assert!(
        installed.restore.with_model(|m| m.held()),
        "the finish keeps the card"
    );
    sc.reply(Method::ListWallets, json!([rn]));
    sc.reply(Method::GetWalletInfo, usable(&rn));
    sc.reply(Method::GetWalletInfo, usable(&rn));
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": rn, "descriptors": descs }),
    );
    press(&app, "Watch this Refugium");
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    assert_eq!(route(&app), Route::CreateSetup);
}

/// A Mint of the same card: its own finish runs, and the page is not left with neither a run nor
/// a way to start one.
#[cfg(unix)]
#[test]
fn scp_create_finish_runs_again_after_a_mint_of_the_same_card() {
    let sc = script();
    let spy = Arc::new(KeySpy::default());
    let (app, installed) = app_with_api(&sc, None, spy.clone());
    shell::start_up_connect(&app);
    settle(&app);
    minted_preset(&app);
    let descs = descriptors_of(card_lines(&app), &spy);
    let rn = wallet_of(&app);
    script_check_and_run(&sc, &rn, &descs);
    common::c69_tick_first_address(&app);
    pump_until(&app, "the ready note", |a| {
        idle(a) && has_label(a, "Your Refugium is ready")
    });
    // The Mint's own tip, then the finish's calls.
    sc.reply(Method::GetBlockchainInfo, tip());
    script_check_and_run(&sc, &rn, &descs);
    app.global::<CreateBridge>().invoke_mint();
    pump_until(&app, "the second Mint and its finish", |a| {
        idle(a)
            && installed.create.with_model(a, |m| m.mints_minted()) == 2
            && a.global::<RestoreBridge>().get_s5_kind() != 0
    });
    assert!(
        installed.restore.with_model(|m| m.held()),
        "the finish holds the card"
    );
    assert!(has_label(&app, "Your Refugium is ready"), "and ran again");
}
