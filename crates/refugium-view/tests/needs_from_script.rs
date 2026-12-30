//! Warning F against the script itself: the template of each random refuge is taken apart, its
//! people are taken away one at a time, and whoever cannot be missed must be the one the warning
//! names. The other rows of needs_warning.rs count from the same fields as the warning; this one
//! asks what the coins will ask. Signet test wallets only.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use refugium_node::node::Tip;
use refugium_view::create::menu::path::{Field, PathKind};
use refugium_view::create::menu::{Band, RefugeId};
use refugium_view::create::{CreateModel, Role, RowId};

const NOW: u64 = 1_790_986_000;
const NAMES: [&str; 5] = ["Alice", "Bob", "Carol", "Dan", "Eve"];

struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(n).unwrap()).unwrap()
    }
}

/// Whether `text`'s script can be satisfied once every wait is over, by the seats that `has` holds.
fn opens(text: &str, has: &dyn Fn(usize) -> bool) -> bool {
    let inner = text.strip_prefix("wsh(").unwrap().strip_suffix(')');
    satisfied(inner.unwrap(), has)
}

/// The arguments between the outermost brackets.
fn arguments(text: &str) -> Vec<&str> {
    let (mut depth, mut from, mut out) = (0, 0, Vec::new());
    for (i, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&text[from..i]);
                from = i + 1;
            }
            _ => {}
        }
    }
    out.push(&text[from..]);
    out
}

fn satisfied(text: &str, has: &dyn Fn(usize) -> bool) -> bool {
    let (word, rest) = text.split_once('(').unwrap();
    let inside = rest.strip_suffix(')').unwrap();
    let word = word.rsplit(':').next().unwrap();
    let args = arguments(inside);
    let key = |a: &str| has(a.strip_prefix('@').unwrap().parse().unwrap());
    let enough = |met: usize| met >= args[0].parse::<usize>().unwrap();
    match word {
        "pk" | "pkh" => key(args[0]),
        "older" | "after" => true,
        "multi" | "sortedmulti" => enough(args[1..].iter().filter(|a| key(a)).count()),
        "thresh" => enough(args[1..].iter().filter(|a| satisfied(a, has)).count()),
        "and_v" => args.iter().all(|a| satisfied(a, has)),
        "or_i" => args.iter().any(|a| satisfied(a, has)),
        other => panic!("{other} in {text}"),
    }
}

/// The titles of the people without whom the script of `r` never opens, and how many it names.
fn needed(m: &CreateModel, r: RefugeId) -> (Vec<String>, usize) {
    let tip = Tip {
        blocks: 900_000,
        mediantime: NOW,
    };
    let text = m.template_text(r, tip);
    if m.paths(r).is_empty() {
        return (Vec::new(), 0);
    }
    let seats = m.seat_seeds();
    let named: BTreeSet<RowId> = (0..seats.len())
        .filter(|i| {
            [",", ")"]
                .iter()
                .any(|end| text.contains(&format!("@{i}{end}")))
        })
        .map(|i| seats[i].person)
        .collect();
    assert!(opens(&text, &|_| true), "{text}");
    let who = m
        .people()
        .into_iter()
        .filter(|p| named.contains(p) && !opens(&text, &|i| seats[i].person != *p))
        .map(|p| m.person_title(p))
        .collect();
    (who, named.len())
}

fn warned(m: &CreateModel, r: RefugeId) -> Option<String> {
    m.refuge_warnings(r)
        .into_iter()
        .find(|w| w.starts_with("Every way to spend from this refuge needs "))
}

/// A path through the picker, with random keys and waits. A person ticked twice is not possible
/// there: whoever has several keys has them by several paths and roles.
fn add(m: &mut CreateModel, d: &mut Dice, r: RefugeId) {
    let kinds = [
        PathKind::Multisig,
        PathKind::Multisig,
        PathKind::Multisig,
        PathKind::Decaying,
        PathKind::PrimaryHeir,
        PathKind::SecondaryHeir,
        PathKind::Emergency,
    ];
    m.open_picker(r);
    for p in m.people() {
        if d.below(3) > 0 {
            m.picker_tick(p, true);
        }
    }
    m.picker_choose(kinds[d.below(kinds.len())]);
    let Some(id) = m.picker_add() else {
        m.picker_cancel();
        return;
    };
    m.set_path_keys(id, u32::try_from(1 + d.below(5)).unwrap());
    m.set_path_keys_after(id, u32::try_from(1 + d.below(4)).unwrap());
    if d.below(2) == 0 {
        m.set_wait_on(id, true);
        m.set_field(id, Field::Wait, "30000");
    }
    m.close_editor();
}

/// What the script of `r` asks, with the person and the seed in place of each seat's number (the
/// numbers move when another refuge changes).
fn asked(m: &CreateModel, r: RefugeId) -> String {
    let tip = Tip {
        blocks: 900_000,
        mediantime: NOW,
    };
    let mut text = m.template_text(r, tip);
    for (i, s) in m.seat_seeds().iter().enumerate().rev() {
        let who = format!("<{} {s:?}>", m.person_title(s.person));
        text = text.replace(&format!("@{i}"), &who);
    }
    text
}

/// One change of a kind the screens allow.
fn change(m: &mut CreateModel, d: &mut Dice, r: RefugeId) {
    let people = m.people();
    if people.is_empty() {
        return;
    }
    let who = people[d.below(people.len())];
    let roles = [Role::Creator, Role::Cosigner, Role::Heir, Role::Helper];
    let paths = m.paths(r);
    match d.below(7) {
        0 => m.set_person_name(who, "Zoe"),
        1 | 2 => {
            let role = roles[d.below(roles.len())];
            let on = !m.person_roles(who).contains(&role);
            m.tick_role(who, role, on);
        }
        3 => m.remove_person(who),
        4 => add(m, d, r),
        5 if !paths.is_empty() => m.remove_path(paths[d.below(paths.len())]),
        _ if !paths.is_empty() => {
            m.set_path_keys(
                paths[d.below(paths.len())],
                u32::try_from(1 + d.below(5)).unwrap(),
            );
        }
        _ => {}
    }
}

#[test]
fn the_warning_names_who_the_script_cannot_miss() {
    let mut d = Dice(0x0DD5_EED5);
    let (mut warnings, mut silent, mut alone) = (0, 0, 0);
    let (mut taken, mut kept, mut again) = (0, 0, 0);
    for i in 0..3_000 {
        let n = 1 + d.below(5).min(d.below(5));
        let mut m = CreateModel::new();
        m.set_now(NOW);
        m.set_person_name(m.people()[0], NAMES[0]);
        for name in &NAMES[1..n] {
            let id = m.add_person();
            m.set_person_name(id, name);
            m.tick_role(id, Role::Cosigner, d.below(4) > 0);
            m.tick_role(id, Role::Heir, d.below(4) > 0);
        }
        let mut refuges = Vec::new();
        for (name, band) in [("Savings", Band::Vault), ("Spare", Band::Middle)] {
            let r = m.add_refuge(band).unwrap();
            m.set_refuge_name(r, name);
            for _ in 0..1 + d.below(3) {
                add(&mut m, &mut d, r);
            }
            refuges.push(r);
        }
        refuges.retain(|r| !m.paths(*r).is_empty());
        for &r in &refuges {
            let (who, named) = needed(&m, r);
            let what = format!("wallet {i}: {:?}, needs {who:?} of {named}", asked(&m, r));
            if named < 2 || who.is_empty() {
                assert_eq!(warned(&m, r), None, "{what}");
                assert_eq!(m.needs_tick(r), None, "{what}");
                if named < 2 {
                    alone += 1
                } else {
                    silent += 1
                }
                continue;
            }
            warnings += 1;
            let names = match who.as_slice() {
                [one] => one.clone(),
                [first @ .., last] => format!("{} and {last}", first.join(", ")),
                [] => unreachable!(),
            };
            let text = warned(&m, r).unwrap_or_else(|| panic!("no warning, {what}"));
            assert!(text.contains(&names), "{what}: {text}");
            assert_eq!(
                m.needs_tick(r).unwrap().label,
                format!("I understand that these coins need {names}."),
                "{what}"
            );
            assert!(!m.step_open(4), "{what}");
            m.set_needs_tick(r, true);
        }
        // A tick stands for exactly this script and these people.
        for _ in 0..3 {
            let Some(&r) = refuges.first() else { continue };
            let ticked = |m: &CreateModel, r| m.needs_tick(r).is_some_and(|t| t.ticked);
            let before: Vec<_> = refuges
                .iter()
                .map(|r| (asked(&m, *r), ticked(&m, *r)))
                .collect();
            change(&mut m, &mut d, r);
            for (r, (was, set)) in refuges.iter().zip(before) {
                let (now, still) = (asked(&m, *r), ticked(&m, *r));
                if !set {
                    assert!(!still, "wallet {i}: a tick came by itself");
                } else if was != now {
                    assert!(!still, "wallet {i}: ticked for {was}, stands for {now}");
                    taken += 1;
                } else if still {
                    kept += 1;
                } else {
                    again += 1;
                }
            }
        }
    }
    assert!(
        warnings > 500 && silent > 500 && alone > 500 && taken > 200,
        "{warnings} {silent} {alone} {taken}"
    );
    println!(
        "warned {warnings}, silent {silent}, one person {alone}, taken {taken}, kept {kept}, again {again}"
    );
}
