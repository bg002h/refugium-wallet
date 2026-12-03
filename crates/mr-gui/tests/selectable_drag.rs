//! Walk-2 PR 1, S5a (D24-E30; framework addendum §3 row "§5.5 keyboard
//! operation"): selecting a block with the mouse and the keyboard, on a page
//! that still pans on a drag. Its own binary on mock time
//! (`init_no_event_loop`): the drag rows need `Flickable`'s 500 ms
//! threshold (`i-slint-core` `items/flickable.rs` L382-386).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::path::{Path, PathBuf};
use std::time::Duration;

use i_slint_backend_testing::{ElementHandle, mock_elapsed_time};
use i_slint_core::platform::Clipboard as Which;
use mr_gui::ui::SelectableHarness;
use slint::ComponentHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};

fn harness(tall: bool) -> SelectableHarness {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_no_event_loop);
    let h = SelectableHarness::new().unwrap();
    h.window().set_size(slint::LogicalSize::new(600.0, 400.0));
    h.set_tall(tall);
    h.show().unwrap();
    h
}

/// The first SelectableText's read-only text input.
fn block(h: &SelectableHarness) -> ElementHandle {
    ElementHandle::find_by_element_type_name(h, "SelectableText")
        .next()
        .expect("a SelectableText")
        .query_descendants()
        .match_type_name("TextInput")
        .find_first()
        .expect("its TextInput")
}

fn centre(e: &ElementHandle) -> slint::LogicalPosition {
    let (p, s) = (e.absolute_position(), e.size());
    slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0)
}

fn ev(h: &SelectableHarness, e: WindowEvent) {
    h.window().dispatch_event(e);
}

fn press_at(h: &SelectableHarness, position: slint::LogicalPosition) {
    ev(h, WindowEvent::PointerMoved { position });
    ev(
        h,
        WindowEvent::PointerPressed {
            position,
            button: PointerEventButton::Left,
        },
    );
}

fn release_at(h: &SelectableHarness, position: slint::LogicalPosition) {
    ev(
        h,
        WindowEvent::PointerReleased {
            position,
            button: PointerEventButton::Left,
        },
    );
}

/// A move 40 px up from `from`, in 4 px steps.
fn move_up(h: &SelectableHarness, from: slint::LogicalPosition) -> slint::LogicalPosition {
    let mut at = from;
    for _ in 0..10 {
        at = slint::LogicalPosition::new(at.x, at.y - 4.0);
        ev(h, WindowEvent::PointerMoved { position: at });
    }
    at
}

#[test]
fn selectable_text_quick_drag_pans() {
    let h = harness(true);
    let c = centre(&block(&h));
    let y0 = h.get_page_y();
    press_at(&h, c);
    mock_elapsed_time(Duration::from_millis(50));
    let to = move_up(&h, c);
    release_at(&h, to);
    mock_elapsed_time(Duration::from_millis(50));
    assert_ne!(h.get_page_y(), y0, "the page pans");
    assert_eq!(h.get_anchor(), h.get_cursor(), "nothing is selected");
}

#[test]
fn selectable_text_held_drag_selects() {
    let h = harness(true);
    let c = centre(&block(&h));
    let y0 = h.get_page_y();
    press_at(&h, c);
    mock_elapsed_time(Duration::from_millis(600));
    let to = move_up(&h, c);
    release_at(&h, to);
    assert_eq!(h.get_page_y(), y0, "the page stays");
    assert_ne!(h.get_anchor(), h.get_cursor(), "the drag selects");
}

#[test]
fn selectable_text_drag_selects_on_still_page() {
    let h = harness(false);
    let c = centre(&block(&h));
    press_at(&h, c);
    mock_elapsed_time(Duration::from_millis(50));
    let to = move_up(&h, c);
    release_at(&h, to);
    assert_ne!(h.get_anchor(), h.get_cursor(), "the drag selects at once");
}

fn click(h: &SelectableHarness, at: slint::LogicalPosition) {
    press_at(h, at);
    release_at(h, at);
}

#[test]
fn selectable_text_click_word_and_paragraph() {
    let h = harness(false);
    h.set_value("alpha beta\ngamma".into());
    let b = block(&h);
    let (p, s) = (b.absolute_position(), b.size());
    // Find a point inside "beta" (bytes 6 to 10) on the first line by
    // single clicks: the cursor tells where each lands.
    let y = p.y + 4.0;
    let mut inside = None;
    let mut x = p.x + 1.0;
    while x < p.x + s.width {
        click(&h, slint::LogicalPosition::new(x, y));
        mock_elapsed_time(Duration::from_millis(1000));
        let c = h.get_cursor();
        if (7..=9).contains(&c) {
            inside = Some(x);
            break;
        }
        x += 2.0;
    }
    let at = slint::LogicalPosition::new(inside.expect("a point inside \"beta\""), y);
    let selected = |h: &SelectableHarness| {
        let (a, c) = (h.get_anchor() as usize, h.get_cursor() as usize);
        "alpha beta\ngamma"[a.min(c)..a.max(c)].to_owned()
    };
    click(&h, at);
    click(&h, at);
    assert_eq!(selected(&h), "beta", "a double click selects the word");
    click(&h, at);
    assert_eq!(
        selected(&h),
        "alpha beta",
        "a triple click selects the paragraph"
    );
}

fn with_platform<R>(f: impl FnOnce(&dyn slint::platform::Platform) -> R) -> R {
    i_slint_core::context::with_global_context(
        || Err(slint::PlatformError::NoPlatform),
        |ctx| f(ctx.platform()),
    )
    .unwrap()
}

fn chord(h: &SelectableHarness, letter: &str) {
    ev(
        h,
        WindowEvent::KeyPressed {
            text: Key::Control.into(),
        },
    );
    ev(
        h,
        WindowEvent::KeyPressed {
            text: letter.into(),
        },
    );
    ev(
        h,
        WindowEvent::KeyReleased {
            text: letter.into(),
        },
    );
    ev(
        h,
        WindowEvent::KeyReleased {
            text: Key::Control.into(),
        },
    );
}

/// Whether the button `label` shows its focus ring.
fn button_focused(h: &SelectableHarness, label: &str) -> bool {
    ElementHandle::find_by_accessible_label(h, label)
        .next()
        .unwrap_or_else(|| panic!("no {label}"))
        .query_descendants()
        .match_type_name("FocusRing")
        .find_first()
        .is_some()
}

/// Whether the first SelectableText shows its focus ring.
fn block_focused(h: &SelectableHarness) -> bool {
    ElementHandle::find_by_element_type_name(h, "SelectableText")
        .next()
        .unwrap()
        .query_descendants()
        .match_type_name("FocusRing")
        .find_first()
        .is_some()
}

/// Tab until the first SelectableText has the focus.
fn tab_to_block(h: &SelectableHarness) {
    for _ in 0..6 {
        common::tab(h.window());
        if block_focused(h) {
            return;
        }
    }
    panic!("Tab does not reach the block");
}

#[test]
fn selectable_text_keyboard_select_all_copy() {
    let h = harness(false);
    h.set_value("alpha beta\ngamma".into());
    tab_to_block(&h);
    chord(&h, "a");
    chord(&h, "c");
    assert_eq!(
        with_platform(|p| p.clipboard_text(Which::DefaultClipboard)).as_deref(),
        Some("alpha beta\ngamma"),
        "both lines on the clipboard"
    );
}

#[test]
fn selectable_text_wheel_scrolls_page() {
    let h = harness(true);
    let c = centre(&block(&h));
    let y0 = h.get_page_y();
    ev(
        &h,
        WindowEvent::PointerScrolled {
            position: c,
            delta_x: 0.0,
            delta_y: -40.0,
        },
    );
    let over_block = h.get_page_y() - y0;
    let y1 = h.get_page_y();
    ev(
        &h,
        WindowEvent::PointerScrolled {
            position: slint::LogicalPosition::new(5.0, c.y),
            delta_x: 0.0,
            delta_y: -40.0,
        },
    );
    let beside = h.get_page_y() - y1;
    assert_ne!(over_block, 0.0, "the wheel over the block scrolls the page");
    assert_eq!(over_block, beside, "as anywhere else");
}

/// `.slint` files under `ui/`, every folder.
fn slint_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            slint_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "slint") {
            out.push(p);
        }
    }
}

/// The `.slint` files under `ui/` that hold `needle`.
fn sources_holding(needle: &str) -> Vec<String> {
    let mut files = Vec::new();
    slint_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("ui"),
        &mut files,
    );
    files
        .into_iter()
        .filter(|f| std::fs::read_to_string(f).unwrap().contains(needle))
        .map(|f| f.display().to_string())
        .collect()
}

#[test]
fn selectable_text_shift_arrow_selects() {
    let h = harness(false);
    h.set_value("alpha beta".into());
    tab_to_block(&h);
    assert_eq!(
        (h.get_anchor(), h.get_cursor()),
        (0, 0),
        "Tab selects nothing"
    );
    for _ in 0..2 {
        ev(
            &h,
            WindowEvent::KeyPressed {
                text: Key::Shift.into(),
            },
        );
        ev(
            &h,
            WindowEvent::KeyPressed {
                text: Key::RightArrow.into(),
            },
        );
        ev(
            &h,
            WindowEvent::KeyReleased {
                text: Key::RightArrow.into(),
            },
        );
        ev(
            &h,
            WindowEvent::KeyReleased {
                text: Key::Shift.into(),
            },
        );
    }
    assert_eq!(
        (h.get_anchor(), h.get_cursor()),
        (0, 2),
        "Shift and the arrow keys select"
    );
    assert_eq!(
        sources_holding("text-cursor-width"),
        Vec::<String>::new(),
        "nothing hides the cursor"
    );
}

#[test]
fn selectable_text_tab_leaves_block() {
    let h = harness(false);
    tab_to_block(&h);
    common::tab(h.window());
    assert!(
        button_focused(&h, "After"),
        "Tab from the block: the next button"
    );
    tab_to_block(&h);
    common::press(h.window(), Key::Backtab);
    assert!(
        button_focused(&h, "Before"),
        "Shift+Tab from the block: the one before"
    );
}

#[test]
fn only_wallet_reordering_changes_mouse_drag_pan() {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/round/balance.slint");
    assert!(
        std::fs::read_to_string(&page)
            .unwrap()
            .contains("mouse-drag-pan-enabled: !GridBridge.shown || Theme.map;")
    );
    assert_eq!(
        sources_holding("mouse-drag-pan-enabled"),
        vec![page.display().to_string()]
    );
}

/// One key press and release, with `held` modifier keys down around it.
fn key(h: &SelectableHarness, k: Key, held: &[Key]) {
    for m in held {
        ev(h, WindowEvent::KeyPressed { text: (*m).into() });
    }
    ev(h, WindowEvent::KeyPressed { text: k.into() });
    ev(h, WindowEvent::KeyReleased { text: k.into() });
    for m in held.iter().rev() {
        ev(h, WindowEvent::KeyReleased { text: (*m).into() });
    }
}

/// R5 (architect-keyboard-scroll.md, W3a-E1): the harness's page, 400 px
/// high over 2000 px of content, pages on Page Down, End and Home from a
/// focused button; a page is its height less 40 px.
#[test]
fn harness_page_keys() {
    let h = harness(true);
    common::tab(h.window());
    key(&h, Key::PageDown, &[]);
    assert_eq!(h.get_page_y(), -360.0, "Page Down pages");
    key(&h, Key::End, &[]);
    assert_eq!(h.get_page_y(), -1600.0, "End pages to the end");
    key(&h, Key::Home, &[]);
    assert_eq!(h.get_page_y(), 0.0, "Home pages to the top");
}

/// R6 (guard): in a selectable block Home and End move the text cursor and
/// the page stays where it is; Ctrl+End goes to the text's end.
#[test]
fn harness_home_end_move_the_cursor() {
    let h = harness(true);
    h.set_value("alpha beta\ngamma".into());
    tab_to_block(&h);
    key(&h, Key::End, &[]);
    assert_eq!((h.get_cursor(), h.get_page_y()), (10, 0.0), "End: line end");
    key(&h, Key::End, &[Key::Control]);
    assert_eq!(h.get_cursor(), 16, "Ctrl+End: the text's end");
    key(&h, Key::Home, &[]);
    assert_eq!(
        (h.get_cursor(), h.get_page_y()),
        (11, 0.0),
        "Home: line start"
    );
}
