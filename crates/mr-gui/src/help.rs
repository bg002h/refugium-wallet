#![deny(clippy::unwrap_used, clippy::expect_used)]
//! The explainer, the definitions and Settings (Create 6-9 spec C9-9 to C9-11): the texts on
//! `HelpBridge`, the switch kept in `app-settings`, the explainer's first show and its way back
//! from the pages it opens. The rules are `app_settings`'s and the texts are refugium-view's;
//! this module forwards.

use std::cell::Cell;

use refugium_view::route::Route;
use refugium_view::texts;
use slint::{ComponentHandle, Model};

use crate::app_settings;
use crate::ui::{self, AppWindow, HelpBridge, ShellBridge};

thread_local! {
    /// The explainer opened a page: its Close and Esc bring the explainer back (C9-9 item 5).
    static RETURN: Cell<bool> = const { Cell::new(false) };
}

fn grid_text(id: &str) -> slint::SharedString {
    refugium_view::dashboard::grid::texts::t(id).into()
}

fn apply_palette(theme: &ui::Theme<'_>, name: &str) -> bool {
    let Some((index, palette)) = theme
        .get_palettes()
        .iter()
        .enumerate()
        .find(|(_, p)| p.name == name)
    else {
        return false;
    };
    theme.set_paper(palette.light);
    theme.set_palette_index(index as i32);
    true
}

pub(crate) fn load_appearance(theme: &ui::Theme<'_>) {
    let (view, _) = app_settings::appearance();
    theme.set_designs(crate::designs::choices());
    theme.set_dashboard_view(view.into());
    apply_palette(theme, &app_settings::palette());
}

/// Set the texts and the stored switch, and take the bridge's callbacks.
pub fn install(app: &AppWindow) {
    let b = app.global::<HelpBridge>();
    let theme = app.global::<ui::Theme>();
    load_appearance(&theme);
    let weak = app.as_weak();
    theme.on_choose_view(move |view| {
        if crate::designs::known(&view)
            && let Some(app) = weak.upgrade()
        {
            app_settings::set_dashboard_view(&view);
            let theme = app.global::<ui::Theme>();
            if theme.get_dashboard_view() != view {
                theme.set_dashboard_view(view);
                crate::grid_round::render(&app);
            }
        }
    });
    let weak = app.as_weak();
    theme.on_choose_palette(move |name| {
        if let Some(app) = weak.upgrade()
            && apply_palette(&app.global::<ui::Theme>(), &name)
        {
            app_settings::set_palette(&name);
        }
    });
    let weak = app.as_weak();
    theme.on_choose_paper(move |paper| {
        if let Some(app) = weak.upgrade() {
            app.global::<ui::Theme>()
                .invoke_choose_palette(if paper { "Paper" } else { "Midnight" }.into());
        }
    });
    b.set_definitions(app_settings::definitions());
    b.set_explainer_title(texts::HOW_REFUGIUM_WORKS.into());
    b.set_explainer_close(texts::EXPLAINER_CLOSE.into());
    let strs = |v: &[&str]| -> slint::ModelRc<slint::SharedString> {
        slint::ModelRc::new(slint::VecModel::from(
            v.iter().map(|s| (*s).into()).collect::<Vec<_>>(),
        ))
    };
    b.set_intro_titles(strs(&[
        texts::INTRO_1_TITLE,
        texts::INTRO_2_TITLE,
        texts::INTRO_3_TITLE,
    ]));
    b.set_intro_texts(strs(&[
        texts::INTRO_1_TEXT,
        texts::INTRO_2_TEXT,
        texts::INTRO_3_TEXT,
    ]));
    b.set_intro_drawings(strs(&[
        texts::INTRO_1_DRAWING,
        texts::INTRO_2_DRAWING,
        texts::INTRO_3_DRAWING,
    ]));
    b.set_entry_finding(texts::FINDING_YOUR_WAY.into());
    b.set_entry_manual(texts::RECOVERY_MANUAL.into());
    b.set_entry_glossary(texts::GLOSSARY.into());
    b.set_explainer_line(texts::EXPLAINER_LINE.into());
    b.set_hd_eyebrow(texts::HD_EYEBROW.into());
    b.set_hd_word(texts::HD_WORD.into());
    b.set_hd_text(grid_text("T-GR-60"));
    b.set_hd_more_text(grid_text("T-GR-61"));
    b.set_hd_more(grid_text("T-GR-62"));
    b.set_hd_less(grid_text("T-GR-63"));
    b.set_hd_source(grid_text("T-GR-64"));
    b.set_hd_link(grid_text("T-GR-65"));
    b.set_settings_kicker(texts::SETTINGS_KICKER.into());
    b.set_settings_title(texts::SETTINGS_TITLE.into());
    b.set_help_heading(texts::HELP_HEADING.into());
    b.set_help_switch(texts::HELP_SWITCH.into());
    b.set_help_switch_desc(texts::HELP_SWITCH_DESC.into());
    b.set_help_kept(texts::HELP_KEPT.into());
    b.set_state_on(texts::STATE_ON.into());
    b.set_state_off(texts::STATE_OFF.into());
    b.set_row_manual(texts::ROW_MANUAL.into());
    b.set_row_glossary(texts::ROW_GLOSSARY.into());
    b.set_off_title(texts::OFF_TITLE.into());
    b.set_off_body(texts::OFF_BODY.into());
    b.set_off_how(texts::OFF_HOW.into());
    b.set_off_step_1(texts::OFF_STEP_1.into());
    b.set_off_step_2(texts::OFF_STEP_2.into());
    b.set_off_turn_back_on(texts::OFF_TURN_BACK_ON.into());
    b.set_off_keep_off(texts::OFF_KEEP_OFF.into());

    // The switch: each time it goes from On to Off the off modal opens at once; turning On
    // shows nothing (C9-10 item 6).
    let w = app.as_weak();
    b.on_set_definitions(move |on| {
        let Some(app) = w.upgrade() else { return };
        let b = app.global::<HelpBridge>();
        let was = b.get_definitions();
        app_settings::set_definitions(on);
        b.set_definitions(on);
        if was && !on {
            b.invoke_close_card();
            b.set_off_open(true);
        }
    });
    let w = app.as_weak();
    b.on_turn_back_on(move || {
        let Some(app) = w.upgrade() else { return };
        app_settings::set_definitions(true);
        app.global::<HelpBridge>().set_definitions(true);
    });
    // The card's link T-GR-65: Settings, with the keyboard focus on the switch.
    let w = app.as_weak();
    b.on_open_settings(move || {
        let Some(app) = w.upgrade() else { return };
        app.global::<HelpBridge>().set_focus_switch(true);
        app.global::<ShellBridge>()
            .invoke_navigate(ui::Route::RailSettings);
    });
    // The explainer's three buttons open their pages and the explainer comes back after them.
    let w = app.as_weak();
    b.on_explainer_entry(move |name| {
        let Some(app) = w.upgrade() else { return };
        let to = if name == texts::FINDING_YOUR_WAY {
            ui::Route::FindingYourWay
        } else if name == texts::RECOVERY_MANUAL {
            ui::Route::ManualPage
        } else {
            ui::Route::GlossaryPage
        };
        RETURN.with(|r| r.set(true));
        app.global::<ShellBridge>().invoke_navigate(to);
    });
}

/// A navigation to `to`: the way back to the explainer holds only for its own three pages.
pub fn navigated(to: Route) {
    if !matches!(
        to,
        Route::FindingYourWay | Route::ManualPage | Route::GlossaryPage
    ) {
        RETURN.with(|r| r.set(false));
    }
}

/// Close or Esc moved from `from` to `to`: returning to the screen that opened the explainer
/// also restores its dialog, including when it was opened from Start.
pub fn page_closed(app: &AppWindow, from: Route, to: Route) {
    if matches!(to, Route::Dashboard | Route::Start)
        && RETURN.with(|r| r.replace(false))
        && matches!(
            from,
            Route::FindingYourWay | Route::ManualPage | Route::GlossaryPage
        )
    {
        app.global::<HelpBridge>().set_explainer_open(true);
    }
}

/// The app launched: when `test_hooks::intro_auto()` holds, the intro is started (see
/// [`start_opened`]).
pub fn launch(app: &AppWindow) {
    if crate::test_hooks::intro_auto() {
        start_opened(app);
    }
}

/// The app launched on Start: the first time on this computer the three-panel intro shows by
/// itself, at step 1, and is recorded as shown when it opens. It is kept in `app-settings`,
/// never in a `.refugium` file.
pub fn start_opened(app: &AppWindow) {
    if app_settings::intro_seen() {
        return;
    }
    app_settings::mark_intro_seen();
    let b = app.global::<HelpBridge>();
    b.set_explainer_header(false);
    b.set_explainer_start(false);
    b.set_explainer_open(true);
}
