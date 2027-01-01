//! Shared helpers for mr-gui's integration tests.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

pub mod keys;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};

use slint::platform::{Key, WindowEvent};

// imported.rs builds on `w2_sitting_wiring`, which is `#![cfg(unix)]`.
#[cfg(unix)]
pub mod imported;

/// Roles a user operates; each needs a name, a focus ring and 44 px (UI §5.5).
pub const INTERACTIVE: &[AccessibleRole] = &[
    AccessibleRole::Button,
    AccessibleRole::Checkbox,
    AccessibleRole::Combobox,
    AccessibleRole::Slider,
    AccessibleRole::Spinbox,
    AccessibleRole::Tab,
    AccessibleRole::TextInput,
    AccessibleRole::Switch,
    AccessibleRole::ListItem,
    AccessibleRole::RadioButton,
];

/// One accessible node as the dump records it.
#[derive(Debug, Clone)]
pub struct Node {
    pub role: AccessibleRole,
    pub label: String,
    pub value: String,
    pub description: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub type_name: String,
    /// The element's accessible-enabled flag (a disabled input takes no focus).
    pub enabled: bool,
}

/// The buttons of the start screen of a window with no network of its own (signet), in order.
#[allow(dead_code)]
pub fn start_buttons() -> Vec<String> {
    use refugium_node::node::{MAINNET, Network};
    let mut v = [
        "Create a Refugium",
        "Open a Refugium from its plates",
        "Open saved work",
        "Connect to your node",
        "How Refugium works",
        "Settings",
    ]
    .map(str::to_owned)
    .to_vec();
    let others = Network::offered(MAINNET).into_iter();
    v.extend(
        others
            .filter(|n| *n != Network::session())
            .map(|n| format!("Open {} window", n.label())),
    );
    v
}

/// Every visible element with an accessible role other than `none`.
pub fn dump(root: &impl i_slint_backend_testing::ElementRoot) -> Vec<Node> {
    let root = root.root_element();
    let mut out = Vec::new();
    root.visit_descendants(|e| {
        if let Some(role) = e.accessible_role()
            && role != AccessibleRole::None
        {
            let size = e.size();
            let pos = e.absolute_position();
            out.push(Node {
                role,
                label: e.accessible_label().unwrap_or_default().to_string(),
                value: e.accessible_value().unwrap_or_default().to_string(),
                description: e.accessible_description().unwrap_or_default().to_string(),
                x: pos.x,
                y: pos.y,
                w: size.width,
                h: size.height,
                type_name: e.type_name().unwrap_or_default().to_string(),
                enabled: e.accessible_enabled().unwrap_or(true),
            });
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    out
}

/// The visible focus rings, as (x, y, w, h).
pub fn focus_rings(root: &impl i_slint_backend_testing::ElementRoot) -> Vec<(f32, f32, f32, f32)> {
    let root = root.root_element();
    let mut out = Vec::new();
    root.visit_descendants(|e| {
        if e.type_name().as_deref() == Some("FocusRing") {
            let p = e.absolute_position();
            let s = e.size();
            out.push((p.x, p.y, s.width, s.height));
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    out
}

/// Press and release a key on a window.
pub fn press(window: &slint::Window, key: impl Into<slint::SharedString>) {
    let text = key.into();
    window.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window.dispatch_event(WindowEvent::KeyReleased { text });
}

pub fn tab(window: &slint::Window) {
    press(window, Key::Tab);
}

pub fn enter(window: &slint::Window) {
    press(window, Key::Return);
}

/// The first element with this accessible label.
pub fn by_label(root: &impl i_slint_backend_testing::ElementRoot, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(root, label)
        .next()
        .unwrap_or_else(|| panic!("no element labelled {label:?}"))
}

pub fn has_label(root: &impl i_slint_backend_testing::ElementRoot, label: &str) -> bool {
    ElementHandle::find_by_accessible_label(root, label)
        .next()
        .is_some()
}

/// Whether `line` is shown: an element labelled with it, or a line of a
/// selectable text (a panel "What mr printed" or Send's Review is one
/// selectable text holding every line, walk1 I-1).
pub fn shows_line(root: &impl i_slint_backend_testing::ElementRoot, line: &str) -> bool {
    if has_label(root, line) {
        return true;
    }
    let mut found = false;
    root.root_element().visit_descendants(|e| {
        if e.accessible_read_only() == Some(true)
            && e.accessible_label()
                .is_some_and(|l| l.split('\n').any(|x| x == line))
        {
            found = true;
            return std::ops::ControlFlow::Break(());
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    found
}

// ---- Fonts and looks (moved from tests/fonts.rs, walk-2 PR 2 S4) ------------

use std::collections::BTreeSet;
use std::path::Path;

use i_slint_core::item_rendering::HasFont;
use i_slint_core::item_tree::ParentItemTraversalMode;
use i_slint_core::items::{ComplexText, ItemRc, SimpleText, TextInput};
use i_slint_core::window::WindowInner;
use skrifa::raw::TableProvider;
use skrifa::{FontRef, MetadataProvider, string::StringId};

/// One of the app's own faces (`ui/fonts`).
pub struct Face {
    pub file: String,
    pub family: String,
    pub weight: i32,
    pub chars: BTreeSet<char>,
}

/// The app's own faces.
pub fn faces() -> Vec<Face> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../mr-gui-ui/ui/fonts");
    let mut v = Vec::new();
    for e in std::fs::read_dir(&dir).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_none_or(|x| x != "ttf") {
            continue;
        }
        let data = std::fs::read(&p).unwrap();
        let font = FontRef::new(&data).unwrap();
        let name = |id| {
            font.localized_strings(id)
                .english_or_first()
                .map(|s| s.chars().collect::<String>())
        };
        let family = name(StringId::TYPOGRAPHIC_FAMILY_NAME)
            .or_else(|| name(StringId::FAMILY_NAME))
            .unwrap();
        let weight = i32::from(font.os2().unwrap().us_weight_class());
        let chars = font
            .charmap()
            .mappings()
            .filter_map(|(c, _)| char::from_u32(c))
            .collect();
        v.push(Face {
            file: p.file_name().unwrap().to_string_lossy().into_owned(),
            family,
            weight,
            chars,
        });
    }
    assert!(
        v.len() >= 7,
        "the app's faces: {:?}",
        v.iter().map(|f| &f.file).collect::<Vec<_>>()
    );
    v
}

/// The face the request gets among the app's own: the family's nearest weight.
pub fn face_for<'a>(faces: &'a [Face], family: &str, weight: i32) -> Option<&'a Face> {
    faces
        .iter()
        .filter(|f| f.family.eq_ignore_ascii_case(family))
        .min_by_key(|f| (f.weight - weight).abs())
}

/// (text, family, weight) of every text item in the window's tree.
pub fn texts(window: &slint::Window) -> Vec<(String, Option<String>, Option<i32>)> {
    text_items(window)
        .into_iter()
        .map(|t| (t.text, t.family, t.weight))
        .collect()
}

/// Characters that never need a glyph of their own.
pub fn needs_glyph(c: char) -> bool {
    !c.is_control() && !matches!(c, '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{FEFF}')
}

/// One text item as drawn: its text, its resolved font request
/// (`HasFont::font_request`), its colour, its place in the window, its own
/// element types and those of its ancestors, and its ancestors' roles.
#[derive(Clone, Debug)]
pub struct TextItem {
    pub text: String,
    pub family: Option<String>,
    pub weight: Option<i32>,
    pub size: Option<f32>,
    pub letter_spacing: Option<f32>,
    pub line_height_factor: Option<f32>,
    pub color: slint::Color,
    /// x, y, width, height in the window.
    pub rect: (f32, f32, f32, f32),
    pub types: Vec<String>,
    pub ancestors: Vec<String>,
    pub ancestor_roles: Vec<i_slint_core::items::AccessibleRole>,
    /// Whether the item is a text input (a field or a selectable block).
    pub input: bool,
}

impl TextItem {
    /// Whether this item or an ancestor is an element of type `t`.
    pub fn within(&self, t: &str) -> bool {
        self.types.iter().chain(&self.ancestors).any(|n| n == t)
    }
}

fn element_types(item: &ItemRc) -> Vec<String> {
    let n = item.element_count().unwrap_or(0);
    (0..n)
        .flat_map(|i| item.element_type_names_and_ids(i).unwrap_or_default())
        .map(|(t, _)| t.to_string())
        .collect()
}

/// Every text item with text in the window's tree, in tree order.
pub fn text_items(window: &slint::Window) -> Vec<TextItem> {
    let root = ItemRc::new_root(WindowInner::from_pub(window).component());
    let mut out = Vec::new();
    let mut visit = |item: &ItemRc| {
        let found = if let Some(t) = item.downcast::<SimpleText>() {
            let t = t.as_pin_ref();
            Some((t.text(), t.font_request(item), t.color().color(), false))
        } else if let Some(t) = item.downcast::<ComplexText>() {
            let t = t.as_pin_ref();
            Some((t.text(), t.font_request(item), t.color().color(), false))
        } else if let Some(t) = item.downcast::<TextInput>() {
            let t = t.as_pin_ref();
            Some((t.text(), t.font_request(item), t.color().color(), true))
        } else {
            None
        };
        if let Some((text, req, color, input)) = found
            && !text.is_empty()
        {
            let g = item.geometry();
            let o = item.map_to_window(g.origin);
            let mut ancestors = Vec::new();
            let mut roles = Vec::new();
            let mut p = item.parent_item(ParentItemTraversalMode::FindAllParents);
            while let Some(a) = p {
                ancestors.extend(element_types(&a));
                roles.push(a.accessible_role());
                p = a.parent_item(ParentItemTraversalMode::FindAllParents);
            }
            out.push(TextItem {
                text: text.to_string(),
                family: req.family.map(|f| f.to_string()),
                weight: req.weight,
                size: req.pixel_size.map(|s| s.get()),
                letter_spacing: req.letter_spacing.map(|s| s.get()),
                line_height_factor: req.line_height_factor,
                color,
                rect: (o.x, o.y, g.width(), g.height()),
                types: element_types(item),
                ancestors,
                ancestor_roles: roles,
                input,
            });
        }
        std::ops::ControlFlow::<()>::Continue(())
    };
    root.visit_descendants(&mut visit);
    out
}

/// One drawn box (a `Rectangle` item and its border variants): its place,
/// ground, border and radius, its element types and its ancestors'.
#[derive(Clone, Debug)]
pub struct BoxItem {
    pub rect: (f32, f32, f32, f32),
    pub background: slint::Color,
    pub border_width: f32,
    pub border_color: slint::Color,
    pub radius: f32,
    pub types: Vec<String>,
    pub ancestors: Vec<String>,
}

impl BoxItem {
    /// Whether this item or an ancestor is an element of type `t`.
    pub fn within(&self, t: &str) -> bool {
        self.types.iter().chain(&self.ancestors).any(|n| n == t)
    }
}

/// One drawn path (an `Icon`): its SVG commands, stroke, place and types.
#[derive(Clone, Debug)]
pub struct PathItem {
    pub commands: String,
    pub stroke: slint::Color,
    pub rect: (f32, f32, f32, f32),
    pub types: Vec<String>,
    pub ancestors: Vec<String>,
}

impl PathItem {
    /// Whether this item or an ancestor is an element of type `t`.
    pub fn within(&self, t: &str) -> bool {
        self.types.iter().chain(&self.ancestors).any(|n| n == t)
    }
}

fn ancestors_of(item: &ItemRc) -> Vec<String> {
    let mut out = Vec::new();
    let mut p = item.parent_item(ParentItemTraversalMode::FindAllParents);
    while let Some(a) = p {
        out.extend(element_types(&a));
        p = a.parent_item(ParentItemTraversalMode::FindAllParents);
    }
    out
}

fn rect_of(item: &ItemRc) -> (f32, f32, f32, f32) {
    let g = item.geometry();
    let o = item.map_to_window(g.origin);
    (o.x, o.y, g.width(), g.height())
}

/// Every drawn box in the window's tree, in tree order.
pub fn boxes(window: &slint::Window) -> Vec<BoxItem> {
    use i_slint_core::items::{BasicBorderRectangle, BorderRectangle, Rectangle};
    let root = ItemRc::new_root(WindowInner::from_pub(window).component());
    let mut out = Vec::new();
    let mut visit = |item: &ItemRc| {
        let found = if let Some(r) = item.downcast::<Rectangle>() {
            let r = r.as_pin_ref();
            Some((r.background().color(), 0.0, slint::Color::default(), 0.0))
        } else if let Some(r) = item.downcast::<BasicBorderRectangle>() {
            let r = r.as_pin_ref();
            Some((
                r.background().color(),
                r.border_width().get(),
                r.border_color().color(),
                r.border_radius().get(),
            ))
        } else if let Some(r) = item.downcast::<BorderRectangle>() {
            let r = r.as_pin_ref();
            Some((
                r.background().color(),
                r.border_width().get(),
                r.border_color().color(),
                r.border_radius().get(),
            ))
        } else {
            None
        };
        if let Some((background, border_width, border_color, radius)) = found {
            out.push(BoxItem {
                rect: rect_of(item),
                background,
                border_width,
                border_color,
                radius,
                types: element_types(item),
                ancestors: ancestors_of(item),
            });
        }
        std::ops::ControlFlow::<()>::Continue(())
    };
    root.visit_descendants(&mut visit);
    out
}

/// Every drawn path in the window's tree whose data are SVG commands.
pub fn paths(window: &slint::Window) -> Vec<PathItem> {
    use i_slint_core::graphics::PathData;
    use i_slint_core::items::Path;
    let root = ItemRc::new_root(WindowInner::from_pub(window).component());
    let mut out = Vec::new();
    let mut visit = |item: &ItemRc| {
        if let Some(p) = item.downcast::<Path>() {
            let p = p.as_pin_ref();
            if let PathData::Commands(c) = p.elements() {
                out.push(PathItem {
                    commands: c.to_string(),
                    stroke: p.stroke().color(),
                    rect: rect_of(item),
                    types: element_types(item),
                    ancestors: ancestors_of(item),
                });
            }
        }
        std::ops::ControlFlow::<()>::Continue(())
    };
    root.visit_descendants(&mut visit);
    out
}

/// One drop shadow (a `BoxShadow` item): its place, blur, offsets, colour,
/// and the element types of its ancestors.
#[derive(Clone, Debug)]
pub struct ShadowItem {
    pub rect: (f32, f32, f32, f32),
    pub blur: f32,
    pub offset: (f32, f32),
    pub color: slint::Color,
    pub types: Vec<String>,
    pub ancestors: Vec<String>,
}

/// Every drop shadow in the window's tree.
pub fn shadows(window: &slint::Window) -> Vec<ShadowItem> {
    use i_slint_core::items::BoxShadow;
    let root = ItemRc::new_root(WindowInner::from_pub(window).component());
    let mut out = Vec::new();
    let mut visit = |item: &ItemRc| {
        if let Some(b) = item.downcast::<BoxShadow>() {
            let b = b.as_pin_ref();
            out.push(ShadowItem {
                rect: rect_of(item),
                blur: b.blur().get(),
                offset: (b.offset_x().get(), b.offset_y().get()),
                color: b.color(),
                types: element_types(item),
                ancestors: ancestors_of(item),
            });
        }
        std::ops::ControlFlow::<()>::Continue(())
    };
    root.visit_descendants(&mut visit);
    out
}

/// The default action of the one element with the qualified id `id` (for
/// example `CreateScreen::kit-notes-save`): the way to press one of two
/// buttons that share a label.
pub fn press_id(root: &impl i_slint_backend_testing::ElementRoot, id: &str) {
    let mut found = ElementHandle::find_by_element_id(root, id);
    let element = found
        .next()
        .unwrap_or_else(|| panic!("no element with id {id:?}"));
    assert!(
        found.next().is_none(),
        "more than one element with id {id:?}"
    );
    element.invoke_accessible_default_action();
}

/// The bridge's role index for one of mr's role words: `creator` 0,
/// `cosigner` 1, `heir` 2, `helper` 3 (the order of the Preset rows' role
/// boxes). Any other word panics.
pub fn role_index(role: &str) -> i32 {
    match role {
        "creator" => 0,
        "cosigner" => 1,
        "heir" => 2,
        "helper" => 3,
        other => panic!("not a role word: {other:?}"),
    }
}

/// The lowest control on the visible round page (learned on a 1440 x 40000
/// window) after the wheel scrolls the page to its end on a 1440 px wide
/// window of each of `heights`: one line per height where that control is
/// not fully inside the page (above the action bar). Leaves the window at
/// 1440 x 40000.
pub fn last_control_errors<T: slint::ComponentHandle>(
    app: &T,
    what: &str,
    heights: &[f32],
) -> Vec<String> {
    let page = |app: &T| -> Option<(f32, f32, f32, f32)> {
        ElementHandle::find_by_element_type_name(app, "RoundPage")
            .map(|e| {
                let (p, s) = (e.absolute_position(), e.size());
                (p.x, p.y, s.width, s.height)
            })
            .max_by(|a, b| (a.2 * a.3).total_cmp(&(b.2 * b.3)))
    };
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let Some((px, py, pw, ph)) = page(app) else {
        return vec![format!("{what}: no round page")];
    };
    let mid = |n: &Node, x: f32, w: f32| n.x + n.w / 2.0 >= x && n.x + n.w / 2.0 <= x + w;
    let tall: Vec<Node> = dump(app)
        .into_iter()
        .filter(|n| {
            INTERACTIVE.contains(&n.role) && mid(n, px, pw) && n.y >= py && n.y + n.h <= py + ph
        })
        .collect();
    let Some(last) = tall
        .iter()
        .max_by(|a, b| (a.y + a.h).total_cmp(&(b.y + b.h)))
        .cloned()
    else {
        return vec![format!("{what}: no control on the page")];
    };
    // Hold that very control: its label may repeat down the page, and one that the page or a
    // panel clips is left out of every search, so another instance must not stand in for it.
    let held = ElementHandle::find_by_accessible_label(app, &last.label)
        .find(|e| {
            let p = e.absolute_position();
            e.accessible_role() == Some(last.role) && p.x == last.x && p.y == last.y
        })
        .expect("the last control");
    let mut errs = Vec::new();
    for &h in heights {
        app.window().set_size(slint::LogicalSize::new(1440.0, h));
        let Some((qx, qy, qw, qh)) = page(app) else {
            errs.push(format!("{what} at 1440x{h}: no round page"));
            continue;
        };
        let at = slint::LogicalPosition::new(qx + qw / 2.0, qy + qh / 2.0);
        for _ in 0..150 {
            app.window().dispatch_event(WindowEvent::PointerScrolled {
                position: at,
                delta_x: 0.0,
                delta_y: -200.0,
            });
        }
        // Still shown (a search finds it at its place), and fully inside the page.
        let (p, s) = (held.absolute_position(), held.size());
        let inside = p.y >= qy - 0.5
            && p.y + s.height <= qy + qh + 0.5
            && ElementHandle::find_by_accessible_label(app, &last.label)
                .any(|e| e.accessible_role() == Some(last.role) && e.absolute_position() == p);
        if !inside {
            errs.push(format!(
                "{what} at 1440x{h}: the last control {:?} {:?} is not inside the page ({qy}..{})",
                last.role,
                last.label,
                qy + qh
            ));
        }
        for _ in 0..150 {
            app.window().dispatch_event(WindowEvent::PointerScrolled {
                position: at,
                delta_x: 0.0,
                delta_y: 200.0,
            });
        }
    }
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    errs
}

/// W2-26 (class rule): make every seed of the Build my own card on the record
/// route (W2-S-00, "Made elsewhere") through the screen's own radios, so a test
/// that types key records keeps doing so; call it with step 4 open.
pub fn records_everywhere(app: &mr_gui::ui::AppWindow) {
    CREATE.with(|c| {
        c.borrow()
            .as_ref()
            .expect("the test kept its Create handle (`keep_create`)")
            .with_model(app, |m| m.type_keys_by_hand());
    });
}

thread_local! {
    static CREATE: std::cell::RefCell<Option<mr_gui::create_round::CreateHandle>> =
        const { std::cell::RefCell::new(None) };
}

/// RW-1 interim seam: keep the round's Create handle so `records_everywhere` can reach the
/// model (the radios no longer have a record route; removed with the Mint page in RW-2).
pub fn keep_create(h: &mr_gui::create_round::CreateHandle) {
    CREATE.with(|c| *c.borrow_mut() = Some(h.clone()));
}

/// One `Opacity` item (an element whose `opacity` is not a constant 1): its
/// place and current opacity, at the window's current (mock) time.
#[derive(Clone, Debug)]
pub struct OpacityItem {
    pub rect: (f32, f32, f32, f32),
    pub opacity: f32,
    pub types: Vec<String>,
    pub ancestors: Vec<String>,
}

impl OpacityItem {
    /// Whether this item or an ancestor is an element of type `t`.
    pub fn within(&self, t: &str) -> bool {
        self.types.iter().chain(&self.ancestors).any(|n| n == t)
    }
}

/// Every `Opacity` item in the window's tree, in tree order.
pub fn opacities(window: &slint::Window) -> Vec<OpacityItem> {
    use i_slint_core::items::Opacity;
    let root = ItemRc::new_root(WindowInner::from_pub(window).component());
    let mut out = Vec::new();
    let mut visit = |item: &ItemRc| {
        if let Some(o) = item.downcast::<Opacity>() {
            out.push(OpacityItem {
                rect: rect_of(item),
                opacity: o.as_pin_ref().opacity(),
                types: element_types(item),
                ancestors: ancestors_of(item),
            });
        }
        std::ops::ControlFlow::<()>::Continue(())
    };
    root.visit_descendants(&mut visit);
    out
}

/// H-11: choosing a Preset fills step 2's People rows. Tests written for the
/// older shape (one Creator row, the rest added by hand) choose through this:
/// it chooses the preset, then removes every row after the first.
#[allow(dead_code)]
pub fn bare_preset(b: &mr_gui::ui::CreateBridge, name: &str) {
    b.invoke_choose_preset(name.into());
    let ids: Vec<i32> = slint::Model::iter(&b.get_rows()).map(|r| r.id).collect();
    for id in ids.into_iter().skip(1) {
        b.invoke_remove_participant(id);
    }
}

/// The fixture address step 9's job hands out in `c69_reach_step9`.
pub const C69_ADDRESS: &str = "tb1qc69fixtureaddress0000000000000000000x";

/// An epoch and address seam for the c69 fixture: epoch 0 is the first receivable epoch and mr
/// hands out `C69_ADDRESS` (the finish tests change what mr printed, so the real call would
/// refuse; `c69_first_address_handout` runs the real one).
struct C69Api;

impl refugium_view::balance::AddressApi for C69Api {
    fn address(
        &self,
        _req: mr_codec::api::AddressRequest,
        _network: mr_codec::api::Network,
        _io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<Option<String>> {
        mr_codec::api::Outcome {
            report: mr_codec::api::Report::default(),
            result: Ok((0, Some(C69_ADDRESS.to_owned()))),
        }
    }

    fn first_receivable_epoch(
        &self,
        _req: mr_codec::api::FirstReceivableEpochRequest,
        _network: mr_codec::api::Network,
        _io: &mut dyn mr_codec::api::Io,
    ) -> refugium_view::balance::FirstEpoch {
        refugium_view::balance::FirstEpoch::Epoch(0)
    }
}

/// RW-2 PORT: steps 6 to 9 of the ten-step rail (engrave, closing, register, first address)
/// are gone (spec DS-1); the wallet the import made is already finished (D? the finish gate is
/// the import alone). Kept as a no-op with the old name so the finish rows read as before.
pub fn c69_reach_step9(
    _app: &mr_gui::ui::AppWindow,
    _create: &mr_gui::create_round::CreateHandle,
    _sc: &refugium_node::fake::ScriptedCore,
    _settle: &dyn Fn(&mr_gui::ui::AppWindow),
) -> String {
    C69_ADDRESS.to_owned()
}

/// RW-2 PORT: no first-address tick exists any more; it releases the finish run the fixture held.
pub fn c69_tick_first_address(app: &mr_gui::ui::AppWindow) {
    kept_create().hold_finish(app, false);
}

fn by_role_button(root: &impl i_slint_backend_testing::ElementRoot, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(root, label)
        .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .unwrap_or_else(|| panic!("no button {label:?}"))
}

thread_local! {
    static SETTINGS_GIVEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// C9-16 preamble: this test's own settings folder (fresh). A test that already gave the
/// folder (`quiet_settings_at`) keeps it.
pub fn quiet_settings() {
    if SETTINGS_GIVEN.with(std::cell::Cell::get) {
        return;
    }
    let d = std::env::temp_dir().join(format!(
        "c69-settings-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&d);
    let _ = std::fs::create_dir_all(&d);
    quiet_settings_at(d);
}

/// [`quiet_settings`] in the folder `dir`.
pub fn quiet_settings_at(dir: std::path::PathBuf) {
    SETTINGS_GIVEN.with(|g| g.set(true));
    mr_gui::grid_round::set_settings_dir(Some(dir));
}

/// The Create handle `keep_create` kept.
pub fn kept_create() -> mr_gui::create_round::CreateHandle {
    CREATE.with(|c| {
        c.borrow()
            .as_ref()
            .expect("the test kept its Create handle (`keep_create`)")
            .clone()
    })
}

/// `plane_preset_example` through the Create handle `keep_create` kept.
pub fn plane_preset_example_kept(app: &mr_gui::ui::AppWindow) {
    plane_preset_example(app, &kept_create());
}

/// SH-4 makes every seed default to W2_S_01 (drawn in the sitting). Fixtures whose plan and
/// hand-back bytes are about the root (`make grown root 1`) set Grown on every seed but a
/// Co-signer's, as the defaults of the earlier Template did.
pub fn grow_non_cosigners(m: &mut refugium_view::create::CreateModel) {
    use refugium_view::create::menu::seeds::{Make, SeedKind};
    for s in m.build_seeds() {
        if s.kind != SeedKind::Cosigner {
            let _ = m.set_seed_make(s, Make::Grown);
        }
    }
}

/// Seat @0's and @1's key records (the API spec §8.2's `REC0`, `REC1`).
pub const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
pub const REC1: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";

/// RW-1 port fixture: UI §8.3's example on the plane (the Template route is gone, SH-1a). The
/// `owner-heir` preset is added on Start, its two people are named Ann and Ben, the heir's seed
/// plate is "P", the keys are typed by hand (the two key records), and the other-cards tick is
/// set. Mint is then one click on the Mint page (step 5).
pub fn plane_preset_example(
    app: &mr_gui::ui::AppWindow,
    create: &mr_gui::create_round::CreateHandle,
) {
    use refugium_view::create::menu::seeds::{SeedId, SeedKind};
    create.with_model(app, |m| {
        // MOH A2: a new Create opens with Owner and heir already picked (a second press removes it).
        if !m.owner_heir_picked() {
            m.start_toggle_preset("owner-heir")
                .expect("the preset is added");
        }
        grow_non_cosigners(m);
        let p = m.people();
        m.set_person_name(p[0], "Ann");
        m.set_person_name(p[1], "Ben");
        m.set_seed_letter(
            SeedId {
                n: 1,
                person: p[1],
                kind: SeedKind::Heir,
            },
            'P',
        );
        m.type_keys_by_hand();
        m.set_sibling_tick(true);
        m.edit_key(0, REC0);
        m.edit_key(1, REC1);
    });
}

/// RW-1 port seam: the Start page's Build my own card adds one empty refuge (SH-1). The old
/// Build my own tests began with none, so a holder who wants none removes it; this does that
/// through the kept Create handle (`keep_create`): every refuge with no spending path goes.
pub fn drop_empty_refuges(app: &mr_gui::ui::AppWindow) {
    CREATE.with(|c| {
        c.borrow()
            .as_ref()
            .expect("the test kept its Create handle (`keep_create`)")
            .with_model(app, |m| {
                for r in m.refuges() {
                    if m.paths(r).is_empty() {
                        m.remove_refuge(r);
                    }
                }
            });
    });
}

/// mr's refusal of a quorum whose seats hold one seed (refugium-view's `SAME_SEED_LINE`).
pub const SAME_SEED_LINE: &str = "seats @0 and @1 hold one seed (equal master fingerprints) \
inside one `thresh`: one seed then supplies several of the signatures the path requires, so the \
quorum is weaker than it looks; pass `--same-seed` to accept";

/// A `CreateApi` that refuses with mr's same-seed line until the request carries `--same-seed`,
/// then passes it to the real one. RW-1: the plane gives each seat its own seed, so the real mr
/// never meets two seats of one seed; the gate stands in for it.
pub struct SameSeedGate;

impl refugium_view::create::CreateApi for SameSeedGate {
    fn create(
        &self,
        req: mr_codec::api::CreateRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<Option<mr_codec::api::MintedCard>> {
        if req.same_seed {
            // The real mint of a request whose seats share no seed; mr's two `--same-seed` warnings
            // are added, as mr prints them for seats of one seed.
            let mut o = refugium_view::create::RealApi.create(req, network, io);
            o.report.warn(
                "seats @0 and @1 hold one seed (equal master fingerprints) inside one `thresh`: one seed then supplies several of the signatures the path requires, so the quorum is weaker than it looks",
            );
            o.report.warn(
                "seats @0 and @1 hold one seed (equal master fingerprints), which alone meets the quorum 2 of @0, @1, @2: whoever holds that seed spends there with no other signer",
            );
            o
        } else {
            // mr checks the tip before it meets the seats, so its tip warnings (if any) are in the
            // refusal's report: the real mint of the same request gives them.
            let mut with = req;
            with.same_seed = true;
            let o = refugium_view::create::RealApi.create(with, network, io);
            mr_codec::api::Outcome {
                report: o.report,
                result: Err(mr_codec::api::Failure::invalid(SAME_SEED_LINE)),
            }
        }
    }
}

/// RW-1 port fixture: UI §8.3's example on the plane, with mr's same-seed gate in front of the
/// real mint (`SameSeedGate`), so Mint is refused until the `--same-seed` tick.
pub fn same_seed_ready(app: &mr_gui::ui::AppWindow) {
    kept_create().set_api(std::sync::Arc::new(SameSeedGate));
    plane_preset_example_kept(app);
}

// ---- RW-2: the sitting's v2 result file (spec 4.3, 4.4), as the offline sitting writes it ----

pub fn v2_result(approval: &serde_json::Value, handback: &str) -> serde_json::Value {
    use sha2::Digest;
    let core = refugium_view::create::CreateModel::offline_request(approval, Some(handback))
        .unwrap()["core"]
        .clone();
    let hex = |b: &[u8]| format!("{:x}", sha2::Sha256::digest(b));
    let inventory: serde_json::Value =
        serde_json::from_str(core["inventory"].as_str().unwrap()).unwrap();
    let items: Vec<serde_json::Value> = inventory[1]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let value = t[2].as_str().unwrap();
            let kind = ["mr1", "mk1", "md1"]
                .into_iter()
                .find(|p| value.starts_with(p))
                .unwrap_or("seed");
            serde_json::json!({"index":i,"kit":t[0],"label":t[1],"kind":kind,
                "state":"verified","copies":[{"form":"paper"}]})
        })
        .collect();
    let network = mr_codec::sitting::plan::parse(approval["plan"].as_str().unwrap().as_bytes())
        .unwrap()
        .network;
    let receipt = serde_json::json!({
        "format":"refugium-sitting-receipt-1",
        "core_sha256":hex(core.to_string().as_bytes()),
        "inventory_sha256":hex(core["inventory"].as_str().unwrap().as_bytes()),
        "network":network,"test_network_skip":false,"wallet_check":"passed",
        "made_by":"mr-sitting 0.0.0 (00000000)","seeds":[],"items":items,
        "creator_sheet":"none","bags":[],"seedhammer_cleared":false,"recovery":[]});
    serde_json::json!({"core":core,"format":"refugium-offline-result-2","receipt":receipt})
}

pub fn result_for(a: &serde_json::Value, text: &str) -> serde_json::Value {
    if refugium_view::create::CreateModel::offline_request(a, Some(text)).is_ok() {
        v2_result(a, text)
    } else {
        // The finalizer refuses `text`: a v2 file of this approval whose `core.handback` is
        // `text`; the import re-makes the core from it and refuses before any receipt check.
        use sha2::Digest;
        let approval = format!("{:x}", sha2::Sha256::digest(a.to_string().as_bytes()));
        serde_json::json!({"core":{"approval":approval,"handback":text},
            "format":"refugium-offline-result-2","receipt":{}})
    }
}

/// A small card for the Open walk's rows: seeds A, B and C (a phone wallet is not part of it)
/// and one refuge any one of A and B can spend (RW-2 group C).
pub fn walk_test_input() -> refugium_view::create::walk::WalkInput {
    use mr_codec::paths::Quorum;
    use refugium_view::create::walk::{WalkInput, WalkPath, WalkRefuge, WalkSeed};
    let seed = |letter: char, person: &str| WalkSeed {
        letter,
        person: person.to_owned(),
        label: format!("Seed {letter}"),
        fp: "0123abcd".to_owned(),
        root: None,
        brought: false,
        passphrase: false,
        device: String::new(),
    };
    WalkInput {
        seeds: vec![seed('A', "Ann"), seed('B', "Bo"), seed('C', "Cy")],
        refuges: vec![WalkRefuge {
            name: "Savings".to_owned(),
            epoch: 0,
            seat_letters: vec!['A', 'B', 'C'],
            first_address: "tb1qexample".to_owned(),
            paths: vec![WalkPath {
                quorum: Quorum::Sets(vec![[0u8].into(), [1u8].into()]),
                keys: [0u8, 1].into(),
                locked: false,
            }],
        }],
        hot: None,
        phone_label: None,
        connected: false,
        skip: false,
        network: "signet".to_owned(),
        words_qr: false,
        unchecked_warn: false,
    }
}

/// The Open walk as the model keeps it, as saved bytes (input, record).
pub fn walk_bytes(w: &refugium_view::create::walk::Walk) -> (Vec<u8>, Vec<u8>) {
    (w.input().to_bytes(), w.record().to_bytes())
}

/// MOH A2 and A3: a new Create opens with "Owner and heir" picked and its two people named Owner
/// and Heir. A row about an empty start (Build my own from nothing, or a card picked by hand)
/// un-picks the card first and, when the test kept its Create handle, drops the second person and the first one's name; with no such pick it does nothing.
pub fn blank_start(app: &mr_gui::ui::AppWindow) {
    let card =
        i_slint_backend_testing::ElementHandle::find_by_accessible_label(app, "Owner and heir")
            .find(|e| {
                e.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::RadioButton)
            });
    let Some(card) = card.filter(|c| c.accessible_checked().unwrap_or(false)) else {
        return;
    };
    card.invoke_accessible_default_action();
    CREATE.with(|c| {
        if let Some(h) = c.borrow().as_ref() {
            // A fresh model: the preset's people and their ids go too.
            h.with_model(app, |m| *m = refugium_view::create::CreateModel::new());
        }
    });
}

static CONFIG_REDIRECTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Send the app-data folder the window's production services name (`APPDATA` on Windows,
/// `XDG_CONFIG_HOME` on Unix) into this test binary's scratch tree, once per process. The services
/// read those variables when the window is made (`SaveState::new`), so call this BEFORE
/// `AppWindow::new()`. With the real folder a test could write the account's own, which
/// `launcher_windows` watches. Each nextest test is its own process.
pub fn redirect_config_env() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
        std::fs::create_dir_all(root).unwrap();
        // A previous process may have used this PID. Never trust an existing marker.
        let dir = (0u64..)
            .find_map(|n| {
                let path = root.join(format!("config-redirect-{}-{n}", std::process::id()));
                match std::fs::create_dir(&path) {
                    Ok(()) => Some(path),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => None,
                    Err(e) => panic!("cannot create test config folder: {e}"),
                }
            })
            .unwrap();
        // SAFETY: called before the window and its worker threads exist.
        unsafe {
            std::env::set_var("APPDATA", &dir);
            std::env::set_var("XDG_CONFIG_HOME", &dir);
        }
        CONFIG_REDIRECTED.store(true, std::sync::atomic::Ordering::SeqCst);
    });
}

/// Require redirection before the window saves. Never inspect real config timestamps.
pub fn assert_config_redirected(_since: std::time::SystemTime) {
    use refugium_view::restore::config_dir::{ConfigEnv, ConfigOs, config_dir};
    assert!(
        CONFIG_REDIRECTED.load(std::sync::atomic::Ordering::SeqCst),
        "call common::redirect_config_env() before AppWindow::new()"
    );
    let dir = config_dir(ConfigOs::this(), &ConfigEnv::from_process())
        .expect("a folder: APPDATA or XDG_CONFIG_HOME is set");
    assert!(
        dir.starts_with(env!("CARGO_TARGET_TMPDIR")),
        "the app-data folder is not the redirected one: {dir:?}"
    );
}

/// MOH A5: Restore's "Watch this Refugium" opens the Save dialog first. This answers it: the file
/// goes to a scratch name of this test process (never the holder's folder), unencrypted, and the
/// Save ends; the wallet is made after it.
pub fn watch_save(app: &mr_gui::ui::AppWindow) {
    use mr_gui::ui::SaveLoadBridge;
    use slint::ComponentHandle;
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let sl = app.global::<SaveLoadBridge>();
    if !sl.get_save_open() {
        return;
    }
    let since = std::time::SystemTime::now();
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("watch_save");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join(format!(
        "w-{}-{}.refugium",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_file(&path);
    sl.set_save_to(path.to_string_lossy().as_ref().into());
    sl.invoke_save_press();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while sl.get_save_open() && std::time::Instant::now() < until {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_config_redirected(since);
}

/// MOH R4 checks by itself once the set is complete: let that run end, and press Check only if
/// it did not leave the wallet ready to watch.
pub fn check_unless_auto(app: &mr_gui::ui::AppWindow) {
    use slint::ComponentHandle;
    let busy = |a: &mr_gui::ui::AppWindow| {
        a.global::<mr_gui::ui::NodeBridge>().get_job_running()
            || a.global::<mr_gui::ui::RoundBridge>().get_mr_running() != 0
    };
    let until = std::time::Instant::now() + std::time::Duration::from_millis(400);
    while std::time::Instant::now() < until || busy(app) {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
        if std::time::Instant::now() > until + std::time::Duration::from_secs(60) {
            break;
        }
    }
    if !app
        .global::<mr_gui::ui::RestoreBridge>()
        .get_watch_enabled()
        && let Some(b) = ElementHandle::find_by_accessible_label(app, "Check")
            .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
    {
        b.invoke_accessible_default_action();
    }
}

/// Watch without the Save dialog.
pub fn watch_screen(app: &mr_gui::ui::AppWindow) {
    use slint::ComponentHandle;
    app.global::<mr_gui::ui::RestoreBridge>()
        .invoke_watch_screen();
}

/// The tip of a test file's chain, and its last block's time (each file's own `TIP_TIME`).
pub const TIP: u64 = 324_700;
const TIP_TIME: u64 = 1_790_985_704;

/// `getblockchaininfo` of a synced signet node at block `blocks`, its median time `mediantime`.
pub fn tip_info(blocks: u64, mediantime: u64) -> serde_json::Value {
    use refugium_node::node::{Clock, SystemClock};
    serde_json::json!({
        "chain": "signet", "blocks": blocks, "headers": blocks, "time": SystemClock.now(),
        "mediantime": mediantime, "initialblockdownload": false, "pruned": false,
        "signet_challenge": "512103ad", "bestblockhash": format!("{blocks:064x}"),
    })
}

/// The `getblockchaininfo` replies of `jobs` jobs that read this Refugium at block `blocks`: a
/// run, or one Balance read, one Receive read, one Build. Each asks three times.
pub fn jobs_at(sc: &refugium_node::fake::ScriptedCore, jobs: usize, blocks: u64, mediantime: u64) {
    for _ in 0..3 * jobs {
        sc.reply(
            refugium_node::core::Method::GetBlockchainInfo,
            tip_info(blocks, mediantime),
        );
    }
}

/// [`jobs_at`] at [`TIP`].
pub fn jobs(sc: &refugium_node::fake::ScriptedCore, n: usize) {
    jobs_at(sc, n, TIP, TIP_TIME);
}

/// A chain up to block `tip`, its last block at `time`, with `events` in it.
pub fn chain_at(
    tip: u64,
    time: u64,
    events: Vec<refugium_node::fake::FakeEvent>,
) -> refugium_node::fake::FakeChain {
    refugium_view::local::few_scripts();
    refugium_node::fake::FakeChain {
        tip,
        fork: None,
        time,
        events,
        derive: std::sync::Arc::new(|text, index| {
            refugium_view::local::address_of(text, index).unwrap_or_default()
        }),
    }
}

/// [`chain_at`] at [`TIP`].
pub fn chain_with(events: Vec<refugium_node::fake::FakeEvent>) -> refugium_node::fake::FakeChain {
    chain_at(TIP, TIP_TIME, events)
}

/// A run that reads an empty chain up to [`TIP`] and ends at Watching.
pub fn empty_chain(sc: &refugium_node::fake::ScriptedCore) {
    sc.chain(chain_with(Vec::new()));
    jobs(sc, 1);
}

/// The calls of a run held at its second batch of blocks, for a chain already in `sc`.
pub fn held_run(sc: &refugium_node::fake::ScriptedCore) -> std::sync::mpsc::Sender<()> {
    use refugium_node::core::Method;
    let info = || tip_info(TIP, TIP_TIME);
    sc.reply(Method::GetBlockchainInfo, info());
    sc.reply(
        Method::GetDescriptorActivity,
        serde_json::json!({ "activity": [] }),
    );
    let go = sc.hold();
    sc.reply(Method::GetBlockchainInfo, info());
    sc.reply(Method::GetBlockchainInfo, info());
    go
}

/// The windows' node: `sc`, which also answers a Build's calls about its transaction.
pub fn node(sc: &refugium_node::fake::ScriptedCore) -> mr_gui::node_screen::NodeFactory {
    let (sc, jobs) = (sc.clone(), sc.factory());
    Box::new(move |v| {
        // Recorded among the jobs made from `sc`.
        drop(jobs(v));
        Box::new(refugium_view::local::fake::FakeNode(sc.clone()))
    })
}

/// What a Build of 0.0015 sBTC at 1.5 sat/vB from [`two_coins`] pays in fees, in satoshis.
pub const TWO_COINS_FEE: u64 = 384;

/// Two payments of a wallet, 2 blocks deep at block `tip`: 0.00150000 to its receive descriptor
/// and 0.00050000 to its change descriptor, both at index 3, so index 0 of each stays unused.
pub fn two_coins(receive: &str, change: &str, tip: u64) -> Vec<refugium_node::fake::FakeEvent> {
    use refugium_view::local::fake::paid;
    vec![
        paid(1, "0.00150000", receive, 3, Some(tip - 1)),
        paid(2, "0.00050000", change, 3, Some(tip - 1)),
    ]
}
