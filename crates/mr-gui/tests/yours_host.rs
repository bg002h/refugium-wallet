//! Studio P0 W4 (SP-6): the empty, hidden Your-screens host. The wallet ships a global
//! `YourScreens` (current screen and eight back slots) and a host component that nothing
//! shows while `current` is empty.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mr_gui::ui::{AppWindow, Route, ShellBridge, YourScreens};
use slint::ComponentHandle;
use std::path::{Path, PathBuf};

fn app() -> AppWindow {
    i_slint_backend_testing::init_no_event_loop();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1000.0, 700.0));
    app.show().unwrap();
    app
}

fn ui_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../mr-gui-ui/ui")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(ui_dir().join(rel)).unwrap()
}

fn slots(y: &YourScreens<'_>) -> [String; 8] {
    [
        y.get_back_1().to_string(),
        y.get_back_2().to_string(),
        y.get_back_3().to_string(),
        y.get_back_4().to_string(),
        y.get_back_5().to_string(),
        y.get_back_6().to_string(),
        y.get_back_7().to_string(),
        y.get_back_8().to_string(),
    ]
}

fn host_count(app: &AppWindow) -> usize {
    i_slint_backend_testing::ElementHandle::find_by_element_type_name(app, "YourScreensHost")
        .count()
}

#[test]
fn p0_host_is_empty_and_hidden() {
    let app = app();
    let y = app.global::<YourScreens>();
    assert_eq!(y.get_current().as_str(), "");
    assert_eq!(host_count(&app), 0, "no YourScreensHost in the tree");
}

#[test]
fn yours_screens_slots_shift() {
    let app = app();
    let y = app.global::<YourScreens>();
    y.invoke_open("a".into());
    y.invoke_open("b".into());
    assert_eq!(y.get_current().as_str(), "b");
    assert_eq!(y.get_back_1().as_str(), "a");
    y.invoke_back();
    assert_eq!(y.get_current().as_str(), "a");
    assert_eq!(y.get_back_1().as_str(), "");
    y.invoke_back();
    assert_eq!(y.get_current().as_str(), "");
    for i in 1..=10 {
        y.invoke_open(format!("a{i}").into());
    }
    assert_eq!(y.get_current().as_str(), "a10");
    let s = slots(&y);
    assert_eq!(s[0], "a9");
    assert_eq!(s[7], "a2", "back-8 is a2, a1 is gone");
    assert!(!s.iter().any(|x| x == "a1"));
    y.invoke_back();
    assert_eq!(y.get_current().as_str(), "a9");
    assert_eq!(slots(&y)[7], "", "back clears back-8");
}

#[test]
fn yours_leave_clears_and_navigates() {
    let app = app();
    app.global::<ShellBridge>().set_route(Route::Dashboard);
    let weak = app.as_weak();
    app.global::<ShellBridge>().on_navigate(move |r| {
        weak.unwrap().global::<ShellBridge>().set_route(r);
    });
    let y = app.global::<YourScreens>();
    y.invoke_open("a".into());
    y.invoke_open("b".into());
    y.invoke_open("c".into());
    y.invoke_leave(Route::Start);
    assert_eq!(y.get_current().as_str(), "");
    assert!(slots(&y).iter().all(|s| s.is_empty()));
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Start);
}

#[test]
fn yours_host_source_shape() {
    let host = read("yours/host.slint");
    let begin = host.find("// studio-registry-begin").expect("begin marker");
    let end = host.find("// studio-registry-end").expect("end marker");
    assert!(begin < end, "markers in order");
    assert!(host.contains("background: Theme.ground;"));
    assert!(host.contains("FocusScope"));
    assert!(host.contains("Key.Escape"));
    assert!(host.contains("YourScreens.back()"));
    let between = &host[begin..end];
    let after_begin = between.split_once('\n').map_or("", |(_, rest)| rest);
    assert!(
        after_begin.trim().is_empty(),
        "no branch between the markers: {after_begin:?}"
    );
}

#[test]
fn shell_and_app_wire_the_host() {
    let shell = read("shell.slint");
    let imp = r#"import { YourScreens, YourScreensHost } from "yours/host.slint";"#;
    let last_import = shell.lines().rfind(|l| l.starts_with("import ")).unwrap();
    assert_eq!(last_import, imp, "the host import is the last import");
    let child = "    if YourScreens.current != \"\": YourScreensHost { }";
    let lines: Vec<&str> = shell.lines().collect();
    let last = lines.iter().rposition(|l| !l.trim().is_empty()).unwrap();
    assert_eq!(lines[last], "}", "AppWindow closes the file");
    assert_eq!(lines[last - 1], child, "the host is the last child");
    assert!(
        lines[last - 2].contains("ReceivePicker { }"),
        "right after the Receive picker"
    );

    let app = read("app.slint");
    let lines: Vec<&str> = app.lines().collect();
    let help = lines
        .iter()
        .position(|l| *l == r#"export { HelpBridge } from "help.slint";"#)
        .unwrap();
    assert_eq!(
        lines[help + 1],
        r#"export { YourScreens } from "yours/host.slint";"#
    );
    assert!(!app.contains("YourScreensHost"), "the host is not exported");
}

/// A screen of yours imports `YourScreens`, and `host.slint` imports the screen: the global must be in a
/// file that does not import the host, or Slint refuses the cycle (`Recursive import`).
#[test]
fn yours_nav_stands_apart_from_the_host() {
    let nav = read("yours/nav.slint");
    assert!(nav.contains("export global YourScreens {"));
    let imports: Vec<&str> = nav
        .lines()
        .filter(|l| l.starts_with("import ") || l.contains("from \""))
        .collect();
    assert_eq!(
        imports,
        [r#"import { Route, ShellBridge } from "../bridge.slint";"#]
    );
    let host = read("yours/host.slint");
    assert!(
        host.lines()
            .any(|l| l == r#"import { YourScreens } from "nav.slint";"#)
    );
    assert!(
        host.lines()
            .any(|l| l == r#"export { YourScreens } from "nav.slint";"#)
    );
    assert!(!host.contains("global YourScreens"));
}
