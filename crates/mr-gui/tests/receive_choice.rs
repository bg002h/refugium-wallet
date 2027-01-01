//! Receive choices exercised through the window.
use super::*;
use refugium_view::balance::FirstEpoch::Epoch;

#[test]
fn rc_picker_all_off_keys() {
    let app = dashboard_over(FirstEpoch::Refused("no epoch".into()), Epoch(1));
    app.window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    open_picker(&app);
    settle(&app);
    assert_eq!(focused(&app).as_deref(), Some("Cancel"));
    esc(&app);
    picker_closed(&app);
}
fn choose_origin() -> (AppWindow, ScriptedCore) {
    let (app, sc) = wait_wallet_at(Epoch(1), Epoch(1), Some(a_of(0)));
    // High enough for the whole Receive section, whose sentence names the date and the wait.
    app.window()
        .set_size(slint::LogicalSize::new(1440., 1800.));
    app.global::<ShellBridge>().invoke_close_page();
    pump_until(&app, "dashboard", |a| route(a) == Route::Dashboard);
    app.window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    open_picker(&app);
    let rows = picker_rows(&app);
    assert_eq!(rows.len(), 3, "{rows:?}");
    assert!(rows[1].0.starts_with(&format!("{FIXTURE_R}, Origin")));
    press(&app, &rows[1].0);
    pump_until(&app, "wallet", |a| route(a) == Route::Wallet);
    let _ = common::dump(&app);
    mock_elapsed_time(Duration::from_millis(5));
    settle(&app);
    (app, sc)
}
const ACK: &str = "I have read the lines above. I still want to receive into Origin.";
#[test]
fn rc_open_wallet_from_picker() {
    let (app, sc) = choose_origin();
    let sb = app.global::<ShellBridge>();
    assert_eq!(sb.get_wallet_title().as_str(), FIXTURE_R);
    assert_eq!(sb.get_wallet_e(), 0);
    assert_eq!(
        focused(&app).as_deref(),
        Some(ACK),
        "rings {:?}, tick {:?}",
        common::focus_rings(&app),
        common::dump(&app).into_iter().find(|n| n.label == ACK)
    );
    assert!(!enabled(&app, "Receive"));
    let tick = || {
        by_role(&app, AccessibleRole::Checkbox, ACK)
            .unwrap()
            .invoke_accessible_default_action()
    };
    let before = sc.events().len();
    tick();
    settle(&app);
    assert!(enabled(&app, "Receive") && idle(&app));
    assert_eq!(sc.events().len(), before);
    add_receive_read(&sc);
    press(&app, "Receive");
    pump_until(&app, "address", |a| {
        a.global::<BalanceBridge>().get_address().as_str() == a_of(0)
    });
    kits_line(&app, true, true);
    tick();
    settle(&app);
    assert!(app.global::<BalanceBridge>().get_address().is_empty());
    tick();
    settle(&app);
    assert_eq!(
        app.global::<BalanceBridge>().get_address().as_str(),
        a_of(0)
    );
    press(&app, "Open Epoch I");
    pump_until(&app, "epoch I", |a| {
        a.global::<ShellBridge>().get_wallet_e() == 1
    });
}

fn kits_line(app: &AppWindow, show: bool, expected: bool) {
    app.global::<mr_gui::ui::KitsBridge>().set_show_button(show);
    settle(app);
    assert_eq!(
        common::shows_line(app, refugium_view::wallet::texts::REMAKE_PAGES_AFTER_MONEY),
        expected
    );
}
fn back(app: &AppWindow) {
    app.global::<ShellBridge>().invoke_close_page();
    pump_until(app, "dashboard", |a| route(a) == Route::Dashboard);
    mock_elapsed_time(Duration::from_millis(5));
    settle(app);
}
fn origin_with_address() -> AppWindow {
    let (app, sc) = choose_origin();
    by_role(&app, AccessibleRole::Checkbox, ACK)
        .unwrap()
        .invoke_accessible_default_action();
    settle(&app);
    add_receive_read(&sc);
    press(&app, "Receive");
    wait_address(&app);
    app
}
fn wait_address(app: &AppWindow) {
    pump_until(app, "address", |a| {
        idle(a) && !a.global::<BalanceBridge>().get_address().is_empty()
    });
}
#[test]
fn rc_no_pages_line_owner_heir() {
    let app = origin_with_address();
    kits_line(&app, false, false);
    kits_line(&app, true, true);
}
#[test]
fn rc_tick_goes_by_the_dashboard() {
    let app = origin_with_address();
    back(&app);
    let cells = stub_cells(&app);
    assert!(
        cells
            .iter()
            .any(|(name, _)| Some(name.clone()) == focused(&app)),
        "{:?}",
        focused(&app)
    );
    open_first_wallet(&app);
    settle(&app);
    let b = app.global::<BalanceBridge>();
    assert_eq!(app.global::<ShellBridge>().get_wallet_e(), 0);
    assert!(!b.get_recv_ticked() && b.get_address().is_empty());
    assert!(common::shows_line(
        &app,
        refugium_view::wallet::texts::RECEIVE_NEEDS_TICK
    ));
}
#[test]
fn rc_no_pages_line() {
    let (app, sc) = wait_wallet_at(Epoch(1), Epoch(1), Some(a_of(0)));
    for (i, e) in [(0, 1), (2, 2)] {
        back(&app);
        add_receive_read(&sc);
        open_picker(&app);
        press(&app, &picker_rows(&app)[i].0);
        wait_address(&app);
        assert_eq!(app.global::<ShellBridge>().get_wallet_e(), e);
        kits_line(&app, true, false);
    }
}
#[test]
fn rc_picker_scrolls() {
    let (app, _) = wait_with_api(
        Arc::new(EpochFake {
            d: Epoch(1),
            o: Epoch(1),
            addr: None,
        }),
        4_000_000,
        40,
    );
    back(&app);
    app.window().set_size(slint::LogicalSize::new(1440., 700.));
    app.window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    open_picker(&app);
    use slint::Model;
    let rows = app.global::<BalanceBridge>().get_picker_rows();
    assert_eq!(rows.row_count(), 40);
    let last = rows.row_data(39).unwrap().label;
    tab_to(&app, &last);
    settle(&app);
    for label in [T_RC_01, "Cancel", last.as_str()] {
        let el = ElementHandle::find_by_accessible_label(&app, label)
            .next()
            .unwrap();
        let y = el.absolute_position().y;
        assert!(y >= 0. && y + el.size().height <= 700., "{label} y={y}");
    }
}
#[test]
fn rc_box_hidden_by_kit_gate() {
    let status=serde_json::to_vec(&json!({"schema":1,"backups":[],"kits":[{"id":"kit-1","title":"Owner's kit","holds":[],"public":"not made","packed":false,"mark":null,"marked":null}]})).unwrap();
    mr_gui::balance_round::set_test_api(Some(Arc::new(EpochFake {
        d: Epoch(1),
        o: Epoch(1),
        addr: None,
    })));
    let app = crate::balance_behaviour::balance_with_status(status);
    mr_gui::balance_round::set_test_api(None);
    app.global::<ShellBridge>()
        .invoke_open_wallet(0, 0, "Savings".into());
    settle(&app);
    assert!(common::shows_line(
        &app,
        "Receive turns on when one kit's wallet restore page is made and checked. To make one: Open saved work, press Continue, then Kits."
    ));
    assert!(!app.global::<BalanceBridge>().get_recv_tick_shown());
}

/// Public records 0..3 of refugium-view/tests/support/family.rs as keys.txt.
/// mr --network signet create --height 324700 --time 1790985704 --accept-tip
/// --accept-set-end --no-other-cards-on-these-paths --role creator=creator:B,C,D,E
/// --seat-map B,C,D,E --keys-file keys.txt --shapes shapes.txt
/// Each printed mk encode command produces one plate. shapes.txt follows.
/// template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(400000))))
/// slots none
/// delta-blocks 52560
/// name Savings
///
/// template wsh(or_d(pk(@2),and_v(v:pkh(@3),after(410000))))
/// slots none
/// delta-blocks 52560
/// name Family
const AXIS: &str = "mr1pngyjsgqy9pzx9u34gvgq305ter2scsqzyxxy3574anyqyppqqxpxpgnxjakqqxr2q244t43qzvupqp\nmr1pngyjsgyq9uycazfyu0z5xq73pqggqpsfs2ye5hdsqpjpjq9uypkwmlx9k55zu0q6rpsacwl6ukpu";
const PLATES: [&str; 4] = [
    "@0=mk1ppjry3pqpcqn92evarr5fyn3lcpue0vssqygrqyqsqygpqyqsqyqgdv8elgunm93ulr0mks7xc4wm8xy63yann5yq0ud5fkzkmv8x2j9tq5v mk1ppjry3pp8qx8lq2wpd65fa9yt8nkt2qr95kv78hra09gszlwerh8yl2rsfmvr75xyye2r3s45unnu48gpdyfpjgcvcelk6d5kumam689l",
    "@1=mk1ppvr9wpqpcqn92evarz5xq73lcpue0vssqygrqyqsqygrqyqsqyqgdv8e76k07vyyfwf32qjsewvkp47tv22rer5juphqx8n7ykx7wzdknps mk1ppvr9wpp3tgme5h5dzpr3whnc50ketczgnrvleqc92pz0n0fpgnf0ktp3y74hpz6eta77qtv87t3dl6c9vskpjhtuy26c7k2kvu6xkuuc",
    "@2=mk1ppcffgpqpcqu2ynj4sxem0uclcpue0vssqygrqyqsqyg9qyqsqyqgdv8e7pz60rtlkuahylhy9nryuxt0qzzusy6ach3j4klpant3tvuf0np mk1ppcffgpprvc3ampcdjkta6jvf8vlt5qrsx5g9sydl2gnjremd8n74ed9h6tzc3usfnntj2zacsqlkreyudkuy552fy2hse3x492xxus6w",
    "@3=mk1pp4xdspqpcqu2ynj43k55zu0lcpue0vssqygrqyqsqyg8qyqsqyqgdv8euq746jet5yhrk9k3fnku99awgy8fv844226qjxruvpk9j8h6cad mk1pp4xdsppz7ltfhcttgrztcrr33c29dcr35hapzpuuhfchh7hrhakqg6s8kexx2t5txkc77fmpuyfd8pj8dq6nxczuqrdavnlpc84txs4t",
];
const CHECKS: [&str; 4] = [
    "556cf86818887529:@0=sc:140f-ee40-5247-575a-d335-affb-3cdc-4e45",
    "556cf86818887529:@1=sc:4fba-1482-dc19-91a4-3d04-cab5-a75d-c29d",
    "556cf86818887529:@2=sc:de85-0f0c-2115-16da-c727-623b-b59c-4e4b",
    "556cf86818887529:@3=sc:d7cb-daff-603d-41a6-a2da-c021-a1b8-b58d",
];

fn pair() -> (AppWindow, ScriptedCore, Vec<mr_codec::api::WatchDescriptor>) {
    let descriptors = two_descriptors(AXIS, PLATES, CHECKS);
    let name = "watch-556cf868";
    let mut info = t_usable();
    info["walletname"] = json!(name);
    let sc = script();
    sc.reply(Method::ListWallets, json!([name]));
    sc.reply(Method::GetWalletInfo, info.clone());
    sc.reply(Method::GetWalletInfo, info.clone());
    let listed: Vec<_> = descriptors
        .iter()
        .map(|w| json!({"desc":w.descriptor}))
        .collect();
    sc.reply(
        Method::ListDescriptors,
        json!({"wallet_name":name,"descriptors":listed}),
    );
    mr_gui::balance_round::set_test_api(Some(Arc::new(ShapeFake {
        d: vec![Epoch(1), Epoch(1)],
    })));
    let app = watch_pair(&sc, AXIS, PLATES, CHECKS);
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::GetWalletInfo, info);
    sc.reply_text(Method::ListUnspent, "[]");
    sc.reply(
        Method::GetBalances,
        json!({"mine":{"trusted":0,"untrusted_pending":0,"immature":0}}),
    );
    press(&app, "Open your Refugium");
    pump_until(&app, "read", |a| idle(a) && has_label(a, "Confirmed"));
    resize(&app, 1440.);
    app.window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    (app, sc, descriptors)
}
fn pair_pay(sc: &ScriptedCore, ds: &[mr_codec::api::WatchDescriptor], k: usize) -> String {
    let d = refugium_view::wallet::wallet_descriptor(ds, k, 1).unwrap();
    let address =
        mr_codec::export::addresses(&d.descriptor, [0, 0], mr_codec::api::Network::Signet)
            .unwrap()
            .remove(0);
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::DeriveAddresses, json!([address]));
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    address
}
#[test]
fn rc_picker_keys() {
    let (app, sc, ds) = pair();
    let expected = pair_pay(&sc, &ds, 0);
    open_picker(&app);
    settle(&app);
    let rows = picker_rows(&app);
    assert_eq!(rows.len(), 4, "{rows:?}");
    assert_eq!(focused(&app), Some(rows[0].0.clone()));
    common::enter(app.window());
    wait_address(&app);
    assert_eq!(
        app.global::<BalanceBridge>().get_address().as_str(),
        expected
    );
    back(&app);
    open_picker(&app);
    tab_to(&app, &rows[1].0);
    common::press(app.window(), " ");
    settle(&app);
    let expanded = picker_rows(&app);
    assert!(expanded.len() > 4);
    assert!(expanded[1].0.starts_with("Hide the other wallets of "));
    assert_eq!(focused(&app), Some(expanded[1].0.clone()));
}
#[test]
fn rc_picker_opens_collapsed() {
    let (app, sc, ds) = pair();
    open_picker(&app);
    let rows = picker_rows(&app);
    assert_eq!(rows.len(), 4, "{rows:?}");
    press(&app, &rows[1].0);
    settle(&app);
    assert!(picker_rows(&app).len() > 4);
    assert_ne!(rows[1].0, rows[3].0, "the two refuge names must differ");
    // The viewport limits the list, never the height of a wrapped row.
    let first = button(&app, &rows[0].0);
    let bottom = first.absolute_position().y + first.size().height;
    let line = common::text_items(app.window())
        .into_iter()
        .find(|t| t.text.starts_with("Deposits go to Epoch I,"))
        .expect("suggested row explanation");
    assert!(
        line.rect.1 + line.rect.3 <= bottom + 0.5,
        "sentence {:?} below row bottom {bottom}",
        line.rect
    );

    press(&app, "Cancel");
    picker_closed(&app);
    open_picker(&app);
    assert_eq!(picker_rows(&app), rows);
    let expected = pair_pay(&sc, &ds, 1);
    press(&app, &rows[2].0);
    wait_address(&app);
    let s = app.global::<ShellBridge>();
    assert_eq!((s.get_wallet_k(), s.get_wallet_e()), (1, 1));
    assert!(rows[2].0.starts_with(s.get_wallet_title().as_str()));
    assert_eq!(
        app.global::<BalanceBridge>().get_address().as_str(),
        expected
    );
}

struct Moved;
impl refugium_view::balance::AddressApi for Moved {
    fn address(
        &self,
        req: mr_codec::api::AddressRequest,
        _network: mr_codec::api::Network,
        _io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<Option<String>> {
        assert_eq!(req.epoch, 1);
        assert_eq!(req.tip.height, 800_000);
        mr_codec::api::Outcome {
            report: Default::default(),
            result: Ok((0, Some(a_of(0)))),
        }
    }
    fn first_receivable_epoch(
        &self,
        req: mr_codec::api::FirstReceivableEpochRequest,
        _network: mr_codec::api::Network,
        _io: &mut dyn mr_codec::api::Io,
    ) -> FirstEpoch {
        Epoch(if req.min_lead == 180 && req.tip.height == 800_001 {
            2
        } else {
            1
        })
    }
}
#[test]
fn rc_kind_changed_on_screen() {
    let (app, sc) = wait_with_api(Arc::new(Moved), 800_000, 3);
    back(&app);
    add_receive_read(&sc);
    open_picker(&app);
    press(&app, &picker_rows(&app)[0].0);
    wait_address(&app);
    script_read(&sc, "0.00200000", "0.00000000");
    READ_BLOCKS.store(800_001, Ordering::SeqCst);
    sc.reply(Method::GetBlockchainInfo, tip());
    press(&app, "Recheck balance");
    let b = app.global::<BalanceBridge>();
    pump_until(&app, "deadline changed", |a| {
        idle(a) && b.get_recv_tick_shown()
    });
    assert!(b.get_address().is_empty() && !b.get_recv_ticked());
    let line = refugium_view::wallet::texts::receive_kind_changed("Epoch I");
    assert_eq!(count_of(&app, &line), 1);
    by_role(&app, AccessibleRole::Checkbox, &b.get_recv_tick_label())
        .unwrap()
        .invoke_accessible_default_action();
    settle(&app);
    assert_eq!(count_of(&app, &line), 0);
    assert!(enabled(&app, "Receive") && b.get_address().is_empty());
}

use crate::balance_behaviour::{
    EPOCH_ONE_ADDRESS_0 as ZERO, EPOCH_ONE_ADDRESS_1 as ONE, EpochOne, HEIGHT,
};
use crate::w2_receive_warns_screen as w2;

fn limited(part: bool) -> (AppWindow, ScriptedCore) {
    let mut input = common::walk_test_input();
    if part {
        input.refuges[0].paths[0].quorum = mr_codec::paths::Quorum::Sets(vec![[0u8, 1].into()]);
    }
    let mut walk = refugium_view::create::walk::Walk::new(input);
    assert!(walk.answer_fp('A', true).is_none());
    walk.answer_addr('A', 0, true);
    use refugium_view::create::walk::RcvCondition;
    assert_eq!(
        walk.limit_note(0, 1).unwrap().condition,
        if part {
            RcvCondition::Part
        } else {
            RcvCondition::OtherWallet
        }
    );
    let sc = w2::script_receive_at(HEIGHT.into(), w2::descriptors_at(HEIGHT), &[]);
    sc.reply(Method::DeriveAddresses, json!([ZERO]));
    mr_gui::balance_round::set_test_api(Some(Arc::new(EpochOne)));
    let (app, _) = w2::receive_with(w2::CARD, None, Some(common::walk_bytes(&walk)), sc.clone());
    mr_gui::balance_round::set_test_api(None);
    pump_until(&app, "read", |a| idle(a) && has_label(a, "Confirmed"));
    open_picker(&app);
    press(&app, &picker_rows(&app)[0].0);
    wait_address(&app);
    assert_eq!(app.global::<BalanceBridge>().get_address().as_str(), ZERO);
    (app, sc)
}
#[test]
fn rc_limit_only_other_wallet() {
    let (app, _) = limited(true);
    let b = app.global::<BalanceBridge>();
    assert!(!b.get_recv_compared_shown());
    assert!(by_role(&app, AccessibleRole::Checkbox, &b.get_recv_compared_label()).is_none());
}
fn compare(app: &AppWindow) {
    let b = app.global::<BalanceBridge>();
    by_role(app, AccessibleRole::Checkbox, &b.get_recv_compared_label())
        .unwrap()
        .invoke_accessible_default_action();
    settle(app);
}
fn recheck(app: &AppWindow, sc: &ScriptedCore, paid: bool) {
    let t = w2::tip_at(HEIGHT.into());
    sc.reply(Method::GetBlockchainInfo, t.clone());
    sc.reply(Method::GetWalletInfo, w2::usable(0));
    sc.reply_text(Method::ListUnspent, "[]");
    sc.reply(
        Method::GetBalances,
        json!({"mine":{"trusted":0,"untrusted_pending":0,"immature":0}}),
    );
    sc.reply(Method::GetBlockchainInfo, t);
    sc.reply(Method::DeriveAddresses, json!([ZERO]));
    if paid {
        sc.reply_text(Method::GetReceivedByAddress, "0.00100000");
        sc.reply(Method::DeriveAddresses, json!([ONE]));
        sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    }
    let offset = sc.calls().len();
    press(app, "Recheck balance");
    pump_until(app, "new address read", |a| {
        idle(a) && sc.calls()[offset..].contains(&Method::DeriveAddresses)
    });
    assert_eq!(
        app.global::<BalanceBridge>().get_address().as_str(),
        if paid { ONE } else { ZERO }
    );
}
#[test]
fn rc_limit_compared() {
    let (app, sc) = limited(false);
    let b = app.global::<BalanceBridge>();
    assert!(
        b.get_recv_other_note()
            .contains("Origin of Savings, not with Epoch I")
    );
    compare(&app);
    assert!(b.get_recv_compared());
    compare(&app);
    assert!(!b.get_recv_compared());
    recheck(&app, &sc, false);
    compare(&app);
    recheck(&app, &sc, true);
    assert!(!b.get_recv_compared_shown());
    back(&app);
    sc.reply(Method::GetBlockchainInfo, w2::tip_at(HEIGHT.into()));
    sc.reply(Method::DeriveAddresses, json!([ZERO]));
    open_picker(&app);
    let rows = picker_rows(&app);
    press(
        &app,
        &rows
            .iter()
            .find(|r| r.0.contains(", Epoch II:"))
            .expect("epoch II")
            .0,
    );
    wait_address(&app);
    assert_eq!(app.global::<ShellBridge>().get_wallet_e(), 2);
    assert!(b.get_recv_compared_shown() && !b.get_recv_compared());
    assert_eq!(b.get_address().as_str(), ZERO);
}

/// Same fallback words. The second name's suffix must travel with the shape.
#[test]
fn rc_distinct_fallback_titles() {
    let (app, sc, ds) = pair();
    for k in 0..2 {
        if k != 0 {
            back(&app);
        }
        open_picker(&app);
        for width in [1440., 360.] {
            resize(&app, width);
            let rows = picker_rows(&app);
            assert_eq!(rows.len(), 4);
            for (i, name) in [FIXTURE_R.to_owned(), format!("{FIXTURE_R} 2")]
                .iter()
                .enumerate()
            {
                let heading = format!("{name}, Epoch I");
                let label = &rows[2 * i].0;
                assert!(
                    label.starts_with(&format!("{heading}, suggested:")),
                    "{label}"
                );
                let row = button(&app, label);
                let p = row.absolute_position();
                let size = row.size();
                let texts = common::text_items(app.window());
                let t = texts
                    .iter()
                    .find(|t| t.text == heading)
                    .expect("full heading");
                let (x, y, w, h) = t.rect;
                assert!(
                    x >= p.x - 0.5
                        && y >= p.y - 0.5
                        && x + w <= width.min(p.x + size.width) + 0.5
                        && y + h <= p.y + size.height + 0.5,
                    "{width} {heading} {:?} in {p:?} {size:?}",
                    t.rect
                );
            }
        }
        let expected = pair_pay(&sc, &ds, k);
        press(&app, &picker_rows(&app)[2 * k].0);
        wait_address(&app);
        let shell = app.global::<ShellBridge>();
        let name = if k == 0 {
            FIXTURE_R.to_owned()
        } else {
            format!("{FIXTURE_R} 2")
        };
        assert_eq!(shell.get_wallet_title().as_str(), name);
        assert_eq!(usize::try_from(shell.get_wallet_k()).unwrap(), k);
        assert_eq!(shell.get_wallet_e(), 1);
        assert_eq!(
            app.global::<BalanceBridge>().get_address().as_str(),
            expected
        );
    }
}

#[path = "../../refugium-view/tests/support/locked.rs"]
mod locked;
fn locked_dashboard(near: bool) -> (AppWindow, ScriptedCore, Vec<mr_codec::api::WatchDescriptor>) {
    use mr_codec::api::{self, ExportRequest, KeyRequest, Network, ScriptedIo, SeatCheckRequest};
    let (card, plates, checks) = locked::records();
    let req = ExportRequest {
        card: card.clone(),
        keys: KeyRequest {
            keys: plates.clone(),
            ..Default::default()
        },
        seat_checks: SeatCheckRequest {
            seat_check: checks
                .iter()
                .map(|s| mr_codec::seatcheck::parse(s).unwrap())
                .collect(),
        },
        height: Some(324700),
        time: Some(TIP_TIME as u32),
        ..Default::default()
    };
    let descriptors = api::export(req, Network::Signet, &mut ScriptedIo::new(""))
        .result
        .unwrap()
        .1;
    let name = "watch-936730bb";
    let mut info = t_usable();
    info["walletname"] = json!(name);
    let sc = script();
    sc.reply(Method::ListWallets, json!([name]));
    sc.reply(Method::GetWalletInfo, info.clone());
    sc.reply(Method::GetWalletInfo, info.clone());
    let listed: Vec<_> = descriptors
        .iter()
        .map(|w| json!({"desc":w.descriptor}))
        .collect();
    sc.reply(
        Method::ListDescriptors,
        json!({"wallet_name":name,"descriptors":listed}),
    );
    mr_gui::balance_round::set_test_api(Some(Arc::new(ShapeFake {
        d: vec![Epoch(u64::from(near)); 7],
    })));
    let app = watch_pair(
        &sc,
        &card.join("\n"),
        std::array::from_fn::<_, 3, _>(|i| plates[i].as_str()),
        std::array::from_fn(|i| checks[i].as_str()),
    );
    if near {
        READ_BLOCKS.store(380000, std::sync::atomic::Ordering::SeqCst);
    }
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::GetWalletInfo, info);
    sc.reply_text(Method::ListUnspent, "[]");
    sc.reply(
        Method::GetBalances,
        json!({"mine":{"trusted":0,"untrusted_pending":0,"immature":0}}),
    );
    press(&app, "Open your Refugium");
    pump_until(&app, "read", |a| idle(a) && has_label(a, "Confirmed"));
    resize(&app, 1440.);
    app.window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));

    (app, sc, descriptors)
}

#[test]
fn lw_receive_loaded_card() {
    use mr_codec::api::Network;
    let (app, sc, descriptors) = locked_dashboard(false);
    open_picker(&app);
    let rows = picker_rows(&app);
    assert!(
        rows[0]
            .0
            .starts_with("Locked at first, two ways to spend, Origin,")
    );
    assert!(
        rows[0].0.contains("Nobody can spend a deposit at first."),
        "{:?}",
        rows[0]
    );
    press(&app, &rows[1].0);
    settle(&app);
    let rows = picker_rows(&app);
    let row = rows
        .iter()
        .find(|r| r.0.contains(", Epoch II:") && r.0.contains("505,120"))
        .unwrap_or_else(|| panic!("{rows:?}"));
    let d = refugium_view::wallet::wallet_descriptor(&descriptors, 0, 2).unwrap();
    let expected = mr_codec::export::addresses(&d.descriptor, [0, 0], Network::Signet)
        .unwrap()
        .remove(0);
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::DeriveAddresses, json!([expected]));
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    press(&app, &row.0);
    wait_address(&app);
    let b = app.global::<BalanceBridge>();
    assert!(!b.get_recv_tick_shown());
    assert_eq!(b.get_address().as_str(), expected);
    assert!(b.get_recv_choice_text().starts_with("Nobody can spend what you send here at first, not even you. The earliest that anybody can is block 505,120"));
}

#[test]
fn lw_receive_chosen_inside_lead() {
    let (app, sc, descriptors) = locked_dashboard(true);
    open_picker(&app);
    let rows = picker_rows(&app);
    press(&app, &rows[1].0);
    settle(&app);
    let rows = picker_rows(&app);
    let row = rows
        .iter()
        .find(|r| r.0.contains(", Origin:") && r.0.contains("400,000"))
        .unwrap();
    press(&app, &row.0);
    pump_until(&app, "tick", |a| {
        idle(a) && a.global::<BalanceBridge>().get_recv_tick_shown()
    });
    let b = app.global::<BalanceBridge>();
    assert!(b.get_address().is_empty() && !enabled(&app, "Receive"));
    assert!(
        b.get_recv_choice_text()
            .contains("Nobody can spend what you send here at first")
    );
    assert!(b.get_recv_choice_text().contains("400,000"));
    by_role(&app, AccessibleRole::Checkbox, ACK)
        .unwrap()
        .invoke_accessible_default_action();
    settle(&app);
    let d = refugium_view::wallet::wallet_descriptor(&descriptors, 0, 0).unwrap();
    let expected =
        mr_codec::export::addresses(&d.descriptor, [0, 0], mr_codec::api::Network::Signet)
            .unwrap()
            .remove(0);
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::DeriveAddresses, json!([expected]));
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    press(&app, "Receive");
    wait_address(&app);
    assert_eq!(b.get_address().as_str(), expected);
}
