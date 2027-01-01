//! Send for an heir whose money must rest, in the window (`SPEC_heir_send_restore` 3; row
//! `rp_screen`): the kits' test family (signet), opened from its save file and watched.
use super::*;
use mr_gui::ui::SendBridge;

/// The chain's last block: the reading starts at block 300,000, and a coin that has rested 65,535
/// blocks is newer.
const BLOCKS: u64 = 400_000;
const PAY: &str = "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx";
const REST: &str = "An heir whose money must rest 65,535 blocks (409 to 501 days), alone";
const TODAY: &str = "Those who can spend at any time: 3-of-5";

/// The heir's wallet of the "Estate" refuge open in Send at block 400,000, holding `coins`
/// (amount, confirmations).
fn estate_send(name: &str, coins: &[(&str, u64)]) -> (Win, ScriptedCore) {
    member_send(name, coins, family_with_notes(), 2, "Estate 3of5")
}
fn member_send(
    name: &str,
    coins: &[(&str, u64)],
    records: Vec<Record>,
    shape: i32,
    title: &str,
) -> (Win, ScriptedCore) {
    let all = descriptors_for(&records, BLOCKS as u32);
    let estate = all
        .iter()
        .find(|w| {
            w.label.starts_with("member (0, 0) ")
                && w.label.contains(&format!("; shape {shape} (id "))
        })
        .unwrap();
    let coins = (1..).zip(coins).map(|(n, (amount, conf))| {
        let height = BLOCKS + 1 - conf;
        paid(n, amount, &estate.descriptor, 0, Some(height))
    });
    let sc = ScriptedCore::new().synced(now());
    // The Check of the file's opening, the reading and the Balance read.
    sc.reply(Method::GetBlockchainInfo, chain(BLOCKS));
    holds(&sc, BLOCKS, coins.collect());
    reads_at(&sc, 2, BLOCKS);
    let w = kits_page_on(name, records, &sc);
    w.app
        .global::<ShellBridge>()
        .invoke_open_wallet(shape, 0, title.into());
    settle(&w.app);
    press(&w, "Send");
    assert!(route(&w) == Route::RoundSend);
    assert!(w.app.global::<SendBridge>().get_enabled());
    (w, sc)
}

fn family_with_notes() -> Vec<Record> {
    support::family_setup()
}

fn radio(w: &Win, label: &str) -> ElementHandle {
    by_role(w, AccessibleRole::RadioButton, label).unwrap_or_else(|| panic!("no answer {label:?}"))
}

fn checked(w: &Win, label: &str) -> bool {
    radio(w, label).accessible_checked() == Some(true)
}

/// Every text of the chooser lies inside its card, whole, one under the other.
fn laid_out(w: &Win, width: f32) {
    let (today, rest) = (radio(w, TODAY), radio(w, REST));
    let bottom = |e: &ElementHandle| e.absolute_position().y + e.size().height;
    assert!(bottom(&today) <= rest.absolute_position().y, "{width}");
    let s = w.app.global::<SendBridge>();
    let lines = s.get_signers().row_data(1).unwrap().lines;
    let shown = ElementHandle::find_by_element_id(&w.app, "SendSigners::send-signer-lines")
        .next()
        .expect("the lines under the answer");
    assert!(bottom(&rest) <= shown.absolute_position().y, "{width}");
    assert!(
        rest.absolute_position().x + rest.size().width <= width,
        "{width}: the answer leaves the window"
    );
    // A row for each line at least.
    let rows = lines.lines().count() as f32;
    assert!(shown.size().height >= rows * 16.0, "{width}: {lines}");
    let pay = field(w, "Pay to");
    assert!(bottom(&shown) <= pay.absolute_position().y, "{width}");
}

#[test]
fn rp_screen() {
    let (w, sc) = estate_send(
        "rp-screen",
        &[("0.30000000", 65_535), ("0.10000000", 20_000)],
    );
    let app = &w.app;
    let s = app.global::<SendBridge>();
    assert_eq!(s.get_signers_heading(), "Who will sign?");
    assert!(has_label(app, "Who will sign?"));
    assert!(checked(&w, TODAY) && !checked(&w, REST));
    let lines = s.get_signers().row_data(1).unwrap().lines;
    let lines: Vec<&str> = lines.lines().collect();
    assert_eq!(
        lines[0],
        "Rested long enough: 1 of 2 sums, 0.30000000 sBTC."
    );
    assert!(
        lines[1].starts_with("0.10000000 sBTC rests until block 445,536, estimated between "),
        "{lines:?}"
    );
    assert!(common::shows_line(app, lines[1]));
    for width in [1440.0, 961.0, 700.0] {
        app.window()
            .set_size(slint::LogicalSize::new(width, 2600.0));
        settle(app);
        laid_out(&w, width);
    }

    // The answer by the keyboard: Space on the focused answer, which keeps the focus.
    let rest = radio(&w, REST);
    rest.invoke_accessible_default_action();
    settle(app);
    assert!(checked(&w, REST) && !checked(&w, TODAY));
    assert_eq!(s.get_everything_label(), "Send everything that has rested");
    by_role(
        &w,
        AccessibleRole::Checkbox,
        "Send everything that has rested",
    )
    .expect("the tick box")
    .invoke_accessible_default_action();
    type_in(&w, "Pay to", PAY);
    type_in(&w, "Fee rate", "2");
    assert!(s.get_build_enabled(), "{}", s.get_build_reason());

    sc.clear();
    reads_at(&sc, 1, BLOCKS);
    press(&w, "Build PSBT");
    pump_until(app, "the Build", |a| {
        let s = a.global::<SendBridge>();
        s.get_has_review() || s.get_result().row_count() > 0
    });
    assert!(s.get_has_review(), "{:?}", s.get_result().row_data(0));
    let review = s.get_review_text();
    assert!(
        review.contains("Not signed. This PSBT can be signed by an heir whose money must rest 65,535 blocks (409 to 501 days), alone, or by a path that spends at any time: 3-of-5."),
        "{review}"
    );
    assert_eq!(s.get_review_above(), "");

    press(&w, "Save unsigned PSBT…");
    let name = "unsigned-rested-65535-blocks.psbt";
    assert!(s.get_save_path().ends_with(name), "{}", s.get_save_path());
    let path = w.dir.join(name);
    s.set_save_path(path.display().to_string().as_str().into());
    s.invoke_save();
    settle(app);
    assert!(s.get_saved_text().starts_with("Saved to "));
    assert_eq!(&std::fs::read(path).unwrap()[..5], b"psbt\xff");

    // The other answer drops it.
    radio(&w, TODAY).invoke_accessible_default_action();
    settle(app);
    assert!(!s.get_has_review());
    assert_eq!(s.get_everything_label(), "Send everything from this wallet");
}

/// With nothing rested the answer is off, and what it says when asked is why.
#[test]
fn rp_screen_none_rested() {
    let (w, ..) = estate_send("rp-screen-none", &[("0.40000000", 65_534)]);
    let rest = radio(&w, REST);
    assert_eq!(rest.accessible_enabled(), Some(false));
    let why = rest.accessible_description().unwrap();
    assert!(
        why.starts_with(
            "No sum has rested long enough yet. The first one can be paid from block 400,002, "
        ),
        "{why}"
    );
    assert!(common::shows_line(&w.app, &why));
    rest.invoke_accessible_default_action();
    settle(&w.app);
    assert!(checked(&w, TODAY) && !checked(&w, REST));
}

/// Space on an answer chooses it, and the keyboard stays there.
#[test]
fn rp_screen_keyboard_keeps_its_place() {
    let (w, ..) = estate_send("rp-screen-keys", &[("0.40000000", 65_535)]);
    let window = w.app.window();
    // Tab until Space moves the choice.
    for _ in 0..40 {
        common::tab(window);
        let at = common::focus_rings(&w.app);
        let rest = radio(&w, REST);
        let (p, size) = (rest.absolute_position(), rest.size());
        let on = |r: &(f32, f32, f32, f32)| {
            (r.0 + 4.0 - p.x).abs() < 1.5 && (r.1 + 4.0 - p.y).abs() < 1.5 && r.2 > size.width
        };
        if at.iter().any(on) {
            common::press(window, " ");
            settle(&w.app);
            assert!(checked(&w, REST));
            assert_eq!(common::focus_rings(&w.app), at, "the focus moved");
            return;
        }
    }
    panic!("Tab never reaches the answer");
}

#[test]
fn pw_screen() {
    for (shape, title, answer, summary) in [
        (
            0,
            "Block and wait",
            "An heir whose money must rest 52,560 blocks (328 to 402 days) and whose date must have come, alone",
            "The date has not come yet. Nothing can be paid before block 1,260,000",
        ),
        (
            1,
            "Days",
            "An heir whose money must rest about 356 days, alone",
            "Rested long enough: 1 of 1 sums, 0.40000000 sBTC.",
        ),
    ] {
        let records = minted(include_str!(
            "../../refugium-view/tests/goldens/kits/v4.create.txt"
        ));
        let (w, _) = member_send(
            &format!("pw-{shape}"),
            &[("0.40000000", 65535)],
            records,
            shape,
            title,
        );
        let s = w.app.global::<SendBridge>();
        assert_eq!(s.get_signers_heading(), "Who will sign?");
        if shape == 1 {
            assert!(
                s.get_card_plain()
                    .contains("about 356 days after each deposit"),
                "{}",
                s.get_card_plain()
            );
        }
        let choices = s.get_signers();
        assert_eq!(choices.row_count(), 2);
        let line = choices.row_data(1).unwrap().lines;
        assert!(line.starts_with(summary), "{line}");
        assert!(!checked(&w, answer));
        assert_eq!(radio(&w, answer).accessible_enabled(), Some(shape == 1));
    }
}
