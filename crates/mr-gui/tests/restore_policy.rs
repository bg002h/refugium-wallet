//! A wallet restored from its plates gives the policy a signing device needs, on each wallet's page
//! (`rw-restore-shows-device-policy`; `SPEC_heir_send_restore.md` section 4). The goldens are the
//! standard output of the program `mr`, for the test card (signet) at the late tip:
//! `mr member <card> --network signet --epoch <0|2> --slot 0 --height 1300000 --time 2378918400
//! --for-spend --as policy --keys <@0, @1> --seat-check <@0, @1>`.
use super::*;
use mr_gui::ui::PolicyBridge;
use refugium_view::balance::title::title_line;

const E0: &str = include_str!("goldens/policy_e0.txt");
const E2: &str = include_str!("goldens/policy_e2.txt");
const SHOW: &str = "Show the policy";
const SAVE: &str = "Save as a file…";

/// The card's receive descriptor of member (e, s) at the late tip.
fn descriptor(e: u64, s: usize) -> String {
    use mr_codec::api::{ExportRequest, KeyRequest, ScriptedIo, SeatCheckRequest};
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            let req = ExportRequest {
                card: vec![CARD.to_owned()],
                keys: KeyRequest {
                    keys: vec![format!("@0={PLATE0}"), format!("@1={PLATE1}")],
                    ..Default::default()
                },
                seat_checks: SeatCheckRequest {
                    seat_check: vec![
                        mr_codec::seatcheck::parse(SC0).unwrap(),
                        mr_codec::seatcheck::parse(SC1).unwrap(),
                    ],
                },
                height: Some(u32::try_from(LATE).unwrap()),
                time: Some(u32::try_from(LATE_TIME).unwrap()),
                ..Default::default()
            };
            let network = mr_codec::network::Network::Signet;
            let all = mr_codec::api::export(req, network, &mut ScriptedIo::new(""))
                .result
                .unwrap()
                .1;
            let prefix = format!("member ({e}, {s}) ");
            all.into_iter()
                .find(|w| !w.change && w.label.starts_with(&prefix))
                .unwrap_or_else(|| panic!("the export lists no {prefix}"))
                .descriptor
        })
        .unwrap()
        .join()
        .unwrap()
}

fn late_tip() -> serde_json::Value {
    json!({
        "chain": "signet", "blocks": LATE, "headers": LATE, "time": now(),
        "mediantime": LATE_TIME, "initialblockdownload": false, "pruned": false,
    })
}

/// The replies of one Balance read that finds one coin in each member (e, s) of `at`.
fn money_in(sc: &ScriptedCore, at: &[(u64, usize)]) {
    sc.reply(Method::GetBlockchainInfo, late_tip());
    sc.reply(Method::GetWalletInfo, usable_at(at.len() as u64, LATE));
    let coins: Vec<String> = at
        .iter()
        .enumerate()
        .map(|(i, (e, s))| {
            format!(
                "{{\"txid\": \"{:064x}\", \"vout\": 0, \"amount\": 0.00150000, \
                 \"confirmations\": 2, \"parent_descs\": [{}]}}",
                i + 1,
                json!(descriptor(*e, *s))
            )
        })
        .collect();
    sc.reply_text(Method::ListUnspent, &format!("[{}]", coins.join(", ")));
    sc.reply_text(
        Method::GetBalances,
        &format!(
            "{{\"mine\": {{\"trusted\": {:.8}, \"untrusted_pending\": 0.00000000, \"immature\": 0.00000000}}}}",
            0.0015 * at.len() as f64
        ),
    );
    for _ in at {
        sc.reply(Method::GetTransaction, json!({ "blocktime": LATE_TIME }));
    }
}

/// A wallet restored at the late tip, at Watching: epoch 2 takes deposits there.
fn late(name: &str) -> Rig {
    let r = rig_in(name, watch_script_at(LATE, LATE_TIME));
    read_all_but_code_1(&r.app);
    settle(&r.app);
    watch(r)
}

/// "Watch this Refugium" after the Check, to Watching.
fn watch(r: Rig) -> Rig {
    let app = &r.app;
    press_button(app, "Watch this Refugium");
    settle(app);
    app.global::<SaveLoadBridge>().invoke_save_press();
    pump_saved(app);
    settle(app);
    assert!(common::has_label(app, "Watching"));
    r
}

/// Process queued events until `cond` holds.
fn wait(app: &AppWindow, what: &str, cond: impl Fn(&AppWindow) -> bool) {
    let until = Instant::now() + Duration::from_secs(60);
    while !cond(app) {
        assert!(Instant::now() < until, "timed out: {what}");
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Wallet (0, e)'s page, with its policy made.
fn page(app: &AppWindow, e: i32) {
    app.global::<ShellBridge>()
        .invoke_open_wallet(0, e, "Savings".into());
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Wallet);
    wait(app, "the policy", |a| {
        a.global::<PolicyBridge>().get_show_enabled()
    });
}

/// The texts on the screen that hold a policy.
fn policies(app: &AppWindow) -> Vec<String> {
    common::dump(app)
        .into_iter()
        .map(|n| n.label)
        .filter(|l| l.contains("policy template:"))
        .collect()
}

#[test]
fn restored_wallets_show_the_policy_of_their_epoch() {
    let r = late("policy-show");
    let app = &r.app;
    // Money in epoch 0, and in a variant of it.
    money_in(&r.sc, &[(0, 0), (0, 1)]);
    press_button(app, "Open your Refugium");
    settle(app);
    page(app, 0);
    let intro = |e| {
        format!(
            "A signing device must hold this wallet's policy before it signs a payment from it. Every wallet and every epoch has its own. This one is for {}.",
            title_line("Savings", e)
        )
    };
    let variant = "This wallet also holds money in variant 1. This policy is not for that money.";
    assert!(shows_line(app, "The policy for a signing device"));
    assert!(shows_line(app, &intro(0)));
    assert!(shows_line(app, variant));
    // Above the buttons: it is read before the policy is copied.
    let top = |text: &str| {
        common::dump(app)
            .into_iter()
            .find(|n| n.label == text || n.value == text)
            .unwrap_or_else(|| panic!("{text}"))
            .y
    };
    assert!(top(variant) < top(SHOW));
    assert_eq!(policies(app), Vec::<String>::new(), "hidden at first");
    press_button(app, SHOW);
    assert_eq!(policies(app), [E0]);
    press_button(app, "Hide the policy");
    assert_eq!(policies(app), Vec::<String>::new());
    press_button(app, SHOW);

    // The next epoch's page: hidden again, and its own policy.
    page(app, 2);
    assert_eq!(policies(app), Vec::<String>::new());
    press_button(app, SHOW);
    assert_eq!(policies(app), [E2]);
    assert!(shows_line(app, &intro(2)));
    assert!(!shows_line(app, variant));
}

/// The page changes while mr still makes the first page's policy: the late answer is not shown there.
#[test]
fn restored_wallets_late_policy_is_not_shown_for_another_epoch() {
    let r = late("policy-late");
    let app = &r.app;
    money_in(&r.sc, &[(0, 0), (2, 0)]);
    press_button(app, "Open your Refugium");
    settle(app);
    let sb = app.global::<ShellBridge>();
    sb.invoke_open_wallet(0, 0, "Savings".into());
    assert!(!app.global::<PolicyBridge>().get_show_enabled());
    page(app, 2);
    press_button(app, SHOW);
    assert_eq!(policies(app), [E2]);
}

/// The texts on the screen by which mr says "but", with their top edge.
fn buts(app: &AppWindow) -> Vec<(String, f32)> {
    common::dump(app)
        .into_iter()
        .map(|n| (if n.value.is_empty() { n.label } else { n.value }, n.y))
        .filter(|(t, _)| t.starts_with("verify: passed, but ") || t.starts_with("warning: "))
        .collect()
}

/// What the Check said in amber stands on the card too, above the buttons and the policy, however
/// often the card is closed; a green Check leaves nothing there.
#[test]
fn restored_wallets_policy_keeps_the_checks_amber_lines() {
    let r = rig_in("policy-amber", watch_script_at(LATE, LATE_TIME));
    let rb = r.app.global::<RestoreBridge>();
    rb.invoke_edit_card(CARD.into());
    for plate in [format!("@0={PLATE0}"), format!("@1={PLATE1}")] {
        let i = rb.invoke_add_plate();
        rb.invoke_edit_plate(i, plate.into());
    }
    // Seat @1's check is missing: nothing ties its key to this wallet.
    let i = rb.invoke_add_seat_check();
    rb.invoke_edit_seat_check(i, SC0.into());
    rb.invoke_check();
    settle(&r.app);
    assert!(rb.get_s5_amber());
    let tie = rb.get_s5_tie().to_string();
    assert!(tie.starts_with("verify: passed, but "), "{tie}");
    let r = watch(r);
    let app = &r.app;
    money_in(&r.sc, &[(0, 0)]);
    press_button(app, "Open your Refugium");
    settle(app);
    let on_the_card = |when: &str| {
        let lines = buts(app);
        assert!(
            lines.iter().any(|(t, _)| *t == tie),
            "{when}: {tie:?} is not on the card: {lines:?}"
        );
        let copy = common::dump(app)
            .into_iter()
            .filter(|n| n.role == AccessibleRole::Button && n.label == SAVE)
            .map(|n| n.y)
            .next()
            .unwrap();
        assert!(lines.iter().all(|(_, y)| *y < copy), "{when}: {lines:?}");
    };
    for (e, golden) in [(0, E0), (2, E2)] {
        page(app, e);
        on_the_card("closed");
        press_button(app, SHOW);
        assert_eq!(policies(app), [golden]);
        on_the_card("open");
        press_button(app, "Hide the policy");
        on_the_card("closed again");
        press_button(app, SHOW);
        on_the_card("open again");
        let b = app.global::<PolicyBridge>();
        assert!(b.get_copy_enabled() && b.get_save_enabled());
    }

    // A green Check.
    let r = late("policy-green");
    money_in(&r.sc, &[(0, 0)]);
    press_button(&r.app, "Open your Refugium");
    settle(&r.app);
    page(&r.app, 0);
    press_button(&r.app, SHOW);
    assert_eq!(buts(&r.app), Vec::<(String, f32)>::new());
}

/// A clipboard that keeps what was put on it, and whether it stays out of the history.
#[derive(Clone, Default)]
struct Clip(Rc<std::cell::RefCell<Vec<(String, bool)>>>);

impl mr_gui::clipboard::Clipboard for Clip {
    fn text(&self) -> Option<String> {
        self.0.borrow().last().map(|(t, _)| t.clone())
    }
    fn set_text(&self, text: &str) {
        self.0.borrow_mut().push((text.to_owned(), false));
    }
    fn set_text_excluded(&self, text: &str) {
        self.0.borrow_mut().push((text.to_owned(), true));
    }
    fn clear(&self) {
        self.0.borrow_mut().clear();
    }
}

/// The value of golden line `head`.
fn value<'a>(golden: &'a str, head: &str) -> &'a str {
    golden.lines().find_map(|l| l.strip_prefix(head)).unwrap()
}

#[test]
fn restored_wallets_copy_and_save_the_policy() {
    let r = late("policy-save");
    let app = &r.app;
    let clip = Clip::default();
    mr_gui::round_fields::install(app, Rc::new(clip.clone()));
    money_in(&r.sc, &[(0, 0)]);
    press_button(app, "Open your Refugium");
    settle(app);
    let b = app.global::<PolicyBridge>();
    for (e, golden) in [(0, E0), (2, E2)] {
        page(app, e);
        b.invoke_copy();
        assert_eq!(clip.0.borrow().last(), Some(&(golden.to_owned(), true)));

        press_button(app, SAVE);
        let name = format!("52f7710e-r0e{e}s0");
        assert!(b.get_save_path().ends_with(&format!("{name}.json")));
        let path = r.dir.join(format!("{name}.json"));
        b.set_save_path(path.display().to_string().into());
        press_button(app, "Save");
        assert!(!b.get_save_open(), "{}", b.get_save_message());
        assert!(shows_line(
            app,
            &format!(
                "Saved to {}. When the device has the policy, delete this file, also from the memory card.",
                path.display()
            )
        ));
        let file: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(
            file,
            json!({
                "name": name,
                "desc_template": value(golden, "policy template: "),
                "keys_info": [value(golden, "policy key @0: "), value(golden, "policy key @1: ")],
            })
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }

    // A file that is there is asked about, and "Go back" leaves it as it is.
    let there = r.dir.join("there.json");
    std::fs::write(&there, "mine").unwrap();
    press_button(app, SAVE);
    b.set_save_path(there.display().to_string().into());
    press_button(app, "Save");
    assert!(b.get_save_ask_replace());
    press_button(app, "Go back");
    assert!(b.get_save_open() && !b.get_save_ask_replace());
    assert_eq!(std::fs::read_to_string(&there).unwrap(), "mine");
    // A path that cannot be written: told, and the dialog stays.
    let nowhere = r.dir.join("no-such-folder").join("x.json");
    b.set_save_path(nowhere.display().to_string().into());
    press_button(app, "Save");
    assert!(b.get_save_open());
    assert!(
        b.get_save_message().starts_with("Not saved: "),
        "{}",
        b.get_save_message()
    );
    b.set_save_path(there.display().to_string().into());
    press_button(app, "Save");
    press_button(app, "Replace");
    assert!(!b.get_save_open());
    assert_ne!(std::fs::read_to_string(&there).unwrap(), "mine");
}

#[test]
fn restored_wallets_policy_waits_for_the_amounts() {
    let r = late("policy-waits");
    let app = &r.app;
    r.sc.reply(Method::GetBlockchainInfo, late_tip());
    let mut scanning = usable_at(0, LATE);
    scanning["scanning"] = json!({ "duration": 5, "progress": 0.25 });
    r.sc.reply(Method::GetWalletInfo, scanning);
    press_button(app, "Open your Refugium");
    settle(app);
    app.global::<ShellBridge>()
        .invoke_open_wallet(0, 0, "Savings".into());
    let b = app.global::<PolicyBridge>();
    assert!(!b.get_show_enabled() && !b.get_copy_enabled() && !b.get_save_enabled());
    assert_eq!(
        b.get_reason(),
        "Bitcoin Core is scanning this Refugium's wallet: 25 %. Press Recheck balance when it has finished."
    );
    money_in(&r.sc, &[(0, 0)]);
    app.global::<mr_gui::ui::BalanceBridge>().invoke_refresh();
    settle(app);
    page(app, 0);
    assert!(b.get_copy_enabled() && b.get_save_enabled());
    assert_eq!(b.get_reason(), "");
}
