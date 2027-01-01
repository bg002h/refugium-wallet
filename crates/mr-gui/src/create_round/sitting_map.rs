//! The sitting map uses only the public plan and the wallet's seat assignments.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use mr_codec::sitting::plan::{HotParent, Make, Plan};
use refugium_view::create::CreateModel;
use std::fmt::Write;

const GREEN: &str = "#286253";
const INK: &str = "#193833";
const GOLD: &str = "#965327";

fn text(x: usize, y: usize, value: &str, size: usize, ink: &str, bold: bool) -> String {
    let value = value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let weight = if bold { "bold" } else { "normal" };
    format!(
        r#"<text x="{x}" y="{y}" fill="{ink}" font-family="sans-serif" font-weight="{weight}" font-size="{size}">{value}</text>"#
    )
}

fn short(value: &str, limit: usize) -> String {
    if value.chars().count() <= limit {
        return value.to_owned();
    }
    format!("{}…", value.chars().take(limit - 1).collect::<String>())
}

fn plate(x: usize, y: usize, label: &str, ink: &str) -> String {
    format!(
        r#"<g fill="none" stroke="{ink}" stroke-width="1.6"><rect x="{x}" y="{}" width="21" height="14" rx="2"/><path d="M{} {}h10m-10 4h7"/></g>{}"#,
        y - 12,
        x + 5,
        y - 7,
        text(x + 28, y, label, 14, ink, true)
    )
}

// Draw connections behind their nodes. A shared key has one outlet, even across refuges.
fn edge(x: usize, y: usize, end: usize, to: usize, ink: &str) -> String {
    let mid = (x + end) / 2;
    format!(
        r#"<path d="M{x} {y} C{mid} {y} {mid} {to} {} {to}" fill="none" stroke="{ink}" stroke-width="2.3"/><path d="M{} {}l7 4 -7 4z" fill="{ink}"/>"#,
        end - 5,
        end - 7,
        to - 4
    )
}

struct Seed {
    holder: String,
    title: String,
    kind: &'static str,
    root: Option<u32>,
    plate: &'static str,
    seats: Vec<usize>,
}

pub(super) fn seed_name(plan: &Plan, index: usize, letter: Option<char>) -> String {
    if let Some(l) = letter {
        format!("Seed {l}")
    } else if let Some(n) = plan.seed_number(index) {
        format!("Existing seed {n}")
    } else {
        "Existing seed".into()
    }
}

pub(super) fn draw(model: &CreateModel, plan: &Plan, kits: &[(String, Vec<usize>)]) -> String {
    let mut seeds: Vec<_> = plan
        .keys
        .iter()
        .enumerate()
        .map(|(index, key)| {
            let (kind, root, backup) = match key.make {
                Make::GrownRoot(n) => (
                    "CHILD SEED",
                    Some(n),
                    if key.role == "creator" {
                        ""
                    } else {
                        "Seed plate"
                    },
                ),
                Make::Existing => ("BROUGHT SEED", None, "Plate optional"),
                Make::Draws => ("INDEPENDENT SEED", None, "Seed plate"),
            };
            Seed {
                holder: model.sitting_holder(&key.person),
                title: seed_name(plan, index, key.letter),
                kind,
                root,
                plate: backup,
                seats: key.seats.iter().map(|s| s.seat as usize).collect(),
            }
        })
        .collect();
    seeds.sort_by_key(|s| (s.root.is_none(), s.root));
    let refuges = model.sitting_refuge_seats();
    let top = 112usize;
    let mut cursor = top;
    let mut nodes = String::new();
    let mut links = String::new();
    let mut roots = std::collections::BTreeMap::<u32, Vec<usize>>::new();
    let mut outlets = Vec::new();
    for s in &seeds {
        let h = (s.seats.len() * 70 + 12).max(108);
        let cy = cursor + h / 2;
        let ink = if s.root.is_some() { GREEN } else { GOLD };
        let fill = if s.root.is_some() {
            "#e9f0e7"
        } else {
            "#f7ebd5"
        };
        let _ = write!(
            nodes,
            r#"<rect x="275" y="{}" width="214" height="96" rx="11" fill="{fill}" stroke="{ink}"/>"#,
            cy - 48
        );
        nodes += &text(292, cy - 25, s.kind, 13, ink, true);
        nodes += &text(292, cy, &s.title, 23, INK, true);
        nodes += &text(292, cy + 21, &short(&s.holder, 19), 17, INK, false);
        if !s.plate.is_empty() {
            nodes += &plate(292, cy + 41, s.plate, ink);
        }
        if let Some(n) = s.root {
            roots.entry(n).or_default().push(cy);
        }
        for (i, &seat) in s.seats.iter().enumerate() {
            let y = cy + i * 70 - (s.seats.len() - 1) * 35;
            links += &edge(489, cy, 547, y, ink);
            let _ = write!(
                nodes,
                r##"<rect x="547" y="{}" width="137" height="38" rx="19" fill="#fffdf6" stroke="{ink}"/><g fill="none" stroke="{ink}" stroke-width="2.6"><circle cx="563" cy="{y}" r="4.5"/><path d="M568 {y}h11v4m-5 -4v3"/></g>"##,
                y - 19
            );
            nodes += &text(586, y + 6, &format!("Key @{seat}"), 17, INK, true);
            let copies = kits.iter().filter(|(_, keys)| keys.contains(&seat)).count();
            if copies > 0 {
                nodes += &plate(
                    548,
                    y + 37,
                    &format!(
                        "MK1 · {copies} {}",
                        if copies == 1 { "kit" } else { "kits" }
                    ),
                    GREEN,
                );
            }
            outlets.push((seat, y));
        }
        cursor += h + 14;
    }
    let span = (cursor - top).max(refuges.len() * 108).max(140);
    for root in &plan.roots {
        if let Some(children) = roots.get(&root.number) {
            let y = (children[0] + children[children.len() - 1]) / 2;
            // One trunk, with an elbow and arrow at each child.
            let _ = write!(
                links,
                r#"<path d="M200 {y}H235 M235 {}V{}" fill="none" stroke="{GREEN}" stroke-width="3"/>"#,
                children[0],
                children[children.len() - 1]
            );
            for &child in children {
                links += &edge(235, child, 275, child, GREEN);
            }
            let _ = write!(
                nodes,
                r##"<rect x="22" y="{}" width="178" height="108" rx="12" fill="#d8e8dc" stroke="{GREEN}" stroke-width="2"/>"##,
                y - 54
            );
            nodes += &text(36, y - 29, "BIP-85 ROOT", 14, GREEN, true);
            nodes += &text(
                36,
                y,
                &short(&model.sitting_holder(&root.person), 13),
                21,
                INK,
                true,
            );
            nodes += &plate(36, y + 33, &format!("ROOT {}", root.number), GREEN);
        }
    }
    for (i, (name, seats)) in refuges.iter().enumerate() {
        let y = top + span * (2 * i + 1) / (2 * refuges.len());
        for &(seat, sy) in &outlets {
            if seats.contains(&seat) {
                links += &edge(684, sy, 772, y, "#56837b");
            }
        }
        let _ = write!(
            nodes,
            r##"<rect x="772" y="{}" width="206" height="88" rx="12" fill="#e1ece7" stroke="#577b72"/><path d="M790 {}l9 -3 9 3v8q-1 8 -9 12q-8 -4 -9 -12z" fill="none" stroke="{GREEN}" stroke-width="2"/>"##,
            y - 44,
            y - 24
        );
        nodes += &text(818, y - 11, "REFUGE", 13, GREEN, true);
        nodes += &text(790, y + 20, &short(name, 14), 21, INK, true);
    }
    let footer = top + span + 28;
    let kit_lines: usize = kits.iter().map(|(_, k)| k.len().div_ceil(7).max(1)).sum();
    let kit_bottom = footer + 58 + 27 * kit_lines;
    let height = kit_bottom + if plan.hot.is_some() { 57 } else { 17 };
    let offset = if roots.is_empty() { 250 } else { 0 };
    let width = 1000 - offset;
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><rect width="{width}" height="{height}" rx="12" fill="#f8f6ed"/>"##
    );
    svg += &text(24, 33, "REFUGIUM   /   SITTING PLAN", 14, GREEN, true);
    svg += &text(24, 73, "Your seed family tree", 32, INK, true);
    let _ = write!(svg, r#"<g transform="translate(-{offset} 0)">"#);
    svg += &links;
    svg += &nodes;
    svg += "</g>";
    let _ = write!(svg, r##"<path d="M24 {footer}h952" stroke="#c9c8b9"/>"##);
    svg += &plate(24, footer + 29, "MR1 · wallet policy", GREEN);
    svg += &text(
        248,
        footer + 29,
        "Planned copies · one MR1 per listed kit",
        16,
        INK,
        false,
    );
    let mut y = footer + 61;
    for (kit, keys) in kits {
        svg += &text(24, y, &short(kit, 22), 16, INK, true);
        if keys.is_empty() {
            svg += &text(248, y, "No MK1 plates", 16, INK, false);
            y += 27;
        } else {
            for chunk in keys.chunks(7) {
                let list = chunk
                    .iter()
                    .map(|j| format!("@{j}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                svg += &text(248, y, &format!("MK1 · {list}"), 16, GREEN, false);
                y += 27;
            }
        }
    }
    if let Some(hot) = &plan.hot {
        let parent = match &hot.parent {
            HotParent::Letter { letter, .. } => format!("Seed {letter}"),
            HotParent::Brought { person, .. } => format!(
                "{}’s brought seed",
                short(&model.sitting_holder(person), 20)
            ),
        };
        let backup = if hot.plate {
            "  ·  phone-wallet plate"
        } else {
            ""
        };
        svg += &text(
            24,
            kit_bottom + 29,
            &format!(
                "{parent}  →  {}’s phone wallet{backup}",
                short(&model.sitting_holder(&hot.holder), 20)
            ),
            18,
            INK,
            true,
        );
    }
    svg += "</svg>";
    svg
}

#[cfg(test)]
#[test]
fn skp_existing_seed_titles() {
    let Ok(mut p) = mr_codec::sitting::plan::parse(include_bytes!(
        "../../../refugium-view/tests/fixtures/w2/plan-example.txt"
    )) else {
        panic!("the plan fixture")
    };
    assert_eq!(seed_name(&p, 1, None), "Existing seed");
    p.keys[1].person = "creator".into();
    p.keys[1].role = "creator".into();
    p.keys[1].letter = None;
    p.keys[1].make = mr_codec::sitting::plan::Make::Existing;
    assert_eq!(seed_name(&p, 0, p.keys[0].letter), "Seed B");
    assert_eq!(seed_name(&p, 1, None), "Existing seed 2");
    let m = CreateModel::new();
    let svg = draw(&m, &p, &[]);
    assert!(svg.contains(">Existing seed 2</text>"));
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::draw;
    use mr_codec::sitting::plan;
    use refugium_view::create::menu::path::PathKind;
    use refugium_view::create::menu::{Band, RefugeId};
    use refugium_view::create::{CreateModel, HeirCard, Role, RowId};

    const PLAN_EXAMPLE: &str =
        include_str!("../../../refugium-view/tests/fixtures/w2/plan-example.txt");

    fn person(m: &mut CreateModel, name: &str, role: Role) -> RowId {
        let id = m.add_person();
        m.set_person_name(id, name);
        m.tick_role(id, role, true);
        id
    }

    fn add_path(m: &mut CreateModel, r: RefugeId, ticked: &[RowId], kind: PathKind) {
        m.open_picker(r);
        for t in ticked {
            m.picker_tick(*t, true);
        }
        m.picker_choose(kind);
        m.picker_add().expect("the path is added");
    }

    /// The model that feeds the diagram: the example of the plan fixture (Alice, Bob,
    /// Carol; seats @0 to @2), with Carol's heir card handed to Dana the executor, so
    /// the kits are Alice @1 @2, Bob @0 @2 and Dana @0 @1 @2 (no kit for Carol).
    #[test]
    fn sitting_map_counts_kits_per_seat_and_lists_every_kit() {
        let mut m = CreateModel::new();
        let a = m.people()[0];
        m.set_person_name(a, "Alice");
        let b = person(&mut m, "Bob", Role::Cosigner);
        let c = person(&mut m, "Carol", Role::Heir);
        let dana = person(&mut m, "Dana", Role::Helper);
        m.set_person_heir_card(c, HeirCard::Executor(Some(dana)));
        let v = m.add_refuge(Band::Vault).unwrap();
        add_path(&mut m, v, &[a, b], PathKind::Multisig);
        add_path(&mut m, v, &[c], PathKind::PrimaryHeir);
        let kits = m.sitting_public_kits();
        assert_eq!(
            kits,
            [
                ("Alice".to_owned(), vec![1, 2]),
                ("Bob".to_owned(), vec![0, 2]),
                ("Dana".to_owned(), vec![0, 1, 2]),
            ]
        );
        let plan = plan::parse(PLAN_EXAMPLE.as_bytes()).expect("the plan fixture parses");
        let svg = draw(&m, &plan, &kits);
        // Seat @0 is in Bob's and Dana's kits, @1 in Alice's and Dana's, @2 in all three.
        assert_eq!(svg.matches("MK1 · 2 kits").count(), 2, "{svg}");
        assert_eq!(svg.matches("MK1 · 3 kits").count(), 1, "{svg}");
        // The footer lists every kit by name, with its own seat list.
        for (name, list) in [
            ("Alice", "MK1 · @1, @2"),
            ("Bob", "MK1 · @0, @2"),
            ("Dana", "MK1 · @0, @1, @2"),
        ] {
            assert!(
                svg.contains(&format!(r#"font-size="16">{name}</text>"#)),
                "kit {name} is listed: {svg}"
            );
            assert!(svg.contains(&format!(">{list}</text>")), "{list}: {svg}");
        }
    }
}
