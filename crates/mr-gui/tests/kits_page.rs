//! The Kits page in the window (`design/SPEC_kits_slice1_v0_1.md` 5 and 6, plan PR2).
//! Signet test keys only.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::kits_round::KitsHandle;
use mr_gui::picker::{PickReply, Picker};
use mr_gui::shell;
use mr_gui::ui::{
    AppWindow, DashboardBridge, KitsBridge, NodeBridge, RoundBridge, Route, SaveLoadBridge,
    ShellBridge,
};
use refugium_node::core::{Failure, Method};
use refugium_node::fake::{Event, ScriptedCore};
use refugium_view::fixtures;
use refugium_view::saveload::format::Record;
use serde_json::json;
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, Model};

use crate::common::{self, has_label, press_id};
use crate::kits_support::{self as support, FaultOps};

const SEED_RULE: &str = "This looks like seed words. Refugium Wallet never takes cold seeds here. If these are the words of one of your cold seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual).";
/// The BIP-39 test phrase of zero entropy, and an ms1 line of the same kind.
const WORDS_12: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const MS1: &str = "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw";
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

// ---- the window ------------------------------------------------------------

fn init() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_mock_time);
}

fn script() -> ScriptedCore {
    let now = now();
    let sc = ScriptedCore::new().synced(now);
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now,
            "mediantime": now - 600, "initialblockdownload": false, "pruned": false,
        }),
    );
    sc
}

/// The choosers: each takes the next answer and keeps the window's title.
#[derive(Default)]
struct Answers {
    next: RefCell<Vec<Option<PathBuf>>>,
    titles: RefCell<Vec<String>>,
    /// While set, a chooser stays open until [`release`].
    hold: Cell<bool>,
    held: RefCell<Vec<(PickReply, Option<PathBuf>)>>,
}

impl Answers {
    fn answer(&self, reply: PickReply) {
        let mut next = self.next.borrow_mut();
        let a = if next.is_empty() {
            None
        } else {
            next.remove(0)
        };
        if self.hold.get() {
            self.held.borrow_mut().push((reply, a));
        } else {
            reply(a);
        }
    }
}

/// The open choosers answer now.
fn release(w: &Win) {
    let held: Vec<_> = w.picks.held.borrow_mut().drain(..).collect();
    for (reply, a) in held {
        reply(a);
    }
    settle(&w.app);
}

struct Stub(Rc<Answers>);

impl Picker for Stub {
    fn pick_folder(&self, _start: Option<&Path>, reply: PickReply) {
        self.0.answer(reply);
    }
    fn pick_file(&self, _start: Option<&Path>, reply: PickReply) {
        self.0.answer(reply);
    }
    fn folder_titled(&self, title: &str, _start: Option<&Path>, reply: PickReply) {
        self.0.titles.borrow_mut().push(title.to_owned());
        self.0.answer(reply);
    }
    fn file_titled(&self, title: &str, _start: Option<&Path>, reply: PickReply) {
        self.0.titles.borrow_mut().push(title.to_owned());
        self.0.answer(reply);
    }
}

struct Win {
    app: AppWindow,
    kits: KitsHandle,
    picks: Rc<Answers>,
    ops: Arc<FaultOps>,
    dir: PathBuf,
}

impl Drop for Win {
    fn drop(&mut self) {
        let _ = self.app.hide();
    }
}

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

fn settle(app: &AppWindow) {
    // The testing backend runs no change handler by itself.
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(1));
    pump_until(app, "a job did not end", |a| {
        !a.global::<NodeBridge>().get_job_running()
            && a.global::<RoundBridge>().get_mr_running() == 0
            && !a.global::<SaveLoadBridge>().get_running()
    });
}

/// The window, switch on, over a save file in `name`'s folder that holds `records`.
fn window(name: &str, records: Vec<Record>) -> Win {
    window_of(name, records, false)
}

/// [`window`]; `two`: the file holds a second item.
fn window_of(name: &str, records: Vec<Record>, two: bool) -> Win {
    window_with(name, records, two, script())
}

/// [`window_of`] on the node `sc`.
fn window_with(name: &str, records: Vec<Record>, two: bool, sc: ScriptedCore) -> Win {
    window_switched(name, records, two, sc, Some(true))
}

/// [`window_with`] with the Kits switch set as given; `None` leaves it as the program ships it.
fn window_switched(
    name: &str,
    records: Vec<Record>,
    two: bool,
    sc: ScriptedCore,
    switch: Option<bool>,
) -> Win {
    init();
    let dir = support::scratch(name);
    let ops = support::ops();
    let svc = support::services(ops.clone());
    let mut file = support::new_file(&svc, &dir, records);
    if two {
        file.add_item(support::SETUP, &support::setup()).unwrap();
    }
    file.close();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let installed = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    );
    installed.create.set_services(svc);
    let kits = installed.kits.clone().expect("the kits seams");
    let picks = Rc::new(Answers::default());
    kits.set_picker(Rc::new(Stub(picks.clone())));
    common::keep_create(&installed.create);
    std::mem::forget(installed);
    app.show().unwrap();
    if let Some(on) = switch {
        kits.set_switch(&app, on);
    }
    shell::start_up_connect(&app);
    settle(&app);
    Win {
        app,
        kits,
        picks,
        ops,
        dir,
    }
}

/// Open the window's file through "Open saved work".
fn open_file(w: &Win) {
    open_path(w, &w.dir.join("w.dat"));
}

/// [`open_file`] of the save file at `path`.
fn open_path(w: &Win, path: &Path) {
    press(w, "Open saved work");
    field(w, "Open from").set_accessible_value(path.display().to_string());
    field(w, "Password, hidden").set_accessible_value("pw");
    press_id(&w.app, "SlOpenDialog::open-button");
    settle(&w.app);
}

/// The rail's Plates page.
fn plates_page(w: &Win) {
    w.app
        .global::<ShellBridge>()
        .invoke_navigate(Route::RailPlates);
    settle(&w.app);
}

/// The window with the file open and the Kits page showing.
fn kits_page(name: &str, records: Vec<Record>) -> Win {
    let w = window(name, records);
    open_file(&w);
    plates_page(&w);
    assert!(
        has_button(&w, "Kits"),
        "no Kits button: route {:?}, shown {}",
        route(&w),
        w.app.global::<KitsBridge>().get_show_button()
    );
    press(&w, "Kits");
    settle(&w.app);
    assert_eq!(route(&w), Route::RailKits);
    w
}

fn route(w: &Win) -> Route {
    w.app.global::<ShellBridge>().get_route()
}

fn by_role(w: &Win, role: AccessibleRole, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(&w.app, label)
        .find(|e| e.accessible_role() == Some(role))
}

fn has_button(w: &Win, label: &str) -> bool {
    by_role(w, AccessibleRole::Button, label).is_some()
}

fn press(w: &Win, label: &str) {
    by_role(w, AccessibleRole::Button, label)
        .unwrap_or_else(|| panic!("no button {label:?}\n{}", page(w)))
        .invoke_accessible_default_action();
    settle(&w.app);
}

fn field(w: &Win, label: &str) -> ElementHandle {
    by_role(w, AccessibleRole::TextInput, label)
        .unwrap_or_else(|| panic!("no field {label:?}\n{}", page(w)))
}

fn value(w: &Win, label: &str) -> String {
    field(w, label)
        .accessible_value()
        .unwrap_or_default()
        .to_string()
}

fn type_in(w: &Win, label: &str, text: &str) {
    field(w, label).set_accessible_value(text.to_owned());
    settle(&w.app);
}

/// Click into the field and press Enter.
fn enter_in(w: &Win, label: &str) {
    let e = field(w, label);
    let (p, s) = (e.absolute_position(), e.size());
    let at = slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0);
    w.app.window().dispatch_event(WindowEvent::PointerPressed {
        position: at,
        button: PointerEventButton::Left,
    });
    w.app.window().dispatch_event(WindowEvent::PointerReleased {
        position: at,
        button: PointerEventButton::Left,
    });
    common::enter(w.app.window());
    settle(&w.app);
}

/// Every row of the page, one line each.
fn page(w: &Win) -> String {
    w.app
        .global::<KitsBridge>()
        .get_rows()
        .iter()
        .map(|r| format!("{} {} [{}] {}", r.kind, r.text, r.value, r.note))
        .collect::<Vec<_>>()
        .join("\n")
}

fn shows(w: &Win, text: &str) -> bool {
    w.app
        .global::<KitsBridge>()
        .get_rows()
        .iter()
        .any(|r| r.text.as_str() == text)
}

/// Close the window (releases the file's lock) and read the item's records from disk.
fn on_disk(w: &Win) -> Vec<Record> {
    w.app.window().dispatch_event(WindowEvent::CloseRequested);
    settle(&w.app);
    pump_until(&w.app, "the window stays open", |a| {
        !a.window().is_visible()
    });
    let svc = support::services(w.ops.clone());
    w.ops.full.store(false, Ordering::SeqCst);
    support::on_disk(&svc, &w.dir).records
}

fn name_label(letter: char) -> String {
    refugium_view::app::kits_words::KP_04.replace("<L>", &letter.to_string())
}

// ---- the rows --------------------------------------------------------------

/// Press the row `id` as the holder does: the button it shows.
fn press_row(w: &Win, id: &str) {
    let label = row(w, id);
    let label = if label.note.is_empty() {
        label.text
    } else {
        label.note
    };
    press(w, &label);
}

fn row(w: &Win, id: &str) -> mr_gui::ui::KitsRow {
    w.app
        .global::<KitsBridge>()
        .get_rows()
        .iter()
        .find(|r| r.id.as_str() == id)
        .unwrap_or_else(|| panic!("no row {id:?}\n{}", page(w)))
}

fn has_row(w: &Win, id: &str) -> bool {
    w.app
        .global::<KitsBridge>()
        .get_rows()
        .iter()
        .any(|r| r.id.as_str() == id)
}

/// The label of the field row `id`.
fn field_label(w: &Win, id: &str) -> String {
    row(w, id).text.to_string()
}

/// The save file's bytes: unchanged bytes are an unchanged record.
fn file_bytes(w: &Win) -> Vec<u8> {
    std::fs::read(w.dir.join("w.dat")).unwrap()
}

/// Open the person's page from the list.
fn open_person(w: &Win, name: &str) {
    if has_row(w, "list") {
        press_row(w, "list");
    }
    let tail = format!(", {name}");
    let button = w
        .app
        .global::<KitsBridge>()
        .get_rows()
        .iter()
        .find(|r| r.note.ends_with(&tail))
        .unwrap_or_else(|| panic!("no button for {name}\n{}", page(w)));
    press(w, &button.note);
}

/// Fay's page with her request saved: KP-10 and KP-11 answered. The request's path.
fn to_request(w: &Win) -> PathBuf {
    open_person(w, "fay");
    press_row(w, "box:1");
    press_row(w, "unsealed");
    w.picks.next.borrow_mut().push(Some(w.dir.clone()));
    press_row(w, "request");
    press_row(w, "req-no");
    std::fs::read_dir(&w.dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("refugium-kit-request")
        })
        .unwrap_or_else(|| panic!("no request file\n{}", page(w)))
}

/// Read a check file of Fay's seed, made with a passphrase; its code.
fn read_check(w: &Win, request: &Path) -> String {
    let mut check = support::check_file(&support::family_model(), request, 'E', 1);
    check.passphrase = mr_codec::sitting::kit_files::Passphrase::Typed;
    let text = check.to_text();
    let path = w.dir.join("check.txt");
    std::fs::write(&path, &text).unwrap();
    w.picks.next.borrow_mut().push(Some(path));
    press_row(w, "read");
    mr_codec::sitting::kit_files::check_code(text.as_bytes())
}

fn refuses(w: &Win, label: &str) {
    let words_6 = WORDS_12.split(' ').take(6).collect::<Vec<_>>().join(" ");
    let words_24 = [WORDS_12, WORDS_12].join(" ");
    let before = file_bytes(w);
    for seed in [MS1, &words_6, WORDS_12, &words_24] {
        type_in(w, label, seed);
        enter_in(w, label);
        assert_eq!(value(w, label), "", "{label}: {seed}");
        assert!(has_label(&w.app, SEED_RULE), "{label}: no rule for {seed}");
        type_in(w, label, "");
    }
    assert_eq!(file_bytes(w), before, "{label}: the record changed");
}

// ---- the rows --------------------------------------------------------------

#[test]
fn kits_field_refuses_seed() {
    // The names' fields (KP-04).
    let w = kits_page("refuses-seed", support::setup());
    for (_, letter, _) in support::FAMILY {
        refuses(&w, &name_label(letter));
    }
    drop(w);
    // The check code's field, then the ending's and KP-51's.
    let w = kits_page("refuses-seed-steps", support::family_setup());
    let request = to_request(&w);
    let code = read_check(&w, &request);
    refuses(&w, &field_label(&w, "code"));
    type_in(&w, &field_label(&w, "code"), &code);
    enter_in(&w, &field_label(&w, "code"));
    refuses(&w, &field_label(&w, "end"));
    refuses(&w, &field_label(&w, "arranged"));
}

// The texts of spec 9 (`words/kits_care.rs`): every constant has a row here.
const CARE_TEXTS: &[(&str, &str)] = &[
    (
        care::LW_61,
        "Nobody, you included, can move this money before {when}. Make new wallets without this seed now, so that the money can go there as soon as somebody can sign.",
    ),
    (
        care::LW_62,
        " Nobody, you included, can move the money in <w> before {when}.",
    ),
    (
        care::LW_63,
        "Make new wallets without this seed now. Then open <w> with a node connected: it says whether the coins can be moved yet. Move them as soon as they can.",
    ),
    (
        care::LW_65,
        " Only those whose way to spend is open now can sign. Open <w> with a node connected: its list says when each way opens. The \"Spend from\" lines on each person's page in Kits say whose way it is. Use the signing devices of those people.",
    ),
    (
        care::KP_57,
        "Plate <k> has not been checked. Everything in a kit must be right before you close it.",
    ),
    (
        care::KP_57_CARD,
        "Card <k> has not been checked. Everything in a kit must be right before you close it.",
    ),
    (
        care::KP_57_PAGE,
        "<name>'s page must be made before you pack.",
    ),
    (
        care::KP_57_PASSPHRASE,
        "You have not said yet how <name> will get the passphrase.",
    ),
    (
        care::KP_57_NO_OWNER,
        "This kit cannot be packed: the words on its bag name the owner, and nobody on this page is the owner.",
    ),
    (
        care::KIT_CHANGED,
        "This kit has changed since you started. Start again.",
    ),
    (
        care::KP_59_OTHER,
        "That is <name>'s plate of SEED <L2>. The plate of SEED <L> is needed now.",
    ),
    (
        care::KP_59_OTHER_LETTERS,
        "SEED <L2> is the title of another plate of <name>. The plate of SEED <L> is needed now.",
    ),
    (
        care::KP_58,
        "Now fetch <name>'s second seed plate. Leave it put away until this moment. Read its title from the steel and type it. If you cannot find it, choose the button. [I cannot find it]",
    ),
    (
        care::KP_58_PAPER,
        "Now fetch <name>'s second seed plate. Leave it put away until this moment. Read its title from the paper and type it. If you cannot find it, choose the button. [I cannot find it]",
    ),
    (
        care::KP_58A,
        "<other>'s seed plate has the same title. Did this one come out of the envelope marked <NAME>, SECRET? [Yes] [No, or not sure]",
    ),
    (
        care::KP_58B,
        "Do not pack it. On the offline computer run the kit sitting for <name> again, choose have, and type this plate as the second copy.",
    ),
    (
        care::KP_59,
        "That is not <name>'s seed plate. It should say SEED <L>: DEVICE.",
    ),
    (
        care::KP_58C,
        "<name> has two different seeds with the title SEED <L>. Are both plates in front of you, and are their words different? [Yes] [No, or not sure]",
    ),
    (
        care::KP_60,
        "Look in your backup box. Is a SEED <L> plate still there too? [Yes, two plates exist] [No, this is the only one]",
    ),
    (
        care::KP_60B,
        "Look in your backup box. More than one seed has the title SEED <L>, so compare the words. Is a plate with the same words as the plate you just read still there too? [Yes, two plates exist] [No, this is the only one]",
    ),
    (
        care::KP_60C,
        "Take the next SEED <L> plate of <name>, one whose words you have not looked for yet, and look in your backup box. Is a plate with the same words as that plate still there too? [Yes, two plates exist] [No, this is the only one]",
    ),
    (
        care::KP_60D,
        "Take <name>'s plate of <seed>: the one for which you typed a SEED <L> plate in the kit sitting, not a root plate. A SEED <L> plate for which you typed a root plate does not count here. If you cannot tell which plate that is, choose No. Look in your backup box. Is a plate with the same words as the plate you took still there too? [Yes, two plates exist] [No, or not sure]",
    ),
    (
        care::KP_60E,
        "Take a SEED <L> plate of <name> for which you typed a SEED <L> plate in the kit sitting, not a root plate, one whose words you have not looked for yet. A SEED <L> plate for which you typed a root plate does not count here. If you cannot tell which plates those are, choose No. Look in your backup box. Is a plate with the same words as the plate you took still there too? [Yes, two plates exist] [No, or not sure]",
    ),
    (
        care::KP_60F,
        "In the kit sittings of <name> you typed a root plate for more than one SEED <L>, and each may have no plate of its own in your box. Choose one of those whose root plate you have not looked for yet. Is that root plate still in your backup box? [Yes, it is there] [No]",
    ),
    (care::KP_61_OF, "<k> of the SEED <L> plates"),
    (
        care::KP_61_OF_ROOTED,
        "<k> of the SEED <L> plates for which you typed a root plate",
    ),
    (
        care::KP_61_OF_OWN,
        "<k> of the SEED <L> plates for which you typed no root plate",
    ),
    (
        care::KP_61_COMPARE,
        " Compare the words to find which your box has none for.",
    ),
    (
        care::KP_60A,
        "SEED <L> grows from a root plate and may have no plate of its own in your box. Is that root plate still in your backup box? [Yes, it is there] [No]",
    ),
    (
        care::KP_61,
        "Put it back in your backup box. <name>'s kit needs a second plate.",
    ),
    (
        care::KP_61_SEVERAL,
        "Put them back in your backup box. <name>'s kit needs a second plate of <seeds>.",
    ),
    (
        care::KP_62,
        "Put the plates, the cards and the page in a pouch. Outside, write only <NAME>. Pack one kit, close it, then start the next.",
    ),
    (
        care::KP_62_STICK,
        "Put the plates, the cards, the page and a USB stick that holds a copy of Refugium Wallet in a pouch. Outside, write only <NAME>. Pack one kit, close it, then start the next.",
    ),
    (care::KP_62_OWN, "Keep it in another place than your box."),
    (
        care::KP_62A,
        "Put every plate, every card and the page in one sealed bag, with a USB stick that holds a copy of Refugium Wallet. Outside, write only: <NAME>. Kit of <day>. Sealed by <owner>. If you find it open, tell <owner>. Type the number printed on the bag, or none:",
    ),
    (
        care::KP_62B,
        "Put the seed plate in its own envelope and keep it apart from the cards and the page: somebody who has both can try out passphrases.",
    ),
    (
        care::KP_62C,
        "Do not open the bag. Put the second seed plate, the page and a USB stick that holds a copy of Refugium Wallet in one envelope marked <NAME>, SECRET, and keep it with the bag. Type the number printed on the bag, or none:",
    ),
    (
        care::OLD_BAG_CARDS,
        "cards: sealed in the first sitting, not looked at since",
    ),
    (
        care::KP_63,
        "Tell <name> that you keep a plate of SEED <L> too. It is not on the page, so that a thief does not learn it.",
    ),
    (
        care::KP_64,
        "Give it to <name> in person. Before <name> leaves, let <name> open it and read you the title of plate <n>. Type it:",
    ),
    (
        care::KP_64A,
        "<other>'s seed plate has the same title. Let <name> read you whose kit the first line of the page names. Type that name:",
    ),
    (
        care::KP_65,
        "Read the name and the bag number back to each other. Do not open it. Type the bag number <name> reads to you:",
    ),
    (
        care::KP_65A,
        "Read the name on the bag back to each other. Do not open it. Type the name:",
    ),
    (
        care::KP_66,
        "The seal must be broken for this. The kit then needs a new bag. [Unpack] [Cancel]",
    ),
    (
        care::KP_90,
        "Is SEED <L> (<name>), or the root plate it grows from, in this box? [Its own plate] [Its root plate] [No]",
    ),
    (
        care::KP_90A,
        "Is the card with <name>'s key in this box? [Yes] [No]",
    ),
    (care::KP_67, "<name> holds this kit since <day>."),
    (
        care::KP_68,
        "That is not what is on this kit. Is this the right bag? Do not give it yet.",
    ),
    (
        care::KP_69,
        "Look at <name>'s seal. [It is closed] [It is open or gone]",
    ),
    (
        care::KP_69A,
        "Does <name> still have the kit? [Yes, it is there] [No, it is gone]",
    ),
    (
        care::KP_69_REST_SHORT,
        "<name> can spend from <w> alone when money has rested there for less than a day. If you do not want that yet, open <w> and choose Refresh the wait before then.",
    ),
    (
        care::KP_69_REST,
        "<name> can spend from <w> alone when money has rested there for <d1> days. If you do not want that yet, open <w> and choose Refresh the wait before then.",
    ),
    (
        care::KP_69_REST_DAYS,
        "<name> can spend from <w> alone when money has rested there for about <D> days. If you do not want that yet, open <w> and choose Refresh the wait before then.",
    ),
    (
        care::KP_69_MORE,
        "<w> needs more than one person to sign: ask each of <names of the people in such a path> whether they still can.",
    ),
    (
        care::KP_69_MORE_ONE,
        "<w> needs more than one person to sign: ask <name> whether they still can.",
    ),
    // Spec 10.
    (
        care::KP_70,
        "What happened to <name>'s kit? [It was lost or stolen, or I am not sure] [It was destroyed, and I am sure]",
    ),
    (
        care::KP_71,
        "Then make the same kit again. The cards and the page can be made here; the seed plate comes from your box.",
    ),
    (care::KP_72, "Someone may have <name>'s seed."),
    (
        care::KP_73,
        "You have no plate of SEED <L>, so this kit cannot be made again. If <name>'s signing device still works, move the coins now to new wallets.",
    ),
    (
        care::KP_74,
        "A new kit for these wallets would hold a seed that someone else may have. Make new wallets first.",
    ),
    (
        care::KP_75,
        "After the move, old kits can still open the old wallets. Keep plate 1 secret. If a new wallet uses the same seed, that plate still holds it. New kits are needed for: <names of every person but the owner>. Do not stop until they have them. [Make new wallets] [The coins are in new wallets]",
    ),
    (care::KP_76, "Someone may have copied this seed."),
    (
        care::KP_76A,
        "Did <name> open it, and is <name> sure that nobody else had plate 1? [Yes] [No, or not sure]",
    ),
    (
        care::KP_76A_SEVERAL,
        "Did <name> open it, and is <name> sure that nobody else had any of <name>'s seed plates? [Yes] [No, or not sure]",
    ),
    (
        care::KP_76B,
        "Then nothing is lost: <name> has only seen the wallets and balances. Take the kit back, check it and put it in a new bag.",
    ),
    (
        care::KP_77,
        "Get it back today. They may have copied the seed. With <name>'s seed, <other> can: <CV lines for both people's seats together, Now first>. Make new wallets without <name>'s seed and move the coins, even if you get the kit back.",
    ),
    (
        care::KP_80,
        "**Act today.** It can spend everything in <w>, alone, now. Move the coins at once.",
    ),
    (
        care::KP_81,
        "**Act today.** It can spend, alone, any money that has rested in <w> for <W> blocks (<d1> to <d2> days). At risk now: <amount>. Open <w> and choose Refresh the wait. Then make new wallets without this seed and move the coins.",
    ),
    (
        care::KP_82,
        "It cannot spend from <w> alone before block <H>, expected between <month year> and <month year>. Make new wallets without this seed and move the coins well before then.",
    ),
    (
        care::KP_82_NO_NODE,
        "No synced node is available, so this program cannot see whether that block has come.",
    ),
    (
        care::KP_84,
        "It cannot spend alone. With <k> more of <names> it can spend from <w>. Make new wallets without this seed and move the coins.",
    ),
    (
        care::KP_81_NO_NODE,
        "not known, because no synced node is available. Treat it as everything in <w>.",
    ),
    (
        care::KP_81_DAYS,
        "not known. Treat it as everything in <w>.",
    ),
    (care::KP_81_MORE, "More becomes at risk as it rests longer."),
    (
        care::KP_85,
        "Is every wallet of this Refugium empty, and is every payment out of them confirmed? Coins sent to an old address later can still be spent by old kits. Keep the old card. [Yes] [No]",
    ),
    (
        care::KP_85_NOT_SEEN,
        "This program cannot see the coins of this Refugium on this node yet, so nothing was saved. Go to the dashboard: it says what to do. When it shows the amounts, press The coins are in new wallets again.",
    ),
    (
        care::KP_85_UNCONFIRMED,
        "A payment out of these wallets is not confirmed yet, so nothing was saved. If it stays unconfirmed, check its status in the sending wallet before taking further action. When it is confirmed, press The coins are in new wallets again.",
    ),
    (
        care::KP_85_NO_ANSWER,
        "The node this program is set up with has not answered, so nothing was saved. Start it, press Connect on the Node screen, then press The coins are in new wallets again. If that node is gone for good: on the Node screen, type another file into Cookie file, then press Forget under each file in the list.",
    ),
    (care::KP_86, "<w> still holds <amount>. Move it first."),
    (
        care::KP_86_MINED,
        "Bitcoin Core also counts <amount> in newly mined coins that cannot be spent yet.",
    ),
    (
        care::DANGER_UNKNOWN,
        "**Act today.** This program cannot tell what the seed can do in <w>. Treat it as able to spend everything there now, and move the coins.",
    ),
    (
        care::KP_87,
        "The seeds of <names> may be in wrong hands too. The lines below count all of them together.",
    ),
    (
        care::KP_83,
        "<name> holds an old kit. It can still open the old wallets. Keep plate 1 secret. If a new wallet uses the same seed, that plate still holds it. Make the new kit on the new Refugium's Kits page.",
    ),
];

// The texts of the spec's section 7 that this page shows, copied from the spec's table by line.
const SPEC_TEXTS: &[(&str, &str)] = &[
    // Every constant of `words/kits.rs` has a row here: `kits_texts` reads the names.
    (
        words::KP_06,
        "The kits kept here belong to an earlier card of this Refugium. Start a new list for this card? The old list is then removed, but a kit marked lost and a seal found open stay, for everyone who has one of those seeds. [Start a new list] [Cancel]",
    ),
    (
        words::KP_06A,
        "The list of the earlier card says that <name>'s kit was lost, and nobody here fits that. If someone here has that seed now, open their kit, choose This kit is gone and answer It was lost or stolen, or I am not sure. Until then nothing here stops a new kit with it.",
    ),
    (
        words::KP_06B,
        "The list of the earlier card says that the seal of <name>'s kit was found open, and nobody here fits that. If someone here has that seed now, open their kit, choose This kit is gone and answer It was lost or stolen, or I am not sure. Until then nothing here stops a new kit with it.",
    ),
    (
        words::KP_07,
        "This list was kept by a newer Refugium Wallet. You can read it here. To change it, update this program.",
    ),
    (
        words::KP_09,
        "Your backup is what your box holds: every seed plate and the wallet card. Kits are optional.",
    ),
    // The notes of KP-94, KP-95 and KP-14.
    (
        words::KP_94_MANY,
        "You gave the name <name> to <n> seeds. Is this one person? [Yes, one person] [No, change a name]",
    ),
    (
        words::KP_95_MANY,
        "Then you cannot make another plate of SEED <L>: it is not here. If <name> loses it, you cannot replace it. <name>'s kit still needs its own plates of <SEED G>. [<name> has it] [Cancel]",
    ),
    (
        words::KP_14_TWO,
        "Leave the bag sealed: do not open it. SEED F and SEED G are in their own envelopes outside the bag. When the second plates are checked, put them and this page in one envelope marked <NAME>, SECRET, and keep that envelope with the bag, never in it.",
    ),
    // Spec 5.5.
    (words::STATE_OLD_KIT, "old kit"),
    (words::STATE_PACKED_NOT_GIVEN, "packed, not given"),
    (words::STATE_READY, "ready to pack"),
    (words::STATE_WAITING, "waiting for its seed plate"),
    (words::STATE_CARDS, "<n> of <N> cards checked"),
    (words::STATE_SEED_CHECKED, ", seed plate checked"),
    (words::STATE_NOT_STARTED, "not started"),
    (words::BUTTON_NEW_KIT, "Make a new kit"),
    // Spec 10.1 and 10.2.
    (words::BUTTON_GONE, "This kit is gone"),
    (words::BUTTON_SOMEBODY, "Someone else got this kit"),
    (words::BUTTON_LOOK, "Look at it"),
    (words::BUTTON_GIVE, "Give it"),
    (words::BUTTON_PACK, "Pack it"),
    (words::BUTTON_POUCH_CLOSED, "The pouch is closed"),
    (words::BUTTON_CONTINUE, "Continue"),
    (words::BUTTON_START, "Start"),
    // Spec 5.2 and 6.
    (words::OWN_SPARE_SET, "Your own spare set"),
    (words::ALL_KITS, "All kits"),
    (
        words::NOT_SAVED_BUSY,
        "The file was not saved: another save was running. Press the button again.",
    ),
    (words::STEP_SEED, "1 Seed plate"),
    (words::STEP_SAVE, "2 Save and load"),
    (words::STEP_CUT, "3 Cut"),
    (words::STEP_CHECK, "4 Check"),
    (words::STEP_PAGE, "5 Page"),
    (words::STEP_PACK, "6 Pack"),
    (words::SAVE_REQUEST, "Save the kit request"),
    (words::READ_CHECK, "Read a check file"),
    (words::SAVE_KITS, "Save the kit files"),
    (words::PRINT, "Print <name>'s cards and keys instead"),
    (words::STEEL, "Cut <name>'s cards on steel instead"),
    (words::MAKE_PAGE, "Make <name>'s page"),
    (words::MAKE_BOX_PAGE, "Make the page for my box"),
    (words::UNPACK, "Unpack"),
    (words::WHOLE_LINE, "Check a whole line"),
    (words::UNTICK, "Take the tick off"),
    (words::CARD_WALLET, "the wallet card"),
    (words::CARD_KEY, "<name>'s key"),
    (
        words::KP_01,
        r##"This Refugium has one card for all its wallets. Everyone who has a kit can see every wallet in it. [Keep it, and look after the kits] [Make new wallets and move the coins] [Not now]"##,
    ),
    (
        words::KP_02,
        r##"A new Refugium with the same people can be made with Create. Move each wallet in its own payment, and keep the old card until every old wallet is empty. People who hold an old kit can watch the coins leave and see where they go. Today's version still makes one card for all wallets, so wait if hiding wallets is your reason."##,
    ),
    (
        words::KP_03,
        r##"Kits need everyone's public key and check number. Missing: <list, as SEED F (bob): key, check number>. Open Restore and add them from your key plates or your kit notes."##,
    ),
    (
        words::KP_04,
        r##"This Refugium was opened without its kit notes, so it does not know the names. Who holds SEED <L>?"##,
    ),
    (words::KP_05, r##"Which of these seeds is yours?"##),
    (
        words::KP_94,
        r##"You gave the name <name> to two seeds. Is this one person? [Yes, one person] [No, change a name]"##,
    ),
    (
        words::KP_08,
        r##"Save this Refugium to a file first. The page must remember which plates were checked. [Save]"##,
    ),
    (
        words::KP_10,
        r##"Where is <name>'s seed plate, SEED <L>, now? [In my box] [<name> has it]"##,
    ),
    (
        words::KP_11,
        r##"Was <name>'s bag already sealed when this Refugium was made? [Yes, it is sealed] [No]"##,
    ),
    (
        words::KP_12,
        r##"Then <name>'s kit counts as given. You cannot make another plate of SEED <L>: it is not here. If <name> loses it, you cannot replace it. [<name> has it] [Cancel]"##,
    ),
    (
        words::KP_95,
        r##"Then you cannot make another plate of SEED <L>: it is not here. If <name> loses it, you cannot replace it. <name>'s kit still needs its own plate of <SEED G>. [<name> has it] [Cancel]"##,
    ),
    (
        words::KP_13,
        r##"Your box needs the card with <name>'s key. Without it, and without this file, your box opens no wallet of this Refugium, not even one that is only yours. [Check it now] [Later]"##,
    ),
    (
        words::KP_14,
        r##"Leave the bag sealed: do not open it. SEED <L> is in its own envelope outside the bag. When the second plate is checked, put it and this page in one envelope marked <NAME>, SECRET, and keep that envelope with the bag, never in it."##,
    ),
    (
        words::KP_20,
        r##"<name>'s kit needs its own plate of SEED <L>. It is made on the offline computer, from the plate in your box. Your plate stays yours. 1. Save the kit request to the stick. 2. On the offline computer run: mr-sitting kit-seed --request refugium-kit-request-<set8>.txt --check refugium-kit-check-<L><seat>-<req4>.txt 3. Bring the stick back and choose Read a check file."##,
    ),
    (
        words::KP_18,
        r##"Is there still a locked seed on your SeedHammer, from a sitting that stopped? Making the new plate replaces it. [No] [Yes, and I still have to cut it] [Yes, and I do not need it any more] [I am not sure]"##,
    ),
    (
        words::KP_18A,
        r##"Cut those plates first. Open Sealed Payload on the SeedHammer and type the words from your paper. Nothing was erased. Come back when every plate is cut and checked."##,
    ),
    (
        words::KP_18B,
        r##"Then clear it. On the offline computer, connect the SeedHammer with BOOTSEL held and run: mr-sitting erase-sealed Then destroy the paper with its words."##,
    ),
    (
        words::KP_18C,
        r##"Then keep it as it is for now. Count the seed plates of your last sitting. If one is missing, cut it from the SeedHammer first. If all are there and checked, choose: Yes, and I do not need it any more."##,
    ),
    (
        words::KP_19,
        r##"Seed plate: not known. Look for an envelope marked <NAME>, SECRET before you make another."##,
    ),
    (
        words::KP_20A,
        r##"If it says unrecognized subcommand, the offline stick is older than this program: make a new stick first."##,
    ),
    (
        words::KP_21,
        r##"This saves one file for each person whose kit is still being made, all in one trip. They hold no secret: only the card and the public keys."##,
    ),
    (
        words::KP_22,
        r##"On the offline computer, hold the SeedHammer's BOOTSEL button while you plug it in. Then run: mr-sitting kit-write --kit <file> Cut only if the SeedHammer shows this Payload Digest: <digest>"##,
    ),
    (
        words::KP_23,
        r##"On the SeedHammer choose Engrave kit. It should say <N> cards. Stop between plates, never in the middle of one. It forgets what is cut when it is switched off; this page does not. Next card to cut: CARD <k>/<N>, <what it is>."##,
    ),
    (
        words::KP_24,
        r##"Check each plate while the next one cuts. A plate holds several long codes, each starting mk1 or mr1 and running over several rows. For each code, type its last 6 characters: the ones just before the next mk1 or mr1, or at the very end. Then look along every row for a letter you cannot read."##,
    ),
    (
        words::KP_25,
        r##"Do you already have <name>'s cards from the first sitting? Then check those here; nothing has to be cut again. [Check them] [Cut new ones]"##,
    ),
    (
        words::KP_26,
        r##"<file> exists and is different. Nothing was overwritten. Choose another folder."##,
    ),
    (
        words::KP_27,
        r##"This check file is not from this Refugium. Nothing was marked."##,
    ),
    (
        words::KP_27A,
        r##"This is not a check file this program reads (line <n>: <reason>). Nothing was marked."##,
    ),
    (
        words::KP_28,
        r##"This check file belongs to a request this program did not save, or to one that was changed. Nothing was marked. Save the kit request again and run the kit sitting with it. A second plate you already have can be checked with the answer have."##,
    ),
    (
        words::KP_29,
        r##"This kit request is used up for SEED <L> since <day>: a check file was read, or a new kit was started. Nothing was changed. Save the kit request again and run the kit sitting with it. Answer have only if you still have the second copy you want checked; if it was destroyed, answer steel or paper."##,
    ),
    (
        words::KP_30,
        r##"The file says: a second copy of SEED <L> (<name>), on <steel, paper or your own copy>, was typed back in full and matched. This program cannot see the plate. A file alone can be changed by anyone who has the stick, so type the check code you wrote down from the offline computer's screen:"##,
    ),
    (
        words::KP_31,
        r##"The code does not fit this file. Nothing was marked. Look at your paper again. If it is right, the file was changed or is another run's: save the kit request again, run the kit sitting with it and answer have."##,
    ),
    (
        words::KP_32,
        r##"SEED <L>, <name>: second copy checked on the offline computer."##,
    ),
    (
        words::KP_33,
        r##"The SeedHammer was not erased. Run mr-sitting erase-sealed on the offline computer until it says blank, before the SeedHammer leaves your hands."##,
    ),
    (
        words::KP_40,
        r##"Card <k> of <N>, <what it is>: <m> of <M> codes found."##,
    ),
    (
        words::KP_41,
        r##"A code never contains <character>. Look at the steel again."##,
    ),
    (
        words::KP_41A,
        r##"That is only <n> characters. Type the last 6 of the code."##,
    ),
    (words::KP_42, r##"That code is already ticked."##),
    (
        words::KP_43,
        r##"That is <name>'s own key. It is on no plate of this kit; it goes on the page. Whose kit is this plate from?"##,
    ),
    (
        words::KP_44,
        r##"No plate ends like this. Look again. If the steel is wrong, cut this card again: choose the same card on the SeedHammer, then go back, or the cards after it are cut again too. Bend the bad plate so it cannot end up in a bag."##,
    ),
    (
        words::KP_45_WHOLE,
        "Two plates end like this. Type the whole code.",
    ),
    (
        words::KP_45,
        r##"Two plates end like this. Type the last <10 characters, or the whole code>."##,
    ),
    (
        words::KP_46,
        r##"Clear the SeedHammer when you are done: it still shows which wallets exist. On the offline computer run: mr-sitting kit-wipe"##,
    ),
    (
        words::KP_51,
        r##"<name>'s seed needs a passphrase that is on no plate. How will <name> get it after you are gone? Write that down somewhere other than this bag. Type arranged:"##,
    ),
    (
        words::KP_96,
        r##"A name here can have letters, digits, spaces and these signs: . , ' - ’ _ ( ). Take out <character>."##,
    ),
    (
        words::KP_96A,
        r##"A name here has at most 64 characters. This one has <n>."##,
    ),
    (
        words::KP_97,
        r##"This check file is for SEED <L>, and <name>'s kit is <gone, an old kit, given or packed>. Nothing was marked."##,
    ),
    (
        words::KP_98,
        r##"<name>'s kit is gone. It opened wallets that are empty now. Make the new kit on the new Refugium's Kits page."##,
    ),
    (
        words::KP_99,
        r##"<name>'s kit has a card that is too long for one load of the SeedHammer, so no file was saved for it. Choose Print <name>'s cards and keys instead: they are checked here in the same way."##,
    ),
    (
        words::KP_50,
        r##"<name>'s plates and page work: <every wallet, or every wallet of the person> open."##,
    ),
    (
        words::KP_50A,
        r##"<name>'s plates and page do not open <wallet>: <mr's first line>. The page was not made."##,
    ),
    (
        words::KP_52,
        r##"<name>'s seed needs a passphrase that is on no plate. Tell <name> in person. Never write it on this page or put it with the plate."##,
    ),
    (
        words::KP_53,
        r##"<name>'s page needs the address to download this program, and this version has none. The page cannot be made yet. Everything else on this kit can go on."##,
    ),
    (
        words::KP_54,
        r##"This version cannot write the steps <name> would need for one way to spend: <the CV line of that path, with its full stop> The page cannot be made yet. Everything else on this kit can go on."##,
    ),
    (
        words::KP_55,
        r##"The page waits for a synced node (Node: <state>). It says from when people can spend, and that depends on where the coins are now."##,
    ),
    (
        words::KP_92,
        r##"The stick still holds the kit files. They cannot spend, but they show your balances. Delete them when all kits are done."##,
    ),
    (
        words::KP_93,
        r##"An extra seed plate is a full secret. Destroy it, or use it for that person's kit."##,
    ),
    (
        words::EXTRA_PLATE_OLD_KIT,
        "An extra seed plate is a full secret. Destroy it.",
    ),
    (
        words::FINISH_CHOOSING,
        "Finish choosing a file or folder in the open window first.",
    ),
    (words::NO_REQUEST_SAVED, "No kit request was saved."),
    // Spec 5.1.
    (words::TITLE_REQUEST, "Choose where to save the kit request"),
    (words::TITLE_PLANS, "Choose where to save the kit files"),
    (
        words::TITLE_PRINT,
        "Choose where to save <name>'s cards and keys",
    ),
    (words::TITLE_CHECK, "Choose the check file"),
    // Pieces of the page's sentences, moved out of refugium-view (Studio P0, B-18).
    (words::AN_OLD_KIT, "an old kit"),
    (
        words::IT_WAS_WRITTEN_FOR_A_DIFFERENT_VERSION,
        "it was written for a different version",
    ),
    (words::YOUR_OWN_COPY, "your own copy"),
    (words::THE_WHOLE_CODE, "the whole code"),
    (words::CHARACTERS_10, "10 characters"),
    (words::KEY_CHECK_NUMBER, ": key, check number"),
    (words::KEY_ONLY, ": key"),
    (words::CHECK_NUMBER, ": check number"),
    (words::THE_WALLET_CARD, "the wallet card"),
];

#[test]
fn kits_texts() {
    // No constant of the page's words is without a row.
    let source = include_str!("../../refugium-words/src/kits.rs");
    let table = include_str!("kits_page.rs")
        .split_once("const SPEC_TEXTS")
        .and_then(|(_, rest)| rest.split_once("\n];"))
        .unwrap()
        .0;
    let names: Vec<&str> = source
        .lines()
        .filter_map(|l| l.strip_prefix("pub const "))
        .map(|l| l.split_once(':').unwrap().0)
        .collect();
    assert!(names.len() > 80, "{}", names.len());
    let unnamed: Vec<&&str> = names
        .iter()
        .filter(|n| !table.contains(&format!("words::{n},")))
        .collect();
    assert!(unnamed.is_empty(), "no table row names {unnamed:?}");
    let source = include_str!("../../refugium-words/src/kits_care.rs");
    let table = include_str!("kits_page.rs")
        .split_once("const CARE_TEXTS")
        .and_then(|(_, rest)| rest.split_once("\n];"))
        .unwrap()
        .0;
    let unnamed: Vec<&str> = source
        .lines()
        .filter_map(|l| l.strip_prefix("pub const "))
        .map(|l| l.split_once(':').unwrap().0)
        .filter(|n| !table.contains(&format!("care::{n},")))
        .collect();
    assert!(unnamed.is_empty(), "no care row names {unnamed:?}");
    for (i, (ours, spec)) in CARE_TEXTS.iter().enumerate() {
        assert_eq!(ours, spec, "care row {i}");
    }
    for (i, (ours, spec)) in SPEC_TEXTS.iter().enumerate() {
        // KP-20 and KP-22 are compared after their command is filled.
        let command = if *ours == words::KP_20 {
            refugium_view::kits::KIT_SEED_COMMAND
        } else {
            refugium_view::kits::KIT_WRITE_COMMAND
        };
        assert_eq!(&ours.replace("<command>", command), spec, "row {i}");
    }
    // KP-14's form for two seeds, as the spec's note gives it.
    let one = "SEED <L> is in its own envelope outside the bag. When the second plate is \
               checked, put it and this page";
    let two = "SEED F and SEED G are in their own envelopes outside the bag. When the second \
               plates are checked, put them and this page";
    assert_eq!(words::KP_14_TWO, words::KP_14.replace(one, two));
}

// ---- shared by the rows below ----------------------------------------------

use refugium_view::app::kits_words as words;
use refugium_view::kits::KitsModel;
use refugium_view::kits::moves::Move;
use refugium_view::kits::record::{GoneHow, Keep, Where};

const NAMES: [&str; 8] = ["Ada", "Bo", "Cy", "Di", "Ed", "Flo", "Gil", "Hu"];

/// Type the eight names, seat 0 first, then answer KP-05 with seat 0.
fn fill_names(w: &Win, names: &[&str; 8]) {
    for ((_, letter, _), name) in support::FAMILY.iter().zip(names) {
        type_in(w, &name_label(*letter), name);
    }
    press_row(w, "owner:0");
}

/// A text of the spec without its bracketed buttons.
fn body(text: &str) -> String {
    text.split(" [").next().unwrap().to_owned()
}

fn warns(w: &Win, text: &str) -> bool {
    w.app
        .global::<KitsBridge>()
        .get_rows()
        .iter()
        .any(|r| r.text.as_str().contains(text))
}

fn count(w: &Win, id_prefix: &str) -> usize {
    w.app
        .global::<KitsBridge>()
        .get_rows()
        .iter()
        .filter(|r| r.id.starts_with(id_prefix))
        .count()
}

/// The names of the folder's files, the save file and its lock aside.
fn written(w: &Win) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(&w.dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| !n.starts_with("w.dat"))
        .collect();
    v.sort();
    v
}

fn choose_folder(w: &Win) {
    w.picks.next.borrow_mut().push(Some(w.dir.clone()));
}

/// `records` with the kits record that the model writes after `f`.
fn records_after(records: Vec<Record>, f: impl FnOnce(&mut KitsModel)) -> Vec<Record> {
    let mut m = support::model_of(&records);
    f(&mut m);
    let mut out: Vec<Record> = records
        .into_iter()
        .filter(|r| r.kind != support::KITS)
        .collect();
    out.push(support::record(support::KITS, m.record().to_bytes()));
    out
}

/// Fay with her plate in the box and her bag not sealed.
fn fay_answered() -> Vec<Record> {
    records_after(support::family_setup(), |m| {
        let person = support::who(m, "fay");
        support::do_move(m, Move::InBox { person, seat: 1 });
        support::do_move(
            m,
            Move::OldBag {
                person,
                sealed: false,
            },
        );
    })
}

// ---- the rows --------------------------------------------------------------

/// After [Start a new list]: a lost kit that fits nobody stands on the list, and a person who got
/// only an opened seal from the old list has KP-74 in place of [Pack it].
#[test]
fn kits_new_list_shows_the_marks_it_kept() {
    use refugium_view::kits::record::{Gone, Seal};
    // The old list: bob (SEED F) and gus (SEED B) apart, zoe with no seat.
    let mut old = support::model_of(&support::family_setup()).record().clone();
    old.card = "1111111111111111".to_owned();
    for p in &mut old.people {
        if p.name == "bob" {
            p.seals.push(Seal {
                day: "2026-12-21".to_owned(),
                ok: false,
            });
        }
        if p.name == "cara" {
            p.name = "zoe".to_owned();
            p.seats.clear();
            p.gone = Some(Gone {
                day: "2026-12-21".to_owned(),
                how: GoneHow::Lost,
            });
        }
    }
    let mut records = two_seeds();
    records.push(support::record(support::KITS, old.to_bytes()));
    let records = records_after(records, |m| {
        support::do_move(m, Move::NewList);
        let person = support::who(m, "bob");
        for s in m.kit_seeds(person) {
            support::do_move(
                m,
                Move::InBox {
                    person,
                    seat: s.seat(),
                },
            );
        }
    });
    let w = kits_page("new-list-marks", records);
    assert!(
        warns(&w, &words::KP_06A.replace("<name>", "zoe")),
        "{}",
        page(&w)
    );
    open_person(&w, "bob");
    assert!(warns(&w, care::KP_76), "{}", page(&w));
    assert!(warns(&w, care::KP_74), "{}", page(&w));
    assert!(!has_row(&w, "pack"), "{}", page(&w));
}

#[test]
fn kits_names_saved() {
    let w = kits_page("names-saved", support::setup());
    let before = file_bytes(&w);
    // A failed save: the fields keep what was typed and nothing changes.
    w.ops.full.store(true, Ordering::SeqCst);
    fill_names(&w, &NAMES);
    assert_eq!(value(&w, &name_label('O')), "Ada");
    assert_eq!(value(&w, &name_label('H')), "Hu");
    assert_eq!(file_bytes(&w), before);
    w.ops.full.store(false, Ordering::SeqCst);
    press_row(&w, "owner:0");
    assert_ne!(file_bytes(&w), before, "not saved");
    assert!(!has_row(&w, "name:0"), "still asked\n{}", page(&w));
    let m = support::model_of(&on_disk(&w));
    for (i, name) in NAMES.iter().enumerate() {
        let person = m.people().iter().find(|p| p.name == *name);
        let person = person.unwrap_or_else(|| panic!("{name} not in the record"));
        assert_eq!(Vec::from_iter(person.seats()), [u8::try_from(i).unwrap()]);
    }
    let owner = m.people().iter().find(|p| p.name == "Ada").unwrap();
    assert_eq!(owner.role, refugium_view::kits::record::Role::Owner);
}

#[test]
fn kits_page_reads_the_saved_item_again() {
    let w = kits_page("reads-again", support::setup());
    fill_names(&w, &NAMES);
    // After the page's save the page shows the record's names.
    assert!(shows(&w, words::OWN_SPARE_SET), "{}", page(&w));
    press_row(&w, "keep");
    assert!(!has_row(&w, "keep"));
    // After the header's Save too.
    w.app.global::<SaveLoadBridge>().invoke_header_save();
    settle(&w.app);
    assert!(!has_row(&w, "keep"), "{}", page(&w));
    open_person(&w, "Bo");
    // While a save runs no second one starts.
    let bridge = w.app.global::<KitsBridge>();
    bridge.invoke_press("box:1".into());
    assert!(!row(&w, "has:1").enabled, "a control is on while saving");
    bridge.invoke_press("sealed".into());
    bridge.invoke_press("keep-later".into());
    settle(&w.app);
    let m = support::model_of(&on_disk(&w));
    let i = support::who(&m, "Bo");
    let state = m.person_state(i).unwrap();
    assert_eq!(state.wheres.get(&1), Some(&Where::InBox));
    assert_eq!(state.oldbag, None, "a second save ran");
}

#[test]
fn kits_page_opens() {
    let w = kits_page("opens", support::family_setup());
    let heads: Vec<String> = w
        .app
        .global::<KitsBridge>()
        .get_rows()
        .iter()
        .filter(|r| r.kind == 1)
        .map(|r| r.text.to_string())
        .collect();
    assert_eq!(
        heads,
        [
            "fay",
            "hal",
            "gus",
            "cara",
            "bob",
            "dan",
            "eve",
            words::OWN_SPARE_SET
        ]
    );
    // Close goes back to the page the button was on.
    press(&w, "Close");
    assert_eq!(route(&w), Route::RailPlates);
    drop(w);
    // A helper or executor without a letter has no row.
    let mut records = support::setup();
    records.push(support::record(
        support::KIT_NOTES,
        format!("{}kit zed (executor):\n", support::family_notes()),
    ));
    let w = kits_page("opens-executor", records);
    assert!(shows(&w, "fay") && !shows(&w, "zed"), "{}", page(&w));
    drop(w);
    // From plates only: KP-04 and KP-05.
    let w = kits_page("opens-plates", support::setup());
    assert!(has_row(&w, "name:0") && shows(&w, words::KP_05));
    drop(w);
    // One check number gone: KP-03.
    let mut records = support::family_setup();
    let at = records
        .iter()
        .position(|r| r.kind == support::SEAT_CHECK)
        .unwrap();
    records.remove(at);
    let w = kits_page("opens-missing", records);
    let start = words::KP_03.split('<').next().unwrap();
    assert!(warns(&w, start), "{}", page(&w));
    drop(w);
    // A setup with a backup status (0x0011): no button.
    let mut records = support::family_setup();
    records.push(support::record(0x0011, vec![1]));
    let w = window("opens-status", records);
    open_file(&w);
    plates_page(&w);
    assert!(!has_button(&w, "Kits"));
}

#[test]
fn kits_same_name_no() {
    let w = kits_page("same-name", support::setup());
    let before = file_bytes(&w);
    let mut names = NAMES;
    (names[2], names[3]) = ("Ann", "Ann");
    fill_names(&w, &names);
    let asked = body(&words::KP_94.replace("<name>", "Ann"));
    assert!(shows(&w, &asked), "{}", page(&w));
    press_row(&w, "same-no");
    let (a, b) = (name_label('F'), name_label('C'));
    assert_eq!(
        (value(&w, &a), value(&w, &b)),
        ("Ann".into(), String::new())
    );
    assert!(row(&w, "name:3").focus, "no cursor in the second field");
    assert!(!row(&w, "name:2").focus);
    assert_eq!(file_bytes(&w), before);
}

#[test]
fn kits_same_name_no_three() {
    let w = kits_page("same-name-three", support::setup());
    let before = file_bytes(&w);
    let mut names = NAMES;
    (names[2], names[3], names[4]) = ("Ann", "Ann", "Ann");
    fill_names(&w, &names);
    press_row(&w, "same-no");
    let labels = [name_label('F'), name_label('C'), name_label('J')];
    let values: Vec<String> = labels.iter().map(|l| value(&w, l)).collect();
    assert_eq!(values, ["Ann", "", ""]);
    assert!(row(&w, "name:3").focus, "no cursor in the second field");
    assert_eq!(file_bytes(&w), before);
    type_in(&w, &labels[1], "Ann");
    type_in(&w, &labels[2], "Ann");
    enter_in(&w, &labels[2]);
    assert!(has_row(&w, "same-no"), "not asked again\n{}", page(&w));
}

#[test]
fn kits_name_field_refuses() {
    let w = kits_page("name-refused", support::setup());
    let before = file_bytes(&w);
    let label = name_label('F');
    type_in(&w, &label, "Bob & Sue");
    enter_in(&w, &label);
    let refusal = words::KP_96.replace("<character>", "&");
    assert_eq!(row(&w, "name:2").note.as_str(), refusal);
    assert_eq!(value(&w, &label), "Bob & Sue");
    for ((_, letter, _), name) in support::FAMILY.iter().zip(NAMES) {
        if *letter != 'F' {
            type_in(&w, &name_label(*letter), name);
        }
    }
    press_row(&w, "owner:0");
    assert_eq!(value(&w, &label), "Bob & Sue");
    assert_eq!(file_bytes(&w), before);
}

#[test]
fn kits_several_items_read_only() {
    let w = window_of("several", support::family_setup(), true);
    open_file(&w);
    ElementHandle::find_by_element_id(&w.app, "SlItemList::item-open")
        .next()
        .expect("the item list")
        .invoke_accessible_default_action();
    settle(&w.app);
    plates_page(&w);
    let before = file_bytes(&w);
    press(&w, "Kits");
    let t46 = refugium_view::saveload::texts::T46.replace("<file name>", "w.dat");
    let first = w.app.global::<KitsBridge>().get_rows().row_data(0).unwrap();
    assert_eq!(first.text.as_str(), t46);
    assert!(!has_row(&w, "save"), "KP-08 shown\n{}", page(&w));
    for id in ["keep", "keep-new", "keep-later", "box:1", "has:1"] {
        if id == "box:1" {
            open_person(&w, "fay");
        }
        assert!(!row(&w, id).enabled, "{id} is on");
        w.app.global::<KitsBridge>().invoke_press(id.into());
        settle(&w.app);
    }
    assert_eq!(file_bytes(&w), before);
}

#[test]
fn kits_files_need_a_saved_file() {
    let w = window("no-file", support::family_setup());
    w.kits.show_unsaved(&w.app, fay_answered());
    settle(&w.app);
    assert!(shows(&w, &body(words::KP_08)), "{}", page(&w));
    open_person(&w, "fay");
    for id in ["request", "plans", "print", "page"] {
        assert!(!row(&w, id).enabled, "{id} is on");
        choose_folder(&w);
        press_row(&w, id);
    }
    // Past the disabled control too.
    for id in ["req-no", "plans", "print"] {
        choose_folder(&w);
        w.app.global::<KitsBridge>().invoke_press(id.into());
        settle(&w.app);
    }
    assert_eq!(written(&w), Vec::<String>::new());
}

#[test]
fn kits_asks_before_clearing() {
    let w = kits_page("clearing", fay_answered());
    open_person(&w, "fay");
    let asked = body(words::KP_18);
    let erase = "erase-sealed";
    assert!(!warns(&w, erase));
    for (answer, told, saves) in [
        ("req-cut", Some(words::KP_18A), false),
        ("req-unsure", Some(words::KP_18C), false),
        ("req-clear", Some(words::KP_18B), true),
        ("req-no", None, true),
    ] {
        for f in written(&w) {
            std::fs::remove_file(w.dir.join(f)).unwrap();
        }
        press_row(&w, "request");
        assert!(shows(&w, &asked), "KP-18 not asked before {answer}");
        if saves {
            choose_folder(&w);
        }
        press_row(&w, answer);
        if let Some(told) = told {
            assert!(shows(&w, told), "{answer}: {}", page(&w));
        }
        for other in [words::KP_18A, words::KP_18B, words::KP_18C] {
            assert_eq!(shows(&w, other), told == Some(other), "{answer}");
        }
        assert_eq!(warns(&w, erase), answer == "req-clear", "{answer}");
        assert_eq!(!written(&w).is_empty(), saves, "{answer}");
    }
    assert_eq!(w.picks.titles.borrow().len(), 2);
}

#[test]
fn kits_brought_key_card() {
    let notes: Vec<(&str, &str, &[char])> = vec![
        ("alice", "creator", &['O']),
        ("fay", "heir", &['E', 'H']),
        ("bob", "co-signer", &['F']),
        ("cara", "co-signer", &['C']),
        ("dan", "co-signer", &['J']),
        ("eve", "co-signer", &['L']),
        ("gus", "co-signer", &['B']),
    ];
    let mut records = support::setup();
    records.push(support::record(support::KIT_NOTES, support::notes(&notes)));
    let w = kits_page("brought", records);
    open_person(&w, "fay");
    press_row(&w, "box:1");
    press_row(&w, "has:7");
    assert!(warns(&w, "SEED H"), "{}", page(&w));
    press_row(&w, "has-yes");
    let kp11 = body(&words::KP_11.replace("<name>", "fay"));
    assert!(shows(&w, &kp11), "KP-11 not asked\n{}", page(&w));
    // Again when the page is opened before it is answered.
    press(&w, "Close");
    press(&w, "Kits");
    open_person(&w, "fay");
    assert!(shows(&w, &kp11));
    press_row(&w, "unsealed");
    assert!(!shows(&w, &kp11));
    assert!(has_row(&w, "check-now:7"), "{}", page(&w));
    assert_eq!(count(&w, "check-now:"), 1);
    let step = |letter: &str| format!("fay's kit needs its own plate of SEED {letter}.");
    assert!(warns(&w, &step("E")), "{}", page(&w));
    assert!(!warns(&w, &step("H")));
}

#[test]
fn kits_answer_changed_on_the_page() {
    let notes: Vec<(&str, &str, &[char])> = vec![
        ("alice", "creator", &['O']),
        ("fay", "heir", &['E', 'H']),
        ("bob", "co-signer", &['F']),
        ("cara", "co-signer", &['C']),
        ("dan", "co-signer", &['J']),
        ("eve", "co-signer", &['L']),
        ("gus", "co-signer", &['B']),
    ];
    let mut base = support::setup();
    base.push(support::record(support::KIT_NOTES, support::notes(&notes)));
    let request_dir = support::scratch("changed-request");
    let prepare = |packed: bool| {
        records_after(base.clone(), |m| {
            let person = support::who(m, "fay");
            for seat in [1, 7] {
                support::do_move(m, Move::InBox { person, seat });
            }
            support::do_move(
                m,
                Move::OldBag {
                    person,
                    sealed: false,
                },
            );
            let request = support::save_request(m, &request_dir);
            support::check_seed(m, &request, 'E', 1);
            if packed {
                support::check_seed(m, &request, 'H', 7);
                support::tick_all(m, person);
            }
            support::do_move(m, Move::PageMade { person });
            if packed {
                support::do_move(
                    m,
                    Move::Packed {
                        person,
                        how: refugium_view::kits::record::Pack::Bag,
                        bag: String::new(),
                    },
                );
            }
            std::fs::remove_file(&request).unwrap();
        })
    };
    let w = kits_page("changed", prepare(false));
    open_person(&w, "fay");
    for seat in [1, 7] {
        assert!(row(&w, &format!("box:{seat}")).marked, "seat {seat}");
        assert!(!row(&w, &format!("has:{seat}")).marked);
    }
    let before = file_bytes(&w);
    press_row(&w, "has:7");
    assert!(warns(&w, "SEED H"), "{}", page(&w));
    press_row(&w, "has-no");
    assert_eq!(file_bytes(&w), before);
    press_row(&w, "has:7");
    press_row(&w, "has-yes");
    assert!(row(&w, "has:7").marked, "{}", page(&w));
    press_row(&w, "box:7");
    assert!(row(&w, "box:7").marked);
    let m = support::model_of(&on_disk(&w));
    let state = m.person_state(support::who(&m, "fay")).unwrap();
    assert_eq!(state.wheres.get(&7), Some(&Where::InBox));
    assert!(state.page.is_none(), "the page stayed");
    assert!(state.seeds.iter().any(|e| e.seat == 1), "the entry is gone");
    drop(w);
    let w = kits_page("changed-packed", prepare(true));
    assert!(!w.app.window().size().width.eq(&0));
    assert_eq!(count(&w, "open:"), 7);
    if has_row(&w, "open:0") {
        press_row(&w, "open:0");
    }
    assert_eq!(count(&w, "box:") + count(&w, "has:"), 0, "{}", page(&w));
}

#[test]
fn kits_print_instead() {
    let base = records_after(support::family_setup(), |m| {
        let person = support::who(m, "bob");
        support::do_move(m, Move::InBox { person, seat: 2 });
    });
    let w = kits_page("print", base);
    open_person(&w, "bob");
    let file = "refugium-kit-print-7158f72c-bob-2.txt";
    let cut_head = words::STEP_CUT;
    assert!(shows(&w, cut_head), "{}", page(&w));
    assert!(!has_row(&w, "steel"));
    // A different file there: KP-26, the form unchanged.
    std::fs::write(w.dir.join(file), "something else").unwrap();
    let before = file_bytes(&w);
    choose_folder(&w);
    press_row(&w, "print");
    assert!(warns(&w, &words::KP_26.replace("<file>", file)));
    assert_eq!(file_bytes(&w), before);
    assert!(shows(&w, cut_head));
    std::fs::remove_file(w.dir.join(file)).unwrap();
    assert!(shows(&w, words::KP_21));
    // The file, then paper.
    choose_folder(&w);
    press_row(&w, "print");
    let title = words::TITLE_PRINT.replace("<name>", "bob");
    assert_eq!(w.picks.titles.borrow().first(), Some(&title));
    assert_eq!(written(&w), [file]);
    assert!(!shows(&w, cut_head), "step 3 with paper\n{}", page(&w));
    assert!(has_row(&w, "steel"));
    assert!(!shows(&w, words::KP_21));
    // Pressed again with a tick: the tick stays.
    let end = field_label(&w, "end");
    let code = support::family_model();
    let person = support::who(&code, "bob");
    let first = code.cards(person)[0].strings[0].clone();
    type_in(&w, &end, &first[first.len() - 6..]);
    enter_in(&w, &end);
    let ticked = file_bytes(&w);
    choose_folder(&w);
    press_row(&w, "print");
    assert_eq!(file_bytes(&w), ticked);
    press_row(&w, "steel");
    assert!(shows(&w, cut_head));
    assert!(!has_row(&w, "steel"));
    // A card over a limit: KP-99, and no file for that person. (Every person's kit holds a
    // card of the same size, so no limit refuses one person and not the others.)
    w.kits.set_limits(1, 32_734);
    choose_folder(&w);
    press_row(&w, "plans");
    let too_long = words::KP_99.replace("<name>", "bob");
    assert!(warns(&w, &too_long), "{}", page(&w));
    assert_eq!(written(&w), [file]);
    w.kits.set_limits(255, 32_734);
    choose_folder(&w);
    press_row(&w, "plans");
    assert!(written(&w).len() > 1, "{}", page(&w));
    drop(w);
    // No button before the seeds are answered.
    let w = kits_page("print-s1", support::family_setup());
    open_person(&w, "fay");
    assert!(!has_row(&w, "print"), "{}", page(&w));
    drop(w);
    // Nor with a bag from the first sitting that stays sealed.
    let sealed = records_after(support::family_setup(), |m| {
        let person = support::who(m, "fay");
        support::do_move(m, Move::InBox { person, seat: 1 });
        support::do_move(
            m,
            Move::OldBag {
                person,
                sealed: true,
            },
        );
    });
    let w = kits_page("print-oldbag", sealed);
    open_person(&w, "fay");
    assert!(has_row(&w, "box:1"), "{}", page(&w));
    assert!(!has_row(&w, "print"), "{}", page(&w));
}

#[test]
fn kits_switch_hides_buttons() {
    let w = window("switch", support::family_setup());
    open_file(&w);
    w.kits.set_switch(&w.app, false);
    settle(&w.app);
    for on in [false, true] {
        w.kits.set_switch(&w.app, on);
        for r in [Route::RailPlates, Route::Overview] {
            w.app.global::<ShellBridge>().invoke_navigate(r);
            settle(&w.app);
            if r == Route::Overview {
                // The plates panel stands once the dashboard has a setup to show.
                w.app
                    .global::<DashboardBridge>()
                    .set_setups(slint::ModelRc::new(slint::VecModel::from(vec![
                        mr_gui::ui::SetupItem::default(),
                    ])));
                settle(&w.app);
            }
            assert_eq!(has_button(&w, "Kits"), on, "{r:?}");
        }
    }
}

#[test]
fn kits_autosave_each_change() {
    let w = kits_page("autosave", support::family_setup());
    let mut last = file_bytes(&w);
    for id in ["keep", "open:0", "box:1", "unsealed"] {
        press_row(&w, id);
        if id == "open:0" {
            continue;
        }
        let now = file_bytes(&w);
        assert_ne!(now, last, "{id}: nothing written");
        last = now;
    }
    // While a save runs every control that writes is off, and the close waits.
    w.app.global::<KitsBridge>().invoke_press("has:1".into());
    w.app.global::<KitsBridge>().invoke_press("request".into());
    w.app.global::<KitsBridge>().invoke_press("has-no".into());
    w.app.global::<KitsBridge>().invoke_press("box:1".into());
    assert!(!row(&w, "request").enabled, "on while saving");
    assert!(!row(&w, "has:1").enabled);
    w.app.window().dispatch_event(WindowEvent::CloseRequested);
    assert!(w.app.window().is_visible(), "the close did not wait");
    settle(&w.app);
    pump_until(&w.app, "the window stays open", |a| {
        !a.window().is_visible()
    });
    drop(w);
    // No password-protected file: KP-08 and no write.
    let w = window("autosave-no-file", support::family_setup());
    w.kits.show_unsaved(&w.app, support::family_setup());
    settle(&w.app);
    assert!(shows(&w, &body(words::KP_08)));
    let before = file_bytes(&w);
    open_person(&w, "fay");
    assert!(!row(&w, "box:1").enabled);
    w.app.global::<KitsBridge>().invoke_press("box:1".into());
    settle(&w.app);
    assert_eq!(file_bytes(&w), before);
}

/// The four choosers of the page: the request, the plans, the print file, the check file.
const CHOOSERS: [&str; 4] = ["request", "plans", "print", "read"];

/// Press the control that opens `which` chooser and leave it open, with its answer chosen.
fn open_chooser_of(w: &Win, which: &str, junk: &Path) {
    let answer = if which == "read" {
        junk.to_owned()
    } else {
        w.dir.clone()
    };
    w.picks.next.borrow_mut().push(Some(answer));
    w.picks.hold.set(true);
    if which == "request" {
        press_row(w, "request");
        press_row(w, "req-no");
    } else {
        press_row(w, which);
    }
    assert_eq!(w.picks.held.borrow().len(), 1, "{which}\n{}", page(w));
}

/// A file that is no check file, outside the windows' folders.
fn junk_file(name: &str) -> PathBuf {
    let dir = support::scratch(name);
    let path = dir.join("junk.txt");
    std::fs::write(&path, "junk\n").unwrap();
    path
}

#[test]
fn kits_cancel_request_reports_no_write() {
    for answer in ["req-no", "req-clear"] {
        let w = kits_page(&format!("cancel-{answer}"), fay_answered());
        open_person(&w, "fay");
        let before = file_bytes(&w);
        w.picks.next.borrow_mut().push(None);
        press_row(&w, "request");
        press_row(&w, answer);
        assert!(shows(&w, "No kit request was saved."), "{}", page(&w));
        assert!(!shows(&w, words::KP_18B));
        assert_eq!(file_bytes(&w), before);
    }
    // Of the other windows only silence: they save no request.
    for which in CHOOSERS.into_iter().filter(|w| *w != "request") {
        let w = kits_page(&format!("cancel-{which}"), fay_answered());
        open_person(&w, "fay");
        let before = page(&w);
        w.picks.next.borrow_mut().push(None);
        press_row(&w, which);
        assert_eq!(w.picks.titles.borrow().len(), 1, "{which}");
        assert_eq!(page(&w), before, "{which}");
    }
}

#[test]
fn kits_newer_record_warns_once() {
    let mut records = fay_answered();
    let r = records
        .iter_mut()
        .find(|r| r.kind == support::KITS)
        .unwrap();
    r.data = String::from_utf8(r.data.clone())
        .unwrap()
        .replace(r#""v":1"#, r#""v":2"#)
        .into_bytes();
    let w = kits_page("newer-record", records);
    open_person(&w, "fay");
    assert_eq!(page(&w).matches(words::KP_07).count(), 1, "{}", page(&w));
}

#[test]
fn kits_chooser_answer_of_another_item_dropped() {
    let junk = junk_file("dropped-junk");
    for which in CHOOSERS {
        // The plain case: the answer is taken up.
        let w = kits_page(&format!("kept-{which}"), fay_answered());
        open_person(&w, "fay");
        let before = page(&w);
        open_chooser_of(&w, which, &junk);
        // While one is open no second opens.
        if which == "plans" {
            let view = || w.app.global::<KitsBridge>().get_view();
            for _ in 0..2 {
                let before = view();
                press_row(&w, "print");
                // The line is at the top and the button far below it: the page goes there.
                assert_ne!(view(), before, "the page stays where the line is not seen");
            }
            assert_eq!(w.picks.titles.borrow().len(), 1, "a second chooser");
            assert!(shows(
                &w,
                "Finish choosing a file or folder in the open window first."
            ));
        }
        release(&w);
        if which == "read" {
            assert_ne!(page(&w), before, "{which}: the answer is lost");
        } else {
            assert!(!written(&w).is_empty(), "{which}: the answer is lost");
        }
        drop(w);
        for way in ["another file", "page closed", "file closed"] {
            // Another file, made anew: the window before holds its own open.
            let other_dir = support::scratch(&format!("dropped-{which}-other"));
            let svc = support::services(support::ops());
            support::new_file(&svc, &other_dir, fay_answered()).close();
            let w = kits_page(&format!("dropped-{which}-{}", &way[..4]), fay_answered());
            open_person(&w, "fay");
            open_chooser_of(&w, which, &junk);
            match way {
                "page closed" => press(&w, "Close"),
                _ => {
                    w.app.global::<SaveLoadBridge>().invoke_header_close();
                    settle(&w.app);
                }
            }
            if way == "another file" {
                open_path(&w, &other_dir.join("w.dat"));
            }
            if way != "file closed" {
                plates_page(&w);
                assert!(has_button(&w, "Kits"), "{which}, {way}: {:?}", route(&w));
                press(&w, "Kits");
                open_person(&w, "fay");
            }
            let shown = page(&w);
            let file = w.dir.join("w.dat");
            let bytes = std::fs::read(&file).unwrap();
            let others = std::fs::read(other_dir.join("w.dat")).unwrap();
            release(&w);
            assert_eq!(written(&w), Vec::<String>::new(), "{which}, {way}");
            assert_eq!(std::fs::read(&file).unwrap(), bytes, "{which}, {way}");
            let now = std::fs::read(other_dir.join("w.dat")).unwrap();
            assert_eq!(now, others, "{which}, {way}");
            assert_eq!(page(&w), shown, "{which}, {way}: text shown");
        }
    }
}

/// The line that asks for the open chooser goes with the chooser, also when its answer is
/// dropped: after it there is no window to finish in.
#[test]
fn kits_chooser_reminder_goes_with_a_dropped_answer() {
    let w = kits_page("dropped-reminder", fay_answered());
    open_person(&w, "fay");
    open_chooser_of(&w, "plans", &junk_file("dropped-reminder-junk"));
    press(&w, "Close");
    plates_page(&w);
    press(&w, "Kits");
    open_person(&w, "fay");
    press_row(&w, "print");
    let line = "Finish choosing a file or folder in the open window first.";
    assert!(shows(&w, line), "{}", page(&w));
    release(&w);
    assert!(!shows(&w, line), "{}", page(&w));
}

#[test]
fn kits_check_file_read_is_bounded() {
    let w = kits_page("bounded", fay_answered());
    let dir = support::scratch("bounded-files");
    let big = dir.join("big.txt");
    std::fs::write(&big, vec![b'x'; 65_537]).unwrap();
    let larger = dir.join("larger.txt");
    std::fs::write(&larger, vec![b'x'; 200_000]).unwrap();
    let model = support::family_model();
    let says = |bytes: &[u8]| model.read_check(bytes).unwrap_err().text();
    let too_big = says(&vec![b'x'; 65_537]);
    assert!(too_big.contains("more than 65,536 bytes"), "{too_big}");
    let unreadable = says(&[]);
    // Only the unix case adds to it.
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut cases = vec![
        (big, too_big.clone()),
        (larger, too_big),
        (dir.clone(), unreadable.clone()),
        (dir.join("missing.txt"), unreadable.clone()),
    ];
    #[cfg(unix)]
    {
        let fifo = dir.join("fifo");
        let made = std::process::Command::new("mkfifo").arg(&fifo).status();
        assert!(made.unwrap().success());
        // A read that waits for a writer gets one late, so that the row can end.
        let late = fifo.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(4));
            drop(std::fs::OpenOptions::new().write(true).open(late));
        });
        cases.insert(0, (fifo, unreadable));
    }
    open_person(&w, "fay");
    let read = field_label(&w, "read");
    for (path, text) in cases {
        w.picks.next.borrow_mut().push(Some(path.clone()));
        let started = Instant::now();
        press(&w, &read);
        assert!(started.elapsed() < Duration::from_secs(2), "{path:?} hangs");
        assert!(shows(&w, &text), "{path:?}: {}", page(&w));
    }
}

// ---- rows of review s1 -----------------------------------------------------

/// The ends of fay's strings, in the order of the cards.
fn fay_ends() -> Vec<String> {
    let m = support::family_model();
    m.cards(support::who(&m, "fay"))
        .iter()
        .flat_map(|c| c.strings.clone())
        .map(|s| s[s.len() - 6..].to_owned())
        .collect()
}

/// A check file for one seed, read on the page that is open; its code.
fn read_check_of(w: &Win, request: &Path, letter: char, seat: u8, passphrase: bool) -> String {
    let mut check = support::check_file(&support::family_model(), request, letter, seat);
    if passphrase {
        check.passphrase = mr_codec::sitting::kit_files::Passphrase::Typed;
    }
    let text = check.to_text();
    let path = w.dir.join(format!("check-{letter}.txt"));
    std::fs::write(&path, &text).unwrap();
    w.picks.next.borrow_mut().push(Some(path));
    press_row(w, "read");
    mr_codec::sitting::kit_files::check_code(text.as_bytes())
}

fn type_row(w: &Win, id: &str, text: &str) {
    let label = field_label(w, id);
    type_in(w, &label, text);
    enter_in(w, &label);
}

fn keys(w: &Win, text: &str) {
    for c in text.chars() {
        common::press(w.app.window(), c.to_string());
        settle(&w.app);
    }
}

#[test]
fn kits_arranged_is_not_carried_to_another_heir() {
    // Both checks already in the record: the field alone is at work.
    let records = records_after(support::family_setup(), both_heirs_checked);
    let w = kits_page("s2-arranged", records);
    open_person(&w, "fay");
    type_row(&w, "arranged", "arranged");
    open_person(&w, "hal");
    assert_eq!(value(&w, &field_label(&w, "arranged")), "");
    let label = field_label(&w, "arranged");
    enter_in(&w, &label);
    let m = support::model_of(&on_disk(&w));
    let hal = m.person_state(support::who(&m, "hal")).unwrap();
    assert_eq!(hal.arranged, None);
    drop(w);

    // The same through the check files, read in the window.
    let w = kits_page("s1-arranged", support::family_setup());
    let request = to_request(&w);
    let code = read_check_of(&w, &request, 'E', 1, true);
    type_row(&w, "code", &code);
    type_row(&w, "arranged", "arranged");
    assert!(!has_row(&w, "arranged"), "{}", page(&w));
    open_person(&w, "hal");
    press_row(&w, "box:7");
    press_row(&w, "unsealed");
    let code = read_check_of(&w, &request, 'H', 7, true);
    type_row(&w, "code", &code);
    assert_eq!(value(&w, &field_label(&w, "arranged")), "");
    // A Tab through the page answers nothing.
    for _ in 0..60 {
        common::tab(w.app.window());
        settle(&w.app);
    }
    let m = support::model_of(&on_disk(&w));
    let hal = m.person_state(support::who(&m, "hal")).unwrap();
    assert_eq!(hal.arranged, None);
}

#[test]
fn kits_sealed_bag_has_step_one() {
    let w = kits_page("s1-sealed", support::family_setup());
    open_person(&w, "fay");
    press_row(&w, "box:1");
    press_row(&w, "sealed");
    assert!(warns(&w, "marked FAY, SECRET"), "{}", page(&w));
    assert!(!warns(&w, "<"), "{}", page(&w));
    for step in [words::STEP_SAVE, words::STEP_CUT, words::STEP_CHECK] {
        assert!(!shows(&w, step), "{step}");
    }
    choose_folder(&w);
    press_row(&w, "request");
    press_row(&w, "req-no");
    let request = w.dir.join(written(&w)[0].clone());
    let code = read_check_of(&w, &request, 'E', 1, false);
    type_row(&w, "code", &code);
    let m = support::model_of(&on_disk(&w));
    let fay = m.person_state(support::who(&m, "fay")).unwrap();
    assert_eq!(fay.seeds.len(), 1);
}

#[test]
fn kits_check_a_whole_line_moves_the_cursor() {
    let w = kits_page("s1-cursor", fay_answered());
    open_person(&w, "fay");
    let end = fay_ends()[0].clone();
    for _ in 0..2 {
        press_row(&w, "whole");
        keys(&w, &end);
        assert_eq!(value(&w, words::STEP_CHECK), end);
        type_in(&w, words::STEP_CHECK, "");
    }
}

#[test]
fn kits_check_them_skips_to_step_four() {
    let w = kits_page("s1-them", fay_answered());
    open_person(&w, "fay");
    press_row(&w, "check-them");
    assert!(row(&w, "check-them").marked);
    for end in &fay_ends()[..2] {
        assert!(!shows(&w, words::STEP_SAVE) && !shows(&w, words::STEP_CUT));
        assert!(!warns(&w, "Next card to cut"), "{}", page(&w));
        type_row(&w, "end", end);
    }
    press_row(&w, "cut-new");
    assert!(row(&w, "cut-new").marked);
    assert!(shows(&w, words::STEP_SAVE) && shows(&w, words::STEP_CUT));
}

#[test]
fn kits_failed_save_keeps_the_check_file() {
    let w = kits_page("s1-failed", support::family_setup());
    let request = to_request(&w);
    let code = read_check_of(&w, &request, 'E', 1, false);
    w.ops.full.store(true, Ordering::SeqCst);
    type_row(&w, "code", &code);
    assert_eq!(value(&w, &field_label(&w, "code")), code, "{}", page(&w));
    w.ops.full.store(false, Ordering::SeqCst);
    let label = field_label(&w, "code");
    enter_in(&w, &label);
    assert!(!has_row(&w, "code"), "{}", page(&w));
    let m = support::model_of(&on_disk(&w));
    let fay = m.person_state(support::who(&m, "fay")).unwrap();
    assert_eq!(fay.seeds.len(), 1);
}

#[test]
fn kits_one_page_at_a_time() {
    let w = kits_page("s1-page", fay_answered());
    let view = |w: &Win| w.app.global::<KitsBridge>().get_view();
    let before = view(&w);
    open_person(&w, "fay");
    assert_eq!(count(&w, "open:"), 0, "{}", page(&w));
    assert!(view(&w) > before, "the page does not go to its top");
    press_row(&w, "list");
    assert_eq!(count(&w, "open:"), 8, "{}", page(&w));
}

#[test]
fn kits_stick_line_waits_for_every_seed() {
    let dir = support::scratch("s1-stick-request");
    let prepare = |sealed: bool, seeds: bool| {
        records_after(support::family_setup(), |m| {
            for (seat, (name, _, _)) in support::FAMILY.iter().enumerate() {
                let person = support::who(m, name);
                support::do_move(
                    m,
                    Move::InBox {
                        person,
                        seat: seat as u8,
                    },
                );
                if let "fay" | "hal" = *name {
                    support::do_move(m, Move::OldBag { person, sealed });
                }
                if !(sealed && matches!(*name, "fay" | "hal")) {
                    support::tick_all(m, person);
                }
            }
            if seeds {
                let request = support::save_request(m, &dir);
                for (seat, (_, letter, _)) in support::FAMILY.iter().enumerate() {
                    support::check_seed(m, &request, *letter, seat as u8);
                }
            }
        })
    };
    for (i, (sealed, seeds)) in [(false, false), (true, false), (false, true), (true, true)]
        .into_iter()
        .enumerate()
    {
        let w = kits_page(&format!("s1-stick-{i}"), prepare(sealed, seeds));
        assert_eq!(shows(&w, words::KP_92), seeds, "{sealed} {seeds}");
    }
}

// ---- rows of review s2 and of the fold -------------------------------------

/// Fay's and Hal's seeds in the box, their bags not sealed, both checked with a passphrase.
fn both_heirs_checked(m: &mut KitsModel) {
    // Its own folder: tests that run beside this one make theirs afresh.
    let dir = support::scratch(&format!("both-heirs-request-{}", std::process::id()));
    for (name, seat) in [("fay", 1u8), ("hal", 7u8)] {
        let person = support::who(m, name);
        support::do_move(m, Move::InBox { person, seat });
        support::do_move(
            m,
            Move::OldBag {
                person,
                sealed: false,
            },
        );
    }
    let request = support::save_request(m, &dir);
    for (letter, seat) in [('E', 1u8), ('H', 7u8)] {
        let mut check = support::check_file(m, &request, letter, seat);
        check.passphrase = mr_codec::sitting::kit_files::Passphrase::Typed;
        let text = check.to_text();
        let found = m.read_check(text.as_bytes()).expect("read");
        let code = mr_codec::sitting::kit_files::check_code(text.as_bytes());
        let mv = m.code_typed(&found, &code).expect("code");
        support::do_move(m, mv);
    }
}

/// Click into the field; the cursor is then in it.
fn click_in(w: &Win, label: &str) {
    let e = field(w, label);
    let (p, s) = (e.absolute_position(), e.size());
    let at = slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0);
    w.app.window().dispatch_event(WindowEvent::PointerPressed {
        position: at,
        button: PointerEventButton::Left,
    });
    w.app.window().dispatch_event(WindowEvent::PointerReleased {
        position: at,
        button: PointerEventButton::Left,
    });
    settle(&w.app);
}

/// Keys as they come, with no wait for a save that runs.
fn keys_at_once(w: &Win, text: &str) {
    for c in text.chars() {
        common::press(w.app.window(), c.to_string());
    }
}

#[test]
fn kits_sealed_heir_still_checks_its_seed_plate() {
    let records = records_after(support::family_setup(), |m| {
        let person = support::who(m, "fay");
        support::do_move(m, Move::InBox { person, seat: 1 });
        support::do_move(
            m,
            Move::OldBag {
                person,
                sealed: true,
            },
        );
    });
    let w = kits_page("s2-sealed", records);
    open_person(&w, "fay");
    assert!(
        has_row(&w, "request") && has_row(&w, "read"),
        "{}",
        page(&w)
    );
    assert!(warns(&w, "marked FAY, SECRET"), "{}", page(&w));
    assert!(
        !warns(&w, "<NAME>") && !has_row(&w, "plans"),
        "{}",
        page(&w)
    );
}

#[test]
fn kits_check_file_keeps_its_person() {
    let records = records_after(support::family_setup(), |m| {
        let person = support::who(m, "bob");
        let seat = *m.people()[person].seats().iter().next().unwrap();
        support::do_move(m, Move::Brought { person, seat });
        let alice = support::who(m, "alice");
        support::do_move(
            m,
            Move::InBox {
                person: alice,
                seat: 0,
            },
        );
        let fay = support::who(m, "fay");
        support::do_move(
            m,
            Move::InBox {
                person: fay,
                seat: 1,
            },
        );
        support::do_move(
            m,
            Move::OldBag {
                person: fay,
                sealed: false,
            },
        );
    });
    let w = kits_page("s2-checknow", records);
    let request = to_request_again(&w);
    let _ = read_check(&w, &request);
    let id = w
        .app
        .global::<KitsBridge>()
        .get_rows()
        .iter()
        .find(|r| r.id.starts_with("check-now"))
        .expect("KP-13")
        .id;
    press_row(&w, &id);
    assert!(!warns(&w, "(alice)"), "{}", page(&w));
}

/// Fay's request, saved from her page when KP-10 and KP-11 are answered.
fn to_request_again(w: &Win) -> PathBuf {
    open_person(w, "fay");
    w.picks.next.borrow_mut().push(Some(w.dir.clone()));
    press_row(w, "request");
    press_row(w, "req-no");
    std::fs::read_dir(&w.dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("refugium-kit-request")
        })
        .expect("request")
}

#[test]
fn kits_failed_save_keeps_the_typed_code() {
    let w = kits_page("s2-codefail", fay_answered());
    let request = to_request_again(&w);
    let code = read_check(&w, &request);
    w.ops.full.store(true, Ordering::SeqCst);
    type_row(&w, "code", &code);
    w.ops.full.store(false, Ordering::SeqCst);
    assert_eq!(value(&w, &field_label(&w, "code")), code);
    let label = field_label(&w, "code");
    enter_in(&w, &label);
    assert!(!has_row(&w, "code"), "{}", page(&w));
    let m = support::model_of(&on_disk(&w));
    let fay = support::who(&m, "fay");
    assert_eq!(m.person_state(fay).unwrap().seeds.len(), 1);
}

#[test]
fn kits_failed_move_marks_nothing_on_the_page() {
    let w = kits_page("failed-move", support::family_setup());
    open_person(&w, "fay");
    let before = file_bytes(&w);
    w.ops.full.store(true, Ordering::SeqCst);
    press_row(&w, "box:1");
    assert!(!row(&w, "box:1").marked, "{}", page(&w));
    assert_eq!(file_bytes(&w), before);
}

#[test]
fn kits_owner_answer_is_the_saved_owner() {
    let w = kits_page("owner-three", support::setup());
    for ((_, letter, _), name) in support::FAMILY.iter().zip(NAMES) {
        type_in(&w, &name_label(*letter), name);
    }
    press_row(&w, "owner:3");
    let m = support::model_of(&on_disk(&w));
    let owners: Vec<&str> = m
        .people()
        .iter()
        .filter(|p| p.role == refugium_view::kits::record::Role::Owner)
        .map(|p| p.name.as_str())
        .collect();
    assert_eq!(owners, [NAMES[3]]);
}

/// Text that may be a passphrase: the field guard cannot know it.
const TYPED: &str = "Tr0ub4dor-and-3";

/// No field and no row of the page holds [`TYPED`].
fn nothing_typed_left(w: &Win, at: &str) {
    let rows = w.app.global::<KitsBridge>().get_rows();
    assert!(
        rows.iter().all(|r| !r.value.contains(TYPED)
            && !r.text.contains(TYPED)
            && !r.note.contains(TYPED)),
        "{at}\n{}",
        page(w)
    );
    for r in rows.iter().filter(|r| r.kind == 3 || r.kind == 4) {
        assert_eq!(value(w, &r.text), "", "{at}: {}", r.id);
    }
}

#[test]
fn kits_no_field_keeps_typed_text() {
    // The name fields (KP-04): the file is closed (locked), and it or another is opened.
    for way in ["file closed", "another file"] {
        let other = support::scratch(&format!("forgets-names-{way}-other"));
        let svc = support::services(support::ops());
        support::new_file(&svc, &other, support::setup()).close();
        let w = kits_page(&format!("forgets-names-{way}"), support::setup());
        let before = file_bytes(&w);
        for (_, letter, _) in support::FAMILY {
            type_in(&w, &name_label(letter), TYPED);
        }
        w.app.global::<SaveLoadBridge>().invoke_header_close();
        settle(&w.app);
        assert_eq!(
            w.app.global::<KitsBridge>().get_rows().row_count(),
            0,
            "{way}: rows stay\n{}",
            page(&w)
        );
        assert_eq!(file_bytes(&w), before, "{way}: stored");
        if way == "another file" {
            open_path(&w, &other.join("w.dat"));
        } else {
            open_file(&w);
        }
        plates_page(&w);
        press(&w, "Kits");
        nothing_typed_left(&w, way);
    }
    // The check code, the ending and KP-51, on a person's page.
    for way in [
        "another person",
        "list and back",
        "Close",
        "file closed",
        "another file",
    ] {
        let tail = way.replace(' ', "-");
        let records = records_after(support::family_setup(), both_heirs_checked);
        let other = support::scratch(&format!("forgets-{tail}-other"));
        let svc = support::services(support::ops());
        support::new_file(&svc, &other, records.clone()).close();
        let w = kits_page(&format!("forgets-{tail}"), records);
        let request = to_request_again(&w);
        let _ = read_check(&w, &request);
        let before = file_bytes(&w);
        for id in ["code", "end", "arranged"] {
            type_in(&w, &field_label(&w, id), TYPED);
        }
        match way {
            "another person" => open_person(&w, "hal"),
            "list and back" => press_row(&w, "list"),
            "Close" => press(&w, "Close"),
            _ => {
                w.app.global::<SaveLoadBridge>().invoke_header_close();
                settle(&w.app);
                assert_eq!(
                    w.app.global::<KitsBridge>().get_rows().row_count(),
                    0,
                    "{way}: rows stay\n{}",
                    page(&w)
                );
            }
        }
        match way {
            "another person" => nothing_typed_left(&w, way),
            "list and back" => nothing_typed_left(&w, way),
            "another file" => open_path(&w, &other.join("w.dat")),
            "file closed" => open_file(&w),
            _ => {}
        }
        if !matches!(way, "another person" | "list and back") {
            plates_page(&w);
            press(&w, "Kits");
        }
        if way != "another person" {
            open_person(&w, "fay");
        }
        nothing_typed_left(&w, way);
        assert!(!has_row(&w, "code"), "{way}: the check file stays");
        if way == "another person" {
            open_person(&w, "fay");
            nothing_typed_left(&w, way);
        }
        if way != "another file" {
            assert_eq!(file_bytes(&w), before, "{way}: stored");
        }
        let m = support::model_of(&on_disk(&w));
        for name in ["fay", "hal"] {
            let s = m.person_state(support::who(&m, name)).unwrap();
            assert_eq!(s.arranged, None, "{way}: {name}");
            assert!(s.ticks.iter().all(|t| !*t), "{way}: {name}");
        }
    }
}

#[test]
fn kits_close_drops_a_waiting_answer() {
    for way in ["Close", "Esc"] {
        let w = kits_page(&format!("late-{way}"), fay_answered());
        open_person(&w, "fay");
        let before = file_bytes(&w);
        w.picks.hold.set(true);
        choose_folder(&w);
        press_row(&w, "print");
        if way == "Close" {
            press(&w, "Close");
        } else {
            common::press(w.app.window(), slint::platform::Key::Escape);
            settle(&w.app);
        }
        assert_ne!(route(&w), Route::RailKits, "{way}");
        release(&w);
        assert_eq!(written(&w), Vec::<String>::new(), "{way}");
        assert_eq!(file_bytes(&w), before, "{way}");
    }
}

#[test]
fn kits_same_name_question_goes_on_no() {
    let w = kits_page("same-no-gone", support::setup());
    let mut names = NAMES;
    names[2] = names[1];
    fill_names(&w, &names);
    assert!(has_row(&w, "same-no"), "{}", page(&w));
    press_row(&w, "same-no");
    assert!(
        !has_row(&w, "same-yes") && !has_row(&w, "same-no") && !warns(&w, "to two seeds"),
        "{}",
        page(&w)
    );
    // The same name again is asked about again.
    type_in(&w, &name_label(support::FAMILY[2].1), names[1]);
    let label = name_label(support::FAMILY[2].1);
    enter_in(&w, &label);
    assert!(has_row(&w, "same-no"), "{}", page(&w));
}

#[test]
fn kits_clear_text_shows_before_the_save() {
    let w = kits_page("kp18b-first", fay_answered());
    open_person(&w, "fay");
    w.picks.hold.set(true);
    choose_folder(&w);
    press_row(&w, "request");
    press_row(&w, "req-clear");
    assert_eq!(written(&w), Vec::<String>::new());
    assert!(shows(&w, words::KP_18B), "{}", page(&w));
    release(&w);
    assert_eq!(written(&w).len(), 1);
    assert!(shows(&w, words::KP_18B), "{}", page(&w));
}

#[test]
fn kits_typing_during_a_save_is_kept() {
    let w = kits_page("typing-save", fay_answered());
    open_person(&w, "fay");
    let ends = fay_ends();
    click_in(&w, words::STEP_CHECK);
    keys_at_once(&w, &ends[0]);
    common::enter(w.app.window());
    // The save of the first tick runs; the next ending is typed already.
    assert!(w.app.global::<SaveLoadBridge>().get_running());
    keys_at_once(&w, &ends[1][..3]);
    settle(&w.app);
    keys(&w, &ends[1][3..]);
    assert_eq!(value(&w, words::STEP_CHECK), ends[1], "{}", page(&w));
    common::enter(w.app.window());
    settle(&w.app);
    // A second turn: the field takes what the save left (no change handler runs by itself).
    settle(&w.app);
    assert_eq!(value(&w, words::STEP_CHECK), "", "{}", page(&w));
    // Enter during a save keeps the text for another Enter.
    keys_at_once(&w, &ends[2]);
    common::enter(w.app.window());
    keys_at_once(&w, &ends[3]);
    common::enter(w.app.window());
    settle(&w.app);
    settle(&w.app);
    assert_eq!(value(&w, words::STEP_CHECK), ends[3], "{}", page(&w));
    common::enter(w.app.window());
    settle(&w.app);
    let m = support::model_of(&on_disk(&w));
    let fay = m.person_state(support::who(&m, "fay")).unwrap();
    assert_eq!(fay.ticks.iter().filter(|t| **t).count(), 4);
}

#[test]
fn kits_field_note_clear_of_the_ring() {
    let w = kits_page("note-gap", fay_answered());
    open_person(&w, "fay");
    type_row(&w, "end", "abc");
    let note = row(&w, "end").note.to_string();
    assert!(!note.is_empty(), "{}", page(&w));
    let input = field(&w, words::STEP_CHECK);
    let shown = ElementHandle::find_by_accessible_label(&w.app, &note)
        .next()
        .or_else(|| {
            ElementHandle::find_by_element_type_name(&w.app, "SelectableText")
                .find(|e| e.accessible_value().is_some_and(|v| v == note.as_str()))
        })
        .expect("the note");
    // The focus ring reaches 4 px under the field's frame.
    let ring = input.absolute_position().y + input.size().height + 4.0;
    let top = shown.absolute_position().y;
    assert!(top >= ring, "the note at {top}, the ring to {ring}");
}

#[test]
fn kits_close_whole_at_page_end() {
    let w = kits_page("close-whole", fay_answered());
    open_person(&w, "fay");
    w.app
        .window()
        .set_size(slint::LogicalSize::new(1240.0, 640.0));
    settle(&w.app);
    let end: slint::SharedString = slint::platform::Key::End.into();
    w.app
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: end.clone() });
    w.app
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: end });
    // The page's scroll takes its time.
    for _ in 0..60 {
        i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(16));
    }
    settle(&w.app);
    let view = ElementHandle::find_by_element_type_name(&w.app, "KitsPage")
        .next()
        .expect("the page");
    let close = by_role(&w, AccessibleRole::Button, "Close").expect("Close");
    let bottom = view.absolute_position().y + view.size().height;
    let edge = close.absolute_position().y + close.size().height;
    assert!(
        edge + 4.0 <= bottom,
        "Close ends at {edge}, the page at {bottom}"
    );
}

#[test]
fn kits_answer_during_a_save_is_said() {
    let w = kits_page("busy-answer", fay_answered());
    open_person(&w, "fay");
    w.picks.hold.set(true);
    choose_folder(&w);
    press_row(&w, "print");
    // A tick's save runs when the window answers.
    click_in(&w, words::STEP_CHECK);
    keys_at_once(&w, &fay_ends()[0]);
    // The answer waits in the queue before the save starts, so it is always taken first.
    let held: Vec<_> = w.picks.held.borrow_mut().drain(..).collect();
    for (reply, a) in held {
        reply(a);
    }
    common::enter(w.app.window());
    assert!(w.app.global::<SaveLoadBridge>().get_running());
    settle(&w.app);
    assert_eq!(written(&w), Vec::<String>::new());
    assert!(warns(&w, words::NOT_SAVED_BUSY), "{}", page(&w));
    // The next press takes the line away, and the file is written.
    w.picks.hold.set(false);
    choose_folder(&w);
    press_row(&w, "print");
    assert_eq!(written(&w).len(), 1);
    assert!(!warns(&w, words::NOT_SAVED_BUSY), "{}", page(&w));
}

#[test]
fn kits_continue_stores_no_keep() {
    let records = records_after(fay_answered(), |m| {
        support::do_move(m, Move::Keep(Keep::Later));
        let person = support::who(m, "fay");
        support::do_move(m, Move::Tick { person, code: 0 });
    });
    let w = kits_page("continue-keep", records);
    open_person(&w, "fay");
    let m = support::model_of(&on_disk(&w));
    assert_eq!(m.record().keep, Some(Keep::Later));
}

// ---- PR5: the page, pack, give and the yearly look -------------------------

use refugium_node::node::Tip;
use refugium_view::app::kits_care_words as care;
use refugium_view::kits::NodeView;
use refugium_view::kits::record::{GivenWord, Pack, SeedEntry};
use refugium_view::kits::states::State;

/// A block's median time never changes, however often and however late Core is asked: the first
/// use sets it for the whole test.
fn median() -> u64 {
    static MEDIAN: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *MEDIAN.get_or_init(|| now() - 600)
}

/// `getblockchaininfo` of a synced signet node at `blocks`: the same each time.
fn chain(blocks: u64) -> serde_json::Value {
    json!({
        "chain": "signet", "blocks": blocks, "headers": blocks, "time": median() + 600,
        "mediantime": median(), "initialblockdownload": false, "pruned": false,
        "bestblockhash": format!("{blocks:064x}"),
    })
}

/// The Kits page over `records` on the node `sc`.
fn kits_page_on(name: &str, records: Vec<Record>, sc: &ScriptedCore) -> Win {
    let w = window_with(name, records, false, sc.clone());
    // Without a node the program starts on another page than the one with the file.
    w.app.global::<ShellBridge>().invoke_navigate(Route::Start);
    settle(&w.app);
    open_file(&w);
    plates_page(&w);
    press(&w, "Kits");
    settle(&w.app);
    w
}

/// Pumps until `cond` holds of the page.
fn wait(w: &Win, what: &str, cond: impl Fn(&Win) -> bool) {
    let until = Instant::now() + Duration::from_secs(60);
    while !cond(w) {
        settle(&w.app);
        assert!(Instant::now() < until, "timed out: {what}\n{}", page(w));
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn dialog(w: &Win) -> bool {
    by_role(
        w,
        AccessibleRole::TextInput,
        refugium_view::create::SAVE_FIELD_LABEL,
    )
    .is_some()
}

fn dialog_path(w: &Win) -> String {
    value(w, refugium_view::create::SAVE_FIELD_LABEL)
}

/// Save the page shown by the save dialog into the test's folder; the file's path.
fn save_page(w: &Win) -> PathBuf {
    let name = PathBuf::from(dialog_path(w));
    let path = w.dir.join(name.file_name().unwrap());
    type_in(
        w,
        refugium_view::create::SAVE_FIELD_LABEL,
        &path.display().to_string(),
    );
    press(w, "Save");
    path
}

fn no_squares(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(at) = rest.find("<svg") {
        out.push_str(&rest[..at]);
        rest = &rest[rest[at..].find("</svg>").map_or(rest.len(), |e| at + e + 6)..];
    }
    out.push_str(rest);
    out
}

/// The page the view makes of `name`'s kit at `tip`, without its squares.
fn view_page(records: &[Record], name: &str, blocks: u64, mediantime: u64) -> String {
    let node = NodeView {
        state: "Synced".into(),
        tip: Some(Tip { blocks, mediantime }),
        coins: None,
    };
    let mut seams = support::seams();
    seams.node = node.clone();
    let m = KitsModel::open(records, seams, None, false).unwrap();
    let press = refugium_view::kits::page::Press {
        node: &node,
        address: refugium_view::kits::DOWNLOAD_ADDRESS,
        release: false,
    };
    let p =
        refugium_view::kits::page::make_page(records, &m, support::who(&m, name), &press, &|_| {
            Some("<svg></svg>".into())
        })
        .unwrap();
    let dir = support::scratch(&format!("view-page-{name}-{blocks}"));
    no_squares(&std::fs::read_to_string(p.save(&dir).unwrap()).unwrap())
}

fn reads(sc: &ScriptedCore) -> usize {
    sc.calls()
        .iter()
        .filter(|m| **m == Method::GetBlockchainInfo)
        .count()
}

/// The records `mr mint` printed for one of the shared-path variants (public test seeds).
fn minted(output: &str) -> Vec<Record> {
    let card: Vec<String> = output
        .lines()
        .skip_while(|l| !(*l == "card:" || l.starts_with("card (") && l.ends_with("chunks):")))
        .skip(1)
        .take_while(|l| l.trim_start().starts_with("mr1"))
        .map(|l| l.trim().to_owned())
        .collect();
    let digest = output
        .lines()
        .find_map(|l| l.strip_prefix("card digest: "))
        .expect("a digest");
    let keys: Vec<String> = output
        .lines()
        .find_map(|l| l.split_once("): --keys \""))
        .map(|(_, rest)| {
            rest.trim_end_matches('"')
                .split("\" \"")
                .map(str::to_owned)
                .collect()
        })
        .expect("key records");
    let mut checks: Vec<String> = Vec::new();
    for part in output.split("--seat-check ").skip(1) {
        let value: String = part.chars().take_while(|c| !"` )".contains(*c)).collect();
        if value.contains(":@")
            && !value.ends_with(":@I=sc:X")
            && value.contains("=sc:")
            && !checks.contains(&value)
        {
            checks.push(value);
        }
    }
    let plates = mr_codec::api::record_plates(
        card.clone(),
        keys,
        mr_codec::Network::Signet,
        mr_codec::api::PlateUse::Cut,
    )
    .expect("plates");
    let mut records = vec![
        support::record(support::CARD_TEXT, card.join("\n")),
        support::record(support::CARD_DIGEST, digest.to_owned()),
    ];
    records.extend(
        plates
            .into_iter()
            .map(|p| support::record(support::PLATE, p)),
    );
    records.extend(
        checks
            .into_iter()
            .map(|c| support::record(support::SEAT_CHECK, c)),
    );
    records.push(support::record(support::KIT_NOTES, output.to_owned()));
    records
}

#[test]
fn kits_make_page_needs_node() {
    // No synced node: the button is off with KP-55 beside it, and nothing is written.
    let sc = ScriptedCore::new();
    let w = kits_page_on("make-tip", fay_answered(), &sc);
    open_person(&w, "fay");
    assert!(!row(&w, "page").enabled, "{}", page(&w));
    let kp55 = words::KP_55.replace("<state>", "Node not reachable");
    assert!(warns(&w, &kp55), "{}", page(&w));
    assert_eq!(written(&w), Vec::<String>::new());

    // The node answers: the page is drawn again, with the button on.
    let _ = sc.clone().synced(now());
    w.app.global::<NodeBridge>().invoke_connect();
    wait(&w, "a synced node", |w| row(w, "page").enabled);
    assert!(!warns(&w, "waits for a synced node"), "{}", page(&w));
    // The tip of one read made at the press, not the one of the connect.
    sc.clear();
    let tip = chain(331_300);
    sc.reply(Method::GetBlockchainInfo, tip.clone());
    let before = reads(&sc);
    press_row(&w, "page");
    wait(&w, "the save dialog", dialog);
    assert_eq!(reads(&sc), before + 1, "{:?}", sc.calls());
    let set = support::model_of(&support::family_setup())
        .record()
        .set
        .clone();
    let named = format!("refugium-kit-page-fay-1-{}.html", &set[..8]);
    assert!(dialog_path(&w).ends_with(&named), "{}", dialog_path(&w));
    let path = save_page(&w);
    assert_eq!(written(&w), [named]);
    let html = no_squares(&std::fs::read_to_string(&path).unwrap());
    let mediantime = tip["mediantime"].as_u64().unwrap();
    assert_eq!(html, view_page(&fay_answered(), "fay", 331_300, mediantime));
    assert_ne!(html, view_page(&fay_answered(), "fay", 324_700, mediantime));
    let m = support::model_of(&on_disk(&w));
    let fay = m.person_state(support::who(&m, "fay")).unwrap();
    assert!(fay.page.is_some(), "the move follows the written file");
    drop(w);

    for (name, output, enabled) in [
        (
            "make-written",
            include_str!("../../refugium-view/tests/goldens/kits/v4.create.txt"),
            true,
        ),
        (
            "make-unwritten",
            include_str!("../../refugium-view/tests/goldens/kits/v7.create.txt"),
            false,
        ),
    ] {
        let sc = ScriptedCore::new();
        let w = kits_page_on(name, minted(output), &sc);
        open_person(&w, "Fay");
        let _ = sc.clone().synced(now());
        w.app.global::<NodeBridge>().invoke_connect();
        settle(&w.app);
        assert!(!warns(&w, "waits for a synced node"), "{}", page(&w));
        assert_eq!(
            warns(&w, "The page cannot be made yet."),
            !enabled,
            "{}",
            page(&w)
        );
        while let Some(id) = w
            .app
            .global::<KitsBridge>()
            .get_rows()
            .iter()
            .find(|r| r.id.starts_with("box:") && !r.marked)
            .map(|r| r.id.to_string())
        {
            press_row(&w, &id);
        }
        if has_row(&w, "unsealed") {
            press_row(&w, "unsealed");
        }
        assert_eq!(row(&w, "page").enabled, enabled, "{}", page(&w));
    }
}

/// The family with Bob holding two seeds (seats 2 and 6, SEED F and SEED B).
fn two_seeds() -> Vec<Record> {
    let kits: &[(&str, &str, &[char])] = &[
        ("alice", "creator", &['O']),
        ("fay", "heir", &['E']),
        ("bob", "co-signer", &['F', 'B']),
        ("cara", "co-signer", &['C']),
        ("dan", "co-signer", &['J']),
        ("eve", "co-signer", &['L']),
        ("hal", "heir", &['H']),
    ];
    let mut r = support::setup();
    r.push(support::record(support::KIT_NOTES, support::notes(kits)));
    r
}

fn entry(seat: u8, letter: char) -> SeedEntry {
    SeedEntry {
        letter: letter.to_string(),
        seat,
        copy: "steel".into(),
        from: "plate".into(),
        passphrase: false,
        seedhammer: "erased".into(),
        code: "AF6E-5FA4".into(),
        read: "2026-12-21".into(),
        request: "r".into(),
    }
}

/// `name` ready to pack: every answer given, each seed checked, every code ticked, the page made.
fn ready(base: Vec<Record>, name: &str, seeds: &[(u8, char)]) -> Vec<Record> {
    records_after(checked(base, name, seeds), |m| {
        let person = support::who(m, name);
        support::do_move(m, Move::PageMade { person });
    })
}

/// `name` with all of [`ready`] but the page.
fn checked(base: Vec<Record>, name: &str, seeds: &[(u8, char)]) -> Vec<Record> {
    records_after(base, |m| {
        let person = support::who(m, name);
        for &(seat, _) in seeds {
            support::do_move(m, Move::InBox { person, seat });
        }
        if m.asks_oldbag(person) {
            support::do_move(
                m,
                Move::OldBag {
                    person,
                    sealed: false,
                },
            );
        }
        for &(seat, letter) in seeds {
            support::do_move(
                m,
                Move::CheckRead {
                    person,
                    entry: entry(seat, letter),
                },
            );
        }
        for code in 0..m.person_state(person).unwrap().ticks.len() {
            support::do_move(m, Move::Tick { person, code });
        }
    })
}

/// Fay's page about to be made, in a window of 1240x640 over a synced node.
fn fay_to_make(name: &str) -> (Win, ScriptedCore) {
    let sc = ScriptedCore::new();
    let records = checked(support::family_setup(), "fay", &[(1, 'E')]);
    let w = kits_page_on(name, records, &sc);
    w.app
        .window()
        .set_size(slint::LogicalSize::new(1240.0, 640.0));
    open_person(&w, "fay");
    let _ = sc.clone().synced(now());
    w.app.global::<NodeBridge>().invoke_connect();
    wait(&w, "a synced node", |w| row(w, "page").enabled);
    sc.clear();
    sc.reply(Method::GetBlockchainInfo, chain(331_300));
    (w, sc)
}

/// The element of the role and label is whole inside the 640 px window.
fn whole(w: &Win, role: AccessibleRole, label: &str) {
    let e = by_role(w, role, label).unwrap_or_else(|| panic!("no {label:?}\n{}", page(w)));
    let top = e.absolute_position().y;
    let bottom = top + e.size().height;
    assert!(
        top >= 0.0 && bottom <= 640.0,
        "{label:?} stands at {top}..{bottom}\n{}",
        page(w)
    );
}

/// `line` is the row directly under the button that makes the page.
fn stands_under_the_page_button(w: &Win, line: &str) {
    let rows = rows_in_order(w);
    let button = rows.iter().position(|(id, _)| id == "page").unwrap();
    assert_eq!(rows[button + 1].1, line, "{}", page(w));
}

/// P-B175: the line that a page was made is a result, not a warning.
#[test]
fn kits_page_made_line_is_no_warning() {
    let (w, _sc) = fay_to_make("made-plain");
    press_make_page(&w);
    wait(&w, "the save dialog", dialog);
    save_as(&w, &w.dir.join("page.html"));
    settle(&w.app);
    settle(&w.app);
    let line = words::KP_50.replace("<name>", "fay").replace(
        "<every wallet, or every wallet of the person>",
        "every wallet",
    );
    let kinds: Vec<i32> = w
        .app
        .global::<KitsBridge>()
        .get_rows()
        .iter()
        .filter(|r| r.text.as_str() == line)
        .map(|r| r.kind)
        .collect();
    assert_eq!(kinds, [0], "{}", page(&w));
}

/// The press of the button that makes the page, which may stand below the window's end.
fn press_make_page(w: &Win) {
    w.app.global::<KitsBridge>().invoke_press("page".into());
    settle(&w.app);
}

#[test]
fn kits_page_made_line_stands_at_its_button() {
    let (w, _sc) = fay_to_make("made-line");
    press_make_page(&w);
    wait(&w, "the save dialog", dialog);
    save_as(&w, &w.dir.join("page.html"));
    settle(&w.app);
    settle(&w.app);
    let line = words::KP_50.replace("<name>", "fay").replace(
        "<every wallet, or every wallet of the person>",
        "every wallet",
    );
    stands_under_the_page_button(&w, &line);
    whole(&w, AccessibleRole::Text, &line);
    whole(&w, AccessibleRole::Button, words::BUTTON_PACK);
}

#[test]
fn kits_page_refusal_stands_at_its_button() {
    let failed = "The page could not be made. Nothing was saved. Close the Refugium, open it \
                  again and try once more.";
    let (w, sc) = fay_to_make("refused-line");
    sc.clear();
    sc.fail(
        Method::GetBlockchainInfo,
        refugium_node::core::Failure::Rpc {
            code: -1,
            message: "refused".to_owned(),
        },
    );
    press_make_page(&w);
    wait(&w, "the read's answer", |w| warns(w, failed));
    settle(&w.app);
    stands_under_the_page_button(&w, failed);
    whole(&w, AccessibleRole::Text, failed);

    // A file that cannot be written: said in the dialog, and at the button after Go back.
    sc.clear();
    sc.reply(Method::GetBlockchainInfo, chain(331_300));
    press_make_page(&w);
    wait(&w, "the save dialog", dialog);
    assert!(!warns(&w, failed), "{}", page(&w));
    save_as(&w, &w.dir.join("no-such-folder").join("page.html"));
    let said = w.app.global::<KitsBridge>().get_save_message().to_string();
    assert!(!said.is_empty());
    press(&w, "Go back");
    settle(&w.app);
    stands_under_the_page_button(&w, &said);
    whole(&w, AccessibleRole::Text, &said);

    // The file is written but the move cannot be saved: said at the button too.
    sc.clear();
    sc.reply(Method::GetBlockchainInfo, chain(331_300));
    press_make_page(&w);
    wait(&w, "the save dialog", dialog);
    w.ops.full.store(true, Ordering::SeqCst);
    save_as(&w, &w.dir.join("page.html"));
    settle(&w.app);
    settle(&w.app);
    let rows = rows_in_order(&w);
    let button = rows.iter().position(|(id, _)| id == "page").unwrap();
    let under = rows[button + 1].1.clone();
    assert!(under.contains("w.dat"), "{}", page(&w));
    whole(&w, AccessibleRole::Text, &under);
}

/// `name`'s ready kit packed, with `bag` for a bag and the empty string for a pouch.
fn packed(base: Vec<Record>, name: &str, bag: &str) -> Vec<Record> {
    records_after(base, |m| {
        let person = support::who(m, name);
        let how = if bag.is_empty() {
            Pack::Pouch
        } else {
            Pack::Bag
        };
        support::do_move(
            m,
            Move::Packed {
                person,
                how,
                bag: bag.to_owned(),
            },
        );
    })
}

/// The row ids of the open pack question.
fn asked_ids(w: &Win) -> Vec<String> {
    w.app
        .global::<KitsBridge>()
        .get_rows()
        .iter()
        .map(|r| r.id.to_string())
        .filter(|i| ["title", "cannot-find", "pack-yes", "pack-no", "bag"].contains(&i.as_str()))
        .collect()
}

fn state_on_disk(w: &Win, name: &str) -> Option<State> {
    let m = support::model_of(&on_disk(w));
    m.state(support::who(&m, name))
}

#[test]
fn kits_pack_screens() {
    let records = ready(two_seeds(), "bob", &[(2, 'F'), (6, 'B')]);
    let kp58 = body(&care::KP_58.replace("<name>", "bob"));
    let kp60 = |l: &str| body(&care::KP_60.replace("<L>", l));
    for second in ["pack-no", "pack-yes"] {
        let w = kits_page(&format!("pack-{second}"), records.clone());
        open_person(&w, "bob");
        press_row(&w, "pack");
        assert_eq!(asked_ids(&w), ["title", "cannot-find"], "{}", page(&w));
        assert_eq!(field_label(&w, "title"), kp58);
        // This person's kit and no other.
        for other in ["fay", "hal", "cara"] {
            assert!(!warns(&w, other), "{}", page(&w));
        }
        type_row(&w, "title", "SEED F");
        assert_eq!(asked_ids(&w), ["pack-yes", "pack-no"], "{}", page(&w));
        assert!(warns(&w, &kp60("F")), "{}", page(&w));
        press_row(&w, "pack-yes");
        assert_eq!(asked_ids(&w), ["title", "cannot-find"], "{}", page(&w));
        type_row(&w, "title", "SEED B");
        assert!(warns(&w, &kp60("B")), "{}", page(&w));
        assert!(!warns(&w, "Put the plates"), "{}", page(&w));
        press_row(&w, second);
        assert!(asked_ids(&w).is_empty(), "{}", page(&w));
        let text = if second == "pack-no" {
            care::KP_61_SEVERAL
                .replace("<name>", "bob")
                .replace("<seeds>", "SEED B")
        } else {
            care::KP_62.replace("<NAME>", "BOB")
        };
        assert!(warns(&w, &text), "{}", page(&w));
        assert_eq!(state_on_disk(&w, "bob"), Some(State::ReadyToPack));
    }
}

#[test]
fn kits_pack_bag_is_packed_by_its_number() {
    let records = ready(support::family_setup(), "fay", &[(1, 'E')]);
    let w = kits_page("pack-bag", records);
    open_person(&w, "fay");
    press_row(&w, "pack");
    type_row(&w, "title", "SEED E");
    press_row(&w, "pack-yes");
    // Fay's bag: nothing is marked before the number.
    assert_eq!(asked_ids(&w), ["bag"], "{}", page(&w));
    // Spec 9.1: a bag is marked by its number, never by the pouch's button.
    assert!(!has_row(&w, "pouch-closed"), "{}", page(&w));
    type_row(&w, "bag", "");
    assert_eq!(asked_ids(&w), ["bag"], "{}", page(&w));
    type_row(&w, "bag", "778-1");
    assert!(asked_ids(&w).is_empty(), "{}", page(&w));
    assert!(!has_row(&w, "pack"), "{}", page(&w));
    let m = support::model_of(&on_disk(&w));
    let fay = m.person_state(support::who(&m, "fay")).unwrap();
    assert_eq!(fay.packed.as_ref().unwrap().bag, "778-1");
}

#[test]
fn kits_pack_lines_stand_for_the_button() {
    let w = kits_page("pack-lines", fay_answered());
    open_person(&w, "fay");
    assert!(!has_row(&w, "pack"), "{}", page(&w));
    assert!(shows(&w, words::STEP_PACK), "{}", page(&w));
    let page_line = care::KP_57_PAGE.replace("<name>", "fay");
    assert!(warns(&w, &page_line), "{}", page(&w));
    assert!(
        warns(&w, &care::KP_57_CARD.replace("<k>", "1")),
        "{}",
        page(&w)
    );
}

/// The page's rows as `(id, text)`, in order.
fn rows_in_order(w: &Win) -> Vec<(String, String)> {
    w.app
        .global::<KitsBridge>()
        .get_rows()
        .iter()
        .map(|r| (r.id.to_string(), r.text.to_string()))
        .collect()
}

/// Pack `name`'s kit up to the last screen: each plate's title typed, each question answered yes.
fn pack_to_the_end(w: &Win, letters: &[char]) {
    press_row(w, "pack");
    for letter in letters {
        type_row(w, "title", &format!("SEED {letter}"));
        press_row(w, "pack-yes");
    }
}

/// The pouch's button stands under every line of the last screen.
fn pouch_button_is_last(w: &Win, last_line: &str) {
    let rows = rows_in_order(w);
    let line = rows.iter().position(|(_, t)| t == last_line);
    let button = rows.iter().position(|(id, _)| id == "pouch-closed");
    assert!(line.is_some() && button > line, "{}", page(w));
    assert_eq!(row(w, "pouch-closed").text, "The pouch is closed");
}

#[test]
fn kits_pack_pouch_is_marked_by_its_button() {
    let records = ready(two_seeds(), "bob", &[(2, 'F'), (6, 'B')]);
    let w = kits_page("pouch-mark", records);
    open_person(&w, "bob");
    pack_to_the_end(&w, &['F', 'B']);
    let kept = care::KP_63.replace("<L>", "B").replace("<name>", "bob");
    pouch_button_is_last(&w, &kept);
    // A failed save marks nothing, as for a bag.
    let before = file_bytes(&w);
    w.ops.full.store(true, Ordering::SeqCst);
    press_row(&w, "pouch-closed");
    w.ops.full.store(false, Ordering::SeqCst);
    assert_eq!(file_bytes(&w), before);
    assert!(!has_row(&w, "give"), "{}", page(&w));
    pack_to_the_end(&w, &['F', 'B']);
    assert_eq!(file_bytes(&w), before);
    press_row(&w, "pouch-closed");
    assert!(!has_row(&w, "pouch-closed"), "{}", page(&w));
    assert!(!has_row(&w, "pack"), "{}", page(&w));
    assert!(has_row(&w, "give"), "{}", page(&w));
    let m = support::model_of(&on_disk(&w));
    let bob = m.person_state(support::who(&m, "bob")).unwrap();
    let packed = bob.packed.as_ref().unwrap();
    assert_eq!((packed.how, packed.bag.as_str()), (Pack::Pouch, ""));
    assert!(!packed.day.is_empty());
}

#[test]
fn kits_pack_own_set_is_packed_and_not_given() {
    let records = ready(two_seeds(), "alice", &[(0, 'O')]);
    let w = kits_page("pouch-own", records);
    press(
        &w,
        &format!("{}, {}", words::BUTTON_PACK, words::OWN_SPARE_SET),
    );
    pack_to_the_end(&w, &['O']);
    pouch_button_is_last(&w, care::KP_62_OWN);
    press_row(&w, "pouch-closed");
    for id in ["pouch-closed", "pack", "give"] {
        assert!(!has_row(&w, id), "{id}: {}", page(&w));
    }
    assert_eq!(state_on_disk(&w, "alice"), Some(State::Packed));
}

#[test]
fn kits_pack_pouch_press_during_a_save_marks_nothing() {
    let records = ready(two_seeds(), "bob", &[(2, 'F'), (6, 'B')]);
    let w = kits_page("pouch-busy", records);
    open_person(&w, "bob");
    pack_to_the_end(&w, &['F', 'B']);
    // Another save: a Save as, which is still writing when the press arrives.
    let save = w.app.global::<SaveLoadBridge>();
    save.invoke_header_save_as();
    save.set_save_to(w.dir.join("other.dat").display().to_string().into());
    save.set_save_password("pw".into());
    save.set_save_again("pw".into());
    save.invoke_save_press();
    assert!(save.get_running(), "{}", save.get_save_message());
    w.app
        .global::<KitsBridge>()
        .invoke_press("pouch-closed".into());
    settle(&w.app);
    assert!(warns(&w, words::NOT_SAVED_BUSY), "{}", page(&w));
    assert!(has_row(&w, "pouch-closed"), "{}", page(&w));
    assert!(!has_row(&w, "give"), "{}", page(&w));
    // The next press, with no save running, packs it: into the new file, and the old one
    // never took the mark.
    pump_until(&w.app, "the Save as runs on", |a| {
        !a.global::<SaveLoadBridge>().get_running()
    });
    settle(&w.app);
    press_row(&w, "pouch-closed");
    assert!(!warns(&w, words::NOT_SAVED_BUSY), "{}", page(&w));
    assert_eq!(state_on_disk(&w, "bob"), Some(State::ReadyToPack));
    let mut new = refugium_view::saveload::file::OpenFile::open(
        &support::services(w.ops.clone()),
        &w.dir.join("other.dat"),
        refugium_view::saveload::format::Password::new("pw"),
    )
    .unwrap();
    let m = support::model_of(&new.body().items[0].records);
    new.close();
    assert_eq!(m.state(support::who(&m, "bob")), Some(State::Packed));
}

#[test]
fn kits_give_pouch_by_a_plate_title() {
    let records = ready(two_seeds(), "bob", &[(2, 'F'), (6, 'B')]);
    let w = kits_page("pouch-give", records);
    open_person(&w, "bob");
    pack_to_the_end(&w, &['F', 'B']);
    press_row(&w, "pouch-closed");
    press_row(&w, "give");
    assert_eq!(
        field_label(&w, "word"),
        care::KP_64.replace("<name>", "bob").replace("<n>", "1")
    );
    // The other plate's title is not the one asked for.
    let before = file_bytes(&w);
    for wrong in ["SEED X", "SEED B"] {
        type_row(&w, "word", wrong);
        assert_eq!(row(&w, "word").note.as_str(), care::KP_68, "{}", page(&w));
        assert_eq!(file_bytes(&w), before);
    }
    type_row(&w, "word", "SEED F");
    assert!(!has_row(&w, "word"), "{}", page(&w));
    assert!(!has_row(&w, "give"), "{}", page(&w));
    let m = support::model_of(&on_disk(&w));
    let bob = support::who(&m, "bob");
    assert_eq!(m.state(bob), Some(State::Given));
}

/// The shared-letter card (seats 0 and 1 are SEED A, seat 2 SEED C) with bob's pouch packed:
/// dan at seat 0, bob at seat 1, cara (the owner) at seat 2.
fn shared_letter_pouch() -> Vec<Record> {
    let (mut card, mut rest) = (Vec::new(), Vec::new());
    for line in include_str!("fixtures/kits_shared_letter.txt").lines() {
        match line.split_once(' ') {
            Some(("card", c)) => card.push(c),
            Some(("digest", d)) => rest.push(support::record(support::CARD_DIGEST, d)),
            Some(("plate", p)) => rest.push(support::record(support::PLATE, p)),
            Some(("check", c)) => rest.push(support::record(support::SEAT_CHECK, c)),
            _ => {}
        }
    }
    let mut records = vec![support::record(support::CARD_TEXT, card.join("\n"))];
    records.extend(rest);
    let names = refugium_view::kits::people::Names {
        by_seat: (0..)
            .zip(["dan", "bob", "cara"].map(str::to_owned))
            .collect(),
        owner: 2,
        one_person: Default::default(),
    };
    let mut m = KitsModel::open(&records, support::seams(), Some(&names), false).unwrap();
    let person = support::who(&m, "bob");
    support::do_move(
        &mut m,
        Move::CheckRead {
            person,
            entry: entry(1, 'A'),
        },
    );
    for code in 0..m.person_state(person).unwrap().ticks.len() {
        support::do_move(&mut m, Move::Tick { person, code });
    }
    support::do_move(&mut m, Move::PageMade { person });
    support::do_move(
        &mut m,
        Move::Packed {
            person,
            how: Pack::Pouch,
            bag: String::new(),
        },
    );
    records.push(support::record(support::KITS, m.record().to_bytes()));
    records
}

#[test]
fn kits_give_pouch_of_a_shared_title_asks_whose() {
    let w = kits_page("pouch-shared", shared_letter_pouch());
    open_person(&w, "bob");
    press_row(&w, "give");
    let before = file_bytes(&w);
    type_row(&w, "word", "SEED C");
    assert_eq!(row(&w, "word").note.as_str(), care::KP_68, "{}", page(&w));
    type_row(&w, "word", "SEED A");
    // The title alone does not give it: the second question, with an empty field.
    let whose = care::KP_64A
        .replace("<other>", "dan")
        .replace("<name>", "bob");
    assert_eq!(field_label(&w, "word"), whose);
    assert_eq!(value(&w, &whose), "");
    assert_eq!(row(&w, "word").note.as_str(), "", "{}", page(&w));
    type_row(&w, "word", "dan");
    assert_eq!(row(&w, "word").note.as_str(), care::KP_68, "{}", page(&w));
    assert_eq!(file_bytes(&w), before);
    type_row(&w, "word", "bob");
    assert!(!has_row(&w, "word"), "{}", page(&w));
    let m = support::model_of(&on_disk(&w));
    assert_eq!(m.state(support::who(&m, "bob")), Some(State::Given));
}

#[test]
fn kits_pack_drops_on_a_move() {
    let records = ready(support::family_setup(), "fay", &[(1, 'E')]);
    let w = kits_page("pack-drop", records);
    open_person(&w, "fay");
    press_row(&w, "pack");
    type_row(&w, "title", "SEED X");
    let refused = care::KP_59.replace("<name>", "fay").replace("<L>", "E");
    assert_eq!(row(&w, "title").note.as_str(), refused, "{}", page(&w));
    // Spec 9.1: KP-70, and nothing is marked before it is answered.
    let before = file_bytes(&w);
    press_row(&w, "cannot-find");
    let asked = care::KP_70.replace("<name>", "fay");
    assert!(shows(&w, &body(&asked)), "{}", page(&w));
    assert!(
        has_row(&w, "gone-lost") && !has_row(&w, "title"),
        "{}",
        page(&w)
    );
    assert_eq!(file_bytes(&w), before);
    open_person(&w, "fay");
    assert!(has_row(&w, "pack"), "{}", page(&w));
    // Another person shows: the open packing is gone, and its words with it.
    press_row(&w, "pack");
    type_row(&w, "title", "SEED X");
    open_person(&w, "hal");
    open_person(&w, "fay");
    assert!(has_row(&w, "pack"), "{}", page(&w));
    assert!(!has_row(&w, "title"), "{}", page(&w));
    assert_eq!(state_on_disk(&w, "fay"), Some(State::ReadyToPack));
}

#[test]
fn kits_pack_confirmed_loss_clears_the_open_title() {
    let records = ready(support::family_setup(), "fay", &[(1, 'E')]);
    let w = kits_page("pack-loss", records);
    open_person(&w, "fay");
    press_row(&w, "pack");
    type_row(&w, "title", "SEED X");
    press_row(&w, "cannot-find");
    pause();
    press_row(&w, "gone-lost");
    assert_eq!(state_on_disk(&w, "fay"), Some(State::Gone));
    assert!(!has_row(&w, "title"), "{}", page(&w));
}

#[test]
fn kits_pack_prompt_is_not_cut() {
    let records = ready(support::family_setup(), "fay", &[(1, 'E')]);
    let w = kits_page("pack-width", records);
    w.app
        .window()
        .set_size(slint::LogicalSize::new(1240.0, 40000.0));
    open_person(&w, "fay");
    press_row(&w, "pack");
    type_row(&w, "title", "SEED E");
    press_row(&w, "pack-yes");
    let e = field(&w, &field_label(&w, "bag"));
    let right = e.absolute_position().x + e.size().width;
    assert!(right <= 1240.0, "the field ends at {right}\n{}", page(&w));
    // The prompt is longer than one line: an elided label would be one line high.
    let fields: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(&w.app, "KitsField").collect();
    assert_eq!(fields.len(), 1);
    // What stands above the input is the prompt and one space.
    let above = e.absolute_position().y - fields[0].absolute_position().y;
    assert!(above > 40.0, "the prompt is {above} high\n{}", page(&w));
}

#[test]
fn kits_give_needs_the_word() {
    let records = packed(
        ready(support::family_setup(), "fay", &[(1, 'E')]),
        "fay",
        "778-1",
    );
    let w = kits_page("give-bag", records);
    open_person(&w, "fay");
    assert!(!has_row(&w, "word"), "{}", page(&w));
    press_row(&w, "give");
    assert_eq!(
        field_label(&w, "word"),
        care::KP_65.replace("<name>", "fay")
    );
    let before = file_bytes(&w);
    type_row(&w, "word", "999");
    assert_eq!(row(&w, "word").note.as_str(), care::KP_68, "{}", page(&w));
    assert_eq!(file_bytes(&w), before);
    type_row(&w, "word", "7781");
    assert!(!has_row(&w, "word"), "{}", page(&w));
    assert!(!has_row(&w, "give"), "{}", page(&w));
    assert_eq!(state_on_disk(&w, "fay"), Some(State::Given));
}

#[test]
fn kits_unpack_asks() {
    let records = packed(
        ready(support::family_setup(), "fay", &[(1, 'E')]),
        "fay",
        "778-1",
    );
    let w = kits_page("unpack", records);
    open_person(&w, "fay");
    let before = file_bytes(&w);
    press_row(&w, "unpack");
    assert!(warns(&w, &body(care::KP_66)), "{}", page(&w));
    press_row(&w, "unpack-no");
    assert_eq!(file_bytes(&w), before);
    press_row(&w, "unpack");
    press_row(&w, "unpack-yes");
    assert_eq!(state_on_disk(&w, "fay"), Some(State::ReadyToPack));
}

#[test]
fn kits_given_kit_says_since_when() {
    let records = records_after(
        packed(
            ready(support::family_setup(), "fay", &[(1, 'E')]),
            "fay",
            "778-1",
        ),
        |m| {
            let person = support::who(m, "fay");
            support::do_move(
                m,
                Move::Given {
                    person,
                    word: GivenWord::Seal,
                },
            );
        },
    );
    let held = support::model_of(&records);
    let since = held.held_since(support::who(&held, "fay")).unwrap();
    let w = kits_page("given-since", records);
    open_person(&w, "fay");
    assert!(warns(&w, &since), "{}", page(&w));
}

#[test]
fn kits_yearly_look_buttons() {
    let records = records_after(
        packed(
            ready(support::family_setup(), "hal", &[(7, 'H')]),
            "hal",
            "123",
        ),
        |m| {
            let person = support::who(m, "hal");
            support::do_move(
                m,
                Move::Given {
                    person,
                    word: GivenWord::Seal,
                },
            );
        },
    );
    let w = kits_page("yearly", aged(records));
    let ask = "Look at hal's seal.";
    assert!(warns(&w, ask), "{}", page(&w));
    let hal = {
        let m = support::model_of(&support::family_setup());
        support::who(&m, "hal")
    };
    let closed = format!("look:{hal}");
    let gone = format!("look-gone:{hal}");
    assert_eq!(row(&w, &closed).text.as_str(), "It is closed");
    assert_eq!(row(&w, &gone).text.as_str(), "It is open or gone");
    // PR6 leg: KP-76a, the record unchanged before the answer, and leaving asks KP-69 again.
    let before = file_bytes(&w);
    press_row(&w, &gone);
    assert!(
        has_row(&w, "opened-yes") && has_row(&w, "opened-no"),
        "{}",
        page(&w)
    );
    assert!(warns(&w, "Did hal open it"), "{}", page(&w));
    assert_eq!(file_bytes(&w), before);
    press_row(&w, "list");
    assert!(warns(&w, ask), "{}", page(&w));
    press_row(&w, &closed);
    assert!(!warns(&w, ask), "{}", page(&w));
    assert!(!has_row(&w, &closed), "{}", page(&w));
    let m = support::model_of(&on_disk(&w));
    let seals = &m.person_state(hal).unwrap().seals;
    assert_eq!(seals.len(), 1);
    assert!(seals[0].ok);
}

#[test]
fn kits_yearly_look_of_a_holder() {
    // KP-69a: the two buttons act as KP-69's two.
    let records = records_after(
        packed(
            ready(support::family_setup(), "hal", &[(7, 'H')]),
            "hal",
            "123",
        ),
        |m| {
            let person = support::who(m, "hal");
            support::do_move(
                m,
                Move::Given {
                    person,
                    word: GivenWord::Holder,
                },
            );
        },
    );
    let w = kits_page("yearly-holder", aged(records));
    let ask = "Does hal still have the kit?";
    assert!(warns(&w, ask), "{}", page(&w));
    let hal = {
        let m = support::model_of(&support::family_setup());
        support::who(&m, "hal")
    };
    let there = format!("look:{hal}");
    let gone = format!("look-gone:{hal}");
    assert_eq!(row(&w, &there).text.as_str(), "Yes, it is there");
    assert_eq!(row(&w, &gone).text.as_str(), "No, it is gone");
    // It does what KP-69's second button does.
    let before = file_bytes(&w);
    press_row(&w, &gone);
    assert!(has_row(&w, "opened-yes"), "{}", page(&w));
    assert_eq!(file_bytes(&w), before);
    press_row(&w, "list");
    press_row(&w, &there);
    assert!(!warns(&w, ask), "{}", page(&w));
    let m = support::model_of(&on_disk(&w));
    let seals = &m.person_state(hal).unwrap().seals;
    assert_eq!(seals.len(), 1);
    assert!(seals[0].ok);
}

/// How many of the window's drawn rows hold `text`.
fn rows_hold(w: &Win, text: &str) -> usize {
    w.app
        .global::<KitsBridge>()
        .get_rows()
        .iter()
        .filter(|r| r.value.contains(text) || r.text.contains(text) || r.note.contains(text))
        .count()
}

#[test]
fn kits_late_save_keeps_the_next_persons_fields() {
    // KP-51: fay's save answers while hal's own text is typed.
    let records = records_after(support::family_setup(), both_heirs_checked);
    let w = kits_page("late-arranged", records);
    open_person(&w, "fay");
    let label = field_label(&w, "arranged");
    click_in(&w, &label);
    keys_at_once(&w, "arranged");
    common::enter(w.app.window());
    assert!(w.app.global::<SaveLoadBridge>().get_running());
    by_role(&w, AccessibleRole::Button, "All kits")
        .unwrap()
        .invoke_accessible_default_action();
    let hal = w
        .app
        .global::<KitsBridge>()
        .get_rows()
        .iter()
        .find(|r| r.note.ends_with(", hal"))
        .unwrap();
    by_role(&w, AccessibleRole::Button, &hal.note)
        .unwrap()
        .invoke_accessible_default_action();
    let label = field_label(&w, "arranged");
    field(&w, &label).set_accessible_value("arr".to_owned());
    assert!(w.app.global::<SaveLoadBridge>().get_running());
    settle(&w.app);
    assert_eq!(row(&w, "arranged").value, "arr", "{}", page(&w));

    // KP-31: hal's check file answers while fay's code is saved.
    let records = records_after(support::family_setup(), |m| {
        for (name, seat) in [("fay", 1u8), ("hal", 7u8)] {
            let person = support::who(m, name);
            support::do_move(m, Move::InBox { person, seat });
            support::do_move(
                m,
                Move::OldBag {
                    person,
                    sealed: false,
                },
            );
        }
    });
    let w = kits_page("late-code", records);
    let request = to_request_again(&w);
    let code = read_check_of(&w, &request, 'E', 1, false);
    let hal = support::check_file(&support::family_model(), &request, 'H', 7).to_text();
    let path = w.dir.join("check-hal.txt");
    std::fs::write(&path, &hal).unwrap();
    w.picks.hold.set(true);
    w.picks.next.borrow_mut().push(Some(path));
    press_row(&w, "read");
    let label = field_label(&w, "code");
    click_in(&w, &label);
    keys_at_once(&w, &code);
    // The answer waits in the queue before the save starts, so it is always taken first.
    let held: Vec<_> = w.picks.held.borrow_mut().drain(..).collect();
    for (reply, a) in held {
        reply(a);
    }
    common::enter(w.app.window());
    assert!(w.app.global::<SaveLoadBridge>().get_running());
    settle(&w.app);
    assert!(has_row(&w, "code"), "{}", page(&w));
}

#[test]
fn kits_saved_retry_takes_the_failure_line() {
    let w = kits_page("stale-failure", fay_answered());
    open_person(&w, "fay");
    w.ops.full.store(true, Ordering::SeqCst);
    type_row(&w, "end", &fay_ends()[0]);
    let failed = w
        .app
        .global::<KitsBridge>()
        .get_rows()
        .iter()
        .find(|r| r.kind == 5)
        .expect("the failure line")
        .text
        .to_string();
    w.ops.full.store(false, Ordering::SeqCst);
    let label = field_label(&w, "end");
    enter_in(&w, &label);
    settle(&w.app);
    let m = support::model_of(&on_disk(&w));
    let fay = m.person_state(support::who(&m, "fay")).unwrap();
    assert_eq!(fay.ticks.iter().filter(|t| **t).count(), 1);
    assert!(!warns(&w, &failed), "{failed}\n{}", page(&w));
}

#[test]
fn kits_close_wipes_the_drawn_rows() {
    for way in ["Close", "Esc"] {
        let records = records_after(support::family_setup(), both_heirs_checked);
        let w = kits_page(&format!("close-rows-{way}"), records);
        open_person(&w, "fay");
        for id in ["end", "arranged"] {
            type_in(&w, &field_label(&w, id), TYPED);
        }
        assert!(rows_hold(&w, TYPED) > 0, "{}", page(&w));
        if way == "Close" {
            press(&w, "Close");
        } else {
            common::press(w.app.window(), slint::platform::Key::Escape);
            settle(&w.app);
        }
        assert_ne!(route(&w), Route::RailKits);
        assert_eq!(rows_hold(&w, TYPED), 0, "{way}");
    }
}

#[test]
fn kits_enter_during_a_save_is_said() {
    let w = kits_page("held-enter", fay_answered());
    open_person(&w, "fay");
    let ends = fay_ends();
    click_in(&w, words::STEP_CHECK);
    keys_at_once(&w, &ends[0]);
    common::enter(w.app.window());
    assert!(w.app.global::<SaveLoadBridge>().get_running());
    keys_at_once(&w, &ends[1]);
    common::enter(w.app.window());
    // Said at once, while the save still runs, and nothing is taken.
    assert!(w.app.global::<SaveLoadBridge>().get_running());
    assert_eq!(row(&w, "end").note, words::NOT_SAVED_BUSY, "{}", page(&w));
    settle(&w.app);
    // A second turn: the field takes what the save left and selects it.
    settle(&w.app);
    assert_ne!(row(&w, "end").note, words::NOT_SAVED_BUSY, "{}", page(&w));
    assert_eq!(value(&w, words::STEP_CHECK), ends[1], "{}", page(&w));
    // The next typing replaces the text; it does not join it.
    keys(&w, &ends[2]);
    assert_eq!(value(&w, words::STEP_CHECK), ends[2], "{}", page(&w));
    // The refused Enter stored nothing: one tick.
    let m = support::model_of(&on_disk(&w));
    let fay = m.person_state(support::who(&m, "fay")).unwrap();
    assert_eq!(fay.ticks.iter().filter(|t| **t).count(), 1);
}

#[test]
fn kits_save_failed_after_close_is_said() {
    let w = kits_page("closed-fail", support::family_setup());
    open_person(&w, "fay");
    let before = file_bytes(&w);
    w.ops.full.store(true, Ordering::SeqCst);
    let label = row(&w, "box:1").note.to_string();
    for label in [label.as_str(), "Close"] {
        by_role(&w, AccessibleRole::Button, label)
            .unwrap_or_else(|| panic!("no button {label:?}\n{}", page(&w)))
            .invoke_accessible_default_action();
    }
    assert!(w.app.global::<SaveLoadBridge>().get_running());
    assert_ne!(route(&w), Route::RailKits);
    settle(&w.app);
    w.ops.full.store(false, Ordering::SeqCst);
    assert_eq!(file_bytes(&w), before);
    // Kits opens again: the failure is said, once.
    let failed = |w: &Win| {
        let rows = w.app.global::<KitsBridge>().get_rows();
        rows.iter()
            .filter(|r| r.kind == 5 && r.text.contains("w.dat"))
            .count()
    };
    w.app.global::<KitsBridge>().invoke_open();
    settle(&w.app);
    assert_eq!(failed(&w), 1, "{}", page(&w));
    press(&w, "Close");
    w.app.global::<KitsBridge>().invoke_open();
    settle(&w.app);
    assert_eq!(failed(&w), 0, "{}", page(&w));
}

#[test]
fn kits_unchecked_restore_has_no_button() {
    init();
    let dir = support::scratch("unchecked-restore");
    let ops = support::ops();
    let svc = support::services(ops.clone());
    // A Restore item (kind 2) with the family's cards, its Check not passed.
    refugium_view::saveload::file::OpenFile::create(
        &svc,
        &dir.join("r.dat"),
        refugium_view::saveload::format::Password::new("pw"),
        2,
        // A Restore draft on step 5 (record kind 0x0008).
        [support::setup(), vec![support::record(8, vec![5])]].concat(),
    )
    .unwrap()
    .close();
    let w = window_of("unchecked-restore-w", support::setup(), false);
    open_path(&w, &dir.join("r.dat"));
    assert_eq!(route(&w), Route::Restore);
    plates_page(&w);
    assert!(!has_button(&w, "Kits"), "{:?}", route(&w));
}

#[test]
fn kits_dashboard_opens_and_closes() {
    let w = window("dashboard-close", fay_answered());
    open_file(&w);
    plates_page(&w);
    w.app.invoke_open_profile(0);
    w.app
        .global::<DashboardBridge>()
        .set_setups(slint::ModelRc::new(slint::VecModel::from(vec![
            mr_gui::ui::SetupItem::default(),
        ])));
    settle(&w.app);
    assert_eq!(route(&w), Route::Overview);
    press(&w, "Kits");
    assert_eq!(route(&w), Route::RailKits);
    press(&w, "Close");
    assert_eq!(route(&w), Route::Overview);
}

#[test]
fn kits_refusal_note_stays() {
    let w = kits_page("note-stays", support::setup());
    let label = name_label('F');
    type_in(&w, &label, "Bob & Sue");
    enter_in(&w, &label);
    let refusal = words::KP_96.replace("<character>", "&");
    let other = name_label('E');
    type_in(&w, &other, "Fay");
    assert_eq!(row(&w, "name:2").note.as_str(), refusal, "{}", page(&w));
}

#[test]
fn kits_rail_leaves_no_typed_text() {
    let records = records_after(support::family_setup(), both_heirs_checked);
    let w = kits_page("rail-wipe", records);
    open_person(&w, "fay");
    for id in ["end", "arranged"] {
        type_in(&w, &field_label(&w, id), TYPED);
    }
    assert!(rows_hold(&w, TYPED) > 0, "{}", page(&w));
    plates_page(&w);
    assert_eq!(rows_hold(&w, TYPED), 0, "{}", page(&w));
}

/// Fay's page with the node synced and one read of it to be answered.
fn synced_fay(name: &str) -> (Win, ScriptedCore) {
    let sc = ScriptedCore::new();
    let w = kits_page_on(name, fay_answered(), &sc);
    open_person(&w, "fay");
    let _ = sc.clone().synced(now());
    w.app.global::<NodeBridge>().invoke_connect();
    wait(&w, "a synced node", |w| row(w, "page").enabled);
    sc.clear();
    sc.reply(Method::GetBlockchainInfo, chain(331_300));
    (w, sc)
}

fn save_as(w: &Win, path: &Path) {
    type_in(
        w,
        refugium_view::create::SAVE_FIELD_LABEL,
        &path.display().to_string(),
    );
    press(w, "Save");
}

#[test]
fn kits_page_file_asks_before_replacing() {
    let (w, _sc) = synced_fay("page-replace");
    let before = file_bytes(&w);
    press_row(&w, "page");
    wait(&w, "the save dialog", dialog);
    let b = w.app.global::<KitsBridge>();
    // The open save file is refused, and nothing is written.
    save_as(&w, &w.dir.join("w.dat"));
    assert_eq!(
        b.get_save_message().as_str(),
        refugium_view::saveload::texts::T29
    );
    assert_eq!(file_bytes(&w), before);
    // Another file that is there is asked about first.
    let old = w.dir.join("old.html");
    std::fs::write(&old, "old").unwrap();
    save_as(&w, &old);
    assert!(b.get_save_ask_replace());
    assert_eq!(std::fs::read_to_string(&old).unwrap(), "old");
    assert_eq!(file_bytes(&w), before);
    // The question was about that file: [Replace] with another path asks about that one.
    let other = w.dir.join("other.html");
    std::fs::write(&other, "other").unwrap();
    type_in(
        &w,
        refugium_view::create::SAVE_FIELD_LABEL,
        &other.display().to_string(),
    );
    press(&w, "Replace");
    assert_eq!(std::fs::read_to_string(&other).unwrap(), "other");
    assert!(b.get_save_ask_replace());
    type_in(
        &w,
        refugium_view::create::SAVE_FIELD_LABEL,
        &old.display().to_string(),
    );
    press(&w, "Replace");
    press(&w, "Replace");
    let got = std::fs::read_to_string(&old).unwrap();
    assert!(got.starts_with("<!doctype html>"), "{got}");
    let m = support::model_of(&on_disk(&w));
    let fay = m.person_state(support::who(&m, "fay")).unwrap();
    assert!(fay.page.is_some());
}

#[test]
fn kits_page_save_failed_marks_nothing() {
    let (w, _sc) = synced_fay("page-fail");
    let before = file_bytes(&w);
    press_row(&w, "page");
    wait(&w, "the save dialog", dialog);
    // A page file that cannot be written: nothing is marked, and the dialog stays.
    save_as(&w, &w.dir.join("no-such-folder").join("page.html"));
    assert!(dialog(&w), "{}", page(&w));
    assert_eq!(file_bytes(&w), before);
    w.ops.full.store(true, Ordering::SeqCst);
    let path = w.dir.join("page.html");
    save_as(&w, &path);
    assert!(path.exists(), "{}", page(&w));
    assert!(warns(&w, "w.dat"), "{}", page(&w));
    assert_eq!(file_bytes(&w), before);
}

#[test]
fn kits_page_late_answer_is_dropped() {
    let (w, _sc) = synced_fay("page-late");
    let before = file_bytes(&w);
    let b = w.app.global::<KitsBridge>();
    // Another page shows before the answer is taken.
    b.invoke_press("page".into());
    b.invoke_press("list".into());
    for _ in 0..200 {
        settle(&w.app);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!dialog(&w), "{}", page(&w));
    open_person(&w, "fay");
    assert!(!dialog(&w), "{}", page(&w));
    assert_eq!(written(&w), Vec::<String>::new());
    assert_eq!(file_bytes(&w), before);
}

#[test]
fn kits_page_failed_read_is_said() {
    let (w, sc) = synced_fay("page-no-read");
    let before = file_bytes(&w);
    sc.clear();
    sc.fail(
        Method::GetBlockchainInfo,
        refugium_node::core::Failure::Rpc {
            code: -1,
            message: "refused".to_owned(),
        },
    );
    press_row(&w, "page");
    wait(&w, "the read's answer", |w| {
        warns(w, "The page could not be made. Nothing was saved.")
    });
    assert!(!dialog(&w), "{}", page(&w));
    assert_eq!(written(&w), Vec::<String>::new());
    assert_eq!(file_bytes(&w), before);
}

#[test]
fn kits_pack_and_give_drop_on_close() {
    let records = ready(support::family_setup(), "fay", &[(1, 'E')]);
    let w = kits_page("pack-close", records);
    open_person(&w, "fay");
    press_row(&w, "pack");
    type_row(&w, "title", "SEED E");
    assert!(
        has_row(&w, "pack-yes") || has_row(&w, "bag"),
        "{}",
        page(&w)
    );
    press(&w, "Close");
    press(&w, "Kits");
    open_person(&w, "fay");
    for id in ["title", "pack-yes", "bag"] {
        assert!(!has_row(&w, id), "{id}: {}", page(&w));
    }
    assert!(has_row(&w, "pack"), "{}", page(&w));

    let records = packed(
        ready(support::family_setup(), "fay", &[(1, 'E')]),
        "fay",
        "778-1",
    );
    let w = kits_page("give-close", records);
    open_person(&w, "fay");
    press_row(&w, "give");
    plates_page(&w);
    // Back to the same page, not a new one.
    w.app
        .global::<ShellBridge>()
        .invoke_navigate(Route::RailKits);
    settle(&w.app);
    // The question is gone, the button is back.
    assert!(!has_row(&w, "word"), "{}", page(&w));
    assert!(has_row(&w, "give"), "{}", page(&w));
    assert_eq!(state_on_disk(&w, "fay"), Some(State::Packed));
}

/// The records of a card with the waits the family's has not (public signet cards), fay's kit
/// given. Its lines are those `kits_states.rs` builds from `kits_care/waits_card.txt`: W0 al, or
/// fay after 10000 blocks; W1 al, or fay after block 1260000 and 20000 blocks.
fn waits_given() -> Vec<Record> {
    let mut kinds: Vec<(u16, Vec<&str>)> = Vec::new();
    for line in include_str!("fixtures/kits_waits.txt").lines() {
        let (kind, rest) = line.split_once(' ').unwrap();
        let kind = u16::from_str_radix(kind.trim_start_matches("0x"), 16).unwrap();
        match kinds.last_mut() {
            Some((k, l))
                if *k == kind && [support::CARD_TEXT, support::KIT_NOTES].contains(&kind) =>
            {
                l.push(rest);
            }
            _ => kinds.push((kind, vec![rest])),
        }
    }
    let records = kinds
        .into_iter()
        .map(|(k, l)| support::record(k, l.join("\n")))
        .collect();
    given(
        packed(ready(records, "fay", &[(1, 'B'), (2, 'C')]), "fay", "A7"),
        "fay",
    )
}

/// The records with every kit given more than a year ago.
fn aged(mut records: Vec<Record>) -> Vec<Record> {
    for r in records.iter_mut().filter(|r| r.kind == support::KITS) {
        r.data = support::long_ago(std::mem::take(&mut r.data));
    }
    records
}

/// `name`'s packed kit given.
fn given(base: Vec<Record>, name: &str) -> Vec<Record> {
    records_after(base, |m| {
        let person = support::who(m, name);
        let word = GivenWord::Seal;
        support::do_move(m, Move::Given { person, word });
    })
}

/// Spec 9.3: a path with a wait and a block gets its sentence once a synced node says that the
/// block has come.
#[test]
fn kits_yearly_look_counts_from_the_node() {
    let come = "fay can spend from W1 alone when money has rested there for 125 days.";
    let always = "fay can spend from W0 alone when money has rested there for 62 days.";
    for (blocks, says) in [(1_259_999, false), (1_260_000, true)] {
        let sc = ScriptedCore::new();
        let w = kits_page_on(&format!("look-{blocks}"), aged(waits_given()), &sc);
        assert!(warns(&w, always), "{}", page(&w));
        assert!(!warns(&w, come), "{}", page(&w));
        sc.clear();
        let _ = sc
            .clone()
            .synced_but(now(), Method::GetBlockchainInfo, chain(blocks));
        w.app.global::<NodeBridge>().invoke_connect();
        wait(&w, "a synced node", |w| row(w, "boxpage").enabled);
        settle(&w.app);
        assert!(warns(&w, always), "{}", page(&w));
        assert_eq!(warns(&w, come), says, "{blocks}\n{}", page(&w));
    }
}

/// Spec 5.6 (S3) and 13: the page of a given kit is made again, and the kit stays given.
#[test]
fn kits_page_of_a_given_kit_is_made_again() {
    let records = given(
        packed(
            ready(support::family_setup(), "fay", &[(1, 'E')]),
            "fay",
            "778-1",
        ),
        "fay",
    );
    let sc = ScriptedCore::new();
    let w = kits_page_on("page-again", records, &sc);
    open_person(&w, "fay");
    assert!(has_row(&w, "page"), "{}", page(&w));
    assert!(!row(&w, "page").enabled, "{}", page(&w));
    let _ = sc.clone().synced(now());
    w.app.global::<NodeBridge>().invoke_connect();
    wait(&w, "a synced node", |w| row(w, "page").enabled);
    sc.clear();
    sc.reply(Method::GetBlockchainInfo, chain(331_300));
    press_make_page(&w);
    wait(&w, "the save dialog", dialog);
    let path = save_page(&w);
    settle(&w.app);
    settle(&w.app);
    assert!(path.exists(), "{}", page(&w));
    let line = words::KP_50.replace("<name>", "fay").replace(
        "<every wallet, or every wallet of the person>",
        "every wallet",
    );
    stands_under_the_page_button(&w, &line);
    let since = support::model_of(&on_disk(&w))
        .held_since(support::who(&support::model_of(&on_disk(&w)), "fay"))
        .unwrap();
    assert!(warns(&w, &since), "{}", page(&w));
    assert_eq!(state_on_disk(&w, "fay"), Some(State::Given));

    // A packed kit is closed: no such button (spec 5.6).
    let records = packed(
        ready(support::family_setup(), "fay", &[(1, 'E')]),
        "fay",
        "778-1",
    );
    let w = kits_page("page-packed", records);
    open_person(&w, "fay");
    assert!(!has_row(&w, "page"), "{}", page(&w));
}

/// Click twice at the middle of the button `id`, as a double click does.
fn double_click(w: &Win, id: &str) {
    let e = by_role(w, AccessibleRole::Button, &row(w, id).text).unwrap();
    let (p, s) = (e.absolute_position(), e.size());
    let at = slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0);
    for _ in 0..2 {
        w.app.window().dispatch_event(WindowEvent::PointerPressed {
            position: at,
            button: PointerEventButton::Left,
        });
        w.app.window().dispatch_event(WindowEvent::PointerReleased {
            position: at,
            button: PointerEventButton::Left,
        });
        settle(&w.app);
    }
}

/// The second click of a double click, or a held Enter, answers no question that was not read:
/// KP-60 stays open after KP-58a.
#[test]
fn kits_pack_double_click_answers_one_question() {
    let records = records_after(shared_letter_pouch(), |m| {
        let person = support::who(m, "bob");
        support::do_move(m, Move::Unpack { person });
    });
    let envelope = body(
        &care::KP_58A
            .replace("<other>", "dan")
            .replace("<NAME>", "BOB"),
    );
    let second = body(&care::KP_60B.replace("<L>", "A"));
    for held in [false, true] {
        let w = kits_page(&format!("pack-double-{held}"), records.clone());
        open_person(&w, "bob");
        w.app
            .window()
            .set_size(slint::LogicalSize::new(1240.0, 640.0));
        w.app.global::<KitsBridge>().invoke_press("pack".into());
        settle(&w.app);
        type_row(&w, "title", "SEED A");
        assert!(warns(&w, &envelope), "{}", page(&w));
        if held {
            press_row(&w, "pack-yes");
            for _ in 0..20 {
                common::enter(w.app.window());
                settle(&w.app);
            }
        } else {
            double_click(&w, "pack-yes");
        }
        assert!(warns(&w, &second), "held {held}\n{}", page(&w));
        // A press after a moment is an answer.
        std::thread::sleep(Duration::from_millis(700));
        press_row(&w, "pack-yes");
        assert!(has_row(&w, "pouch-closed"), "{}", page(&w));
    }
}

/// What `mr export` gives of the family's card at `blocks`, as Core lists it.
fn family_descriptors(blocks: u32, mediantime: u32) -> Vec<serde_json::Value> {
    descriptors_for(&support::setup(), blocks, mediantime)
}
fn descriptors_for(records: &[Record], blocks: u32, mediantime: u32) -> Vec<serde_json::Value> {
    use mr_codec::api::{ExportRequest, KeyRequest, ScriptedIo, SeatCheckRequest};
    let text = |r: &Record| String::from_utf8(r.data.clone()).unwrap();
    let of = move |records: &[Record], kind: u16| -> Vec<String> {
        records
            .iter()
            .filter(|r| r.kind == kind)
            .map(text)
            .collect()
    };
    let card = of(records, support::CARD_TEXT)
        .join("\n")
        .lines()
        .map(str::to_owned)
        .collect();
    let keys: Vec<String> = of(records, support::PLATE)
        .iter()
        .enumerate()
        .map(|(seat, p)| {
            if p.starts_with('@') {
                p.clone()
            } else {
                format!("@{seat}={p}")
            }
        })
        .collect();
    let checks = of(records, support::SEAT_CHECK);
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            let req = ExportRequest {
                card,
                keys: KeyRequest {
                    keys,
                    ..Default::default()
                },
                seat_checks: SeatCheckRequest {
                    seat_check: checks
                        .iter()
                        .map(|c| mr_codec::seatcheck::parse(c).unwrap())
                        .collect(),
                },
                height: Some(blocks),
                time: Some(mediantime),
                ..Default::default()
            };
            let mut io = ScriptedIo::new("");
            mr_codec::api::export(req, mr_codec::Network::Signet, &mut io)
                .result
                .unwrap()
                .1
                .into_iter()
                .map(|w| json!({ "desc": w.descriptor, "label": w.label }))
                .collect()
        })
        .unwrap()
        .join()
        .unwrap()
}

/// Spec 8.1: on a watched setup too, the run, the epochs and the months use the tip of the
/// Balance read made at the press, not the tip of the Connect or the Check.
#[test]
fn kits_page_of_a_watched_setup_uses_the_reads_tip() {
    let (w, html) = watched_page("watched-tip", "0.00000000");
    let right = page_by_hand(Some(Vec::new()), "watched-tip-by-hand");
    if html != right {
        let _ = std::fs::write(w.dir.join("got.html"), &html);
        let _ = std::fs::write(w.dir.join("want.html"), &right);
    }
    assert!(
        html == right,
        "not the page of the read's tip, see {}",
        w.dir.display()
    );
}

/// P-B171: a page made from a read that Core's total does not agree with takes every epoch,
/// not the epochs the read saw coins in.
#[test]
fn kits_page_of_an_incomplete_read_has_every_epoch() {
    let (w, html) = watched_page("watched-incomplete", "0.00050000");
    let every = page_by_hand(None, "watched-every-epoch");
    let seen = page_by_hand(Some(Vec::new()), "watched-seen-epochs");
    assert!(every != seen, "the row cannot tell the two apart");
    assert!(
        html == every,
        "not every epoch's policy, see {}",
        w.dir.display()
    );
}

/// An incomplete read that saw a coin past the epoch in use (1 at block 1,250,000): the page
/// takes every epoch up to the one in use and the coin's.
#[test]
fn kits_page_of_an_incomplete_read_keeps_a_seen_later_epoch() {
    let watched = family_descriptors(1_000_000, u32::try_from(median()).unwrap());
    let parent = watched
        .iter()
        .find(|d| {
            let label = d["label"].as_str().unwrap();
            label.starts_with("member (3, 0)") && label.contains("; shape 0 ")
        })
        .unwrap()["desc"]
        .as_str()
        .unwrap();
    let unspent = format!(
        "[{{\"txid\": \"{:064x}\", \"vout\": 0, \"amount\": 0.00100000, \"confirmations\": 3, \"parent_descs\": [\"{parent}\"]}}]",
        7
    );
    let (w, html, ..) = watched_page_from(1_000_000, "watched-later-epoch", &unspent, "0.00150000");
    let wallets = support::model_of(&fay_answered()).wallets().len();
    let mut held = vec![std::collections::BTreeSet::from([0, 1]); wallets];
    held[0].insert(3);
    let right = page_by_hand(Some(held), "watched-later-by-hand");
    let without = page_by_hand(None, "watched-later-without");
    assert!(right != without, "the row cannot tell the two apart");
    assert!(
        html == right,
        "the seen epoch is lost, see {}",
        w.dir.display()
    );
}

/// P-B178: an heir's kit of a set whose kit notes give the owner no seed says why it cannot
/// be packed.
#[test]
fn kits_pack_without_an_owner_says_why() {
    let notes: Vec<(&str, &str, &[char])> = vec![
        ("alice", "co-signer", &['O']),
        ("fay", "heir", &['E']),
        ("bob", "co-signer", &['F']),
        ("cara", "co-signer", &['C']),
        ("dan", "co-signer", &['J']),
        ("eve", "co-signer", &['L']),
        ("gus", "co-signer", &['B']),
        ("hal", "heir", &['H']),
    ];
    let mut records = support::setup();
    records.push(support::record(support::KIT_NOTES, support::notes(&notes)));
    let w = kits_page("no-owner", ready(records, "fay", &[(1, 'E')]));
    open_person(&w, "fay");
    assert!(!has_row(&w, "pack"), "{}", page(&w));
    assert!(warns(&w, care::KP_57_NO_OWNER), "{}", page(&w));
}

/// P-B177: the watched read with a coin: the page takes the policy of the epoch that holds it.
#[test]
fn kits_page_of_a_watched_read_with_a_coin() {
    let watched = family_descriptors(324_700, u32::try_from(median()).unwrap());
    let parent = watched[0]["desc"].as_str().unwrap();
    let unspent = format!(
        "[{{\"txid\": \"{:064x}\", \"vout\": 0, \"amount\": 0.00100000, \"confirmations\": 3, \"parent_descs\": [\"{parent}\"]}}]",
        7
    );
    let (w, html, sc, usable) = watched_page_holding("watched-coin", &unspent, "0.00100000");
    let wallets = support::model_of(&fay_answered()).wallets().len();
    let mut held = vec![std::collections::BTreeSet::new(); wallets];
    held[0].insert(0);
    let with_the_coin = page_by_hand(Some(held), "watched-coin-by-hand");
    let without = page_by_hand(Some(Vec::new()), "watched-coin-without");
    assert!(
        with_the_coin != without,
        "the row cannot tell the two apart"
    );
    assert!(
        html == with_the_coin,
        "not the coin's epoch, see {}",
        w.dir.display()
    );
    // The coin is spent: the page made again is read again.
    settle(&w.app);
    sc.clear();
    balance_reply(&sc, &usable, 1_250_000, "[]", "0.00000000");
    press_make_page(&w);
    wait(&w, "the save dialog again", dialog);
    let second = w.dir.join("page-again.html");
    save_as(&w, &second);
    let again = no_squares(&std::fs::read_to_string(&second).unwrap()).replace("\r", "");
    assert!(
        again == without,
        "the coins of the first read stayed, see {}",
        w.dir.display()
    );
}

/// The page fay's person page makes by hand at the watched tests' later tip.
fn page_by_hand(coins: Option<Vec<std::collections::BTreeSet<u64>>>, dir: &str) -> String {
    let mediantime = chain(1_250_000)["mediantime"].as_u64().unwrap();
    let node = NodeView {
        state: "Synced".into(),
        tip: Some(Tip {
            blocks: 1_250_000,
            mediantime,
        }),
        coins,
    };
    let mut seams = support::seams();
    seams.node = node.clone();
    let records = fay_answered();
    let m = KitsModel::open(&records, seams, None, false).unwrap();
    let press = refugium_view::kits::page::Press {
        node: &node,
        address: refugium_view::kits::DOWNLOAD_ADDRESS,
        release: false,
    };
    let who = support::who(&m, "fay");
    let p = refugium_view::kits::page::make_page(&records, &m, who, &press, &|_| {
        Some("<svg></svg>".into())
    })
    .unwrap();
    let dir = support::scratch(dir);
    no_squares(&std::fs::read_to_string(p.save(&dir).unwrap()).unwrap())
}

/// Fay's page saved in the window of a watched setup: opened at block 324,700, pressed when the
/// read says block 1,250,000, no coin and Core's `trusted`.
fn watched_page(name: &str, trusted_at_the_press: &str) -> (Win, String) {
    let (w, html, ..) = watched_page_holding(name, "[]", trusted_at_the_press);
    (w, html)
}

/// [`watched_page`] with what `listunspent` answers at the press.
fn watched_page_holding(
    name: &str,
    at_the_press: &str,
    trusted_at_the_press: &str,
) -> (Win, String, ScriptedCore, serde_json::Value) {
    watched_page_from(324_700, name, at_the_press, trusted_at_the_press)
}

/// [`watched_page_holding`] with the file opened at block `opened`.
fn watched_page_from(
    opened: u32,
    name: &str,
    at_the_press: &str,
    trusted_at_the_press: &str,
) -> (Win, String, ScriptedCore, serde_json::Value) {
    let set = support::model_of(&support::family_setup())
        .record()
        .set
        .clone();
    let wallet = format!("watch-{}", &set[..8]);
    let usable = json!({ "walletname": wallet, "private_keys_enabled": false, "descriptors": true,
        "scanning": false, "txcount": 0,
        "lastprocessedblock": { "hash": format!("{opened:064x}"), "height": opened } });
    let sc = ScriptedCore::new().synced(now());
    // The Check of the file's opening.
    sc.reply(Method::GetBlockchainInfo, chain(u64::from(opened)));
    sc.reply(Method::ListWallets, json!([wallet]));
    sc.reply(Method::GetWalletInfo, usable.clone());
    sc.reply(Method::GetWalletInfo, usable.clone());
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": wallet,
            "descriptors": family_descriptors(opened, u32::try_from(median()).unwrap()) }),
    );
    // The Balance read of the opening.
    balance_reply(&sc, &usable, u64::from(opened), "[]", "0.00000000");
    let w = kits_page_on(name, fay_answered(), &sc);
    settle(&w.app);
    open_person(&w, "fay");
    wait(&w, "the page's button", |w| row(w, "page").enabled);
    sc.clear();
    // Months later, at the press.
    balance_reply(&sc, &usable, 1_250_000, at_the_press, trusted_at_the_press);
    press_make_page(&w);
    wait(&w, "the save dialog", dialog);
    let html = no_squares(&std::fs::read_to_string(save_page(&w)).unwrap());
    let html = html.replace("\r", "");
    (w, html, sc, usable)
}

/// The four replies of one Balance read.
fn balance_reply(
    sc: &ScriptedCore,
    usable: &serde_json::Value,
    blocks: u64,
    unspent: &str,
    trusted: &str,
) {
    sc.reply(Method::GetBlockchainInfo, chain(blocks));
    sc.reply(Method::GetWalletInfo, usable.clone());
    sc.reply_text(Method::ListUnspent, unspent);
    sc.reply_text(
        Method::GetBalances,
        &format!(
            "{{\"mine\": {{\"trusted\": {trusted}, \"untrusted_pending\": 0.00000000, \"immature\": 0.00000000}}}}"
        ),
    );
}

/// Spec 11: no field of packing and giving takes a seed or a private key, and what is typed in
/// one is gone when the page is left by any way.
#[test]
fn kits_pack_and_give_fields_refuse_and_forget() {
    let tprv = common::keys::tprv();
    let to_give = || {
        packed(
            ready(support::family_setup(), "fay", &[(1, 'E')]),
            "fay",
            "778-1",
        )
    };
    let open = |id: &str, way: &str| {
        let name = format!("fields-{id}-{}", way.replace(' ', "-"));
        let w = if id == "word" {
            let w = kits_page(&name, to_give());
            open_person(&w, "fay");
            press_row(&w, "give");
            w
        } else {
            let w = kits_page(&name, ready(support::family_setup(), "fay", &[(1, 'E')]));
            open_person(&w, "fay");
            press_row(&w, "pack");
            if id == "bag" {
                type_row(&w, "title", "SEED E");
                press_row(&w, "pack-yes");
            }
            w
        };
        assert!(has_row(&w, id), "{id}: {}", page(&w));
        w
    };
    for id in ["title", "bag", "word"] {
        let w = open(id, "refuses");
        let label = field_label(&w, id);
        refuses(&w, &label);
        let before = file_bytes(&w);
        type_in(&w, &label, &tprv);
        enter_in(&w, &label);
        assert_eq!(value(&w, &label), "", "{id}: a private key stays");
        assert_eq!(file_bytes(&w), before, "{id}");
        drop(w);
        // Words the guard cannot know: leaving the field stores nothing, leaving the page forgets.
        for way in ["the list", "the rail", "Close", "file closed"] {
            let w = open(id, way);
            let before = file_bytes(&w);
            type_in(&w, &field_label(&w, id), "abandon my passphrase");
            match way {
                "the list" => press_row(&w, "list"),
                "the rail" => plates_page(&w),
                "Close" => press(&w, "Close"),
                _ => {
                    w.app.global::<SaveLoadBridge>().invoke_header_close();
                    settle(&w.app);
                }
            }
            let kept = |w: &Win| {
                w.app
                    .global::<KitsBridge>()
                    .get_rows()
                    .iter()
                    .any(|r| r.value.contains("abandon") || r.note.contains("abandon"))
            };
            assert!(!kept(&w), "{id}, {way}: {}", page(&w));
            if way == "the rail" {
                w.app
                    .global::<ShellBridge>()
                    .invoke_navigate(Route::RailKits);
                settle(&w.app);
                assert!(!has_row(&w, id) && !kept(&w), "{id}: {}", page(&w));
            }
            assert_eq!(file_bytes(&w), before, "{id}, {way}: stored");
        }
    }
}

// ---- spec 10: gone, a broken seal, new wallets (plan PR6) --------------------

/// Longer than the press gap of a question.
fn pause() {
    std::thread::sleep(Duration::from_millis(650));
}

fn moved_on_disk(records: &[Record]) -> bool {
    support::model_of(records).record().moved.is_some()
}

/// Hal's kit given, by the paper's word.
fn hal_given() -> Vec<Record> {
    records_after(
        packed(
            ready(support::family_setup(), "hal", &[(7, 'H')]),
            "hal",
            "123",
        ),
        |m| {
            let person = support::who(m, "hal");
            support::do_move(
                m,
                Move::Given {
                    person,
                    word: GivenWord::Seal,
                },
            );
        },
    )
}

/// P-B158: [This kit is gone] asks KP-70, writes nothing before an answer that was up long
/// enough, and a lost kit shows the lines with KP-75 last.
#[test]
fn kits_gone_asks_first() {
    let w = kits_page("gone-asks", hal_given());
    open_person(&w, "hal");
    let before = file_bytes(&w);
    press_row(&w, "gone");
    assert!(warns(&w, "What happened to hal's kit?"), "{}", page(&w));
    // A press in the same place at once answers nothing.
    press_row(&w, "gone-destroyed");
    assert_eq!(file_bytes(&w), before);
    assert!(has_row(&w, "gone-destroyed"), "{}", page(&w));
    pause();
    press_row(&w, "gone-lost");
    assert!(warns(&w, "Someone may have hal's seed."), "{}", page(&w));
    assert!(
        has_row(&w, "newwallets") && has_row(&w, "moved"),
        "{}",
        page(&w)
    );
    // A new kit is refused, and said.
    let after = file_bytes(&w);
    press_row(&w, "newkit");
    assert!(warns(&w, care::KP_74), "{}", page(&w));
    assert_eq!(file_bytes(&w), after);
    let m = support::model_of(&on_disk(&w));
    let hal = support::who(&m, "hal");
    assert_eq!(m.state(hal), Some(State::Gone));
}

/// P-B159: a destroyed kit says KP-71 and is made again from S8.
#[test]
fn kits_gone_destroyed_makes_again() {
    let w = kits_page("gone-destroyed", hal_given());
    open_person(&w, "hal");
    press_row(&w, "gone");
    pause();
    press_row(&w, "gone-destroyed");
    assert!(warns(&w, care::KP_71), "{}", page(&w));
    assert!(!has_row(&w, "newwallets"), "{}", page(&w));
    press_row(&w, "newkit");
    let m = support::model_of(&on_disk(&w));
    let hal = support::who(&m, "hal");
    assert_eq!(m.state(hal), Some(State::NotStarted));
}

/// P-B160: KP-76a's two answers: [Yes] takes the kit back (KP-76b); [No, or not sure] marks the
/// seed and the lines stay on the page.
#[test]
fn kits_open_or_gone_answers() {
    let records = records_after(
        packed(
            ready(support::family_setup(), "hal", &[(7, 'H')]),
            "hal",
            "123",
        ),
        |m| {
            let person = support::who(m, "hal");
            support::do_move(
                m,
                Move::Given {
                    person,
                    word: GivenWord::Holder,
                },
            );
        },
    );
    for (answer, copied) in [("opened-yes", false), ("opened-no", true)] {
        let w = kits_page(&format!("open-{answer}"), aged(records.clone()));
        let hal = support::who(&support::model_of(&records), "hal");
        let before = file_bytes(&w);
        press_row(&w, &format!("look-gone:{hal}"));
        press_row(&w, answer);
        assert_eq!(file_bytes(&w), before, "inside the gap");
        pause();
        press_row(&w, answer);
        assert_eq!(warns(&w, "Then nothing is lost"), !copied, "{}", page(&w));
        assert_eq!(
            warns(&w, "Someone may have copied this seed."),
            copied,
            "{}",
            page(&w)
        );
        let m = support::model_of(&on_disk(&w));
        let seals = &m.person_state(hal).unwrap().seals;
        assert_eq!(seals.iter().any(|s| !s.ok), copied);
        assert_eq!(m.person_state(hal).unwrap().given.is_some(), copied);
    }
}

/// P-B161: [Someone else got this kit] asks who, names no one twice and not the person, marks
/// the seed and says KP-77.
#[test]
fn kits_somebody_else_asks_who() {
    let w = kits_page("somebody", hal_given());
    open_person(&w, "hal");
    let before = file_bytes(&w);
    press_row(&w, "somebody");
    assert!(!has_button(&w, "hal"), "{}", page(&w));
    assert_eq!(file_bytes(&w), before);
    let fay = support::who(&support::model_of(&support::family_setup()), "fay");
    pause();
    press_row(&w, &format!("who:{fay}"));
    assert!(warns(&w, "Get it back today."), "{}", page(&w));
    let m = support::model_of(&on_disk(&w));
    let hal = support::who(&m, "hal");
    assert!(m.person_state(hal).unwrap().seals.iter().any(|s| !s.ok));
}

/// The person page of a lost kit on the node `sc`, with KP-85 asked.
fn asked_empty(name: &str, sc: &ScriptedCore) -> Win {
    let records = records_after(hal_given(), |m| {
        let person = support::who(m, "hal");
        support::do_move(
            m,
            Move::Gone {
                person,
                how: GoneHow::Lost,
            },
        );
    });
    let w = kits_page_on(name, records, sc);
    open_person(&w, "hal");
    press_row(&w, "moved");
    assert!(
        warns(&w, "Is every wallet of this Refugium empty"),
        "{}",
        page(&w)
    );
    pause();
    w
}

/// P-B162: KP-85 [No] writes nothing; [Yes] with no node stores `moved`, and the rows say
/// KP-98 and KP-83 with the name.
#[test]
fn kits_moved_without_a_node() {
    // A node that does not answer: no node is connected.
    let sc = ScriptedCore::new();
    let w = asked_empty("moved-none", &sc);
    let before = file_bytes(&w);
    press_row(&w, "empty-no");
    assert_eq!(file_bytes(&w), before);
    press_row(&w, "moved");
    pause();
    press_row(&w, "empty-yes");
    assert!(
        warns(&w, "hal's kit is gone. It opened wallets"),
        "{}",
        page(&w)
    );
    press_row(&w, "list");
    assert!(
        warns(&w, "hal's kit is gone. It opened wallets"),
        "{}",
        page(&w)
    );
    assert!(moved_on_disk(&on_disk(&w)));
}

/// A node that is set up but does not answer is not "no node": the Yes alone is not stored. The
/// way out for a node that is gone is the Node screen's Forget, and the line names it.
#[test]
fn kits_moved_waits_for_a_node_that_does_not_answer() {
    let sc = ScriptedCore::new().synced(now());
    let w = asked_empty("moved-away", &sc);
    let node = w.app.global::<NodeBridge>();
    sc.clear();
    node.invoke_connect();
    settle(&w.app);
    let before = file_bytes(&w);
    press_row(&w, "empty-yes");
    settle(&w.app);
    assert_eq!(file_bytes(&w), before, "{}", page(&w));
    assert!(warns(&w, care::KP_85_NO_ANSWER), "{}", page(&w));
    // The step the line names: another file in Cookie file, then Forget under each file listed.
    node.invoke_edit_cookie("/nowhere/.cookie".into());
    let listed: Vec<_> = node.get_remembered().iter().collect();
    assert!(!listed.is_empty(), "the node is set up");
    for path in listed {
        node.invoke_forget_path(path);
    }
    press_row(&w, "moved");
    pause();
    press_row(&w, "empty-yes");
    settle(&w.app);
    assert!(moved_on_disk(&on_disk(&w)), "{}", page(&w));
}

/// P-B163: with a node that cannot show every wallet empty nothing is stored, and the page says
/// why: KP-55 while it syncs, the failed page's text when the setup is not watched.
#[test]
fn kits_moved_waits_for_a_read() {
    let mut info = chain(324_700);
    info["initialblockdownload"] = json!(true);
    info["headers"] = json!(400_000);
    let syncing = ScriptedCore::new().synced_but(now(), Method::GetBlockchainInfo, info);
    let synced = ScriptedCore::new().synced(now());
    for (name, sc, said) in [
        (
            "moved-syncing",
            syncing,
            "The page waits for a synced node (Node: ",
        ),
        (
            "moved-unwatched",
            synced,
            "This program cannot see the coins of this Refugium on this node yet, so nothing was \
             saved. Go to the dashboard: it says what to do. When it shows the amounts, press The \
             coins are in new wallets again.",
        ),
    ] {
        let w = asked_empty(name, &sc);
        if name == "moved-unwatched" {
            // The start-up connect asks for the genesis block too; a Connect does not.
            let _ = sc.clone().synced(now());
            w.app.global::<NodeBridge>().invoke_connect();
            settle(&w.app);
        }
        let before = file_bytes(&w);
        press_row(&w, "empty-yes");
        settle(&w.app);
        assert!(warns(&w, said), "{name}: {}", page(&w));
        assert_eq!(file_bytes(&w), before, "{name}");
    }
}

#[test]
fn kits_moved_lost_node_at_first_press() {
    let (w, sc, _, _) = watched_on("lost-first", "[]", "0.00000000", "0.00000000");
    let before = file_bytes(&w);
    sc.clear();
    press_row(&w, "empty-yes");
    settle(&w.app);
    assert_eq!(file_bytes(&w), before);
    assert!(warns(&w, care::KP_85_NO_ANSWER), "{}", page(&w));
}

/// Core leaves out a coin that a payment with 0 confirmations spends, so an empty read is no proof
/// that the payment arrived: KP-85 asks for that.
#[test]
fn kits_moved_asks_for_a_confirmed_payment() {
    let w = watched_empty("moved-unconfirmed", "[]", "0.00000000");
    assert!(
        warns(
            &w,
            "Is every wallet of this Refugium empty, and is every payment out of them confirmed?"
        ),
        "{}",
        page(&w)
    );
}

/// The person page of a lost kit on a watched setup: every read of the coins answers
/// `unspent` and `trusted`. KP-85 is asked.
fn watched_empty(name: &str, unspent: &str, trusted: &str) -> Win {
    watched(name, unspent, trusted, "0.00000000")
}

/// [`watched_empty`] with Core's `immature` too.
fn watched(name: &str, unspent: &str, trusted: &str, immature: &str) -> Win {
    watched_on(name, unspent, trusted, immature).0
}

/// The script of one read of the coins after [Yes]: a Balance read, then Core's list of what was
/// sent since the tip. `since` is the reply of the list.
fn script_yes(
    sc: &ScriptedCore,
    usable: &serde_json::Value,
    unspent: &str,
    balances: &str,
    since: Result<serde_json::Value, Failure>,
) {
    sc.reply(Method::GetBlockchainInfo, chain(324_700));
    sc.reply(Method::GetWalletInfo, usable.clone());
    sc.reply_text(Method::ListUnspent, unspent);
    sc.reply_text(Method::GetBalances, balances);
    match since {
        Ok(list) => sc.reply(Method::ListSinceBlock, list),
        Err(failure) => sc.fail(Method::ListSinceBlock, failure),
    };
}

/// The watched person page with KP-85 asked; the script then holds the read a [Yes] makes, with
/// nothing sent out. A row may `clear` it and script another.
fn watched_on(
    name: &str,
    unspent: &str,
    trusted: &str,
    immature: &str,
) -> (Win, ScriptedCore, serde_json::Value, String) {
    let set = support::model_of(&support::family_setup())
        .record()
        .set
        .clone();
    let wallet = format!("watch-{}", &set[..8]);
    let usable = json!({ "walletname": wallet, "private_keys_enabled": false, "descriptors": true,
        "scanning": false, "txcount": 0,
        "lastprocessedblock": { "hash": format!("{:064x}", 324_700), "height": 324_700 } });
    let sc = ScriptedCore::new().synced_but(now(), Method::GetBlockchainInfo, chain(324_700));
    sc.reply(Method::GetBlockchainInfo, chain(324_700));
    sc.reply(Method::ListWallets, json!([wallet]));
    sc.reply(Method::GetWalletInfo, usable.clone());
    sc.reply(Method::GetWalletInfo, usable.clone());
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": wallet,
            "descriptors": family_descriptors(324_700, u32::try_from(median()).unwrap()) }),
    );
    let balances = format!(
        "{{\"mine\": {{\"trusted\": {trusted}, \"untrusted_pending\": 0.00000000, \"immature\": {immature}}}}}"
    );
    for _ in 0..4 {
        sc.reply(Method::GetBlockchainInfo, chain(324_700));
        sc.reply(Method::GetWalletInfo, usable.clone());
        sc.reply_text(Method::ListUnspent, unspent);
        sc.reply_text(Method::GetBalances, &balances);
    }
    let records = records_after(hal_given(), |m| {
        let person = support::who(m, "hal");
        support::do_move(
            m,
            Move::Gone {
                person,
                how: GoneHow::Lost,
            },
        );
    });
    let w = kits_page_on(name, records, &sc);
    settle(&w.app);
    open_person(&w, "hal");
    settle(&w.app);
    press_row(&w, "moved");
    pause();
    sc.clear();
    script_yes(
        &sc,
        &usable,
        unspent,
        &balances,
        Ok(json!({ "transactions": [] })),
    );
    (w, sc, usable, balances)
}

/// Core leaves out a coin that a payment with 0 confirmations spends, so [Yes] asks Core for what
/// was sent since the tip too, and nothing is stored while one is not confirmed. An abandoned or
/// conflicted payment is none; a list that fails or cannot be read stores nothing.
#[test]
fn kits_moved_waits_for_a_payment_out() {
    let send = |confirmations: i64, abandoned: bool| json!({ "category": "send", "confirmations": confirmations, "abandoned": abandoned });
    let receive = json!({ "category": "receive", "confirmations": 0 });
    let list = |t: Vec<serde_json::Value>| Ok(json!({ "transactions": t }));
    let waits = care::KP_85_UNCONFIRMED;
    let failed = "The page could not be made. Nothing was saved. Close the Refugium, open it again and try once more.";
    for (name, since, said) in [
        ("out-unconfirmed", list(vec![send(0, false)]), Some(waits)),
        // The payment of a second wallet of the set stands further down the one list.
        (
            "out-second",
            list(vec![send(2, false), receive, send(0, false)]),
            Some(waits),
        ),
        ("out-confirmed", list(vec![send(1, false)]), None),
        ("out-abandoned", list(vec![send(0, true)]), None),
        ("out-conflicted", list(vec![send(-1, false)]), None),
        (
            "out-fails",
            Err(Failure::Rpc {
                code: -5,
                message: "Block not found".to_owned(),
            }),
            Some(failed),
        ),
        ("out-no-list", Ok(json!({})), Some(failed)),
        (
            "out-no-confirmations",
            list(vec![json!({ "category": "send" })]),
            Some(failed),
        ),
        (
            "out-no-category",
            list(vec![json!({ "confirmations": 0 })]),
            Some(failed),
        ),
        (
            "out-odd-abandoned",
            list(vec![
                json!({ "category": "send", "confirmations": 0, "abandoned": "no" }),
            ]),
            Some(failed),
        ),
    ] {
        let (w, sc, usable, balances) = watched_on(name, "[]", "0.00000000", "0.00000000");
        sc.clear();
        script_yes(&sc, &usable, "[]", &balances, since);
        let before = file_bytes(&w);
        let asked = sc.events().len();
        press_row(&w, "empty-yes");
        settle(&w.app);
        let calls: Vec<_> = sc.events().split_off(asked);
        // Change outputs are asked too: without them Core lists nothing for a payment to this
        // wallet's own change, and one that is not in the mempool is in no `listunspent` either.
        let since_tip = [
            json!(format!("{:064x}", 324_700)),
            json!(1),
            json!(true),
            json!(true),
            json!(true),
        ];
        let at = |m: Method| {
            calls
                .iter()
                .position(|e| matches!(e, Event::Call { method, .. } if *method == m))
        };
        assert!(
            at(Method::ListUnspent) < at(Method::ListSinceBlock),
            "{name}: {calls:?}"
        );
        assert!(
            calls.iter().any(
                |e| matches!(e, Event::Call { wallet: Some(_), method, params }
                if *method == Method::ListSinceBlock && *params == since_tip)
            ),
            "{name}: {calls:?}"
        );
        match said {
            Some(said) => {
                assert!(warns(&w, said), "{name}: {}", page(&w));
                assert_eq!(file_bytes(&w), before, "{name}");
            }
            None => assert!(moved_on_disk(&on_disk(&w)), "{name}: {}", page(&w)),
        }
    }
}

/// P-B166: a watched read that Core's total does not agree with shows no empty wallet: nothing
/// is stored, and Balance's line about the difference is said.
#[test]
fn kits_moved_needs_a_complete_read() {
    let w = watched_empty("moved-difference", "[]", "0.00050000");
    let before = file_bytes(&w);
    press_row(&w, "empty-yes");
    settle(&w.app);
    let said = refugium_view::balance::core_line("0.00050000");
    assert!(warns(&w, &said), "{}", page(&w));
    assert_eq!(file_bytes(&w), before);
}

/// P-B170: newly mined coins that `listunspent` leaves out: `moved` is not stored.
#[test]
fn kits_moved_sees_mined_coins() {
    let w = watched("moved-mined", "[]", "0.00000000", "50.00000000");
    let before = file_bytes(&w);
    press_row(&w, "empty-yes");
    settle(&w.app);
    assert!(
        warns(
            &w,
            "Bitcoin Core also counts 50.00000000 sBTC in newly mined coins that cannot be spent yet."
        ),
        "{}",
        page(&w)
    );
    assert_eq!(file_bytes(&w), before);
}

/// P-B167: a watched read with a coin: KP-86 names the wallet and the amount, nothing is
/// stored, and the danger lines say what is at risk.
#[test]
fn kits_moved_sees_a_coin() {
    let watched = family_descriptors(324_700, u32::try_from(median()).unwrap());
    let parent = watched[0]["desc"].as_str().unwrap();
    let unspent = format!(
        "[{{\"txid\": \"{:064x}\", \"vout\": 0, \"amount\": 0.00100000, \"confirmations\": 3, \"parent_descs\": [\"{parent}\"]}}]",
        7
    );
    let w = watched_empty("moved-coin", &unspent, "0.00100000");
    let before = file_bytes(&w);
    press_row(&w, "empty-yes");
    settle(&w.app);
    assert!(
        warns(&w, " still holds 0.00100000 sBTC. Move it first."),
        "{}",
        page(&w)
    );
    assert_eq!(file_bytes(&w), before);
}

/// P-B172: [This kit is gone] is on the person page of every state from the second plate on:
/// not started, ready, packed, given, and the owner's.
#[test]
fn kits_gone_on_every_open_page() {
    let answered = records_after(support::family_setup(), |m| {
        let person = support::who(m, "hal");
        support::do_move(m, Move::InBox { person, seat: 7 });
    });
    let cases = [
        ("not-asked", support::family_setup(), "hal"),
        ("answered", answered, "hal"),
        (
            "ready",
            ready(support::family_setup(), "hal", &[(7, 'H')]),
            "hal",
        ),
        ("given", hal_given(), "hal"),
        ("owner", support::family_setup(), "Your own spare set"),
    ];
    for (id, records, name) in cases {
        let w = kits_page(&format!("gone-open-{id}"), records);
        open_person(&w, name);
        assert!(has_row(&w, "gone"), "{id}: {}", page(&w));
        press_row(&w, "gone");
        assert!(has_row(&w, "gone-lost"), "{id}: {}", page(&w));
    }
}

/// P-B164: while a Save as runs no kits change is made; the busy sentence is said and the
/// question stays.
#[test]
fn kits_writes_during_dialog_save() {
    let w = kits_page("gone-busy", hal_given());
    open_person(&w, "hal");
    press_row(&w, "gone");
    pause();
    let save = w.app.global::<SaveLoadBridge>();
    save.invoke_header_save_as();
    save.set_save_to(w.dir.join("other.dat").display().to_string().into());
    save.set_save_password("pw".into());
    save.set_save_again("pw".into());
    save.invoke_save_press();
    assert!(save.get_running(), "{}", save.get_save_message());
    w.app
        .global::<KitsBridge>()
        .invoke_press("gone-lost".into());
    assert!(warns(&w, words::NOT_SAVED_BUSY), "{}", page(&w));
    pump_until(&w.app, "the Save as runs on", |a| {
        !a.global::<SaveLoadBridge>().get_running()
    });
    settle(&w.app);
    // The question stays, and neither the old file nor the new one took the mark.
    assert!(has_row(&w, "gone-lost"), "{}", page(&w));
    let old = on_disk(&w);
    let m = support::model_of(&old);
    assert_eq!(m.state(support::who(&m, "hal")), Some(State::Given));
    let mut new = refugium_view::saveload::file::OpenFile::open(
        &support::services(w.ops.clone()),
        &w.dir.join("other.dat"),
        refugium_view::saveload::format::Password::new("pw"),
    )
    .unwrap();
    let m = support::model_of(&new.body().items[0].records);
    new.close();
    assert_eq!(m.state(support::who(&m, "hal")), Some(State::Given));
}

/// P-B174: a page is not written while a Save as runs: the move that marks it could not be
/// saved, and the file would stand with nothing said.
#[test]
fn kits_no_page_file_during_a_save_as() {
    let (w, _sc) = fay_to_make("page-busy");
    press_make_page(&w);
    wait(&w, "the save dialog", dialog);
    let save = w.app.global::<SaveLoadBridge>();
    save.invoke_header_save_as();
    save.set_save_to(w.dir.join("other.dat").display().to_string().into());
    save.set_save_password("pw".into());
    save.set_save_again("pw".into());
    save.invoke_save_press();
    assert!(save.get_running(), "{}", save.get_save_message());
    let path = w.dir.join("page.html");
    let kits = w.app.global::<KitsBridge>();
    kits.set_save_path(path.display().to_string().into());
    kits.invoke_save_page();
    assert!(!path.exists(), "{}", page(&w));
    assert!(warns(&w, words::NOT_SAVED_BUSY), "{}", page(&w));
    pump_until(&w.app, "the Save as runs on", |a| {
        !a.global::<SaveLoadBridge>().get_running()
    });
}

/// P-B165: [Make new wallets] opens Create, which asks before it closes the file that is
/// open, and writes nothing.
#[test]
fn kits_new_wallets_opens_create() {
    let w = kits_page("new-wallets", hal_given());
    open_person(&w, "hal");
    press_row(&w, "gone");
    pause();
    press_row(&w, "gone-lost");
    let before = file_bytes(&w);
    press_row(&w, "newwallets");
    settle(&w.app);
    let asked = w.app.global::<SaveLoadBridge>().get_open_question();
    assert!(
        !asked.is_empty() || route(&w) == Route::CreateSetup,
        "nothing opened"
    );
    assert_eq!(file_bytes(&w), before);
}

/// The switch is on as the program ships: the "Kits" button shows with no test turning it on.
#[test]
fn kits_switch_is_on() {
    let w = window_switched("switch-shipped", hal_given(), false, script(), None);
    open_file(&w);
    plates_page(&w);
    assert!(has_button(&w, "Kits"), "route {:?}", route(&w));
}

/// Amounts and lines of an older read do not outlast a later read that is not complete, or a new
/// block.
#[test]
fn kits_gone_page_drops_old_amounts() {
    let listed = family_descriptors(324_700, u32::try_from(median()).unwrap());
    let parent = listed[0]["desc"].as_str().unwrap();
    let unspent = format!(
        "[{{\"txid\": \"{:064x}\", \"vout\": 0, \"amount\": 0.00100000, \"confirmations\": 3, \"parent_descs\": [\"{parent}\"]}}]",
        7
    );
    let (w, sc, usable, balances) = watched_on("amount-old", &unspent, "0.00100000", "0.00000000");
    press_row(&w, "empty-no");
    settle(&w.app);
    let known = "At risk now: 0.00000000 sBTC";
    let unknown = "At risk now: not known";
    assert!(warns(&w, known), "{}", page(&w));
    // The page read again, with a total that Core does not agree with.
    let again = |balances: &str| {
        sc.clear();
        sc.reply(Method::GetBlockchainInfo, chain(324_700));
        sc.reply(Method::GetWalletInfo, usable.clone());
        sc.reply_text(Method::ListUnspent, &unspent);
        sc.reply_text(Method::GetBalances, balances);
        press_row(&w, "list");
        pause();
        open_person(&w, "hal");
        settle(&w.app);
    };
    again(&balances.replace("0.00100000", "0.00150000"));
    assert!(warns(&w, unknown), "{}", page(&w));
    assert!(!warns(&w, known), "{}", page(&w));
    again(&balances);
    assert!(warns(&w, known), "{}", page(&w));
    // One block more: the amounts were read at another tip.
    sc.clear();
    let _ = sc
        .clone()
        .synced_but(now(), Method::GetBlockchainInfo, chain(324_701));
    w.app.global::<NodeBridge>().invoke_connect();
    settle(&w.app);
    // The page hears of a node change one turn of the event loop after the node does.
    pause();
    settle(&w.app);
    assert!(warns(&w, unknown), "{}", page(&w));
    assert!(!warns(&w, known), "{}", page(&w));
}

/// The person page of a lost kit, opened from the list, says what a complete watched read holds,
/// and only a complete one.
#[test]
fn kits_gone_page_says_the_amount() {
    let listed = family_descriptors(324_700, u32::try_from(median()).unwrap());
    let parent = listed[0]["desc"].as_str().unwrap();
    let unspent = format!(
        "[{{\"txid\": \"{:064x}\", \"vout\": 0, \"amount\": 0.00100000, \"confirmations\": 3, \"parent_descs\": [\"{parent}\"]}}]",
        7
    );
    for (name, total, known) in [
        ("amount-complete", "0.00100000", true),
        ("amount-incomplete", "0.00150000", false),
    ] {
        let w = watched_empty(name, &unspent, total);
        press_row(&w, "empty-no");
        settle(&w.app);
        assert_eq!(
            warns(&w, "At risk now: 0.00000000 sBTC"),
            known,
            "{name}: {}",
            page(&w)
        );
        assert_eq!(
            warns(&w, "At risk now: not known"),
            !known,
            "{name}: {}",
            page(&w)
        );
    }
}

#[path = "heir_send_screen.rs"]
mod heir_send_screen;

#[test]
fn kits_rail_wipes_name() {
    let w = kits_page("rail-name", support::setup());
    type_in(&w, &name_label('F'), TYPED);
    assert!(rows_hold(&w, TYPED) > 0);
    plates_page(&w);
    assert_eq!(rows_hold(&w, TYPED), 0);
}

#[test]
fn kits_same_person_keeps_ending() {
    let w = kits_page("same-ending", fay_answered());
    let request = to_request_again(&w);
    let label = field_label(&w, "end");
    type_in(&w, &label, "abcd");
    assert_eq!(value(&w, &label), "abcd");
    assert_eq!(row(&w, "end").value.as_str(), "abcd");
    let _ = read_check(&w, &request);
    assert!(has_row(&w, "code"), "{}", page(&w));
    assert_eq!(row(&w, "end").value.as_str(), "abcd");
    assert_eq!(value(&w, &label), "abcd");
}

/// The check file of another person than the one shown: what was typed for the first one is gone.
#[test]
fn kits_other_person_drops_ending() {
    let records = records_after(fay_answered(), |m| {
        let person = support::who(m, "bob");
        support::do_move(m, Move::InBox { person, seat: 2 });
    });
    let w = kits_page("other-ending", records);
    let request = to_request_again(&w);
    open_person(&w, "bob");
    let label = field_label(&w, "end");
    type_in(&w, &label, "abcd");
    assert_eq!(row(&w, "end").value.as_str(), "abcd");
    let _ = read_check(&w, &request);
    assert!(has_row(&w, "code"), "{}", page(&w));
    assert_eq!(rows_hold(&w, "abcd"), 0);
}
