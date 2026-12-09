//! Plan lane D23, D23-3, `create_round_behaviour.rs`: the round's Create
//! screens (UI §8.3) on Slint's testing backend, over a scripted Core (plan
//! "Test seams") and the real `api::create`: the close question, "Print…",
//! and each step rendering the model's texts. The scripted tips are at this
//! computer's clock, which check 7 reads.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::by_label;
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementRoot};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, Route, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::create;
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Timer, TimerMode};

const TIP_TIME: u64 = 1_790_985_704;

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

/// Slint's testing backend, once per test binary.
fn init() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
}

fn app_with(sc: &ScriptedCore) -> AppWindow {
    init();
    mr_gui::grid_round::set_settings_dir(None);
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    ));
    app.show().unwrap();
    app
}

fn route(app: &AppWindow) -> Route {
    app.global::<ShellBridge>().get_route()
}

/// Run the event loop until no job and no mr call runs. The timer asks to
/// quit at most once: the testing backend queues each quit, and a second one
/// left in the queue would end the next `settle`'s loop at once (FOLLOWUPS
/// `gui-settle-early-quit-flake`).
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
    assert!(!busy(app), "a job or an mr call did not end");
}

/// Start up (a Connect that gives Synced), then open the round's Create.
fn open_create(sc: &ScriptedCore) -> AppWindow {
    let app = app_with(sc);
    shell::start_up_connect(&app);
    settle(&app);
    assert_eq!(app.global::<NodeBridge>().get_state_name(), "Synced");
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::CreateSetup);
    app
}

fn by_role(app: &AppWindow, role: AccessibleRole, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label).find(|e| e.accessible_role() == Some(role))
}

fn press(app: &AppWindow, label: &str) {
    by_role(app, AccessibleRole::Button, label)
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .invoke_accessible_default_action();
}

// ---- Walk-2 PR 2, S6: step 1's cards (D24-E22) -------------------------------

const C_PANEL: slint::Color = slint::Color::from_rgb_u8(0x0B, 0x16, 0x28);
const C_PANEL_RAISED: slint::Color = slint::Color::from_rgb_u8(0x12, 0x28, 0x4A);
const C_CONTROL_EDGE: slint::Color = slint::Color::from_rgb_u8(0x5F, 0x80, 0xAE);
const C_LINE: slint::Color = slint::Color::from_rgb_u8(0x16, 0x29, 0x4A);
const C_ICE: slint::Color = slint::Color::from_rgb_u8(0x7C, 0xC4, 0xFF);
const C_ICE_LIGHT: slint::Color = slint::Color::from_rgb_u8(0x9D, 0xD3, 0xFF);
const C_HEIR: slint::Color = slint::Color::from_rgb_u8(0xC9, 0xB6, 0xF2);
const C_FROST: slint::Color = slint::Color::from_rgb_u8(0xCF, 0xE9, 0xFF);
const C_ON_FROST: slint::Color = slint::Color::from_rgb_u8(0x05, 0x21, 0x3F);

/// A step 1 card as seen: (label, x, y, width, height, checked,
/// description).
type ShapeCardSeen = (String, f32, f32, f32, f32, bool, String);

/// The step 1 cards on screen, in reading order.
fn shape_cards(app: &AppWindow) -> Vec<ShapeCardSeen> {
    let mut v: Vec<_> = ElementHandle::find_by_element_type_name(app, "ShapeCard")
        .map(|e| {
            let (p, s) = (e.absolute_position(), e.size());
            (
                e.accessible_label().unwrap_or_default().to_string(),
                p.x,
                p.y,
                s.width,
                s.height,
                e.accessible_checked().unwrap_or(false),
                e.accessible_description().unwrap_or_default().to_string(),
            )
        })
        .collect();
    v.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.1.total_cmp(&b.1)));
    v
}

/// The box drawn at a card's own rect (its frame).
fn frame_of(app: &AppWindow, card: &ShapeCardSeen) -> Option<common::BoxItem> {
    common::boxes(app.window()).into_iter().find(|b| {
        b.types.iter().any(|t| t == "ShapeCard")
            && (b.rect.0 - card.1).abs() < 0.5
            && (b.rect.1 - card.2).abs() < 0.5
    })
}

#[test]
fn create_step1_cards_on_screen() {
    use refugium_view::create::cards::preset_card;
    use refugium_view::dashboard::format::{Dating, Tip};
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    let dating = Dating::Live(Tip {
        height: 324_700,
        time: i64::try_from(now()).unwrap() - 660,
    });
    let mut failures = Vec::new();
    let cards = shape_cards(&app);
    let titles: Vec<&str> = cards.iter().map(|c| c.0.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Owner and heir",
            "2-of-3 and heir",
            "3-of-5 and two heirs",
            "Build my own"
        ]
    );
    for (c, name) in cards.iter().zip(["owner-heir", "2of3-heir", "3of5-2heirs"]) {
        let want = preset_card(name, dating).unwrap().spoken;
        if c.6 != want {
            failures.push(format!("{}: described {:?}, not {want:?}", c.0, c.6));
        }
        if c.5 {
            failures.push(format!("{}: checked at rest", c.0));
        }
        match frame_of(&app, c) {
            Some(f)
                if f.background == C_PANEL
                    && (f.border_width - 1.0).abs() < 0.01
                    && f.border_color == C_CONTROL_EDGE
                    && (f.radius - 16.0).abs() < 0.01 => {}
            other => failures.push(format!("{} at rest: {other:?}", c.0)),
        }
    }
    let roles: Vec<Option<AccessibleRole>> =
        ElementHandle::find_by_element_type_name(&app, "ShapeCard")
            .map(|e| e.accessible_role())
            .collect();
    assert!(
        roles
            .iter()
            .all(|r| *r == Some(AccessibleRole::RadioButton)),
        "{roles:?}"
    );
    let items = common::text_items(app.window());
    for p in ["owner-heir", "2of3-heir", "3of5-2heirs"] {
        let blurb = preset_card(p, dating).unwrap().blurb;
        match items.iter().find(|t| t.text == blurb) {
            Some(t) if (t.line_height_factor.unwrap_or(1.0) - 1.5 / 1.3).abs() <= 0.001 => {}
            other => failures.push(format!("{p}'s blurb: {other:?}")),
        }
    }
    // Pressing "2-of-3 and heir" checks it.
    by_role(&app, AccessibleRole::RadioButton, "2-of-3 and heir")
        .unwrap()
        .invoke_accessible_default_action();
    settle(&app);
    let chosen: Vec<String> = slint::Model::iter(&b.get_presets())
        .filter(|p| p.selected)
        .map(|p| p.name.to_string())
        .collect();
    assert_eq!(chosen, ["2of3-heir"]);
    let cards = shape_cards(&app);
    let c = cards.iter().find(|c| c.0 == "2-of-3 and heir").unwrap();
    if !c.5 {
        failures.push("2-of-3 and heir not checked".to_owned());
    }
    match frame_of(&app, c) {
        Some(f)
            if f.background == C_PANEL_RAISED
                && (f.border_width - 1.0).abs() < 0.01
                && f.border_color == C_ICE => {}
        other => failures.push(format!("the chosen card's frame: {other:?}")),
    }
    // The card's shadow: Slint draws it as its own item at the card's rect.
    let glow = common::shadows(app.window())
        .into_iter()
        .find(|s| (s.rect.0 - c.1).abs() < 0.5 && (s.rect.1 - c.2).abs() < 0.5);
    match glow {
        Some(s)
            if (s.blur - 24.0).abs() < 0.01
                && s.offset == (0.0, 0.0)
                && s.color.red() == C_ICE.red()
                && s.color.green() == C_ICE.green()
                && s.color.blue() == C_ICE.blue()
                && (f32::from(s.color.alpha()) / 255.0 - 0.25).abs() < 0.01 => {}
        other => failures.push(format!("the chosen card's glow: {other:?}")),
    }
    let items = common::text_items(app.window());
    let inside = |t: &common::TextItem| {
        t.rect.0 >= c.1 - 0.5
            && t.rect.1 >= c.2 - 0.5
            && t.rect.0 + t.rect.2 <= c.1 + c.3 + 0.5
            && t.rect.1 + t.rect.3 <= c.2 + c.4 + 0.5
    };
    let title = items
        .iter()
        .find(|t| inside(t) && t.text == "2-of-3 and heir");
    let chip = items.iter().find(|t| inside(t) && t.text == "Selected");
    match (title, chip) {
        (Some(t), Some(ch)) => {
            if t.family.as_deref() != Some("Cinzel") || t.size != Some(19.0) {
                failures.push(format!("the title's look: {t:?}"));
            }
            if ch.rect.0 < t.rect.0 + t.rect.2 - 0.5
                || ch.family.as_deref() != Some("IBM Plex Sans")
                || ch.size != Some(12.0)
                || ch.weight != Some(600)
                || ch.color != C_ON_FROST
            {
                failures.push(format!("the chip: {ch:?}"));
            }
            let ground = common::boxes(app.window()).into_iter().find(|bx| {
                bx.rect.0 <= ch.rect.0
                    && bx.rect.1 <= ch.rect.1
                    && bx.rect.0 + bx.rect.2 >= ch.rect.0 + ch.rect.2
                    && bx.rect.1 + bx.rect.3 >= ch.rect.1 + ch.rect.3
                    && bx.background == C_ICE_LIGHT
            });
            if ground.is_none() {
                failures.push("no ice-light ground under the chip".to_owned());
            }
        }
        other => failures.push(format!("the title and chip: {other:?}")),
    }
    // Its parts top to bottom, a dot per line.
    let card = preset_card("2of3-heir", dating).unwrap();
    let mut order = vec![card.blurb.to_owned()];
    order.extend(card.lines.iter().map(|l| l.text.clone()));
    let ys: Vec<Option<f32>> = order
        .iter()
        .map(|t| {
            items
                .iter()
                .find(|i| inside(i) && &i.text == t)
                .map(|i| i.rect.1)
        })
        .collect();
    if ys.iter().any(Option::is_none) || ys.windows(2).any(|w| w[0] >= w[1]) {
        failures.push(format!(
            "the card's parts out of order: {order:?} at {ys:?}"
        ));
    }
    let dots: Vec<common::BoxItem> = common::boxes(app.window())
        .into_iter()
        .filter(|bx| {
            (bx.rect.2 - 8.0).abs() < 0.01
                && (bx.rect.3 - 8.0).abs() < 0.01
                && bx.rect.0 >= c.1
                && bx.rect.1 >= c.2
                && bx.rect.1 <= c.2 + c.4
        })
        .collect();
    for (line, want) in card.lines.iter().zip([C_ICE, C_HEIR]) {
        let y = items
            .iter()
            .find(|i| inside(i) && i.text == line.text)
            .map(|i| (i.rect.1, i.rect.1 + i.rect.3));
        let dot = y.and_then(|(t, bt)| {
            dots.iter()
                .find(|d| d.rect.1 >= t - 0.5 && d.rect.1 + d.rect.3 <= bt + 0.5)
        });
        if dot.is_none_or(|d| d.background != want) {
            failures.push(format!("{:?}'s dot: {dot:?}", line.text));
        }
    }
    let note = preset_card("3of5-2heirs", dating)
        .unwrap()
        .heir_note
        .unwrap();
    if !common::text_items(app.window())
        .iter()
        .any(|t| t.text == note && t.within("ShapeCard"))
    {
        failures.push("no heir-1 line on the 3-of-5 card".to_owned());
    }
    // Walk-2 PR 3 [D24-E20]: no card shows mr's description.
    for (name, _, d) in mr_codec::app::create::TEMPLATE_PRESETS {
        if common::text_items(app.window())
            .iter()
            .any(|t| t.text == d && t.within("ShapeCard"))
        {
            failures.push(format!("{name}'s card shows mr's description"));
        }
    }
    // The cards' texts are no Tab stops; no text holds "plate".
    let mut stops = Vec::new();
    app.root_element().visit_descendants(|e| {
        if e.accessible_role()
            .is_some_and(|r| common::INTERACTIVE.contains(&r))
        {
            stops.push(e.accessible_label().unwrap_or_default().to_string());
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    for t in order.iter().chain([&card.title]) {
        if t != &card.title && stops.contains(t) {
            failures.push(format!("{t:?} is a Tab stop"));
        }
    }
    let plate: Vec<String> = common::text_items(app.window())
        .into_iter()
        .filter(|t| {
            t.within("Step1")
                && t.text
                    .to_lowercase()
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|w| w == "plate" || w == "plates")
        })
        .map(|t| t.text)
        .collect();
    if !plate.is_empty() {
        failures.push(format!("step 1 says \"plate\": {plate:?}"));
    }
    // Advanced: seven cards, each -tr after its wsh form, Build my own last.
    b.invoke_set_advanced(true);
    settle(&app);
    let titles: Vec<String> = shape_cards(&app).into_iter().map(|c| c.0).collect();
    if titles.len() != 7
        || titles.last().map(String::as_str) != Some("Build my own")
        || titles.iter().position(|t| t == "Owner and heir (taproot)")
            != titles
                .iter()
                .position(|t| t == "Owner and heir")
                .map(|i| i + 1)
    {
        failures.push(format!("Advanced: {titles:?}"));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn preset_card_text_stays_clear_when_heir_conditions_wrap() {
    use slint::Model;
    let app = open_create(&script());
    let bridge = app.global::<CreateBridge>();
    bridge.invoke_set_advanced(true);
    let names: Vec<_> = bridge.get_presets().iter().map(|p| p.name).collect();
    for mode in ["Map", "Cards", "Register", "Guided"] {
        app.global::<mr_gui::ui::Theme>()
            .set_dashboard_view(mode.into());
        for width in [960.0, 1156.0, 1440.0] {
            app.window()
                .set_size(slint::LogicalSize::new(width, 2000.0));
            for name in &names {
                bridge.invoke_choose_preset(name.clone());
                settle(&app);
                let labels: Vec<_> = common::text_items(app.window())
                    .into_iter()
                    .filter(|t| t.within("ShapeCard"))
                    .collect();
                assert!(labels.iter().any(|t| t.text.starts_with("Heir 2 alone")));
                for (i, a) in labels.iter().enumerate() {
                    let (x, y, w, h) = a.rect;
                    for b in &labels[i + 1..] {
                        let (xx, yy, ww, hh) = b.rect;
                        let dx = (x + w).min(xx + ww) - x.max(xx);
                        let dy = (y + h).min(yy + hh) - y.max(yy);
                        assert!(
                            dx <= 0.5 || dy <= 0.5,
                            "{mode} at {width} with {name} selected: {:?} overlaps {:?}",
                            a.text,
                            b.text
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn create_step1_cards_per_row() {
    let sc = script();
    let app = open_create(&sc);
    let mut failures = Vec::new();
    for (w, column, per_row) in [
        (576.0, 536.0, 2usize),
        (575.0, 535.0, 1),
        (1156.0, 812.0, 3),
        (1155.0, 811.0, 2),
        (1890.0, 1546.0, 3),
    ] {
        app.window().set_size(slint::LogicalSize::new(w, 2000.0));
        settle(&app);
        // The step's content column: the page title fills it.
        let grid = ElementHandle::find_by_element_type_name(&app, "PageTitle")
            .next()
            .map(|g| g.size().width);
        if grid.is_none_or(|g| (g - column).abs() > 0.5) {
            failures.push(format!("{w}: the content column {grid:?}, not {column}"));
            continue;
        }
        let cards = shape_cards(&app);
        if cards.len() != 4 {
            failures.push(format!("{w}: {} cards, not 4", cards.len()));
            continue;
        }
        let mut rows: Vec<Vec<ShapeCardSeen>> = Vec::new();
        for c in cards {
            match rows.last_mut() {
                Some(r) if (r[0].2 - c.2).abs() < 0.5 => r.push(c),
                _ => rows.push(vec![c]),
            }
        }
        if rows[0].len() != per_row {
            failures.push(format!("{w}: {} cards a row, not {per_row}", rows[0].len()));
        }
        for (i, r) in rows.iter().enumerate() {
            let h = r.iter().map(|c| c.4).fold(0.0, f32::max);
            for (j, c) in r.iter().enumerate() {
                if (c.3 - r[0].3).abs() > 0.5 || (c.4 - h).abs() > 0.5 {
                    failures.push(format!("{w}: row {i} card {j} {}x{}", c.3, c.4));
                }
                if j > 0 && (c.1 - (r[j - 1].1 + r[j - 1].3) - 16.0).abs() > 0.5 {
                    failures.push(format!("{w}: row {i} cards {j} not 16 px apart"));
                }
            }
            if i > 0 {
                let prev = &rows[i - 1];
                let gap = r[0].2 - (prev[0].2 + prev[0].4);
                if (gap - 16.0).abs() > 0.5 {
                    failures.push(format!("{w}: rows {i} {gap} px apart"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_step1_pills_on_screen() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    let mut failures = Vec::new();
    let group = common::boxes(app.window())
        .into_iter()
        .find(|bx| bx.types.iter().any(|t| t == "PillGroup"));
    match &group {
        Some(g)
            if g.background == C_PANEL
                && (g.border_width - 1.0).abs() < 0.01
                && g.border_color == C_LINE
                && (g.radius - 12.0).abs() < 0.01 => {}
        other => failures.push(format!("the pill group: {other:?}")),
    }
    let tab = |label: &str| by_role(&app, AccessibleRole::Tab, label);
    for (label, chosen) in [("Guided", true), ("Advanced", false)] {
        let Some(t) = tab(label) else {
            failures.push(format!("no {label} tab"));
            continue;
        };
        let (p, s) = (t.absolute_position(), t.size());
        if (s.height - 44.0).abs() > 0.5 {
            failures.push(format!("{label} {} px high", s.height));
        }
        if let Some(g) = &group
            && (p.x - g.rect.0 - 4.0).abs() > 0.5
            && label == "Guided"
        {
            failures.push(format!("the group's padding: {} to {}", g.rect.0, p.x));
        }
        let fill = common::boxes(app.window()).into_iter().find(|bx| {
            bx.types.iter().any(|t| t == "Pill")
                && (bx.rect.0 - p.x).abs() < 0.5
                && (bx.rect.1 - p.y).abs() < 0.5
        });
        let text = common::text_items(app.window())
            .into_iter()
            .find(|t| t.text == label && t.within("Pill"));
        if chosen
            && (fill.as_ref().is_none_or(|f| f.background != C_FROST)
                || text.as_ref().is_none_or(|t| t.color != C_ON_FROST))
        {
            failures.push(format!("{label} chosen: {fill:?} {text:?}"));
        }
    }
    let manual = ElementHandle::find_by_accessible_label(&app, "Manual")
        .find(|e| e.accessible_role() == Some(AccessibleRole::Tab));
    match manual {
        Some(m)
            if (m.computed_opacity() - 0.5).abs() < 0.01
                && m.accessible_enabled() == Some(false) =>
        {
            let reason = common::text_items(app.window())
                .into_iter()
                .find(|t| t.text == create::MANUAL_REASON && !t.within("Pill"));
            match (reason, &group) {
                (Some(r), Some(g))
                    if r.rect.1 >= g.rect.1 + g.rect.3
                        && r.family.as_deref() == Some("IBM Plex Sans")
                        && r.size == Some(14.0) => {}
                (r, _) => failures.push(format!("Manual's reason: {r:?}")),
            }
        }
        other => failures.push(format!(
            "Manual: {:?}",
            other.map(|m| (m.computed_opacity(), m.accessible_enabled()))
        )),
    }
    b.invoke_set_advanced(true);
    settle(&app);
    for label in ["none", "classic"] {
        let Some(t) = tab(label) else {
            failures.push(format!("no slot-table pill {label}"));
            continue;
        };
        let p = t.absolute_position();
        let fill = common::boxes(app.window()).into_iter().find(|bx| {
            bx.types.iter().any(|t| t == "Pill")
                && (bx.rect.0 - p.x).abs() < 0.5
                && (bx.rect.1 - p.y).abs() < 0.5
        });
        let at_rest = label == "classic";
        if at_rest
            && fill.as_ref().is_none_or(|f| {
                f.background != C_PANEL
                    || (f.border_width - 1.0).abs() > 0.01
                    || f.border_color != C_CONTROL_EDGE
            })
        {
            failures.push(format!("slot-table pill {label} at rest: {fill:?}"));
        }
        if !at_rest && fill.as_ref().is_none_or(|f| f.background != C_FROST) {
            failures.push(format!("slot-table pill {label} chosen: {fill:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ---- Walk-2 PR 2, S7: step 2's page (D24-E23) ---------------------------------

/// An element's rect: x, y, width, height.
fn rect(e: &ElementHandle) -> (f32, f32, f32, f32) {
    let (p, s) = (e.absolute_position(), e.size());
    (p.x, p.y, s.width, s.height)
}

/// Whether `inner` lies inside `outer` (0.5 px).
fn within(inner: (f32, f32, f32, f32), outer: (f32, f32, f32, f32)) -> bool {
    inner.0 >= outer.0 - 0.5
        && inner.1 >= outer.1 - 0.5
        && inner.0 + inner.2 <= outer.0 + outer.2 + 0.5
        && inner.1 + inner.3 <= outer.1 + outer.3 + 0.5
}

/// The elements of type `ty`, in reading order.
fn of_type(app: &AppWindow, ty: &str) -> Vec<ElementHandle> {
    let mut v: Vec<ElementHandle> = ElementHandle::find_by_element_type_name(app, ty).collect();
    v.sort_by(|a, b| a.absolute_position().y.total_cmp(&b.absolute_position().y));
    v
}

// ---- Walk-2 PR 2, S8: steps 3 and 4's pages (D24-E24, D24-E25) -----------------

// ---- Walk-2 PR 3, S6: step 1's and step 3's screens (D24-E20, D24-E29) --------

const C_MUTED: slint::Color = slint::Color::from_rgb_u8(0xB7, 0xCB, 0xE4);

/// The text items showing `text`, not inside a text input.
fn plain_texts(app: &AppWindow, text: &str) -> Vec<common::TextItem> {
    common::text_items(app.window())
        .into_iter()
        .filter(|t| t.text == text && t.color.alpha() > 0)
        .collect()
}

/// Whether `t` is Plex Sans 14 px in `text-muted`.
fn muted_14(t: &common::TextItem) -> bool {
    t.family.as_deref() == Some("IBM Plex Sans") && t.size == Some(14.0) && t.color == C_MUTED
}

/// The buttons labelled `label`.
fn buttons(app: &AppWindow, label: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label)
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .collect()
}

#[test]
fn create_step1_details_on_screen() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    let calls = sc.calls().len();
    let mut failures = Vec::new();
    let guided = create::CreateModel::new().step1_details();
    let mut adv = create::CreateModel::new();
    adv.set_level(create::Level::Advanced);
    let advanced = adv.step1_details();
    assert_eq!(guided.len(), 4);
    let show = buttons(&app, "Show details");
    assert_eq!(show.len(), 1, "one \"Show details\" on step 1");
    assert_eq!(show[0].accessible_expandable(), Some(true));
    assert_eq!(show[0].accessible_expanded(), Some(false));
    if !plain_texts(
        &app,
        "owner-heir: the owner spends any time, the heir after the epoch deadline",
    )
    .is_empty()
    {
        failures.push("a details line shown while closed".to_owned());
    }
    show[0].invoke_accessible_default_action();
    settle(&app);
    let hide = buttons(&app, "Hide details");
    assert_eq!(hide.len(), 1, "pressed: \"Hide details\"");
    assert_eq!(hide[0].accessible_expanded(), Some(true));
    let shown = |app: &AppWindow, want: &[String], failures: &mut Vec<String>| -> Vec<f32> {
        let mut ys = Vec::new();
        for l in want {
            let found = plain_texts(app, l);
            match found.iter().find(|t| !t.input) {
                Some(t) => {
                    if !muted_14(t) {
                        failures.push(format!("{l:?}: {t:?}"));
                    }
                    ys.push(t.rect.1);
                }
                None => failures.push(format!("{l:?} not shown")),
            }
            if found.iter().any(|t| t.input) {
                failures.push(format!("{l:?} held by a text input"));
            }
        }
        if ys.windows(2).any(|w| w[0] >= w[1]) {
            failures.push(format!("the lines out of order: {ys:?}"));
        }
        ys
    };
    let ys = shown(&app, &guided, &mut failures);
    if guided[3]
        != "Heir 1's wait is 65,535 blocks (`older(65535)`): \"65,535 blocks (409 to 501 days)\" as Refugium Wallet writes it, \
            rounded down, and \"about 410 days\" as mr writes it; at 9 minutes per block it is \
            409.6 days."
    {
        failures.push(format!("heir 1's sentence: {:?}", guided[3]));
    }
    let cards_bottom = of_type(&app, "ShapeCard")
        .iter()
        .map(|e| e.absolute_position().y + e.size().height)
        .fold(0.0f32, f32::max);
    if ys.first().is_none_or(|y| *y < cards_bottom) {
        failures.push(format!(
            "the first line at {:?}, not below the cards ({cards_bottom})",
            ys.first()
        ));
    }
    // Advanced: seven lines, under the slot table's pills.
    b.invoke_set_advanced(true);
    settle(&app);
    let ys = shown(&app, &advanced, &mut failures);
    let pills_bottom = of_type(&app, "Pill")
        .iter()
        .filter(|e| {
            e.accessible_label()
                .is_some_and(|l| l == "none" || l == "classic")
        })
        .map(|e| e.absolute_position().y + e.size().height)
        .fold(0.0f32, f32::max);
    if ys.first().is_none_or(|y| *y < pills_bottom) {
        failures.push(format!(
            "Advanced: the first line at {:?}, not below the slot pills ({pills_bottom})",
            ys.first()
        ));
    }
    // Pressed again: no line.
    press(&app, "Hide details");
    settle(&app);
    if advanced.iter().any(|l| !plain_texts(&app, l).is_empty()) {
        failures.push("closed: a line still shown".to_owned());
    }
    // Opened, then steps 2 and 1 opened again: still open.
    press(&app, "Show details");
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    settle(&app);
    assert!(b.invoke_open_step(1));
    settle(&app);
    if buttons(&app, "Hide details").len() != 1 {
        failures.push("not open after steps 2 and 1".to_owned());
    }
    assert_eq!(
        app.global::<RoundBridge>().get_mr_running(),
        0,
        "an mr call"
    );
    assert_eq!(sc.calls().len(), calls, "a Core call by a press");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ---- Walk-2 PR 3, S7: step 4 before Mint (D24-E25, D24-E26) -----------------

// ---- S4 close (FIX_w14s2_s4_close): Create's wall clock, `CreateHandle::set_clock` ----------

// ---- Preset multi-role, G7: the mr-gui bridge and Slint ----

/// Whether the one visible focus ring surrounds the first element with this
/// role and label (a ring sits 4 px outside its control).
fn ring_on(app: &AppWindow, role: AccessibleRole, label: &str) -> bool {
    let rings = common::focus_rings(app);
    let Some(e) = by_role(app, role, label) else {
        return false;
    };
    let r = rect(&e);
    rings.len() == 1 && within(r, rings[0]) && rings[0].2 - r.2 < 16.0 && rings[0].3 - r.3 < 16.0
}

/// Tab until the focus ring is on the element, at most 300 times.
fn tab_to(app: &AppWindow, role: AccessibleRole, label: &str) {
    for _ in 0..300 {
        common::tab(app.window());
        if ring_on(app, role, label) {
            return;
        }
    }
    panic!("Tab never reached {label:?}");
}

/// Kill row (`s4-mut-gui-focus-survivors`, `sync_people`): Build my own's
/// step 2 keeps a row's widgets across a redraw, so a Space on a role tick
/// leaves the focus on that tick.
#[test]
fn pmp_gui_sync_people_identity() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset(create::menu::BMO_CARD.into());
    assert!(b.invoke_open_step(2));
    let id = b.invoke_add_person();
    settle(&app);
    tab_to(&app, AccessibleRole::Checkbox, "Heir");
    common::press(app.window(), " ");
    settle(&app);
    let heir = by_role(&app, AccessibleRole::Checkbox, "Heir").unwrap();
    assert_eq!(heir.accessible_checked(), Some(true), "Space ticked Heir");
    assert!(
        ring_on(&app, AccessibleRole::Checkbox, "Heir"),
        "the focus left the Heir tick of person {id} after the redraw"
    );
}

/// Kill row (`s4-mut-gui-focus-survivors`, `sync_bands`): step 3's path
/// editor keeps its parts' pills across a redraw, so a Space on the Days
/// pill leaves the focus on it.
#[test]
fn pmp_gui_sync_bands_identity() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset(create::menu::BMO_CARD.into());
    assert!(b.invoke_open_step(2));
    let hid = b.invoke_add_person();
    b.invoke_tick_role(hid, 2, true);
    assert!(b.invoke_open_step(3));
    b.invoke_press_offer(1);
    settle(&app);
    // The M1 path has a wait: open its editor, where "Waits counted in"
    // draws the Blocks and Days pills.
    let mut edit = None;
    app.root_element().visit_descendants(|e| {
        if edit.is_none()
            && e.accessible_role() == Some(AccessibleRole::Button)
            && e.accessible_label()
                .is_some_and(|l| l.starts_with("Edit spending path 1 of "))
        {
            edit = Some(e);
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    edit.expect("an Edit button")
        .invoke_accessible_default_action();
    settle(&app);
    tab_to(&app, AccessibleRole::Tab, "Days");
    common::press(app.window(), " ");
    settle(&app);
    let days = by_role(&app, AccessibleRole::Tab, "Days").unwrap();
    assert_eq!(
        days.accessible_item_selected(),
        Some(true),
        "Space chose Days"
    );
    assert!(
        ring_on(&app, AccessibleRole::Tab, "Days"),
        "the focus left the Days pill after the redraw"
    );
}

/// Survivor `rows` (create_round.rs): each set a row shows carries the
/// bridge index of its own role, and its ticked letters (SPEC §PM-1: one
/// set per ticked seat-holding role, in the order Creator, Co-signer, Heir).
#[test]
fn survivor_row_sets_carry_their_role_index() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    common::bare_preset(&b, "2of3-heir");
    b.invoke_choose_slot("none".into());
    assert!(b.invoke_open_step(2));
    let bob = b.invoke_add_participant();
    b.invoke_tick_row_role(bob, common::role_index("cosigner"), true);
    b.invoke_tick_row_role(bob, common::role_index("heir"), true);
    b.invoke_toggle_row_letter(bob, common::role_index("cosigner"), "M".into());
    b.invoke_toggle_row_letter(bob, common::role_index("heir"), "G".into());
    let row = slint::Model::iter(&b.get_rows())
        .find(|r| r.id == bob)
        .unwrap();
    let got: Vec<(i32, Vec<String>)> = slint::Model::iter(&row.sets)
        .map(|s| {
            (
                s.role,
                slint::Model::iter(&s.letters)
                    .filter(|l| l.on)
                    .map(|l| l.letter.to_string())
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            (common::role_index("cosigner"), vec!["M".to_owned()]),
            (common::role_index("heir"), vec!["G".to_owned()]),
        ]
    );
}

/// Every button's (label, y) and the focus rings: what Page keys would move.
type Rect = (f32, f32, f32, f32);

fn paging_signature(app: &AppWindow) -> (Vec<(String, f32)>, Vec<Rect>) {
    let mut b: Vec<(String, f32)> = common::dump(app)
        .into_iter()
        .filter(|n| n.role == AccessibleRole::Button)
        .map(|n| (n.label, n.y))
        .collect();
    b.sort_by(|a, c| a.0.cmp(&c.0).then(a.1.total_cmp(&c.1)));
    (b, common::focus_rings(app))
}

fn dialog_key(app: &AppWindow, k: slint::platform::Key) {
    use slint::platform::WindowEvent;
    app.window()
        .dispatch_event(WindowEvent::KeyPressed { text: k.into() });
    app.window()
        .dispatch_event(WindowEvent::KeyReleased { text: k.into() });
    std::thread::sleep(Duration::from_millis(16));
    slint::quit_event_loop().unwrap();
    slint::run_event_loop_until_quit().unwrap();
}

/// SL-E36: with Create's save dialog open, Page Down, Page Up, Home and End
/// leave the page under it where it is and the focus ring where it is.
#[test]
fn page_keys_stay_in_create_save_dialog() {
    let app = open_create(&script());
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 400.0));
    app.global::<CreateBridge>().set_save_open(true);
    for _ in 0..3 {
        std::thread::sleep(Duration::from_millis(16));
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
    }
    let before = paging_signature(&app);
    for k in [
        slint::platform::Key::PageDown,
        slint::platform::Key::PageUp,
        slint::platform::Key::End,
        slint::platform::Key::Home,
    ] {
        dialog_key(&app, k);
        assert_eq!(
            paging_signature(&app),
            before,
            "SL-E36: {k:?} in Create's save dialog pages nothing under it and keeps its focus"
        );
    }
}

// ---- H-14: the Mint button reads Minted until a change needs a new Mint -----------

/// The visible step-rail tabs ("Step N, ..."), top to bottom, as (y, height).
fn rail_tabs(app: &AppWindow) -> Vec<(f32, f32)> {
    let mut v: Vec<(f32, f32)> = common::dump(app)
        .into_iter()
        .filter(|n| {
            (n.role == AccessibleRole::Tab || n.role == AccessibleRole::Text)
                && n.label.starts_with("Step ")
        })
        .map(|n| (n.y, n.h))
        .collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}

/// Canvas C3d item 1 (G5-N9): the Create step rail is a compact list (board
/// pitch about 33 px), not items stretched over the window height.
#[test]
fn c3d_item1_g5_n9_create_rail_compact() {
    let sc = script();
    let app = open_create(&sc);
    let tabs = rail_tabs(&app);
    assert!(tabs.len() >= 5, "rail tabs seen: {}", tabs.len());
    for w in tabs.windows(2) {
        let pitch = w[1].0 - w[0].0;
        assert!(pitch < 60.0, "rail pitch {pitch} px is stretched");
    }
    for (_, h) in &tabs {
        assert!(*h < 60.0, "rail item {h} px tall is stretched");
    }
}

// ---- RW-1 group E: SH-5 ----------------------------------------------------------

/// Pw14 (SH-5): once the Refugium is saved, the sitting page's note names the saved file.
#[test]
fn approve_note_names_the_saved_file() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    assert_eq!(b.get_approve_note().as_str(), "", "no file, no note");
    let dir = std::env::temp_dir().join(format!("pw14-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let sl = app.global::<mr_gui::ui::SaveLoadBridge>();
    sl.invoke_header_save();
    sl.set_save_to(dir.join("pw14.refugium").display().to_string().into());
    sl.set_save_password("correct horse".into());
    sl.set_save_again("correct horse".into());
    sl.invoke_save_press();
    let until = Instant::now() + Duration::from_secs(60);
    while sl.get_save_open() && Instant::now() < until {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!sl.get_save_open(), "{}", sl.get_save_message());
    let _ = dir;
    assert_eq!(
        b.get_approve_note().as_str(),
        create::approve_saved_note("pw14.refugium"),
    );
    assert!(b.get_approve_note().contains("This approval is saved in pw14.refugium. After the sitting, open that file: it finds the result by itself."));
}
