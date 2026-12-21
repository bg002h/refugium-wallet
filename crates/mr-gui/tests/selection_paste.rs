//! Walk-2 PR 1, S5a (D24-E30, build impact 8): a selectable block keeps its
//! value through a middle-click. Slint 1.18.1's read-only `TextInput` pastes
//! the selection clipboard on a middle-button press (`i-slint-core`
//! `items/text.rs` L954-968). The testing backend has no selection
//! clipboard (`i-slint-backend-testing` `testing_backend.rs` L238-250), so
//! this binary sets its own platform: a `MinimalSoftwareWindow` whose
//! selection clipboard holds `EVIL`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use i_slint_core::platform::Clipboard as Which;
use mr_gui::ui::SelectableHarness;
use slint::ComponentHandle;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, PointerEventButton, WindowAdapter, WindowEvent};

struct EvilPlatform {
    window: Rc<MinimalSoftwareWindow>,
}

impl Platform for EvilPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.window.clone())
    }

    fn clipboard_text(&self, clipboard: Which) -> Option<String> {
        (clipboard == Which::SelectionClipboard).then(|| "EVIL".to_owned())
    }
}

/// The components that hold a selectable block's read-only `TextInput`
/// (build impact 8), each in `SelectableHarness`.
const COMPONENTS: [&str; 3] = ["SelectableText", "SelectableNotice", "PanelLines"];

/// The block's read-only text input inside the first instance of `component`.
fn block(h: &SelectableHarness, component: &str) -> ElementHandle {
    let c = ElementHandle::find_by_element_type_name(h, component)
        .next()
        .unwrap_or_else(|| panic!("no {component} in the harness"));
    c.query_descendants()
        .match_predicate(|e| {
            e.type_name().as_deref() == Some("TextInput") && e.accessible_read_only() == Some(true)
        })
        .find_first()
        .unwrap_or_else(|| panic!("no read-only TextInput in {component}"))
}

fn middle_click(h: &SelectableHarness, e: &ElementHandle) {
    let (p, s) = (e.absolute_position(), e.size());
    let position = slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0);
    let w = h.window();
    w.dispatch_event(WindowEvent::PointerMoved { position });
    w.dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Middle,
    });
    w.dispatch_event(WindowEvent::PointerReleased {
        position,
        button: PointerEventButton::Middle,
    });
}

/// `.slint` files under `dir`, every folder.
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

#[test]
fn selectable_text_middle_click_keeps_value() {
    let window = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
    slint::platform::set_platform(Box::new(EvilPlatform {
        window: window.clone(),
    }))
    .unwrap();
    let h = SelectableHarness::new().unwrap();
    window.set_size(slint::PhysicalSize::new(600, 800));
    h.show().unwrap();
    h.set_value("bc1qREALADDRESS".into());
    for name in COMPONENTS {
        let e = block(&h, name);
        assert_eq!(
            e.accessible_value().as_deref(),
            Some("bc1qREALADDRESS"),
            "{name} before"
        );
        middle_click(&h, &e);
        assert_eq!(
            block(&h, name).accessible_value().as_deref(),
            Some("bc1qREALADDRESS"),
            "{name}: its value after a middle-click"
        );
    }
    h.set_value("bc1qNEWVALUE".into());
    // `changed` handlers run at the event loop's next pass; this platform
    // has no loop, so run that pass.
    slint::platform::update_timers_and_animations();
    for name in COMPONENTS {
        assert_eq!(
            block(&h, name).accessible_value().as_deref(),
            Some("bc1qNEWVALUE"),
            "{name}: the new value after a middle-click"
        );
    }

    // No other component holds a read-only TextInput (PanelRow's disabled
    // band aside).
    let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("../mr-gui-ui/ui");
    let mut files = Vec::new();
    slint_files(&ui, &mut files);
    let mut found = Vec::new();
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap();
        let mut component = String::from("(file top)");
        for (i, line) in text.lines().enumerate() {
            let t = line.trim_start();
            let head = t.strip_prefix("export ").unwrap_or(t);
            if let Some(rest) = head.strip_prefix("component ") {
                component = rest.split_whitespace().next().unwrap_or("").to_owned();
            }
            if t.starts_with("read-only: true")
                && !COMPONENTS.contains(&component.as_str())
                && component != "PanelRow"
            {
                found.push(format!("{}:{} in {component}", f.display(), i + 1));
            }
        }
    }
    assert!(
        found.is_empty(),
        "read-only TextInputs outside the listed components: {found:?}"
    );
}
