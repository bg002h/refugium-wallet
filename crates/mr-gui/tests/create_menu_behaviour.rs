//! Plan G8 (spec S4-4, S4-5): Build my own's pages on Slint's testing
//! backend. Each row builds the same state in a plain `CreateModel` and
//! checks the screen draws the texts that model returns.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use crate::menu_records;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, has_label};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, Network, Node, SystemClock};
use refugium_view::create::menu::path::{EDITOR_PEOPLE_HINT, NB_LOCKED_HINT, PathId, PathKind};
use refugium_view::create::menu::seeds::LETTERS;
use refugium_view::create::menu::{self, Band, Offer};
use refugium_view::create::{ADD_PARTICIPANT, HEIR_MODE_LABEL, PEOPLE_INSTRUCTION};
use refugium_view::create::{CreateModel, HeirCard, OPEN_LINE, Role};
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Timer, TimerMode};

fn now() -> u64 {
    SystemClock.now()
}

fn script() -> ScriptedCore {
    let sc = ScriptedCore::new().synced(now());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": 1_790_985_704u64, "initialblockdownload": false, "pruned": false,
        }),
    );
    sc
}

fn settle(app: &AppWindow) {
    let busy = |a: &AppWindow| {
        a.global::<NodeBridge>().get_job_running() || a.global::<RoundBridge>().get_mr_running() > 0
    };
    let weak = app.as_weak();
    let deadline = Instant::now() + Duration::from_secs(60);
    let t = Timer::default();
    let mut quit = false;
    t.start(TimerMode::Repeated, Duration::from_millis(5), move || {
        if quit {
            return;
        }
        let still = weak.upgrade().is_some_and(|a| busy(&a));
        if !still || Instant::now() > deadline {
            quit = true;
            slint::quit_event_loop().unwrap();
        }
    });
    slint::run_event_loop_until_quit().unwrap();
    t.stop();
}

/// Open the round's Create and choose Build my own.
fn open_bmo(sc: &ScriptedCore) -> AppWindow {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let installed = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    );
    common::keep_create(&installed.create);
    std::mem::forget(installed);
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    common::blank_start(&app);
    let _ = app.global::<ShellBridge>().get_route();
    app.global::<CreateBridge>()
        .invoke_choose_preset(menu::BMO_CARD.into());
    app
}

fn twin() -> CreateModel {
    let mut m = CreateModel::new();
    m.start_build_my_own().unwrap();
    m
}

fn all_shown(app: &AppWindow, texts: &[String]) {
    for t in texts {
        assert!(!t.is_empty(), "an empty expected text matches any screen");
        assert!(has_label(app, t), "the screen does not show {t:?}");
    }
}

/// Tab to the `TextInput` labelled `label`, type "1" then "2", and check the
/// field holds "12": a redraw that rebuilt the field would drop the focus
/// and lose the second key.
fn type_two(app: &AppWindow, label: &str) {
    let field = || {
        ElementHandle::find_by_accessible_label(app, label)
            .find(|e| e.type_name().as_deref() == Some("TextInput"))
            .unwrap_or_else(|| panic!("no text input labelled {label:?}"))
    };
    let inside = || {
        let f = field();
        let (q, z) = (f.absolute_position(), f.size());
        common::focus_rings(app).iter().any(|&(x, y, w, h)| {
            x <= q.x && y <= q.y && q.x + z.width <= x + w && q.y + z.height <= y + h && h < 80.0
        })
    };
    let mut n = 0;
    while !inside() {
        common::tab(app.window());
        n += 1;
        assert!(n < 500, "Tab never reached {label:?}");
    }
    common::press(app.window(), "1");
    common::press(app.window(), "2");
    assert_eq!(
        field().accessible_value().unwrap_or_default().as_str(),
        "12",
        "typing in {label:?} lost the focus"
    );
}

#[test]
fn s4_plane_on_screen() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(3));
    common::drop_empty_refuges(&app);
    let mut m = twin();
    assert!(m.open_step(3));
    common::drop_empty_refuges(&app);
    for r in m.refuges() {
        if m.paths(r).is_empty() {
            m.remove_refuge(r);
        }
    }
    let mut want: Vec<String> = vec![
        menu::AXIS_ABOVE.into(),
        menu::AXIS_BELOW.into(),
        menu::W22_WARNING.into(),
        menu::ADD_REFUGE_HERE.into(),
    ];
    for band in Band::ALL {
        want.push(band.title().into());
        want.push(band.caption().into());
        for o in band.offers() {
            want.push(m.offer_label(*o).unwrap());
        }
    }
    all_shown(&app, &want);
    // An offer adds a refuge with its first path: the card, its path row and buttons.
    b.invoke_press_offer(0);
    let r = m.offer_press(Offer::Everyday).unwrap();
    let p = m.paths(r)[0];
    let mut card = vec![
        m.path_row(p),
        "Refuge name".to_string(),
        format!("Edit spending path 1 of {}", m.refuge_name(r)),
        format!("Remove spending path 1 of {}", m.refuge_name(r)),
    ];
    card.push(m.add_path_label(r).into());
    card.push(m.remove_refuge_spoken(r));
    all_shown(&app, &card);
    // Typing in the focused "Refuge name" field keeps the focus.
    type_two(&app, "Refuge name");
    m.set_refuge_name(r, "1");
    m.set_refuge_name(r, "12");
}

/// The top of the first element labelled `t`.
fn top(app: &AppWindow, t: &str) -> f32 {
    ElementHandle::find_by_accessible_label(app, t)
        .next()
        .unwrap_or_else(|| panic!("the screen does not show {t:?}"))
        .absolute_position()
        .y
}

/// Press the `nth` element (from 0) labelled `label`.
fn click(app: &AppWindow, label: &str, nth: usize) {
    ElementHandle::find_by_accessible_label(app, label)
        .nth(nth)
        .unwrap_or_else(|| panic!("no element {nth} labelled {label:?}"))
        .invoke_accessible_default_action();
}

/// The editor's labels for path `p`, in its parts' order (S4-5 "The path editor", items 1-6).
fn editor_labels(m: &CreateModel, p: PathId) -> Vec<String> {
    use menu::path::EditorPart as E;
    let decaying = m.path_kind(p) == Some(PathKind::Decaying);
    let mut v: Vec<String> = Vec::new();
    for part in m.editor_parts(p) {
        match part {
            E::People => v.push(m.editor_people_line(p)),
            E::Keys if decaying => {
                v.push("Keys needed at first".into());
                v.push("Keys needed after the wait".into());
            }
            E::Keys => v.push("Keys needed".into()),
            E::Units => v.push("Waits counted in".into()),
            E::DecayWait => v.push("Wait before fewer keys are needed".into()),
            E::Wait => v.push("Wait after each deposit".into()),
            E::NotBefore => v.push("Not before".into()),
        }
    }
    v
}

/// Each label drawn, each below the one before.
fn in_order(app: &AppWindow, labels: &[String]) {
    all_shown(app, labels);
    let ys: Vec<f32> = labels.iter().map(|t| top(app, t)).collect();
    assert!(
        ys.windows(2).all(|w| w[0] < w[1]),
        "the editor's parts are out of order: {labels:?} at {ys:?}"
    );
}

#[test]
fn s4_editor_on_screen() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    let mut m = twin();
    // Step 2: an Heir row (for the Secondary heir path below).
    assert!(b.invoke_open_step(2));
    assert!(m.open_step(2));
    let hid = b.invoke_add_person();
    let h = m.add_person();
    b.invoke_tick_role(hid, 2, true);
    m.tick_role(h, Role::Heir, true);
    // Step 3: Everyday's path, its editor open.
    assert!(b.invoke_open_step(3));
    assert!(m.open_step(3));
    common::drop_empty_refuges(&app);
    for r in m.refuges() {
        if m.paths(r).is_empty() {
            m.remove_refuge(r);
        }
    }
    b.invoke_press_offer(0);
    let r = m.offer_press(Offer::Everyday).unwrap();
    let p = m.paths(r)[0];
    b.invoke_open_path_editor(1, 1);
    m.open_editor(p);
    in_order(&app, &editor_labels(&m, p));
    all_shown(&app, &[EDITOR_PEOPLE_HINT.into(), "Done".into()]);
    // Everyday has no wait: tick it, then typing in its field keeps the focus.
    by_role(&app, "Wait after each deposit", AccessibleRole::Checkbox)[0]
        .invoke_accessible_default_action();
    m.set_wait_on(p, true);
    type_two(&app, "Wait after each deposit (number)");
    m.set_field(p, menu::path::Field::Wait, "1");
    m.set_field(p, menu::path::Field::Wait, "12");
    // A Secondary heir path in a Vault refuge, through the picker.
    click(&app, menu::ADD_REFUGE_HERE, 2);
    let v = m.add_refuge(Band::Vault).unwrap();
    click(&app, menu::ADD_FIRST_PATH, 0);
    m.open_picker(v);
    let title = m.person_title(h);
    click(&app, &title, 0);
    m.picker_tick(h, true);
    // The "About <type>" buttons: one text at a time, under the pill row.
    let about = |k: PathKind| format!("About {}", k.label());
    let infos_shown = |app: &AppWindow| -> Vec<&'static str> {
        PathKind::ALL
            .iter()
            .map(|k| k.info())
            .filter(|t| has_label(app, t))
            .collect()
    };
    for k in PathKind::ALL {
        assert!(
            has_label(&app, &about(k)),
            "the screen does not show {:?}",
            about(k)
        );
    }
    assert!(
        infos_shown(&app).is_empty(),
        "an info text is shown before any button"
    );
    click(&app, &about(PathKind::SecondaryHeir), 0);
    assert_eq!(infos_shown(&app), [PathKind::SecondaryHeir.info()]);
    click(&app, &about(PathKind::Multisig), 0);
    assert_eq!(infos_shown(&app), [PathKind::Multisig.info()]);
    click(&app, &about(PathKind::Emergency), 0);
    assert_eq!(infos_shown(&app), [PathKind::Emergency.info()]);
    // S4-5: the info text is body role, directly under the pill row (above
    // the disabled pills' reasons, here Decaying multisig's).
    let info = common::text_items(app.window())
        .into_iter()
        .find(|t| t.text == PathKind::Emergency.info())
        .expect("the info text item");
    assert_eq!(
        (info.family.as_deref(), info.size),
        (Some("Refugium Sans"), Some(15.0)),
        "the info text is not in the body role"
    );
    let (iy, ry) = (
        top(&app, PathKind::Emergency.info()),
        top(
            &app,
            "Decaying multisig: Choose at least two keys: tick two people, or give one person two keys.",
        ),
    );
    assert!(
        iy < ry,
        "the info text ({iy}) is below a pill's reason ({ry})"
    );
    click(&app, &about(PathKind::Emergency), 0);
    assert!(
        infos_shown(&app).is_empty(),
        "a second press leaves a text shown"
    );
    click(&app, PathKind::SecondaryHeir.label(), 0);
    m.picker_choose(PathKind::SecondaryHeir);
    click(&app, "Add this path", 0);
    let s = m.picker_add().unwrap();
    b.invoke_open_path_editor(2, 1);
    m.open_editor(s);
    assert!(m.nb_locked(s));
    in_order(&app, &editor_labels(&m, s));
    all_shown(&app, &[NB_LOCKED_HINT.into()]);
    // Its Not before box: drawn ticked and disabled, and a press leaves it ticked.
    let nb = || {
        ElementHandle::find_by_accessible_label(&app, "Not before")
            .find(|e| e.accessible_role() == Some(AccessibleRole::Checkbox))
            .expect("the Not before box")
    };
    assert_eq!(nb().accessible_checked(), Some(true));
    assert_eq!(nb().accessible_enabled(), Some(false));
    nb().invoke_accessible_default_action();
    assert_eq!(nb().accessible_checked(), Some(true));
    // Under Date (UTC) the field is a date, not a number.
    assert!(has_label(&app, "Not before (number)"));
    click(&app, "Date (UTC)", 0);
    m.set_nb_mode(s, menu::path::NbMode::Date);
    assert!(
        has_label(&app, "Not before (date)"),
        "the screen does not show \"Not before (date)\""
    );
    assert!(
        !has_label(&app, "Not before (number)"),
        "the date field is still called a number"
    );
}

/// The elements labelled `label` with role `role`, top to bottom.
fn by_role(app: &AppWindow, label: &str, role: AccessibleRole) -> Vec<ElementHandle> {
    let mut v: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(app, label)
        .filter(|e| e.accessible_role() == Some(role))
        .collect();
    v.sort_by(|a, b| a.absolute_position().y.total_cmp(&b.absolute_position().y));
    v
}

fn count(app: &AppWindow, label: &str) -> usize {
    ElementHandle::find_by_accessible_label(app, label).count()
}

/// Row `row`'s (from 0, top to bottom) box for `role`.
fn role_box(app: &AppWindow, role: Role, row: usize) -> ElementHandle {
    by_role(app, role.label(), AccessibleRole::Checkbox)
        .into_iter()
        .nth(row)
        .unwrap_or_else(|| panic!("no {} box on row {row}", role.label()))
}

#[test]
fn s4p_people_on_screen() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(2));
    let mut m = twin();
    assert!(m.open_step(2));
    // The page's own texts (S4-3), not today's.
    all_shown(
        &app,
        &[
            menu::BMO_INTRO_2.into(),
            menu::BMO_PEOPLE_INSTRUCTION.into(),
            menu::ROLES_LABEL.into(),
            menu::ADD_PERSON.into(),
        ],
    );
    for today in [PEOPLE_INSTRUCTION, ADD_PARTICIPANT] {
        assert!(!has_label(&app, today), "today's {today:?} is shown");
    }
    // "Add a person" adds a row with no role: its title, the gate in the bar, its notice.
    click(&app, menu::ADD_PERSON, 0);
    let new = m.add_person();
    let reason = m
        .people_gate()
        .reason
        .expect("a row with no role holds the gate");
    let mut want = vec![m.person_title(new)];
    want.extend(m.person_notices(new));
    all_shown(&app, &want);
    assert_eq!(b.get_bar_reason().as_str(), reason);
    for role in Role::ALL {
        assert_eq!(
            by_role(&app, role.label(), AccessibleRole::Checkbox).len(),
            2
        );
    }
    // The new row's Heir box, pressed: its title, its heir card choice, no gate.
    role_box(&app, Role::Heir, 1).invoke_accessible_default_action();
    m.tick_role(new, Role::Heir, true);
    assert_eq!(m.people_gate().reason, None);
    all_shown(&app, &[m.person_title(new), HEIR_MODE_LABEL.into()]);
    assert_eq!(b.get_bar_reason().as_str(), "");
    let ticked: Vec<bool> = by_role(&app, Role::Heir.label(), AccessibleRole::Checkbox)
        .iter()
        .map(|e| e.accessible_checked() == Some(true))
        .collect();
    assert_eq!(ticked, [false, true]);
    // Its "Open" pill: the mode chosen and its line drawn.
    let open = m
        .person_heir_pills(new)
        .into_iter()
        .find(|p| p.card == HeirCard::Open)
        .unwrap();
    click(&app, &open.label, 0);
    m.set_person_heir_card(new, HeirCard::Open);
    assert_eq!(
        by_label(&app, &open.label).accessible_item_selected(),
        Some(true)
    );
    all_shown(&app, &[OPEN_LINE.into()]);
    // A name typed in its Name field: the title is the name.
    let names = by_role(&app, "Name", AccessibleRole::TextInput);
    assert_eq!(names.len(), 2);
    names[1].set_accessible_value("Dana");
    m.set_person_name(new, "Dana");
    assert_eq!(m.person_title(new), "Dana");
    all_shown(&app, &[m.person_title(new)]);
    assert!(!has_label(&app, "Heir 1"), "the old title is still shown");
    // "Remove", spoken "Remove Dana": the row goes, and the bar keeps no reason.
    click(&app, "Remove Dana", 0);
    m.remove_person(new);
    assert!(!has_label(&app, "Dana"));
    assert_eq!(
        by_role(&app, Role::Heir.label(), AccessibleRole::Checkbox).len(),
        1
    );
    assert_eq!(
        b.get_bar_reason().as_str(),
        m.people_gate().reason.unwrap_or_default()
    );
}

/// Step 4 draws `m`'s seeds and seats: each block's title, "Letter", pills A
/// to P (the seed's letter chosen, another seed's disabled with its reason as
/// its description) and the help; the letter table's disclosure once, under
/// the first block; each seat's line, Spends line and key field.
fn seeds_drawn(app: &AppWindow, m: &CreateModel, node: &Node) {
    let seeds = m.build_seeds();
    let titles: Vec<String> = seeds.iter().map(|s| m.seed_title(*s)).collect();
    all_shown(app, &titles);
    for s in &seeds {
        if let Some(words) = m.seed_words(*s) {
            assert!(has_label(app, &words.title));
        }
    }
    let tops: Vec<f32> = titles.iter().map(|t| top(app, t)).collect();
    assert!(
        tops.windows(2).all(|w| w[0] < w[1]),
        "seed blocks out of order"
    );
    assert_eq!(count(app, "Show the letter table"), 1);
    let d = top(app, "Show the letter table");
    assert!(tops[0] < d && tops.get(1).is_none_or(|t| d < *t));
    for l in LETTERS {
        let pills = by_role(app, &l.to_string(), AccessibleRole::Tab);
        assert_eq!(pills.len(), seeds.len(), "pills labelled {l}");
        for (s, p) in seeds.iter().zip(&pills) {
            let why = m.seed_letter_refusal(*s, l);
            assert_eq!(
                p.accessible_item_selected(),
                Some(m.seed_letter(*s) == Some(l)),
                "{l}"
            );
            assert_eq!(p.accessible_enabled(), Some(why.is_none()), "{l}");
            assert_eq!(
                p.accessible_description().unwrap_or_default().as_str(),
                why.unwrap_or_default(),
            );
        }
    }
    let mut want = Vec::new();
    for (_seed, blk) in m.seat_seeds().into_iter().zip(m.seat_blocks(node)) {
        if m.needs_wallet_sitting() {
            assert!(
                !has_label(app, &blk.key_spoken),
                "sitting-owned seat has a desktop key input"
            );
            continue;
        }
        want.push(blk.line);
        want.push(blk.spends.expect("a Build my own seat signs a path"));
        want.push(blk.key_spoken);
    }
    all_shown(app, &want);
}

/// Two seeds on step 4: the Creator's (Everyday) and Heir 1's (a Secondary heir
/// path in the Vault); the app and its twin model both at step 4.
fn two_seeds(app: &AppWindow, m: &mut CreateModel) {
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(2));
    assert!(m.open_step(2));
    click(app, menu::ADD_PERSON, 0);
    let h = m.add_person();
    role_box(app, Role::Heir, 1).invoke_accessible_default_action();
    m.tick_role(h, Role::Heir, true);
    assert!(b.invoke_open_step(3));
    assert!(m.open_step(3));
    common::drop_empty_refuges(app);
    for r in m.refuges() {
        if m.paths(r).is_empty() {
            m.remove_refuge(r);
        }
    }
    b.invoke_press_offer(0);
    m.offer_press(Offer::Everyday).unwrap();
    click(app, menu::ADD_REFUGE_HERE, 2);
    let v = m.add_refuge(Band::Vault).unwrap();
    click(app, menu::ADD_FIRST_PATH, 0);
    m.open_picker(v);
    click(app, &m.person_title(h), 0);
    m.picker_tick(h, true);
    click(app, PathKind::SecondaryHeir.label(), 0);
    m.picker_choose(PathKind::SecondaryHeir);
    click(app, "Add this path", 0);
    m.picker_add().unwrap();
    b.invoke_set_locked_tick(i32::try_from(v.0).unwrap(), true);
    m.set_locked_tick(v, true);
    assert!(b.invoke_open_step(4));
    assert!(m.open_step(4));
}

/// Step 4's four parts (S5-1) drawn in order, with the intro and the explanation (S5-2).
fn parts_drawn(app: &AppWindow, m: &CreateModel) {
    let page = m
        .step4_page()
        .expect("a Build my own card has the S5 parts");
    let mut texts: Vec<String> = vec![page.intro.to_owned()];
    let headings = if m.needs_wallet_sitting() {
        use menu::seedpage::heading;
        let mut headings = vec![heading::LETTERS, heading::SEEDS];
        if m.root_section().is_some() {
            headings.push(heading::ROOT);
        }
        if m.phone_section().is_some() {
            headings.push(heading::PHONE);
        }
        headings.push(heading::PLATES);
        assert!(!has_label(app, heading::KEYS));
        assert!(!has_label(app, TICK_LABEL));
        assert!(has_label(app, "Export the plan and start the sitting"));
        headings
    } else {
        page.headings.clone()
    };
    texts.extend(headings.iter().map(|h| (*h).to_owned()));
    texts.extend(page.explanation.paragraphs.iter().map(|p| (*p).to_owned()));
    texts.extend(page.explanation.refuges.iter().cloned());
    texts.push(page.explanation.closing.to_owned());
    all_shown(app, &texts);
    let tops: Vec<f32> = headings.iter().map(|h| top(app, h)).collect();
    assert!(tops.windows(2).all(|w| w[0] < w[1]), "parts out of order");
    // The explanation sits under the first heading, the seed blocks under the second.
    let seeds: Vec<String> = m.build_seeds().iter().map(|s| m.seed_title(*s)).collect();
    assert!(top(app, &seeds[0]) > tops[1] && top(app, &seeds[0]) < tops[2]);
    assert!(top(app, page.explanation.closing) < tops[1]);
}

#[test]
fn s4p_seeds_on_screen() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    let node = Node::new(
        Network::signet(),
        std::path::PathBuf::from("/nonexistent/.cookie"),
    );
    let mut m = twin();
    two_seeds(&app, &mut m);
    let seeds = m.build_seeds();
    assert_eq!(seeds.len(), 2);
    parts_drawn(&app, &m);
    seeds_drawn(&app, &m, &node);
    // The second block's "D" pressed (letters start at B, so Heir 1's seed is C): Heir 1's
    // seed is D, so the first block's D is disabled.
    by_role(&app, "D", AccessibleRole::Tab)[1].invoke_accessible_default_action();
    assert!(m.set_seed_letter(seeds[1], 'D'));
    seeds_drawn(&app, &m, &node);
    let _ = b;
}

/// Alice's Everyday refuge on both sides: a seed with one seat.
fn one_seed_state(app: &AppWindow) -> CreateModel {
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(3));
    common::drop_empty_refuges(app);
    b.invoke_press_offer(0);
    let mut m = twin();
    assert!(m.open_step(3));
    common::drop_empty_refuges(app);
    for r in m.refuges() {
        if m.paths(r).is_empty() {
            m.remove_refuge(r);
        }
    }
    m.offer_press(Offer::Everyday).unwrap();
    m
}

#[test]
fn s4p_mint_on_screen() {
    let sc = script();
    let app = open_bmo(&sc);
    let mut m = one_seed_state(&app);
    let b = app.global::<CreateBridge>();
    assert!(
        !b.invoke_open_step(5),
        "the sitting must come first with a grown seed"
    );
    assert!(b.invoke_open_step(4));
    common::records_everywhere(&app);
    m.type_keys_by_hand();
    assert!(b.invoke_open_step(5));
    assert!(m.open_step(5));
    let sum = m
        .mint_summary(refugium_view::dashboard::format::Dating::Unknown)
        .expect("a summary before Mint");
    let mut want: Vec<String> = vec!["What Mint makes".into(), sum.kits.clone()];
    for r in &sum.refuges {
        want.push(r.name.clone());
        want.extend(r.rows.iter().cloned());
    }
    for row in &sum.rows {
        want.push(row.seat.clone());
        want.push(row.held_by.clone());
    }
    want.extend(sum.heirs.iter().cloned());
    assert!(!sum.refuges.is_empty());
    all_shown(&app, &want);
}

/// The elements labelled `label` (any role), top to bottom.
fn all_labelled(app: &AppWindow, label: &str) -> Vec<ElementHandle> {
    let mut v: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(app, label).collect();
    v.sort_by(|a, b| a.absolute_position().y.total_cmp(&b.absolute_position().y));
    v
}

/// Stepper `i`'s spoken "fewer" and "more" names (architect s4-close Q4).
fn stepper_names(m: &CreateModel, p: PathId, i: usize) -> (&'static str, &'static str) {
    match (m.path_kind(p) == Some(PathKind::Decaying), i) {
        (true, 0) => ("Fewer keys at first", "More keys at first"),
        (true, _) => ("Fewer keys after the wait", "More keys after the wait"),
        (false, _) => ("Fewer keys", "More keys"),
    }
}

/// Each stepper's "Fewer keys" / "More keys" is enabled exactly when the model's
/// range allows it, and the path's row is the model's (S4-5 "Keys needed").
fn steppers_match(app: &AppWindow, m: &CreateModel, p: PathId) {
    let mut want = vec![];
    let (lo, hi) = m.keys_range(p).expect("a keys range");
    let k = m.path_keys(p);
    want.push((k > lo, k < hi));
    if m.path_kind(p) == Some(PathKind::Decaying) {
        let (lo, hi) = m.keys_after_range(p).expect("a second range");
        let a = m.path_keys_after(p);
        want.push((a > lo, a < hi));
    }
    for (i, (f, mo)) in want.into_iter().enumerate() {
        let (fewer, more) = stepper_names(m, p, i);
        let (fewer, more) = (all_labelled(app, fewer), all_labelled(app, more));
        assert_eq!((fewer.len(), more.len()), (1, 1), "stepper {i}");
        assert_eq!(fewer[0].accessible_enabled(), Some(f), "Fewer keys {i}");
        assert_eq!(more[0].accessible_enabled(), Some(mo), "More keys {i}");
    }
    all_shown(app, &[m.path_row(p)]);
}

/// Press stepper `i`'s button on the screen and in the twin.
fn step_keys(app: &AppWindow, m: &mut CreateModel, p: PathId, i: usize, more: bool) {
    let (fewer, plus) = stepper_names(m, p, i);
    let label = if more { plus } else { fewer };
    all_labelled(app, label)[0].invoke_accessible_default_action();
    let cur = if i == 0 {
        m.path_keys(p)
    } else {
        m.path_keys_after(p)
    };
    let to = if more { cur + 1 } else { cur.saturating_sub(1) };
    if i == 0 {
        m.set_path_keys(p, to);
    } else {
        m.set_path_keys_after(p, to);
    }
}

/// Type "12" then "x" into the field labelled `label`, in the twin as well:
/// the screen draws the twin's refusal when blank, the twin's hint for "12"
/// and the twin's refusal for "12x", and a reopened editor holds the typed text.
fn field_leg(
    app: &AppWindow,
    m: &mut CreateModel,
    p: PathId,
    f: menu::path::Field,
    label: &str,
    at: (i32, i32),
) {
    let blank = m.field_refusal(p, f).expect("a blank field is refused");
    all_shown(app, &[blank]);
    type_two(app, label);
    m.set_field(p, f, "1");
    m.set_field(p, f, "12");
    assert_eq!(m.field_refusal(p, f), None);
    let hint = m.field_hint(p, f).expect("a hint for 12");
    all_shown(app, &[hint]);
    common::press(app.window(), "x");
    m.set_field(p, f, "12x");
    assert_eq!(m.field_text(p, f), "12x");
    let refusal = m.field_refusal(p, f).expect("a refusal for 12x");
    all_shown(app, &[refusal]);
    let input = || {
        ElementHandle::find_by_accessible_label(app, label)
            .find(|e| e.type_name().as_deref() == Some("TextInput"))
            .unwrap_or_else(|| panic!("no text input labelled {label:?}"))
    };
    assert_eq!(
        input().accessible_value().unwrap_or_default().as_str(),
        "12x"
    );
    // Close the editor and reopen it: the field holds what the model holds.
    click(app, "Done", 0);
    m.close_editor();
    app.global::<CreateBridge>()
        .invoke_open_path_editor(at.0, at.1);
    m.open_editor(p);
    assert_eq!(
        input().accessible_value().unwrap_or_default().as_str(),
        m.field_text(p, f),
        "the reopened field does not hold the model's text"
    );
}

#[test]
fn s2_editor_values_on_screen() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    let mut m = twin();
    assert!(b.invoke_open_step(2));
    assert!(m.open_step(2));
    for _ in 0..2 {
        let id = b.invoke_add_person();
        let h = m.add_person();
        b.invoke_tick_role(id, 2, true);
        m.tick_role(h, Role::Heir, true);
    }
    assert!(b.invoke_open_step(3));
    assert!(m.open_step(3));
    common::drop_empty_refuges(&app);
    for r in m.refuges() {
        if m.paths(r).is_empty() {
            m.remove_refuge(r);
        }
    }
    b.invoke_press_offer(0);
    let r = m.offer_press(Offer::Everyday).unwrap();
    let e = m.paths(r)[0];
    // Everyday: the Wait and Not before fields, ticked on, draw the model's values.
    b.invoke_open_path_editor(1, 1);
    m.open_editor(e);
    by_role(&app, "Wait after each deposit", AccessibleRole::Checkbox)[0]
        .invoke_accessible_default_action();
    m.set_wait_on(e, true);
    field_leg(
        &app,
        &mut m,
        e,
        menu::path::Field::Wait,
        "Wait after each deposit (number)",
        (1, 1),
    );
    by_role(&app, "Wait after each deposit", AccessibleRole::Checkbox)[0]
        .invoke_accessible_default_action();
    m.set_wait_on(e, false);
    by_role(&app, "Not before", AccessibleRole::Checkbox)[0].invoke_accessible_default_action();
    m.set_nb_on(e, true);
    assert!(!m.nb_locked(e));
    assert_eq!(
        by_role(&app, "Not before", AccessibleRole::Checkbox)[0].accessible_enabled(),
        Some(true),
        "Everyday's Not before box is enabled"
    );
    field_leg(
        &app,
        &mut m,
        e,
        menu::path::Field::NotBefore,
        "Not before (number)",
        (1, 1),
    );
    // A Decaying multisig of all three people, in a Vault.
    click(&app, menu::ADD_REFUGE_HERE, 2);
    let v = m.add_refuge(Band::Vault).unwrap();
    click(&app, menu::ADD_FIRST_PATH, 0);
    m.open_picker(v);
    for id in m.people() {
        click(&app, &m.person_title(id), 0);
        m.picker_tick(id, true);
    }
    click(&app, PathKind::Decaying.label(), 0);
    m.picker_choose(PathKind::Decaying);
    click(&app, "Add this path", 0);
    let d = m.picker_add().unwrap();
    b.invoke_open_path_editor(2, 1);
    m.open_editor(d);
    in_order(&app, &editor_labels(&m, d));
    steppers_match(&app, &m, d);
    for (i, more) in [
        (0, false),
        (1, true),
        (1, false),
        (0, true),
        (0, false),
        (1, false),
        // Three keys, then the second stepper up and down: it moves its own count.
        (0, true),
        (1, true),
        (1, false),
        (0, false),
    ] {
        step_keys(&app, &mut m, d, i, more);
        steppers_match(&app, &m, d);
    }
    click(&app, "Days", 0);
    m.set_path_unit(d, menu::path::Unit::Days);
    all_shown(&app, &[m.path_row(d)]);
    field_leg(
        &app,
        &mut m,
        d,
        menu::path::Field::DecayWait,
        "Wait before fewer keys are needed",
        (2, 1),
    );
    // A plain multisig of two people, in a second Vault.
    click(&app, menu::ADD_REFUGE_HERE, 2);
    let v2 = m.add_refuge(Band::Vault).unwrap();
    click(&app, menu::ADD_FIRST_PATH, 0);
    m.open_picker(v2);
    for id in m.people().into_iter().take(2) {
        click(&app, &m.person_title(id), 0);
        m.picker_tick(id, true);
    }
    click(&app, PathKind::Multisig.label(), 0);
    m.picker_choose(PathKind::Multisig);
    click(&app, "Add this path", 0);
    let ms = m.picker_add().unwrap();
    b.invoke_open_path_editor(3, 1);
    m.open_editor(ms);
    in_order(&app, &editor_labels(&m, ms));
    steppers_match(&app, &m, ms);
    for more in [false, true, false] {
        step_keys(&app, &mut m, ms, 0, more);
        steppers_match(&app, &m, ms);
    }
}

// ---- S4 close (FIX_w14s2_s4_close): spoken names (architect s4-close Q4) ----------

/// Each path row's "Edit" and "Remove" is spoken "Edit spending path <j> of
/// <refuge name>" and "Remove spending path <j> of <refuge name>", one button
/// each, and no button is spoken a bare "Edit" or "Remove".
#[test]
fn s4c_path_buttons_spoken() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    let mut m = twin();
    assert!(b.invoke_open_step(2));
    assert!(m.open_step(2));
    let hid = b.invoke_add_person();
    let h = m.add_person();
    b.invoke_tick_role(hid, 2, true);
    m.tick_role(h, Role::Heir, true);
    assert!(b.invoke_open_step(3));
    assert!(m.open_step(3));
    common::drop_empty_refuges(&app);
    for r in m.refuges() {
        if m.paths(r).is_empty() {
            m.remove_refuge(r);
        }
    }
    b.invoke_press_offer(0);
    let r1 = m.offer_press(Offer::Everyday).unwrap();
    b.invoke_press_offer(1);
    let r2 = m.offer_press(Offer::M1).unwrap();
    // A second path in the first refuge: Alice's Emergency key.
    click(&app, m.add_path_label(r1), 0);
    m.open_picker(r1);
    let a = m.people()[0];
    click(&app, &m.person_title(a), 0);
    m.picker_tick(a, true);
    click(&app, PathKind::Emergency.label(), 0);
    m.picker_choose(PathKind::Emergency);
    click(&app, "Add this path", 0);
    let e = m.picker_add().unwrap();
    assert_eq!(m.paths(r1).len(), 2);
    for (r, n) in [(r1, 2), (r2, 1)] {
        for j in 1..=n {
            for verb in ["Edit", "Remove"] {
                let name = format!("{verb} spending path {j} of {}", m.refuge_name(r));
                assert_eq!(
                    by_role(&app, &name, AccessibleRole::Button).len(),
                    1,
                    "{name}"
                );
            }
        }
    }
    assert!(!has_label(&app, "Edit"), "a bare \"Edit\" is spoken");
    assert!(!has_label(&app, "Remove"), "a bare \"Remove\" is spoken");
    // Each name is its own path's button: removing path 2 of the first refuge
    // removes that path.
    let name = format!("Remove spending path 2 of {}", m.refuge_name(r1));
    by_role(&app, &name, AccessibleRole::Button)[0].invoke_accessible_default_action();
    m.remove_path(e);
    assert_eq!(m.paths(r1).len(), 1);
    assert!(by_role(&app, &name, AccessibleRole::Button).is_empty());
}

/// A Decaying multisig's two steppers are spoken "Fewer keys at first" /
/// "More keys at first" and "Fewer keys after the wait" / "More keys after
/// the wait", one button each; a Multisig's stepper keeps "Fewer keys" /
/// "More keys".
#[test]
fn s4c_stepper_buttons_spoken() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    let mut m = twin();
    assert!(b.invoke_open_step(2));
    assert!(m.open_step(2));
    for _ in 0..2 {
        let id = b.invoke_add_person();
        let h = m.add_person();
        b.invoke_tick_role(id, 2, true);
        m.tick_role(h, Role::Heir, true);
    }
    assert!(b.invoke_open_step(3));
    assert!(m.open_step(3));
    common::drop_empty_refuges(&app);
    for r in m.refuges() {
        if m.paths(r).is_empty() {
            m.remove_refuge(r);
        }
    }
    // A Decaying multisig of all three people, in a Vault.
    click(&app, menu::ADD_REFUGE_HERE, 2);
    let v = m.add_refuge(Band::Vault).unwrap();
    click(&app, menu::ADD_FIRST_PATH, 0);
    m.open_picker(v);
    for id in m.people() {
        click(&app, &m.person_title(id), 0);
        m.picker_tick(id, true);
    }
    click(&app, PathKind::Decaying.label(), 0);
    m.picker_choose(PathKind::Decaying);
    click(&app, "Add this path", 0);
    let d = m.picker_add().unwrap();
    b.invoke_open_path_editor(1, 1);
    m.open_editor(d);
    for name in [
        "Fewer keys at first",
        "More keys at first",
        "Fewer keys after the wait",
        "More keys after the wait",
    ] {
        assert_eq!(
            by_role(&app, name, AccessibleRole::Button).len(),
            1,
            "{name}"
        );
    }
    assert!(
        !has_label(&app, "Fewer keys"),
        "a bare \"Fewer keys\" is spoken"
    );
    assert!(
        !has_label(&app, "More keys"),
        "a bare \"More keys\" is spoken"
    );
    // "More keys at first" is the first stepper's button.
    let k = m.path_keys(d);
    by_role(&app, "More keys at first", AccessibleRole::Button)[0]
        .invoke_accessible_default_action();
    m.set_path_keys(d, k + 1);
    assert_eq!(m.path_keys(d), k + 1);
    all_shown(&app, &[m.path_row(d)]);
    // A Multisig of two people, in a second Vault: "Fewer keys" / "More keys".
    click(&app, "Done", 0);
    m.close_editor();
    click(&app, menu::ADD_REFUGE_HERE, 2);
    let v2 = m.add_refuge(Band::Vault).unwrap();
    click(&app, menu::ADD_FIRST_PATH, 0);
    m.open_picker(v2);
    for id in m.people().into_iter().take(2) {
        click(&app, &m.person_title(id), 0);
        m.picker_tick(id, true);
    }
    click(&app, PathKind::Multisig.label(), 0);
    m.picker_choose(PathKind::Multisig);
    click(&app, "Add this path", 0);
    let ms = m.picker_add().unwrap();
    b.invoke_open_path_editor(2, 1);
    m.open_editor(ms);
    for name in ["Fewer keys", "More keys"] {
        assert_eq!(
            by_role(&app, name, AccessibleRole::Button).len(),
            1,
            "{name}"
        );
    }
    assert!(!has_label(&app, "Fewer keys at first"));
}

// ---- S4 close (FIX_w14s2_s4_close item 8): Build my own's bar primary --------

/// Seat @0's key record (the same record as create_round_behaviour.rs's `REC0`).
const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";

/// The one button labelled `label`, lowest on the page (the action bar's).
fn bar_button(app: &AppWindow, label: &str) -> ElementHandle {
    let v: Vec<ElementHandle> = all_labelled(app, label)
        .into_iter()
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .collect();
    v.last()
        .cloned()
        .unwrap_or_else(|| panic!("no button {label:?}"))
}

/// S4 L375 "step 4's keyless path call" and L562-568 (SPEC_ui L4657 "When
/// step 3 opens", one step on for Build my own): opening Build my own's seat
/// step with the node Synced makes the path line call and shows the paths.
#[test]
fn s4_close_bmo_seat_step_path_line() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(3));
    common::drop_empty_refuges(&app);
    b.invoke_press_offer(0);
    assert!(b.invoke_open_step(4));
    settle(&app);
    assert_eq!(b.get_path_state(), 1, "{}", b.get_path_text());
}

// ---- S6 (SPEC_w14s2_s6_kits.md): the kit page on screen -----------------------

/// One path through the picker, on the screen and on the twin.
fn s6_path(
    app: &AppWindow,
    m: &mut CreateModel,
    refuge: menu::RefugeId,
    ticked: &[refugium_view::create::RowId],
    kind: PathKind,
    wait: Option<&str>,
) {
    let b = app.global::<CreateBridge>();
    b.invoke_open_picker(refuge.0 as i32);
    m.open_picker(refuge);
    for t in ticked {
        b.invoke_picker_tick(t.0 as i32, true);
        m.picker_tick(*t, true);
    }
    let k = PathKind::ALL.iter().position(|x| *x == kind).unwrap();
    b.invoke_picker_choose(k as i32);
    m.picker_choose(kind);
    b.invoke_picker_add();
    let p = m.picker_add().expect("the path is added");
    if let Some(w) = wait {
        b.invoke_set_path_wait_on(p.0 as i32, true);
        b.invoke_set_path_field(p.0 as i32, 1, w.into());
    }
}

// ---- the on-screen hot/cold consent tick runs its Mint ----
/// The consent tick ON SCREEN (the TickBox calls `toggle-consent(c.label)`)
/// must run the Mint under `--hot-cold-seed` when its label names the seeds
/// (S4-8). The label is not a flag, so the tick does nothing.
#[test]
fn hot_cold_tick_on_screen_mints() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    let mut m = twin();
    assert!(b.invoke_open_step(2));
    assert!(m.open_step(2));
    let a = m.people()[0];
    b.invoke_set_person_name(a.0 as i32, "Alice".into());
    m.set_person_name(a, "Alice");
    let bob = b.invoke_add_person();
    assert_eq!(m.add_person().0 as i32, bob);
    b.invoke_set_person_name(bob, "Bob".into());
    b.invoke_tick_role(bob, 1, true);
    b.invoke_tick_role(bob, 2, true);
    let carol = b.invoke_add_person();
    assert_eq!(m.add_person().0 as i32, carol);
    b.invoke_set_person_name(carol, "Carol".into());
    b.invoke_tick_role(carol, 3, true);
    b.invoke_set_person_heir_card(bob, format!("executor:{carol}").into());
    let (bob, carol) = (
        refugium_view::create::RowId(bob as u32),
        refugium_view::create::RowId(carol as u32),
    );
    m.set_person_name(bob, "Bob");
    m.tick_role(bob, Role::Cosigner, true);
    m.tick_role(bob, Role::Heir, true);
    m.set_person_name(carol, "Carol");
    m.tick_role(carol, Role::Helper, true);
    m.set_person_heir_card(bob, HeirCard::Executor(Some(carol)));
    assert!(b.invoke_open_step(3));
    assert!(m.open_step(3));
    common::drop_empty_refuges(&app);
    for r in m.refuges() {
        if m.paths(r).is_empty() {
            m.remove_refuge(r);
        }
    }
    b.invoke_add_refuge(0);
    let e = m.add_refuge(Band::Everyday).unwrap();
    s6_path(&app, &mut m, e, &[a], PathKind::Multisig, None);
    b.invoke_add_refuge(2);
    let v = m.add_refuge(Band::Vault).unwrap();
    s6_path(&app, &mut m, v, &[a, bob], PathKind::Multisig, None);
    s6_path(&app, &mut m, v, &[a], PathKind::Emergency, Some("61215"));
    s6_path(
        &app,
        &mut m,
        v,
        &[bob],
        PathKind::PrimaryHeir,
        Some("26280"),
    );
    assert!(b.invoke_open_step(4));
    assert!(m.open_step(4));
    common::records_everywhere(&app);
    m.type_keys_by_hand();
    for s in 0..m.seat_count() {
        let w = ["bacon", "flag", "gas", "slice", "summer", "they", "zebra"][s % 7];
        b.invoke_edit_key(s as i32, menu_records::record(w, s as u32).into());
    }
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
    assert!(b.invoke_open_step(5));
    settle(&app);
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
    b.invoke_mint();
    settle(&app);
    assert!(!b.get_minted(), "minted without the consent");
    // The tick's Mint job reads the tip too.
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": 1_790_985_704u64, "initialblockdownload": false, "pruned": false,
        }),
    );
    let _ = (&m, a);
    let consents: Vec<_> = slint::Model::iter(&b.get_consents()).collect();
    let labels: Vec<String> = consents.iter().map(|c| c.label.to_string()).collect();
    assert_eq!(labels.len(), 1, "{labels:?}");
    let label = labels[0].clone();
    let tick = by_role(&app, &label, AccessibleRole::Checkbox);
    assert_eq!(tick.len(), 1, "the consent tick on screen: {label}");
    assert_eq!(tick[0].accessible_enabled(), Some(true), "{label}");
    // The holder ticks it.
    tick[0].invoke_accessible_default_action();
    settle(&app);
    assert!(
        b.get_minted(),
        "the on-screen tick {label:?} did not mint; consents now {:?}; job text {:?}",
        slint::Model::iter(&b.get_consents())
            .map(|c| (c.label.to_string(), c.ticked))
            .collect::<Vec<_>>(),
        b.get_job_text()
    );
}

/// Warning F on the page: two people who must both sign are told so, and Continue waits for the
/// tick, which the holder sets on the screen.
#[test]
fn the_tick_of_people_who_are_always_needed_on_screen() {
    use slint::Model;
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    let alice = b.get_people().row_data(0).unwrap().id;
    b.invoke_set_person_name(alice, "Alice".into());
    let bob = b.invoke_add_person();
    b.invoke_set_person_name(bob, "Bob".into());
    b.invoke_tick_role(bob, 1, true);
    assert!(b.invoke_open_step(3));
    common::drop_empty_refuges(&app);
    b.invoke_add_refuge(2);
    let refuge = || {
        let all: Vec<_> = b
            .get_bands()
            .iter()
            .flat_map(|x| x.refuges.iter().collect::<Vec<_>>())
            .collect();
        assert_eq!(all.len(), 1, "one refuge");
        all[0].clone()
    };
    let add = |kind: PathKind| {
        b.invoke_open_picker(refuge().id);
        for who in [alice, bob] {
            b.invoke_picker_tick(who, true);
        }
        let k = PathKind::ALL.iter().position(|x| *x == kind).unwrap();
        b.invoke_picker_choose(k as i32);
        b.invoke_picker_add();
        b.invoke_close_editor();
        settle(&app);
    };
    add(PathKind::Multisig);
    let label = "I understand that these coins need Alice and Bob.";
    let warning = "Every way to spend from this refuge needs both Alice and Bob. If one of them dies, disappears or refuses, and nobody has a plate of that person's seed, its coins can never be moved. Decaying multisig avoids this: once the coins have waited, one of the two can spend alone, whichever it is.";
    all_shown(&app, &[warning.to_owned(), label.to_owned()]);
    let tick = || {
        let t = by_role(&app, label, AccessibleRole::Checkbox);
        assert_eq!(t.len(), 1, "one tick");
        t[0].clone()
    };
    assert_eq!(tick().accessible_checked(), Some(false));
    assert!(!b.invoke_open_step(4), "Continue waits for the tick");
    settle(&app);
    tick().invoke_accessible_default_action();
    settle(&app);
    assert_eq!(tick().accessible_checked(), Some(true));
    assert!(b.invoke_open_step(4), "the tick opens the next step");
    assert!(b.invoke_open_step(3));
    settle(&app);
    // Decaying in place of it: nothing to say, nothing to tick.
    b.invoke_remove_path(refuge().paths.row_data(0).unwrap().id);
    add(PathKind::Decaying);
    assert!(by_role(&app, label, AccessibleRole::Checkbox).is_empty());
    assert!(!has_label(&app, warning));
}

/// Warning F's tick with three long names in the narrowest window: its label takes three lines or
/// more, and the tick is as high as its label.
#[test]
fn the_tick_of_people_with_long_names_is_not_cut() {
    use slint::Model;
    let sc = script();
    let app = open_bmo(&sc);
    app.window()
        .set_size(slint::LogicalSize::new(960.0, 40000.0));
    let b = app.global::<CreateBridge>();
    let mut ids = vec![b.get_people().row_data(0).unwrap().id];
    ids.push(b.invoke_add_person());
    ids.push(b.invoke_add_person());
    let names = [
        "Alexandra Katharina Wilhelmina von Hohenstein-Sigmaringen",
        "Bartholomew Montgomery Featherstone-Harrington of Westmorland",
        "Christina Magdalena Theresia Oberhauser-Lindenbrandt",
    ];
    for (id, name) in ids.iter().zip(names) {
        b.invoke_set_person_name(*id, name.into());
    }
    for id in &ids[1..] {
        b.invoke_tick_role(*id, 1, true);
    }
    assert!(b.invoke_open_step(3));
    common::drop_empty_refuges(&app);
    b.invoke_add_refuge(2);
    let refuge = b
        .get_bands()
        .iter()
        .flat_map(|x| x.refuges.iter().map(|r| r.id).collect::<Vec<_>>())
        .next()
        .unwrap();
    b.invoke_open_picker(refuge);
    for id in &ids {
        b.invoke_picker_tick(*id, true);
    }
    let k = PathKind::ALL
        .iter()
        .position(|x| *x == PathKind::Multisig)
        .unwrap();
    b.invoke_picker_choose(k as i32);
    b.invoke_picker_add();
    let path = b
        .get_bands()
        .iter()
        .flat_map(|x| x.refuges.iter().collect::<Vec<_>>())
        .flat_map(|r| r.paths.iter().map(|p| p.id).collect::<Vec<_>>())
        .next()
        .unwrap();
    b.invoke_set_path_keys(path, 0, 3);
    b.invoke_close_editor();
    settle(&app);
    let label = "I understand that these coins need Alexandra Katharina Wilhelmina von Hohenstein-Sigmaringen, Bartholomew Montgomery Featherstone-Harrington of Westmorland and Christina Magdalena Theresia Oberhauser-Lindenbrandt.";
    let tick = by_role(&app, label, AccessibleRole::Checkbox);
    assert_eq!(tick.len(), 1, "one tick");
    let (top, high) = (tick[0].absolute_position().y, tick[0].size().height);
    assert!(high > 44.0, "the tick is {high} high");
    let text = common::text_items(app.window())
        .into_iter()
        .find(|t| t.text == label && t.within("TickBox"))
        .expect("the label");
    let (_, y, _, h) = text.rect;
    assert!(
        y >= top - 0.5 && y + h <= top + high + 0.5,
        "the label stands at {y}, {h} high, in a tick at {top}, {high} high"
    );
}

/// The text the bridge (so the model) gives the open editor's part of `kind`
/// (4: Wait, 5: Not before, 3: DecayWait), in the first refuge's first path.
fn bridge_part_text(app: &AppWindow, kind: i32) -> String {
    use slint::Model;
    let b = app.global::<CreateBridge>();
    for band in b.get_bands().iter() {
        for r in band.refuges.iter() {
            for p in r.paths.iter() {
                for part in p.parts.iter() {
                    if part.kind == kind {
                        return part.text.to_string();
                    }
                }
            }
        }
    }
    panic!("no editor part of kind {kind} on the bridge");
}

/// Tab to the text input labelled `label` and press `key`.
fn type_key(app: &AppWindow, label: &str, key: &str) {
    let field = || {
        ElementHandle::find_by_accessible_label(app, label)
            .find(|e| e.type_name().as_deref() == Some("TextInput"))
            .unwrap_or_else(|| panic!("no text input labelled {label:?}"))
    };
    let inside = || {
        let f = field();
        let (q, z) = (f.absolute_position(), f.size());
        common::focus_rings(app).iter().any(|&(x, y, w, h)| {
            x <= q.x && y <= q.y && q.x + z.width <= x + w && q.y + z.height <= y + h && h < 80.0
        })
    };
    let mut n = 0;
    while !inside() {
        common::tab(app.window());
        n += 1;
        assert!(n < 500, "Tab never reached {label:?}");
    }
    common::press(app.window(), key);
}

/// STOP 8 (D23-3): steps 1 to 3's inputs are not editable while a Mint runs.
/// Build my own's path editor fields once carried no `enabled` binding (before
/// the fix that added it), so they took typing during a Mint; `act` drops the
/// edit, and the field kept the typed text: after the Mint the screen showed a
/// wait the model (and the card, and any re-Mint) did not hold.
#[test]
fn stop_8_bmo_editor_field_during_mint() {
    const LABEL: &str = "Wait after each deposit (number)";
    let sc = ScriptedCore::new().synced(now());
    let go = sc.hold();
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": 1_790_985_704u64, "initialblockdownload": false, "pruned": false,
        }),
    );
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    // Alice's Everyday refuge; its path's editor open, Wait ticked, "12" typed.
    one_seed_state(&app);
    b.invoke_open_path_editor(1, 1);
    by_role(&app, "Wait after each deposit", AccessibleRole::Checkbox)[0]
        .invoke_accessible_default_action();
    type_two(&app, LABEL);
    assert_eq!(bridge_part_text(&app, 4), "12");
    // Step 4 filled, step 5 open, Mint pressed and held.
    b.invoke_set_locked_tick(1, true);
    assert!(b.invoke_open_step(4));
    settle(&app);
    common::records_everywhere(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
    assert!(b.invoke_open_step(5));
    settle(&app);
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
    bar_button(&app, "Mint").invoke_accessible_default_action();
    assert!(app.global::<NodeBridge>().get_job_running(), "no Mint job");
    assert!(!b.get_inputs_enabled(), "inputs editable during the Mint");
    // Back to step 3 while the Mint runs: the editor is still open.
    assert!(b.invoke_open_step(3));
    common::drop_empty_refuges(&app);
    let input = || {
        ElementHandle::find_by_accessible_label(&app, LABEL)
            .find(|e| e.type_name().as_deref() == Some("TextInput"))
            .unwrap_or_else(|| panic!("no text input labelled {LABEL:?}"))
    };
    let enabled_during_mint = input().accessible_enabled();
    // A holder types where the screen lets them (a disabled field takes no key).
    if enabled_during_mint != Some(false) {
        type_key(&app, LABEL, "3");
    }
    let shown_during_mint = input().accessible_value().unwrap_or_default().to_string();
    let model_during_mint = bridge_part_text(&app, 4);
    // The Mint ends.
    go.send(()).unwrap();
    settle(&app);
    let shown_after = input().accessible_value().unwrap_or_default().to_string();
    let model_after = bridge_part_text(&app, 4);
    assert_eq!(
        shown_after,
        model_after,
        "after the Mint ({}) the Wait field shows {shown_after:?} while the model holds \
         {model_after:?} (during the Mint: field enabled {enabled_during_mint:?}, showed \
         {shown_during_mint:?}, model {model_during_mint:?})",
        if b.get_minted() {
            "Minted"
        } else {
            "not Minted"
        },
    );
    assert_eq!(
        enabled_during_mint,
        Some(false),
        "STOP 8: the Wait field was editable while the Mint ran"
    );
}

/// The text inputs labelled `label`, top to bottom.
fn inputs_bmo(app: &AppWindow, label: &str) -> Vec<ElementHandle> {
    let mut v: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(app, label)
        .filter(|e| e.type_name().as_deref() == Some("TextInput"))
        .collect();
    v.sort_by(|a, b| a.absolute_position().y.total_cmp(&b.absolute_position().y));
    v
}

/// Tab to the `nth` text input labelled `label` and type `s` key by key.
fn type_nth(app: &AppWindow, label: &str, nth: usize, s: &str) {
    let field = || {
        inputs_bmo(app, label)
            .into_iter()
            .nth(nth)
            .unwrap_or_else(|| panic!("no text input {nth} labelled {label:?}"))
    };
    let inside = || {
        let f = field();
        let (q, z) = (f.absolute_position(), f.size());
        common::focus_rings(app).iter().any(|&(x, y, w, h)| {
            x <= q.x && y <= q.y && q.x + z.width <= x + w && q.y + z.height <= y + h && h < 80.0
        })
    };
    let mut n = 0;
    while !inside() {
        common::tab(app.window());
        n += 1;
        assert!(n < 500, "Tab never reached {label:?} {nth}");
    }
    for c in s.chars() {
        common::press(app.window(), c.to_string());
    }
}

/// Build my own's step 2: each Name field shows its own person's name after a
/// person above is removed.
#[test]
fn bmo_name_fields_follow_their_rows() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(2));
    let _ = b.invoke_add_person();
    let _ = b.invoke_add_person();
    settle(&app);
    for (i, name) in ["Ann", "Ben", "Cy"].iter().enumerate() {
        type_nth(&app, "Name", i, name);
    }
    let model_names = |b: &CreateBridge| -> Vec<String> {
        slint::Model::iter(&b.get_people())
            .map(|r| r.name.to_string())
            .collect()
    };
    let shown = |app: &AppWindow| -> Vec<String> {
        inputs_bmo(app, "Name")
            .iter()
            .map(|e| e.accessible_value().unwrap_or_default().to_string())
            .collect()
    };
    assert_eq!(model_names(&b), ["Ann", "Ben", "Cy"]);
    assert_eq!(shown(&app), ["Ann", "Ben", "Cy"]);
    click(&app, "Remove Ann", 0);
    settle(&app);
    assert_eq!(model_names(&b), ["Ben", "Cy"]);
    assert_eq!(
        shown(&app),
        model_names(&b),
        "after removing Ann the Name fields show {:?}, the people hold {:?}",
        shown(&app),
        model_names(&b)
    );
}

/// A unit switch empties the waits in the model (`set_unit`);
/// a Wait field the holder typed in has lost its `text:` binding and keeps
/// showing the number.
#[test]
fn unit_switch_empties_typed_wait() {
    const LABEL: &str = "Wait after each deposit (number)";
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    one_seed_state(&app);
    b.invoke_open_path_editor(1, 1);
    by_role(&app, "Wait after each deposit", AccessibleRole::Checkbox)[0]
        .invoke_accessible_default_action();
    type_two(&app, LABEL);
    assert_eq!(bridge_part_text(&app, 4), "12");
    click(&app, "Days", 0);
    settle(&app);
    let shown = ElementHandle::find_by_accessible_label(&app, LABEL)
        .find(|e| e.type_name().as_deref() == Some("TextInput"))
        .unwrap_or_else(|| panic!("no text input labelled {LABEL:?}"))
        .accessible_value()
        .unwrap_or_default()
        .to_string();
    let model = bridge_part_text(&app, 4);
    assert_eq!(
        shown, model,
        "after the Days pill the Wait field shows {shown:?}, the model holds {model:?}"
    );
}

/// Build my own's step 3: each Refuge name field shows its own refuge's name
/// after a refuge above it in the same band is removed.
#[test]
fn refuge_name_fields_follow_their_rows() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(3));
    common::drop_empty_refuges(&app);
    for _ in 0..3 {
        b.invoke_add_refuge(0);
    }
    settle(&app);
    let band0 = |b: &CreateBridge| -> Vec<(i32, String)> {
        let band = slint::Model::row_data(&b.get_bands(), 0).expect("band 0");
        slint::Model::iter(&band.refuges)
            .map(|r| (r.id, r.name.to_string()))
            .collect()
    };
    assert_eq!(
        band0(&b).len(),
        3,
        "three refuges in band 0: {:?}",
        band0(&b)
    );
    for (i, name) in ["Ann", "Ben", "Cy"].iter().enumerate() {
        type_nth(&app, "Refuge name", i, name);
    }
    let names = |b: &CreateBridge| band0(b).into_iter().map(|(_, n)| n).collect::<Vec<_>>();
    let shown = |app: &AppWindow| -> Vec<String> {
        inputs_bmo(app, "Refuge name")
            .iter()
            .map(|e| e.accessible_value().unwrap_or_default().to_string())
            .collect()
    };
    assert_eq!(names(&b), ["Ann", "Ben", "Cy"]);
    assert_eq!(shown(&app), ["Ann", "Ben", "Cy"]);
    let first = band0(&b)[0].0;
    b.invoke_remove_refuge(first);
    settle(&app);
    assert_eq!(names(&b), ["Ben", "Cy"]);
    assert_eq!(
        shown(&app),
        names(&b),
        "after removing Ann the Refuge name fields show {:?}, the refuges hold {:?}",
        shown(&app),
        names(&b)
    );
}

/// STOP 8 across Build my own's steps 3 and 2: while a Mint runs, no tick, pill,
/// button or field is enabled but the four navigation buttons. No `settle`
/// while the Mint is held: it would wait the 60 s the job takes to time out.
#[test]
fn stop_8_bmo_sweep() {
    const LABEL: &str = "Wait after each deposit (number)";
    let sc = ScriptedCore::new().synced(now());
    let go = sc.hold();
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": 1_790_985_704u64, "initialblockdownload": false, "pruned": false,
        }),
    );
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    // Alice's Everyday refuge; its path's editor open, Wait ticked, "12" typed.
    one_seed_state(&app);
    b.invoke_open_path_editor(1, 1);
    by_role(&app, "Wait after each deposit", AccessibleRole::Checkbox)[0]
        .invoke_accessible_default_action();
    type_two(&app, LABEL);
    assert_eq!(bridge_part_text(&app, 4), "12");
    // Step 4 filled, step 5 open, Mint pressed and held.
    b.invoke_set_locked_tick(1, true);
    assert!(b.invoke_open_step(4));
    settle(&app);
    common::records_everywhere(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
    assert!(b.invoke_open_step(5));
    settle(&app);
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
    bar_button(&app, "Mint").invoke_accessible_default_action();
    assert!(app.global::<NodeBridge>().get_job_running(), "no Mint job");
    assert!(!b.get_inputs_enabled(), "inputs editable during the Mint");
    // Back to step 3 while the Mint runs: the editor is still open.
    assert!(b.invoke_open_step(3));
    common::drop_empty_refuges(&app);

    let live_now = |app: &AppWindow| {
        let mut live = Vec::new();
        let mut notices = Vec::new();
        for ty in ["TickBox", "Pill", "IceButton", "QuietButton", "TextInput"] {
            for e in ElementHandle::find_by_element_type_name(app, ty) {
                let l = e.accessible_label().unwrap_or_default().to_string();
                // Selectable notices have a read-only TextInput for copying.
                // Check every such exception separately, including its full text.
                if ty == "TextInput"
                    && e.accessible_role() == Some(AccessibleRole::Text)
                    && e.accessible_enabled() == Some(true)
                {
                    notices.push(l);
                    continue;
                }
                if e.accessible_enabled() == Some(true)
                    && ![
                        "Save",
                        "Back to start",
                        "Back to People and roles",
                        "Back to step 1: Start",
                    ]
                    .contains(&l.as_str())
                {
                    live.push(format!("{ty}:{l}"));
                }
            }
        }
        (live, notices)
    };
    let (step3, notices3) = live_now(&app);
    assert!(b.invoke_open_step(2));
    let (step2, notices2) = live_now(&app);
    go.send(()).unwrap();
    settle(&app);
    assert_eq!(
        notices3,
        [
            "Nobody can spend from this refuge at first, not even you. The first who can: Creator alone, 12 blocks (1 to 3 hours) after each deposit. Until then the coins stay where they are, and nobody can make that sooner. To be able to spend at any time, add a spending path with no wait and no Not before."
        ]
    );
    assert!(notices2.is_empty(), "{notices2:?}");
    assert!(
        step3.is_empty() && step2.is_empty(),
        "enabled during the Mint: step 3 {step3:?}, step 2 {step2:?}"
    );
}

/// The same unit switch in a Decaying path's "Wait before fewer keys are
/// needed" field (kind 3), then a held Mint: the field is disabled.
#[test]
fn unit_switch_empties_typed_decay_wait() {
    const LABEL: &str = "Wait before fewer keys are needed";
    let sc = ScriptedCore::new().synced(now());
    let go = sc.hold();
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": 1_790_985_704u64, "initialblockdownload": false, "pruned": false,
        }),
    );
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    let mut m = twin();
    assert!(b.invoke_open_step(2));
    assert!(m.open_step(2));
    for _ in 0..2 {
        let id = b.invoke_add_person();
        let h = m.add_person();
        b.invoke_tick_role(id, 2, true);
        m.tick_role(h, Role::Heir, true);
    }
    assert!(b.invoke_open_step(3));
    assert!(m.open_step(3));
    common::drop_empty_refuges(&app);
    for r in m.refuges() {
        if m.paths(r).is_empty() {
            m.remove_refuge(r);
        }
    }
    click(&app, menu::ADD_REFUGE_HERE, 2);
    let v = m.add_refuge(Band::Vault).unwrap();
    click(&app, menu::ADD_FIRST_PATH, 0);
    m.open_picker(v);
    for id in m.people() {
        click(&app, &m.person_title(id), 0);
        m.picker_tick(id, true);
    }
    click(&app, PathKind::Decaying.label(), 0);
    m.picker_choose(PathKind::Decaying);
    click(&app, "Add this path", 0);
    let _ = m.picker_add().unwrap();
    b.invoke_open_path_editor(1, 1);
    type_two(&app, LABEL);
    assert_eq!(bridge_part_text(&app, 3), "12");
    click(&app, "Days", 0);
    settle(&app);
    let shown = ElementHandle::find_by_accessible_label(&app, LABEL)
        .find(|e| e.type_name().as_deref() == Some("TextInput"))
        .unwrap()
        .accessible_value()
        .unwrap_or_default()
        .to_string();
    assert_eq!(
        shown,
        bridge_part_text(&app, 3),
        "DecayWait field vs model after the Days pill"
    );
    // The Days pill emptied the wait; a Decaying path needs one to go on.
    type_two(&app, LABEL);
    assert_eq!(bridge_part_text(&app, 3), "12");
    // Step 4 filled, step 5 open, Mint pressed and held.
    assert!(b.invoke_open_step(4));
    assert!(m.open_step(4));
    settle(&app);
    common::records_everywhere(&app);
    m.type_keys_by_hand();
    for s in 0..m.seat_count() {
        let w = ["bacon", "flag", "gas", "slice", "summer", "they", "zebra"][s % 7];
        b.invoke_edit_key(s as i32, menu_records::record(w, s as u32).into());
    }
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
    assert!(b.invoke_open_step(5));
    settle(&app);
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
    bar_button(&app, "Mint").invoke_accessible_default_action();
    assert!(app.global::<NodeBridge>().get_job_running(), "no Mint job");
    // Back to step 3 while the Mint runs: the editor is still open.
    assert!(b.invoke_open_step(3));
    common::drop_empty_refuges(&app);
    let enabled = ElementHandle::find_by_accessible_label(&app, LABEL)
        .find(|e| e.type_name().as_deref() == Some("TextInput"))
        .unwrap()
        .accessible_enabled();
    go.send(()).unwrap();
    settle(&app);
    assert_eq!(
        enabled,
        Some(false),
        "STOP 8: the DecayWait field was editable while the Mint ran"
    );
}

// ---- Build my own step 4's "Other Refugium cards" tick on a normal window --

const TICK_LABEL: &str = "No other mr1 or md1 card of mine is on these paths";

/// Build my own at step 4 with one Brought seed, on a 1440 px wide window `height`
/// tall.
fn step4_holder(height: f32) -> AppWindow {
    let sc = script();
    let app = open_bmo(&sc);
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, height));
    let _ = one_seed_state(&app);
    // DS-14 (walk-create F13): the tick is shown only while the question is asked, so the seed
    // is Brought (the third radio).
    app.global::<CreateBridge>().invoke_set_seed_make(1, 2);
    settle(&app);
    assert!(app.global::<CreateBridge>().invoke_open_step(4));
    settle(&app);
    app
}

/// The wheel brings the tick fully above the action bar on a 1440 x 900 and
/// a 1440 x 700 window; a click there ticks it and Space unticks it.
#[test]
fn bmo_step4_tick_reachable_normal_window() {
    for h in [900.0f32, 700.0] {
        let app = step4_holder(h);
        let w = app.window();
        let at = slint::LogicalPosition::new(800.0, h / 2.0);
        let mut found = None;
        for _ in 0..60 {
            if let Some(t) = by_role(&app, TICK_LABEL, AccessibleRole::Checkbox).first() {
                let (p, s) = (t.absolute_position(), t.size());
                let bar = by_label(&app, "Back to Refuges").absolute_position().y;
                if p.y >= 0.0 && p.y + s.height <= bar {
                    found = Some((p, s));
                    break;
                }
            }
            w.dispatch_event(slint::platform::WindowEvent::PointerScrolled {
                position: at,
                delta_x: 0.0,
                delta_y: -200.0,
            });
        }
        let (p, s) =
            found.unwrap_or_else(|| panic!("tick never scrolled into view at window height {h}"));
        let b = app.global::<CreateBridge>();
        assert!(!b.get_sibling());
        let c = slint::LogicalPosition::new(p.x + 11.0, p.y + s.height / 2.0);
        let button = slint::platform::PointerEventButton::Left;
        w.dispatch_event(slint::platform::WindowEvent::PointerPressed {
            position: c,
            button,
        });
        w.dispatch_event(slint::platform::WindowEvent::PointerReleased {
            position: c,
            button,
        });
        assert!(
            b.get_sibling(),
            "a click did not tick it at window height {h}"
        );
        common::press(w, " ");
        assert!(
            !b.get_sibling(),
            "Space did not untick it at window height {h}"
        );
    }
}

/// By keyboard only: Tab until the tick holds the focus (Slint scrolls a
/// focused control into the page), its ring lies above the action bar, and
/// Space ticks it; 1440 x 900 and 1440 x 700.
#[test]
fn bmo_step4_tick_by_keyboard_normal_window() {
    for h in [900.0f32, 700.0] {
        let app = step4_holder(h);
        let b = app.global::<CreateBridge>();
        assert!(!b.get_sibling());
        let mut reached = false;
        for _ in 0..400 {
            common::tab(app.window());
            let Some(t) = by_role(&app, TICK_LABEL, AccessibleRole::Checkbox)
                .into_iter()
                .next()
            else {
                continue;
            };
            let (p, s) = (t.absolute_position(), t.size());
            let ringed = common::focus_rings(&app).into_iter().any(|(x, y, w, rh)| {
                x <= p.x && y <= p.y && p.x + s.width <= x + w && p.y + s.height <= y + rh
            });
            if ringed {
                let bar = by_label(&app, "Back to Refuges").absolute_position().y;
                assert!(
                    p.y >= 0.0 && p.y + s.height <= bar,
                    "the focused tick at y={} is not above the bar ({bar}) at {h}",
                    p.y
                );
                reached = true;
                break;
            }
        }
        assert!(reached, "Tab never focused the tick at window height {h}");
        common::press(app.window(), " ");
        assert!(
            b.get_sibling(),
            "Space did not tick it at window height {h}"
        );
    }
}

/// No two texts of Build my own's step 4 are drawn over each other (the
/// make section's lines ran under the next title).
#[test]
fn bmo_step4_texts_do_not_overlap() {
    let app = step4_holder(40000.0);
    let texts: Vec<common::Node> = common::dump(&app)
        .into_iter()
        .filter(|n| n.role == AccessibleRole::Text && n.x > 290.0 && n.w > 0.0 && n.h > 0.0)
        .collect();
    let mut over = Vec::new();
    for (i, a) in texts.iter().enumerate() {
        for b in &texts[i + 1..] {
            let across = a.x < b.x + b.w && b.x < a.x + a.w;
            let down = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
            if across && down > 0.5 {
                over.push(format!(
                    "{:?} y={}..{} over {:?} y={}..{}",
                    a.label,
                    a.y,
                    a.y + a.h,
                    b.label,
                    b.y,
                    b.y + b.h
                ));
            }
        }
    }
    assert!(over.is_empty(), "texts drawn over each other: {over:#?}");
}

/// No two texts of Build my own's steps 2 to 4 are drawn over each other on
/// a narrow window (360 px is the supported minimum; 959 is the last narrow
/// width): the step head's intro wraps to several lines there.
#[test]
fn bmo_steps_texts_do_not_overlap_narrow() {
    let mut over = Vec::new();
    for w in [360.0f32, 600.0, 959.0] {
        let sc = script();
        let app = open_bmo(&sc);
        let _ = one_seed_state(&app);
        for step in [2, 3, 4] {
            assert!(app.global::<CreateBridge>().invoke_open_step(step));
            settle(&app);
            app.window().set_size(slint::LogicalSize::new(w, 40000.0));
            settle(&app);
            let texts: Vec<common::Node> = common::dump(&app)
                .into_iter()
                .filter(|n| n.role == AccessibleRole::Text && n.w > 0.0 && n.h > 0.0)
                .collect();
            for (i, a) in texts.iter().enumerate() {
                for b in &texts[i + 1..] {
                    let across = a.x < b.x + b.w && b.x < a.x + a.w;
                    let down = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
                    if across && down > 0.5 {
                        over.push(format!(
                            "{w} px, step {step}: {:?} y={}..{} over {:?} y={}..{}",
                            a.label,
                            a.y,
                            a.y + a.h,
                            b.label,
                            b.y,
                            b.y + b.h
                        ));
                    }
                }
            }
        }
    }
    assert!(over.is_empty(), "texts drawn over each other: {over:#?}");
}

#[test]
fn add_another_named_preset_from_the_start_screen() {
    use slint::Model;
    // SH-1: a second preset card adds its refuge to the Start page beside the first (the old
    // "Add another preset" disclosure is gone); pressing an added card takes its refuge off.
    let app = open_bmo(&script());
    let b = app.global::<CreateBridge>();
    common::drop_empty_refuges(&app);
    b.invoke_choose_preset("owner-heir".into());
    b.invoke_choose_preset("2of3-heir".into());
    assert!(b.invoke_open_step(2));
    assert_eq!(b.get_seats().row_count(), 5);
    assert!(b.invoke_open_step(1));
    b.invoke_choose_preset("2of3-heir".into());
    assert!(b.invoke_open_step(2));
    assert_eq!(b.get_seats().row_count(), 2);
}

/// The far Not before note of an own path is on screen, and its button writes the value.
#[test]
fn pqp_w16_path_note_on_screen_and_its_button() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    let mut m = twin();
    assert!(b.invoke_open_step(2));
    assert!(m.open_step(2));
    let a = m.people()[0];
    b.invoke_set_person_name(a.0 as i32, "Alice".into());
    m.set_person_name(a, "Alice");
    let bob = b.invoke_add_person();
    assert_eq!(m.add_person().0 as i32, bob);
    b.invoke_set_person_name(bob, "Bob".into());
    b.invoke_tick_role(bob, 2, true);
    let bob = refugium_view::create::RowId(bob as u32);
    m.set_person_name(bob, "Bob");
    m.tick_role(bob, Role::Heir, true);
    assert!(b.invoke_open_step(3));
    assert!(m.open_step(3));
    common::drop_empty_refuges(&app);
    for r in m.refuges() {
        if m.paths(r).is_empty() {
            m.remove_refuge(r);
        }
    }
    b.invoke_add_refuge(2);
    let v = m.add_refuge(Band::Vault).unwrap();
    s6_path(&app, &mut m, v, &[a], PathKind::Multisig, None);
    s6_path(&app, &mut m, v, &[bob], PathKind::SecondaryHeir, None);
    let p = m.paths(v)[1];
    b.invoke_set_path_field(p.0 as i32, 2, "300000".into());
    b.invoke_close_editor();
    settle(&app);
    assert!(
        has_label(&app, "Keep 300,000 blocks"),
        "the note is on screen"
    );
    by_label(&app, "Use 105,120 blocks").invoke_accessible_default_action();
    settle(&app);
    assert!(!has_label(&app, "Keep 300,000 blocks"), "answered");
    assert!(!has_label(&app, "Use 105,120 blocks"), "answered");
    let shown = common::text_items(app.window());
    assert!(
        shown
            .iter()
            .any(|t| t.text.contains("105,120 blocks after Mint"))
            && !shown.iter().any(|t| t.text.contains("300,000")),
        "the value was not written"
    );
}

// ---- the on-screen set-end tick -------------------------------------------------------------------
/// Two Not before dates a year apart: mr refuses, the page shows one tick whose label is mr's own
/// words, and the tick makes the wallet.
#[test]
fn set_end_tick_on_screen_makes_the_wallet() {
    // The tip and the dates follow the clock, so the set keeps ending before the horizon.
    let tip = || {
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": now() - 300, "initialblockdownload": false, "pruned": false,
        })
    };
    let today = i64::try_from(now() / 86_400).unwrap();
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    let mut m = twin();
    assert!(b.invoke_open_step(2));
    assert!(m.open_step(2));
    let a = m.people()[0];
    b.invoke_set_person_name(a.0 as i32, "Alice".into());
    m.set_person_name(a, "Alice");
    let bob = b.invoke_add_person();
    assert_eq!(m.add_person().0 as i32, bob);
    b.invoke_set_person_name(bob, "Bob".into());
    b.invoke_tick_role(bob, 1, true);
    b.invoke_tick_role(bob, 2, true);
    let carol = b.invoke_add_person();
    assert_eq!(m.add_person().0 as i32, carol);
    b.invoke_set_person_name(carol, "Carol".into());
    b.invoke_tick_role(carol, 3, true);
    b.invoke_set_person_heir_card(bob, format!("executor:{carol}").into());
    let (bob, carol) = (
        refugium_view::create::RowId(bob as u32),
        refugium_view::create::RowId(carol as u32),
    );
    m.set_person_name(bob, "Bob");
    m.tick_role(bob, Role::Cosigner, true);
    m.tick_role(bob, Role::Heir, true);
    m.set_person_name(carol, "Carol");
    m.tick_role(carol, Role::Helper, true);
    m.set_person_heir_card(bob, HeirCard::Executor(Some(carol)));
    assert!(b.invoke_open_step(3));
    assert!(m.open_step(3));
    common::drop_empty_refuges(&app);
    for r in m.refuges() {
        if m.paths(r).is_empty() {
            m.remove_refuge(r);
        }
    }
    b.invoke_add_refuge(2);
    let v = m.add_refuge(Band::Vault).unwrap();
    s6_path(&app, &mut m, v, &[a, bob], PathKind::Multisig, None);
    s6_path(&app, &mut m, v, &[a], PathKind::Emergency, Some("61215"));
    s6_path(
        &app,
        &mut m,
        v,
        &[bob],
        PathKind::PrimaryHeir,
        Some("26280"),
    );
    let paths = m.paths(v);
    for (p, days) in [(paths[1], today + 200), (paths[2], today + 565)] {
        let date = refugium_view::create::menu::path::date_text(days);
        b.invoke_set_nb_on(p.0 as i32, true);
        b.invoke_set_nb_mode(p.0 as i32, 1);
        b.invoke_set_path_field(p.0 as i32, 2, date.into());
    }
    assert!(b.invoke_open_step(4));
    assert!(m.open_step(4));
    common::records_everywhere(&app);
    m.type_keys_by_hand();
    for s in 0..m.seat_count() {
        let w = ["bacon", "flag", "gas", "slice", "summer", "they", "zebra"][s % 7];
        b.invoke_edit_key(s as i32, menu_records::record(w, s as u32).into());
    }
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
    assert!(b.invoke_open_step(5));
    settle(&app);
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
    sc.reply(Method::GetBlockchainInfo, tip());
    b.invoke_mint();
    settle(&app);
    assert!(!b.get_minted(), "minted without the consent");
    let consents: Vec<_> = slint::Model::iter(&b.get_consents()).collect();
    let labels: Vec<String> = consents.iter().map(|c| c.label.to_string()).collect();
    assert_eq!(labels.len(), 1, "{labels:?}");
    let label = labels[0].clone();
    assert!(
        label.starts_with("I accept: slot 0 ends at epoch "),
        "{label}"
    );
    assert!(
        label.ends_with("; funds received after the set ends need a new set to leave by."),
        "{label}"
    );
    assert!(!label.contains("--"), "{label}");
    let tick = by_role(&app, &label, AccessibleRole::Checkbox);
    assert_eq!(tick.len(), 1, "the consent tick on screen: {label}");
    assert_eq!(tick[0].accessible_enabled(), Some(true), "{label}");
    assert!(!consents[0].ticked, "never ticked by itself");
    // The holder ticks it.
    sc.reply(Method::GetBlockchainInfo, tip());
    tick[0].invoke_accessible_default_action();
    settle(&app);
    assert!(
        b.get_minted(),
        "the on-screen tick {label:?} did not mint; job text {:?}",
        b.get_job_text()
    );
}

fn skp_picker(width: f32, name: &str, co_signer: bool) -> AppWindow {
    let app = open_bmo(&script());
    app.window().set_size(slint::LogicalSize::new(width, 4400.));
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(2));
    let id = twin().people()[0].0 as i32;
    b.invoke_set_person_name(id, name.into());
    if co_signer {
        let anna = b.invoke_add_person();
        b.invoke_set_person_name(anna, "Anna".into());
        b.invoke_tick_role(anna, 1, true);
    }
    assert!(b.invoke_open_step(3));
    common::drop_empty_refuges(&app);
    click(&app, menu::ADD_REFUGE_HERE, 2);
    click(&app, menu::ADD_FIRST_PATH, 0);
    b.invoke_picker_tick(id, true);
    app
}

#[test]
fn skp_picker_on_screen() {
    let app = skp_picker(960., "Brian", true);
    assert!(has_label(&app, "Keys Brian holds on this path"));
    assert!(!has_label(&app, "Keys Anna holds on this path"));
    let more = || by_label(&app, "More keys for Brian");
    let fewer = || by_label(&app, "Fewer keys for Brian");
    assert_eq!(fewer().accessible_enabled(), Some(false));
    more().invoke_accessible_default_action();
    assert_eq!(fewer().accessible_enabled(), Some(true));
    assert!(has_label(
        &app,
        "Each of Brian's 2 keys comes from a seed of its own. Keep these seeds on different signing devices and in different places, so that one theft or fire does not take them all."
    ));
    for _ in 2..16 {
        more().invoke_accessible_default_action();
    }
    assert_eq!(more().accessible_enabled(), Some(false));
    assert_eq!(
        more().accessible_description().unwrap(),
        "One path takes at most 16 keys."
    );
    assert_eq!(
        by_role(&app, "Anna", AccessibleRole::Checkbox)[0].accessible_enabled(),
        Some(false)
    );
    fewer().invoke_accessible_default_action();
    assert_eq!(more().accessible_enabled(), Some(true));
    assert_eq!(
        by_role(&app, "Anna", AccessibleRole::Checkbox)[0].accessible_enabled(),
        Some(true)
    );
}

#[test]
fn skp_picker_by_keyboard() {
    let name = "M".repeat(64);
    for width in [960., 1440.] {
        let app = skp_picker(width, &name, false);
        let more = format!("More keys for {name}");
        let fewer = format!("Fewer keys for {name}");
        let row = format!("Keys {name} holds on this path");
        by_label(&app, &more).invoke_accessible_default_action();
        let label = by_label(&app, &row);
        let minus = by_label(&app, &fewer);
        let plus = by_label(&app, &more);
        assert!(label.size().width > 0. && label.size().height > 0.);
        assert!(label.absolute_position().x >= 0.);
        assert!(
            label.absolute_position().x + label.size().width <= minus.absolute_position().x + 0.5
        );
        assert!(minus.absolute_position().x + minus.size().width < plus.absolute_position().x);
        assert!(plus.absolute_position().x + plus.size().width <= width + 0.5);
        for key in [&minus, &plus] {
            let (p, s) = (key.absolute_position(), key.size());
            assert!(
                (0..350).any(|_| {
                    common::tab(app.window());
                    common::focus_rings(&app).into_iter().any(|(x, y, w, h)| {
                        x <= p.x + 0.5
                            && y <= p.y + 0.5
                            && x + w >= p.x + s.width - 0.5
                            && y + h >= p.y + s.height - 0.5
                    })
                }),
                "Tab did not reach {:?} at {width}",
                key.accessible_label()
            );
        }
    }
}

/// Signet public test keys, identical to regtest_support/cards.rs::seed and
/// ::record. The companion regtest row spends this same output script.
fn skp_public_key(seat: u8) -> String {
    use mr_codec::seeds::{Seed, SeedLanguage};
    let mut e = [0x40 + seat; 32];
    e[0] = seat << 4 | 1;
    let seed = Seed::from_entropy(SeedLanguage::English, &e, "").unwrap();
    let path = format!("m/270028'/1'/{seat}'");
    let key = seed
        .xpub_at(&path.parse().unwrap(), mr_codec::api::Network::Signet)
        .unwrap();
    format!(
        "@{seat}=[{}/270028h/1h/{seat}h]{key}",
        seed.master_fingerprint()
    )
}

#[test]
fn skp_whole_way() {
    let app = skp_picker(1440., "Brian", false);
    let b = app.global::<CreateBridge>();
    for _ in 0..2 {
        by_label(&app, "More keys for Brian").invoke_accessible_default_action();
    }
    click(&app, PathKind::Multisig.label(), 0);
    click(&app, "Add this path", 0);
    let handle = common::kept_create();
    handle.with_model(&app, |m| {
        let r = m.refuges()[0];
        m.set_refuge_name(r, "Savings");
        let p = m.paths(r)[0];
        assert_eq!(m.path_keys(p), 2);
        assert_eq!(m.build_seeds().len(), 3);
        assert_eq!(m.path_summary(p), "Multisig: 2 of Brian's 3 keys, any time");
    });
    assert!(b.invoke_open_step(4));
    common::records_everywhere(&app);
    for i in 0..3 {
        b.invoke_edit_key(i.into(), skp_public_key(i).into());
    }
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
    assert!(b.invoke_open_step(5));
    settle(&app);
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
    b.invoke_mint();
    settle(&app);
    assert!(b.get_minted(), "{}", b.get_mint_reason());
    let source = handle.with_model(&app, |m| m.finish_source().unwrap());
    let held = refugium_view::create::finish::held_inputs(&source).unwrap();
    assert_eq!(held.plates.len(), 3);
    let request = mr_codec::api::ExportRequest {
        card: held.card,
        keys: mr_codec::api::KeyRequest {
            keys: held.plates,
            ..Default::default()
        },
        height: Some(324700),
        time: Some(1790985704),
        ..Default::default()
    };
    let d = mr_codec::api::export(
        request,
        mr_codec::api::Network::Signet,
        &mut mr_codec::api::ScriptedIo::new(""),
    )
    .result
    .ok()
    .unwrap()
    .1;
    let receive = d.iter().find(|d| !d.change).unwrap();
    let first = |desc: &str| {
        mr_codec::export::addresses(desc, [0, 0], mr_codec::api::Network::Regtest)
            .unwrap()
            .remove(0)
    };
    let keys = (0..3)
        .map(|s| format!("{}/0/*", skp_public_key(s).split_once('=').unwrap().1))
        .collect::<Vec<_>>();
    let a = first(&receive.descriptor);
    assert_eq!(a, first(&format!("wsh(sortedmulti(2,{}))", keys.join(","))));
    // The GUI mint and the independently funded Core fixture must stay the same wallet.
    assert_eq!(
        a,
        "bcrt1qmsme5qnarslxds7ku0hcn2pxumpjhzk3l5dfesglvrnxs60xzpes7d3zwv"
    );
}

#[test]
fn skp_wrapped_name_keeps_its_tick() {
    let name = "M".repeat(64);
    let app = skp_picker(960., &name, false);
    let tick = || by_role(&app, &name, AccessibleRole::Checkbox)[0].clone();
    let label = format!("Keys {name} holds on this path");
    assert_eq!(tick().accessible_checked(), Some(true));
    assert!(tick().absolute_position().x + tick().size().width <= 960.);
    assert!(
        tick().absolute_position().y + tick().size().height
            <= by_label(&app, &label).absolute_position().y
    );
    tick().invoke_accessible_default_action();
    assert_eq!(tick().accessible_checked(), Some(false));
    assert!(!has_label(&app, &label));
    tick().invoke_accessible_default_action();
    assert_eq!(tick().accessible_checked(), Some(true));
    assert!(has_label(&app, &label));
}
