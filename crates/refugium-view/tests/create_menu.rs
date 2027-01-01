//! W-14 S2 S4, `create_menu.rs`: the Create wizard's "Build my own" entry
//! (design/SPEC_w14s2_s4_create.md), one test per TRACE row. The model is
//! `refugium_view::create`; each test drives it as the screens do and reads
//! back what they show. Signet test wallets only; no node but a scripted one.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[allow(dead_code)]
#[path = "support/family.rs"]
mod family;
#[path = "support/kits.rs"]
mod kits;
#[allow(dead_code)]
#[path = "support/menu_records.rs"]
mod menu_records;
#[allow(dead_code)]
#[path = "support/mint.rs"]
mod mint;
#[allow(dead_code)]
mod support;
#[path = "support/taproot.rs"]
mod taproot;

use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, Network, Node, NodeState};
use refugium_view::create::{CreateModel, Entry, Level, PathLine, RailStatus};
use refugium_view::dashboard::format::Dating;
use serde_json::{Value, json};
use support::TIP_TIME;

// ---- fixtures ---------------------------------------------------------------

/// This computer's clock in these tests (as `tests/create_round.rs`'s `NOW`).
const NOW: u64 = 1_790_986_000;

struct FixedClock(u64);

impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

const CLOCK: FixedClock = FixedClock(NOW);

/// A tip read that passes checks 5 to 7.
fn tip_reply(blocks: u64, mediantime: u64) -> Value {
    json!({
        "chain": "signet",
        "blocks": blocks,
        "headers": blocks,
        "time": NOW,
        "mediantime": mediantime,
        "initialblockdownload": false,
        "pruned": false,
        "signet_challenge": "512103ad",
    })
}

fn resolve() -> std::path::PathBuf {
    std::path::PathBuf::from("/nonexistent/signet/.cookie")
}

/// A node a Connect gave Synced, its tip at `blocks`.
fn connected(blocks: u64) -> (Node, ScriptedCore) {
    let sc = ScriptedCore::new().synced_but(
        NOW,
        Method::GetBlockchainInfo,
        tip_reply(blocks, TIP_TIME as u64),
    );
    let mut node = Node::new(Network::signet(), resolve());
    let f = sc.factory();
    node.connect_with(&f, &CLOCK, &resolve).unwrap();
    assert_eq!(node.state(), &NodeState::Synced);
    (node, sc)
}

const NO: Dating = Dating::Unknown;

// ---- G1: entry, rail, bar, intros, step 1 (S4-1, S4-2) -----------------------

// ---- G2: people and roles (S4-3) ---------------------------------------------

use refugium_view::create::{HeirCard, Role, RowId};

const ADD_FIRST: &str = "Add a participant first.";
const MAKE_CREATOR: &str =
    "Make one person the Creator: the one making this Refugium, who keeps a seed of it.";

fn bmo() -> CreateModel {
    CreateModel::new()
}

fn gate(m: &CreateModel) -> Option<String> {
    let g = m.people_gate();
    assert_eq!(g.enabled, g.reason.is_none());
    g.reason
}

#[test]
fn s4_people_gate_order() {
    let mut m = bmo();
    // A new Create starts with one Creator row.
    let people = m.people();
    assert_eq!(people.len(), 1);
    assert_eq!(m.person_roles(people[0]), [Role::Creator]);
    assert_eq!(gate(&m), None);
    // 1: no row.
    m.remove_person(people[0]);
    assert_eq!(gate(&m).as_deref(), Some(ADD_FIRST));
    // 2: a row with no role.
    let a = m.add_person();
    assert_eq!(m.person_roles(a), []);
    assert_eq!(
        gate(&m).as_deref(),
        Some("Pick a role for New participant.")
    );
    m.set_person_name(a, "Alice");
    assert_eq!(gate(&m).as_deref(), Some("Pick a role for Alice."));
    assert_eq!(m.person_notices(a), ["Pick a role for Alice."]);
    // 3: no Creator.
    m.tick_role(a, Role::Heir, true);
    assert_eq!(gate(&m).as_deref(), Some(MAKE_CREATOR));
    // 4: a second Creator (the later row is named).
    m.tick_role(a, Role::Heir, false);
    m.tick_role(a, Role::Creator, true);
    let b = m.add_person();
    m.set_person_name(b, "Bob");
    m.tick_role(b, Role::Creator, true);
    assert_eq!(
        gate(&m).as_deref(),
        Some("Only one person can be the Creator: untick Creator for Bob.")
    );
    assert_eq!(
        m.person_notices(b),
        ["Only one person can be the Creator: untick Creator for Bob."]
    );
    assert_eq!(m.person_notices(a), Vec::<String>::new());
    // 5: the Creator with another role (item 5 comes after item 4).
    m.tick_role(b, Role::Creator, false);
    m.tick_role(b, Role::Cosigner, true);
    m.tick_role(a, Role::Helper, true);
    let five = "Alice is the Creator, who holds no other role: untick their other roles.";
    assert_eq!(gate(&m).as_deref(), Some(five));
    assert_eq!(m.person_notices(a), [five]);
    m.tick_role(a, Role::Helper, false);
    assert_eq!(gate(&m), None);
    // Items 4 before 5: two Creators and the first also an Executor.
    m.tick_role(a, Role::Helper, true);
    m.tick_role(b, Role::Creator, true);
    assert_eq!(
        gate(&m).as_deref(),
        Some("Only one person can be the Creator: untick Creator for Bob.")
    );
    m.tick_role(b, Role::Creator, false);
    m.tick_role(a, Role::Helper, false);
    // 6: duplicate names; equal titles.
    m.set_person_name(b, "Alice");
    let eq = "Two people are called \"Alice\": give each their own name.";
    assert_eq!(gate(&m).as_deref(), Some(eq));
    assert_eq!(m.person_notices(a), Vec::<String>::new());
    assert_eq!(m.person_notices(b), [eq]);
    // 6: titles that differ only in capitals (earlier then later row title).
    m.set_person_name(b, "alice");
    let case = "Two people are called \"Alice\" and \"alice\": names that differ only in \
                capitals count as one. Give each their own name.";
    assert_eq!(gate(&m).as_deref(), Some(case));
    assert_eq!(m.person_notices(b), [case]);
    // Names are trimmed of outer spaces for the title.
    m.set_person_name(b, "  Alice ");
    assert_eq!(m.person_title(b), "Alice");
    assert_eq!(gate(&m).as_deref(), Some(eq));
    m.set_person_name(b, "Bob");
    assert_eq!(gate(&m), None);
    // 6: the pair is found by its later row (rows Alice, Bob, bob, alice).
    let c = m.add_person();
    m.set_person_name(c, "bob");
    m.tick_role(c, Role::Heir, true);
    let d = m.add_person();
    m.set_person_name(d, "alice");
    m.tick_role(d, Role::Heir, true);
    let later = "Two people are called \"Bob\" and \"bob\": names that differ only in \
                 capitals count as one. Give each their own name.";
    assert_eq!(gate(&m).as_deref(), Some(later));
    assert_eq!(m.person_notices(c), [later]);
    assert_eq!(m.person_notices(d), Vec::<String>::new());
    m.remove_person(c);
    m.remove_person(d);
    assert_eq!(gate(&m), None);
    // The rail follows the gate: step 3 opens only while it passes.
    assert!(m.step_open(3));
    m.set_person_name(b, "alice");
    assert!(!m.step_open(3));
}

#[test]
fn s4_role_ticks() {
    let mut m = bmo();
    let alice = m.people()[0];
    // Four checkboxes in the order Creator, Co-signer, Heir, Executor.
    assert_eq!(
        Role::ALL.map(Role::label),
        ["Creator", "Co-signer", "Heir", "Executor"]
    );
    let bob = m.add_person();
    for r in [Role::Cosigner, Role::Heir, Role::Helper] {
        m.tick_role(bob, r, true);
    }
    assert_eq!(
        m.person_roles(bob),
        [Role::Cosigner, Role::Heir, Role::Helper]
    );
    // The title fallback is the first role's, with the number it took.
    assert_eq!(m.person_title(alice), "Creator");
    assert_eq!(m.person_title(bob), "Co-signer 1");
    // A row takes the lowest number no other row holds for that role, whether
    // or not it is the row's first role; unticking frees it.
    let carol = m.add_person();
    m.tick_role(carol, Role::Heir, true);
    assert_eq!(m.person_title(carol), "Heir 2");
    let dave = m.add_person();
    m.tick_role(dave, Role::Heir, true);
    m.tick_role(dave, Role::Cosigner, true);
    assert_eq!(
        m.person_title(dave),
        "Co-signer 2",
        "first role in the fixed order"
    );
    m.tick_role(bob, Role::Cosigner, false);
    assert_eq!(m.person_title(bob), "Heir 1");
    let erin = m.add_person();
    m.tick_role(erin, Role::Cosigner, true);
    assert_eq!(m.person_title(erin), "Co-signer 1", "the freed number");
    // A name wins over the fallback.
    m.set_person_name(bob, " Bobby ");
    assert_eq!(m.person_title(bob), "Bobby");
    // Heir cards: Sealed, Open, and one Executor pill for each OTHER row that
    // ticks Executor; never one for the heir's own row.
    let labels = |m: &CreateModel, id: RowId| -> Vec<String> {
        m.person_heir_pills(id)
            .into_iter()
            .map(|p| p.label)
            .collect()
    };
    assert_eq!(
        labels(&m, bob),
        ["Sealed", "Open"],
        "Bob is his own Executor only"
    );
    let frank = m.add_person();
    m.set_person_name(frank, "Frank");
    m.tick_role(frank, Role::Helper, true);
    assert_eq!(labels(&m, bob), ["Sealed", "Open", "Executor: Frank"]);
    assert_eq!(
        labels(&m, carol),
        ["Sealed", "Open", "Executor: Bobby", "Executor: Frank"]
    );
    let pills = m.person_heir_pills(carol);
    assert_eq!(pills[0].card, HeirCard::Sealed);
    assert_eq!(pills[1].card, HeirCard::Open);
    assert_eq!(pills[3].card, HeirCard::Executor(Some(frank)));
    // A non-heir row has no pills.
    assert!(m.person_heir_pills(alice).is_empty());
}

// ---- xr-2026-11-11 slice 7, I-1 and M-2: each entry keeps its own inputs (S4-1) ----------

// ---- G3a: refuge containers and names (S4-4) -----------------------------------

use refugium_view::create::menu::Band;

#[test]
fn s4_default_name_eighth_refuge_in_one_band() {
    // Seven same-band refuges hold "Vault", "Vault 2" .. "Vault 7"; the eighth
    // (the cap) must still get the first free name, "Vault 8", not a repeat.
    let mut m = bmo();
    let ids: Vec<_> = (0..8).map(|_| m.add_refuge(Band::Vault).unwrap()).collect();
    assert_eq!(m.refuge_name(ids[0]), "Vault");
    for (i, id) in ids.iter().enumerate().skip(1) {
        assert_eq!(m.refuge_name(*id), format!("Vault {}", i + 1));
    }
    assert!(m.add_refuge(Band::Vault).is_none());
}

// ---- G3b: paths (S4-5) ----------------------------------------------------------

use refugium_view::create::menu::path::{
    EditorPart, Field, NbMode, PathId, PathKind, Unit, older_for_days,
};

/// A Create with the clock set: Alice (Creator), Bob (Heir), Carol (Heir),
/// Dan (Co-signer), Eve (Executor only); one Vault refuge.
struct World {
    m: CreateModel,
    alice: RowId,
    bob: RowId,
    carol: RowId,
    dan: RowId,
    eve: RowId,
    vault: refugium_view::create::menu::RefugeId,
}

fn person(m: &mut CreateModel, name: &str, roles: &[Role]) -> RowId {
    let id = m.add_person();
    m.set_person_name(id, name);
    for r in roles {
        m.tick_role(id, *r, true);
    }
    id
}

fn world() -> World {
    let mut m = bmo();
    m.set_now(NOW);
    let alice = m.people()[0];
    m.set_person_name(alice, "Alice");
    let bob = person(&mut m, "Bob", &[Role::Heir]);
    let carol = person(&mut m, "Carol", &[Role::Heir]);
    let dan = person(&mut m, "Dan", &[Role::Cosigner]);
    let eve = person(&mut m, "Eve", &[Role::Helper]);
    let vault = m.add_refuge(Band::Vault).unwrap();
    World {
        m,
        alice,
        bob,
        carol,
        dan,
        eve,
        vault,
    }
}

/// Add a path through the picker, as the screens do.
fn add_path(
    m: &mut CreateModel,
    r: refugium_view::create::menu::RefugeId,
    ticked: &[RowId],
    kind: PathKind,
) -> PathId {
    m.open_picker(r);
    for t in ticked {
        m.picker_tick(*t, true);
    }
    m.picker_choose(kind);
    m.picker_add().expect("the path is added")
}

#[test]
fn s4_picker_type_gating() {
    let mut w = world();
    let m = &mut w.m;
    m.open_picker(w.vault);
    // Nothing ticked: heirs "tick one person", Multisig and Decaying ask for people.
    let one_heir = "Tick one person, an heir.";
    assert_eq!(
        m.picker_pill_reason(PathKind::PrimaryHeir).as_deref(),
        Some(one_heir)
    );
    assert_eq!(
        m.picker_pill_reason(PathKind::SecondaryHeir).as_deref(),
        Some(one_heir)
    );
    assert_eq!(
        m.picker_pill_reason(PathKind::Multisig).as_deref(),
        Some("Tick at least one person.")
    );
    assert_eq!(
        m.picker_pill_reason(PathKind::Decaying).as_deref(),
        Some("Choose at least two keys: tick two people, or give one person two keys.")
    );
    assert_eq!(
        m.picker_pill_reason(PathKind::Emergency).as_deref(),
        Some("For you alone: tick only Alice.")
    );
    // The Creator ticked alone (plan leg s4-spec-r2-n3): the Creator text.
    m.picker_tick(w.alice, true);
    let creator_heir = "Alice is the Creator, who cannot also be an heir: tick an heir instead, or add one at step 2.";
    assert_eq!(
        m.picker_pill_reason(PathKind::PrimaryHeir).as_deref(),
        Some(creator_heir)
    );
    assert_eq!(
        m.picker_pill_reason(PathKind::SecondaryHeir).as_deref(),
        Some(creator_heir)
    );
    assert_eq!(m.picker_pill_reason(PathKind::Multisig), None);
    assert_eq!(m.picker_pill_reason(PathKind::Emergency), None);
    assert_eq!(
        m.picker_pill_reason(PathKind::Decaying).as_deref(),
        Some("Choose at least two keys: tick two people, or give one person two keys.")
    );
    // A non-Creator non-heir ticked alone.
    m.picker_tick(w.alice, false);
    m.picker_tick(w.dan, true);
    assert_eq!(
        m.picker_pill_reason(PathKind::PrimaryHeir).as_deref(),
        Some("Dan is not an heir: tick Heir for them at step 2.")
    );
    assert_eq!(
        m.picker_pill_reason(PathKind::Emergency).as_deref(),
        Some("For you alone: tick only Alice.")
    );
    // An heir ticked alone: both heir pills enabled.
    m.picker_tick(w.dan, false);
    m.picker_tick(w.bob, true);
    assert_eq!(m.picker_pill_reason(PathKind::PrimaryHeir), None);
    assert_eq!(m.picker_pill_reason(PathKind::SecondaryHeir), None);
    // Two ticked: heirs refuse again, Decaying opens, Emergency refuses.
    m.picker_tick(w.carol, true);
    assert_eq!(
        m.picker_pill_reason(PathKind::PrimaryHeir).as_deref(),
        Some(one_heir)
    );
    assert_eq!(m.picker_pill_reason(PathKind::Decaying), None);
    assert!(m.picker_pill_reason(PathKind::Emergency).is_some());
    // The Executor-only person is not listed.
    assert_eq!(m.picker_people(), [w.alice, w.bob, w.carol, w.dan]);
    // A chosen pill that becomes disabled is unchosen; Add is disabled.
    m.picker_choose(PathKind::Decaying);
    assert_eq!(m.picker_chosen(), Some(PathKind::Decaying));
    assert!(m.picker_add_enabled());
    m.picker_tick(w.carol, false);
    assert_eq!(m.picker_chosen(), None);
    assert!(!m.picker_add_enabled());
    assert_eq!(
        m.picker_add_reason(),
        Some("Tick who signs, then pick a kind of path.")
    );
    // A disabled pill cannot be chosen.
    m.picker_choose(PathKind::Decaying);
    assert_eq!(m.picker_chosen(), None);
    // M2: unticking the Creator unchooses Multisig when no one is left.
    m.picker_tick(w.bob, false);
    m.picker_tick(w.alice, true);
    m.picker_choose(PathKind::Multisig);
    assert_eq!(m.picker_chosen(), Some(PathKind::Multisig));
    m.picker_tick(w.alice, false);
    assert_eq!(m.picker_chosen(), None);
}

#[test]
fn s4_type_defaults() {
    let mut w = world();
    let (a, b, c, d) = (w.alice, w.bob, w.carol, w.dan);
    let v = w.vault;
    let m = &mut w.m;
    let text = |m: &CreateModel, p: PathId, f: Field| m.field_text(p, f);
    // Primary heir: wait 26,280 blocks, no Not before.
    let p = add_path(m, v, &[b], PathKind::PrimaryHeir);
    assert_eq!(text(m, p, Field::Wait), "26280");
    assert!(m.wait_on(p) && !m.nb_on(p));
    assert_eq!(m.path_keys(p), 1);
    assert_eq!(m.path_unit(p), Unit::Blocks);
    // Secondary heir: wait 65,535, Not before 105,120 blocks after Mint.
    let p = add_path(m, v, &[c], PathKind::SecondaryHeir);
    assert_eq!(text(m, p, Field::Wait), "65535");
    assert!(m.nb_on(p) && m.nb_locked(p));
    assert_eq!(m.nb_mode(p), NbMode::Blocks);
    assert_eq!(text(m, p, Field::NotBefore), "105120");
    // Emergency key: the Creator, wait 61,215.
    let p = add_path(m, v, &[a], PathKind::Emergency);
    assert_eq!(text(m, p, Field::Wait), "61215");
    assert!(m.wait_on(p) && !m.nb_on(p));
    // Multisig: majority floor(n/2)+1 for n = 1 to 6, no wait, no Not before.
    let mut crowd = vec![a, b, c, d];
    for i in 0..2 {
        crowd.push(person(m, &format!("Extra {i}"), &[Role::Cosigner]));
    }
    let want = [1, 2, 2, 3, 3, 4];
    for n in 1..=6 {
        let p = add_path(m, v, &crowd[..n], PathKind::Multisig);
        assert_eq!(m.path_keys(p), want[n - 1], "n = {n}");
        assert!(!m.wait_on(p) && !m.nb_on(p), "n = {n}");
    }
    // Decaying multisig: majority at first, 1 after; the decay wait is 52,560.
    for n in 2..=6 {
        let p = add_path(m, v, &crowd[..n], PathKind::Decaying);
        assert_eq!(m.path_keys(p), want[n - 1], "n = {n}");
        assert_eq!(m.path_keys_after(p), 1, "n = {n}");
        assert_eq!(text(m, p, Field::DecayWait), "52560");
        assert!(!m.wait_on(p) && !m.nb_on(p));
    }
}

#[test]
fn s4_editor_field_refusals() {
    let mut w = world();
    let (a, b, c) = (w.alice, w.bob, w.carol);
    let v = w.vault;
    let m = &mut w.m;
    let p = add_path(m, v, &[a], PathKind::Multisig);
    m.set_wait_on(p, true);
    // Wait, Blocks: 1 to 65,535; commas allowed.
    let blocks = "Enter a whole number of blocks from 1 to 65,535.";
    for (t, ok) in [
        ("1", true),
        ("65535", true),
        ("65,535", true),
        ("0", false),
        ("65536", false),
        ("", false),
        ("1.5", false),
        ("abc", false),
        ("-1", false),
    ] {
        m.set_field(p, Field::Wait, t);
        let r = m.field_refusal(p, Field::Wait);
        assert_eq!(r.is_none(), ok, "{t:?}");
        if !ok {
            assert_eq!(r.as_deref(), Some(blocks), "{t:?}");
        }
    }
    m.set_field(p, Field::Wait, "26280");
    assert_eq!(
        m.field_hint(p, Field::Wait).as_deref(),
        Some("About 26,280 blocks (164 to 201 days) after each deposit or refresh.")
    );
    // Days: 1 to 388.
    m.set_path_unit(p, Unit::Days);
    for (t, ok) in [("1", true), ("388", true), ("0", false), ("389", false)] {
        m.set_field(p, Field::Wait, t);
        let r = m.field_refusal(p, Field::Wait);
        assert_eq!(r.is_none(), ok, "{t:?}");
        if !ok {
            assert_eq!(
                r.as_deref(),
                Some("Enter a whole number of days from 1 to 388.")
            );
        }
    }
    m.set_field(p, Field::Wait, "90");
    assert_eq!(
        m.field_hint(p, Field::Wait).as_deref(),
        Some("Bitcoin counts a wait in days in steps of 512 seconds, so up to 388 days.")
    );
    // Not before, Blocks after Mint: 525,600 accepted, 525,601 refused.
    m.set_nb_on(p, true);
    assert_eq!(m.nb_mode(p), NbMode::Blocks);
    let nb = "Enter a whole number of blocks from 1 to 525,600.";
    for (t, ok) in [
        ("525600", true),
        ("525,600", true),
        ("1", true),
        ("525601", false),
        ("0", false),
        ("", false),
    ] {
        m.set_field(p, Field::NotBefore, t);
        let r = m.field_refusal(p, Field::NotBefore);
        assert_eq!(r.is_none(), ok, "{t:?}");
        if !ok {
            assert_eq!(r.as_deref(), Some(nb), "{t:?}");
        }
    }
    m.set_field(p, Field::NotBefore, "13140");
    assert_eq!(
        m.field_hint(p, Field::NotBefore).as_deref(),
        Some("About 13,140 blocks (82 to 101 days) after Mint.")
    );
    // A4: under 4,800 blocks the hint adds its sentence.
    let low = "Under 4,800 blocks, the Refugium may start this refuge at its next epoch, so this path may open 52,560 blocks later.";
    for (t, base, sentence) in [
        (
            "4799",
            "About 4,799 blocks (29 to 37 days) after Mint.",
            true,
        ),
        ("1", "About 1 block (9 to 11 minutes) after Mint.", true),
        (
            "4800",
            "About 4,800 blocks (30 to 37 days) after Mint.",
            false,
        ),
    ] {
        m.set_field(p, Field::NotBefore, t);
        let want = if sentence {
            format!("{base} {low}")
        } else {
            base.to_owned()
        };
        assert_eq!(
            m.field_hint(p, Field::NotBefore).as_deref(),
            Some(want.as_str()),
            "{t}"
        );
    }
    // Not before, Date: after today (2026-10-03) and no later than 2038-01-19.
    m.set_nb_mode(p, NbMode::Date);
    assert_eq!(m.field_text(p, Field::NotBefore), "");
    let date = "Enter a date as YYYY-MM-DD, after today and no later than 2038-01-19.";
    for (t, ok) in [
        ("2026-10-04", true),
        ("2038-01-19", true),
        ("2026-10-03", false),
        ("2038-01-20", false),
        ("2026-02-30", false),
        ("2027-1-05", false),
        ("2027/01/05", false),
        ("", false),
    ] {
        m.set_field(p, Field::NotBefore, t);
        let r = m.field_refusal(p, Field::NotBefore);
        assert_eq!(r.is_none(), ok, "{t:?}");
        if !ok {
            assert_eq!(r.as_deref(), Some(date), "{t:?}");
        }
    }
    m.set_field(p, Field::NotBefore, "2030-01-01");
    assert_eq!(
        m.field_hint(p, Field::NotBefore).as_deref(),
        Some("Bitcoin's date locks end at 2038-01-19. Block heights have no such limit.")
    );
    // Secondary heir, Blocks: 65,534 refused with its text, 65,535 accepted, empty refused.
    let s = add_path(m, v, &[c], PathKind::SecondaryHeir);
    let sec = "Enter a whole number of blocks from 65,535 to 525,600: a secondary heir's date is at least 65,535 blocks after Mint.";
    for (t, ok) in [
        ("65534", false),
        ("65535", true),
        ("", false),
        ("525601", false),
    ] {
        m.set_field(s, Field::NotBefore, t);
        let r = m.field_refusal(s, Field::NotBefore);
        assert_eq!(r.is_none(), ok, "{t:?}");
        if !ok {
            assert_eq!(r.as_deref(), Some(sec), "{t:?}");
        }
    }
    // Secondary heir, Date: from today + 457 days (2028-01-03).
    m.set_nb_mode(s, NbMode::Date);
    let sec_date = "Enter a date as YYYY-MM-DD, from 2028-01-03 to 2038-01-19: a secondary heir's date is at least 455 days after Mint.";
    for (t, ok) in [
        ("2028-01-03", true),
        ("2038-01-19", true),
        ("2028-01-02", false),
        ("", false),
    ] {
        m.set_field(s, Field::NotBefore, t);
        let r = m.field_refusal(s, Field::NotBefore);
        assert_eq!(r.is_none(), ok, "{t:?}");
        if !ok {
            assert_eq!(r.as_deref(), Some(sec_date), "{t:?}");
        }
    }
    // Plan leg (architect s4-build-choices-2 Q1): a comma is only a thousands separator.
    m.set_path_unit(p, Unit::Blocks);
    m.set_nb_mode(p, NbMode::Blocks);
    let bad = ["1,5", "13,14", ",26280", "26280,", "26,,280", "2,6,2,8,0"];
    for t in bad {
        m.set_field(p, Field::Wait, t);
        assert_eq!(
            m.field_refusal(p, Field::Wait).as_deref(),
            Some(blocks),
            "{t:?}"
        );
        m.set_field(p, Field::NotBefore, t);
        assert_eq!(
            m.field_refusal(p, Field::NotBefore).as_deref(),
            Some(nb),
            "{t:?}"
        );
    }
    for t in ["26,280", "26280"] {
        m.set_field(p, Field::Wait, t);
        assert_eq!(m.field_refusal(p, Field::Wait), None, "{t:?}");
    }
    m.set_field(p, Field::NotBefore, "105,120");
    assert_eq!(m.field_refusal(p, Field::NotBefore), None);
    m.set_path_unit(p, Unit::Days);
    for t in bad {
        m.set_field(p, Field::Wait, t);
        assert_eq!(
            m.field_refusal(p, Field::Wait).as_deref(),
            Some("Enter a whole number of days from 1 to 388."),
            "{t:?}"
        );
    }
    // The Not before box is ticked on a Secondary heir and unticking does nothing
    // (s4-spec-r3-i1); on other types it unticks.
    assert!(m.nb_on(s) && m.nb_locked(s));
    m.set_nb_on(s, false);
    assert!(m.nb_on(s));
    assert!(!m.nb_locked(p));
    m.set_nb_on(p, false);
    assert!(!m.nb_on(p));
    assert_eq!(m.field_refusal(p, Field::NotBefore), None);
    let _ = b;
}

#[test]
fn s4_days_encoding() {
    for (d, want) in [
        (1, 4_194_473),
        (91, 4_209_661),
        (180, 4_224_679),
        (388, 4_259_779),
    ] {
        assert_eq!(older_for_days(d), want, "d = {d}");
    }
}

#[test]
fn s4_unit_switch_empties_waits() {
    let mut w = world();
    let (a, b) = (w.alice, w.bob);
    let v = w.vault;
    let m = &mut w.m;
    let p = add_path(m, v, &[a, b], PathKind::Decaying);
    m.set_wait_on(p, true);
    m.set_field(p, Field::Wait, "1000");
    assert_eq!(m.field_refusal(p, Field::Wait), None);
    assert_eq!(m.field_refusal(p, Field::DecayWait), None);
    // The switch empties both waits; each is refused until filled; no conversion.
    m.set_path_unit(p, Unit::Days);
    assert_eq!(m.path_unit(p), Unit::Days);
    assert_eq!(m.field_text(p, Field::Wait), "");
    assert_eq!(m.field_text(p, Field::DecayWait), "");
    let days = "Enter a whole number of days from 1 to 388.";
    assert_eq!(m.field_refusal(p, Field::Wait).as_deref(), Some(days));
    assert_eq!(m.field_refusal(p, Field::DecayWait).as_deref(), Some(days));
    m.set_field(p, Field::Wait, "10");
    assert_eq!(m.field_refusal(p, Field::Wait), None);
    assert!(m.field_refusal(p, Field::DecayWait).is_some());
    // Choosing the unit already chosen empties nothing.
    m.set_path_unit(p, Unit::Days);
    assert_eq!(m.field_text(p, Field::Wait), "10");
    // And back.
    m.set_path_unit(p, Unit::Blocks);
    assert_eq!(m.field_text(p, Field::Wait), "");
    // Plan leg (architect s4-build-choices-2 Q3): the Not before pill switch empties its field.
    m.set_nb_on(p, true);
    m.set_field(p, Field::NotBefore, "5000");
    m.set_nb_mode(p, NbMode::Date);
    assert_eq!(m.field_text(p, Field::NotBefore), "");
    assert!(m.field_refusal(p, Field::NotBefore).is_some());
    m.set_field(p, Field::NotBefore, "2030-05-01");
    assert_eq!(m.field_refusal(p, Field::NotBefore), None);
    m.set_nb_mode(p, NbMode::Blocks);
    assert_eq!(m.field_text(p, Field::NotBefore), "");
    assert!(m.field_refusal(p, Field::NotBefore).is_some());
}

#[test]
fn s4_path_summaries() {
    let mut w = world();
    let (a, b, c, d) = (w.alice, w.bob, w.carol, w.dan);
    let v = w.vault;
    let m = &mut w.m;
    let rows = [
        (&[a][..], PathKind::Multisig),
        (&[a][..], PathKind::Emergency),
        (&[b][..], PathKind::PrimaryHeir),
        (&[c][..], PathKind::SecondaryHeir),
    ];
    let ids: Vec<PathId> = rows
        .iter()
        .map(|(who, k)| add_path(m, v, who, *k))
        .collect();
    grow_non_cosigners(m);
    let want = [
        "Spending path 1: Multisig: Alice alone, any time. With the applicable root and child passphrases, root 1 (Alice) can sign for Alice. Once this path opens, the root alone meets the threshold.",
        "Spending path 2: Emergency key: Alice's emergency key alone, 61,215 blocks (382 to 468 days) after each deposit. With the applicable root and child passphrases, root 1 (Alice) can sign for Alice. Once this path opens, the root alone meets the threshold.",
        "Spending path 3: Primary heir: Bob alone, 26,280 blocks (164 to 201 days) after each deposit. With the applicable root and child passphrases, root 1 (Alice) can sign for Bob. Once this path opens, the root alone meets the threshold.",
        "Spending path 4: Secondary heir: Carol alone, from 105,120 blocks after Mint, and 65,535 blocks (409 to 501 days) after each deposit. With the applicable root and child passphrases, root 1 (Alice) can sign for Carol. Once this path opens, the root alone meets the threshold.",
    ];
    for (id, w) in ids.iter().zip(want) {
        assert_eq!(m.path_row(*id), w);
    }
    // Multisig forms: together (k = n), k of names, one person alone.
    let p = add_path(m, v, &[a, b, d], PathKind::Multisig);
    assert_eq!(
        m.path_summary(p),
        "Multisig: 2 of Alice, Bob and Dan, any time"
    );
    m.set_path_keys(p, 3);
    assert_eq!(
        m.path_summary(p),
        "Multisig: Alice, Bob and Dan together, any time"
    );
    let two = add_path(m, v, &[a, b], PathKind::Multisig);
    assert_eq!(
        m.path_summary(two),
        "Multisig: Alice and Bob together, any time"
    );
    // A wait in days; both locks.
    m.set_wait_on(two, true);
    m.set_path_unit(two, Unit::Days);
    m.set_field(two, Field::Wait, "30");
    assert_eq!(
        m.path_summary(two),
        "Multisig: Alice and Bob together, 30 days after each deposit"
    );
    m.set_nb_on(two, true);
    m.set_field(two, Field::NotBefore, "5000");
    assert_eq!(
        m.path_summary(two),
        "Multisig: Alice and Bob together, from 5,000 blocks after Mint, and 30 days after each deposit"
    );
    m.set_nb_mode(two, NbMode::Date);
    m.set_field(two, Field::NotBefore, "2030-05-01");
    assert_eq!(
        m.path_summary(two),
        "Multisig: Alice and Bob together, from 2030-05-01 (UTC), and 30 days after each deposit"
    );
    // A7: at 1 the phrases are singular.
    let one = add_path(m, v, &[a, b], PathKind::Multisig);
    m.set_wait_on(one, true);
    m.set_field(one, Field::Wait, "1");
    m.set_nb_on(one, true);
    m.set_field(one, Field::NotBefore, "1");
    assert_eq!(
        m.path_summary(one),
        "Multisig: Alice and Bob together, from 1 block after Mint, and 1 block (9 to 11 minutes) after each deposit"
    );
    m.set_path_unit(one, Unit::Days);
    m.set_field(one, Field::Wait, "1");
    assert_eq!(
        m.path_summary(one),
        "Multisig: Alice and Bob together, from 1 block after Mint, and 1 day after each deposit"
    );
    // Decaying: "<k0> of <names> <when0>, then <k1> of them once a coin has waited <w1>".
    let dp = add_path(m, v, &[a, b, d], PathKind::Decaying);
    assert_eq!(
        m.path_summary(dp),
        "Decaying multisig: 2 of Alice, Bob and Dan any time, then 1 of them once a coin has waited 52,560 blocks (328 to 402 days)"
    );
    // Plan leg s4-spec-r3-i2: the path's own wait is longer than the decay wait.
    m.set_wait_on(dp, true);
    m.set_field(dp, Field::Wait, "60000");
    assert_eq!(
        m.path_summary(dp),
        "Decaying multisig: 2 of Alice, Bob and Dan 60,000 blocks (375 to 459 days) after each deposit, then 1 of them once a coin has waited 60,000 blocks (375 to 459 days)"
    );
    m.set_field(dp, Field::Wait, "100");
    assert!(
        m.path_summary(dp)
            .ends_with("once a coin has waited 52,560 blocks (328 to 402 days)")
    );
    // Plan leg (architect s4-build-choices-2 Q4): a refused field is left out.
    let pe = add_path(m, v, &[b], PathKind::PrimaryHeir);
    m.set_field(pe, Field::Wait, "");
    assert_eq!(m.path_summary(pe), "Primary heir: Bob alone, any time");
    let dd = add_path(m, v, &[a, c, d], PathKind::Decaying);
    m.set_path_unit(dd, Unit::Days);
    assert_eq!(
        m.path_summary(dd),
        "Decaying multisig: 2 of Alice, Carol and Dan any time, then 1 of them after the wait"
    );
    m.set_wait_on(dd, true);
    m.set_field(dd, Field::Wait, "30");
    assert_eq!(
        m.path_summary(dd),
        "Decaying multisig: 2 of Alice, Carol and Dan 30 days after each deposit, then 1 of them after the wait"
    );
    // The name change renames everywhere.
    m.set_person_name(a, "Zed");
    assert!(
        m.path_summary(dp)
            .starts_with("Decaying multisig: 2 of Zed, Bob and Dan")
    );
}

#[test]
fn s4p_picker_parts() {
    let mut w = world();
    let (a, b) = (w.alice, w.bob);
    let v = w.vault;
    let m = &mut w.m;
    assert_eq!(m.picker_refuge(), None);
    m.open_picker(v);
    assert_eq!(m.picker_refuge(), Some(v));
    // Title, then one box per person with a role other than Executor, in row order.
    assert_eq!(
        refugium_view::create::menu::path::PICKER_TITLE,
        "Who can sign this path?"
    );
    assert_eq!(m.picker_people(), [a, b, w.carol, w.dan]);
    // Hint shows while a row holds only Executor.
    assert_eq!(
        m.picker_hint(),
        Some("A person who is only an executor keeps no seed, so they are not listed.")
    );
    // No person ticked and no pill chosen at open (Mutant: pre-ticks the Creator).
    assert_eq!(m.picker_ticked(), Vec::<RowId>::new());
    assert_eq!(m.picker_chosen(), None);
    assert!(!m.picker_add_enabled());
    // The five pills in order, with their info texts.
    assert_eq!(
        PathKind::ALL.map(|k| k.label()),
        [
            "Primary heir",
            "Secondary heir",
            "Multisig",
            "Decaying multisig",
            "Emergency key"
        ]
    );
    assert!(
        PathKind::PrimaryHeir
            .info()
            .starts_with("A primary heir, often a spouse,")
    );
    assert_eq!(
        PathKind::PrimaryHeir.info(),
        "A primary heir, often a spouse, can spend alone once each coin has waited: by default 26,280 blocks (about 164 days) after it was deposited or last refreshed. Refreshing your coins (sending them to a new address of this refuge) starts the wait again."
    );
    assert!(PathKind::Emergency.info().contains("zenHodl"));
    // Cancel closes the panel and changes nothing.
    m.picker_tick(a, true);
    m.picker_cancel();
    assert_eq!(m.picker_refuge(), None);
    assert!(m.paths(v).is_empty());
    assert_eq!(m.refuges(), [v]);
    // Reopened, nothing is remembered.
    m.open_picker(v);
    assert_eq!(m.picker_ticked(), Vec::<RowId>::new());
    // The hint goes when no row holds only Executor.
    m.picker_cancel();
    m.tick_role(w.eve, Role::Cosigner, true);
    m.open_picker(v);
    assert_eq!(m.picker_hint(), None);
    // Add: the path is numbered next, the panel closes, its editor opens.
    m.picker_tick(a, true);
    m.picker_choose(PathKind::Multisig);
    let p1 = m.picker_add().unwrap();
    assert_eq!(m.picker_refuge(), None);
    assert_eq!(m.editor_open(), Some(p1));
    m.open_picker(v);
    m.picker_tick(b, true);
    m.picker_choose(PathKind::Multisig);
    let p2 = m.picker_add().unwrap();
    assert_eq!(m.paths(v), [p1, p2]);
    assert!(m.path_row(p2).starts_with("Spending path 2: "));
}

#[test]
fn s4p_editor_model() {
    let mut w = world();
    let (a, b, c, d) = (w.alice, w.bob, w.carol, w.dan);
    let v = w.vault;
    let m = &mut w.m;
    // Parts in order for a Decaying multisig; fewer for a one-person path.
    let dp = add_path(m, v, &[a, b, c, d], PathKind::Decaying);
    assert_eq!(
        m.editor_parts(dp),
        [
            EditorPart::People,
            EditorPart::Keys,
            EditorPart::Units,
            EditorPart::DecayWait,
            EditorPart::Wait,
            EditorPart::NotBefore
        ]
    );
    assert_eq!(
        m.editor_people_line(dp),
        "People: Alice, Bob, Carol and Dan"
    );
    assert_eq!(
        refugium_view::create::menu::path::EDITOR_PEOPLE_HINT,
        "To change who signs, or how many keys a person holds, remove this path and add it again."
    );
    // Steppers: first 2 to n, second 1 to (first - 1).
    assert_eq!(m.keys_range(dp), Some((2, 4)));
    assert_eq!(m.path_keys(dp), 3);
    assert_eq!(m.keys_after_range(dp), Some((1, 2)));
    m.set_path_keys_after(dp, 2);
    assert_eq!(m.path_keys_after(dp), 2);
    // Lowering the first lowers the second.
    m.set_path_keys(dp, 2);
    assert_eq!(m.path_keys_after(dp), 1);
    assert_eq!(m.keys_after_range(dp), Some((1, 1)));
    // Out of range is ignored (Mutant: range 0 to n).
    m.set_path_keys(dp, 1);
    m.set_path_keys(dp, 5);
    assert_eq!(m.path_keys(dp), 2);
    // A Multisig: stepper 1 to n for n >= 2, none for one person.
    let ms = add_path(m, v, &[a, b, c], PathKind::Multisig);
    assert_eq!(m.keys_range(ms), Some((1, 3)));
    m.set_path_keys(ms, 0);
    assert_eq!(m.path_keys(ms), 2);
    let one = add_path(m, v, &[a], PathKind::Multisig);
    assert_eq!(m.keys_range(one), None);
    assert_eq!(
        m.editor_parts(one),
        [
            EditorPart::People,
            EditorPart::Units,
            EditorPart::Wait,
            EditorPart::NotBefore
        ]
    );
    // Whole numbers with or without commas.
    m.set_wait_on(one, true);
    m.set_field(one, Field::Wait, "1,000");
    assert_eq!(m.field_refusal(one, Field::Wait), None);
    // The wait and Not before fields show while their boxes are ticked.
    assert!(m.field_shown(one, Field::Wait));
    assert!(!m.field_shown(one, Field::NotBefore));
    m.set_nb_on(one, true);
    assert!(m.field_shown(one, Field::NotBefore));
    assert!(!m.field_shown(one, Field::DecayWait));
    assert_eq!(m.nb_mode(one), NbMode::Blocks);
    // Δ is fixed.
    assert_eq!(refugium_view::create::menu::path::DELTA_BLOCKS, 52_560);
    // One editor open at a time.
    m.open_editor(dp);
    assert_eq!(m.editor_open(), Some(dp));
    m.open_editor(ms);
    assert_eq!(m.editor_open(), Some(ms));
    m.close_editor();
    assert_eq!(m.editor_open(), None);
}

#[test]
fn s4p_people_rows() {
    let mut w = world();
    let (a, b, c, d) = (w.alice, w.bob, w.carol, w.dan);
    let v = w.vault;
    let m = &mut w.m;
    // A new Create starts with one Creator row; "Add a person" adds a row with no role.
    let fresh = bmo();
    assert_eq!(fresh.people().len(), 1);
    assert_eq!(fresh.person_roles(fresh.people()[0]), [Role::Creator]);
    let mut f2 = bmo();
    let n = f2.add_person();
    assert_eq!(f2.person_roles(n), Vec::<Role>::new());
    assert_eq!(f2.person_title(n), "New participant");
    // Any other role change keeps the paths (Mutant: a role change drops paths).
    let p = add_path(m, v, &[b, d], PathKind::Multisig);
    m.tick_role(b, Role::Cosigner, true);
    m.tick_role(b, Role::Heir, false);
    m.tick_role(d, Role::Heir, true);
    assert_eq!(m.paths(v), [p]);
    assert!(m.plane_notices().is_empty());
    // A name change renames everywhere.
    m.set_person_name(b, "Robert");
    assert_eq!(
        m.path_summary(p),
        "Multisig: Robert and Dan together, any time"
    );
    assert_eq!(m.editor_people_line(p), "People: Robert and Dan");
    // Amber notices under rows: two people called alike; the later row is named.
    m.set_person_name(c, "robert");
    assert_eq!(m.person_notices(b), Vec::<String>::new());
    assert_eq!(m.person_notices(c).len(), 1);
    assert!(m.person_notices(c)[0].starts_with("Two people are called \"Robert\" and \"robert\""));
    // Step 2's page texts (S4-3), verbatim.
    assert_eq!(
        refugium_view::create::menu::BMO_PEOPLE_INSTRUCTION,
        "Add each person who will hold a key, starting with yourself. Tick their roles and type their name."
    );
    assert_eq!(refugium_view::create::menu::ROLES_LABEL, "Roles");
    assert_eq!(refugium_view::create::menu::ADD_PERSON, "Add a person");
    let _ = a;
}

// ---- G3c: bands, offers, cap (S4-4) -------------------------------------------

use refugium_view::create::menu::{AXIS_ABOVE, AXIS_BELOW, CAP_REASON, Offer};

#[test]
fn s4_plane_bands_and_offers() {
    let mut w = world();
    let (alice, bob) = (w.alice, w.bob);
    let m = &mut w.m;
    // Captions and axis lines.
    assert_eq!(Band::ALL.map(Band::title), ["Everyday", "Middle", "Vault"]);
    assert_eq!(
        Band::Everyday.caption(),
        "Small amounts you spend often: one key, no wait, the cheapest to spend."
    );
    assert_eq!(
        Band::Middle.caption(),
        "Savings: a wait, a multisig, or both."
    );
    assert_eq!(
        Band::Vault.caption(),
        "Most of your coins: heirs, an emergency key and long waits. The costliest to spend."
    );
    assert_eq!(AXIS_ABOVE, "Smaller pool, cheaper to spend");
    assert_eq!(AXIS_BELOW, "Larger pool, costlier to spend");
    // Offers per band and their texts, with the Creator's title.
    assert_eq!(Band::Everyday.offers(), [Offer::Everyday]);
    assert_eq!(Band::Middle.offers(), [Offer::M1, Offer::M2, Offer::M3]);
    assert_eq!(Band::Vault.offers(), []);
    let labels: Vec<_> = Offer::ALL
        .iter()
        .map(|o| m.offer_label(*o).unwrap())
        .collect();
    assert_eq!(
        labels,
        [
            "Add: Alice alone, any time",
            "Add: Alice alone after a wait",
            "Add: Alice in a multisig",
            "Add: a multisig with a wait"
        ]
    );
    // Everyday: Multisig, the Creator, 1 key, no lock.
    let e = m.offer_press(Offer::Everyday).unwrap();
    assert_eq!(m.refuge_band(e), Some(Band::Everyday));
    let ep = m.paths(e);
    assert_eq!(ep.len(), 1);
    assert_eq!(m.path_kind(ep[0]), Some(PathKind::Multisig));
    assert_eq!(m.path_people(ep[0]), [alice]);
    assert_eq!(m.path_keys(ep[0]), 1);
    assert!(!m.wait_on(ep[0]));
    // M1: the same with a wait of 13,140 blocks.
    let m1 = m.offer_press(Offer::M1).unwrap();
    assert_eq!(m.refuge_band(m1), Some(Band::Middle));
    let p = m.paths(m1)[0];
    assert_eq!(m.path_people(p), [alice]);
    assert_eq!(m.path_keys(p), 1);
    assert!(m.wait_on(p));
    assert_eq!(m.field_text(p, Field::Wait), "13140");
    // M2: the picker opens with the Creator ticked and Multisig chosen; no path yet.
    let r2 = m.offer_press(Offer::M2).unwrap();
    assert_eq!(m.picker_refuge(), Some(r2));
    assert_eq!(m.picker_ticked(), [alice]);
    assert_eq!(m.picker_chosen(), Some(PathKind::Multisig));
    assert!(m.paths(r2).is_empty());
    m.picker_tick(bob, true);
    let p2 = m.picker_add().unwrap();
    assert_eq!(m.path_people(p2), [alice, bob]);
    assert_eq!(m.path_keys(p2), 2);
    assert!(!m.wait_on(p2));
    // M3: as M2 with a wait of 13,140 blocks.
    let r3 = m.offer_press(Offer::M3).unwrap();
    assert_eq!(m.picker_ticked(), [alice]);
    assert_eq!(m.picker_chosen(), Some(PathKind::Multisig));
    let p3 = m.picker_add().unwrap();
    assert_eq!(m.field_text(p3, Field::Wait), "13140");
    assert!(m.wait_on(p3));
    // M3 with another pill: that type's defaults, not the offer's wait.
    let r4 = m.offer_press(Offer::M3).unwrap();
    m.picker_tick(alice, false);
    m.picker_tick(bob, true);
    m.picker_choose(PathKind::PrimaryHeir);
    let p4 = m.picker_add().unwrap();
    assert_eq!(m.path_kind(p4), Some(PathKind::PrimaryHeir));
    assert_eq!(m.field_text(p4, Field::Wait), "26280");
    // Cancel on an offer's picker removes its refuge; on a plain picker it keeps it.
    let before = m.refuges();
    let r5 = m.offer_press(Offer::M2).unwrap();
    assert_eq!(m.refuges().len(), before.len() + 1);
    m.picker_cancel();
    assert_eq!(m.refuges(), before);
    assert_eq!(m.picker_refuge(), None);
    m.open_picker(r4);
    m.picker_cancel();
    assert_eq!(m.refuges(), before);
    let _ = (r3, r5);
    // Plan leg (architect s4-build-choices-2 Q5): opening the picker elsewhere cancels the open one.
    let before = m.refuges();
    let r6 = m.offer_press(Offer::M2).unwrap();
    m.open_picker(r4);
    assert_eq!(m.refuges(), before);
    assert!(!m.refuges().contains(&r6));
    assert_eq!(m.picker_refuge(), Some(r4));
    assert_eq!(m.picker_ticked(), []);
    assert_eq!(m.picker_chosen(), None);
    // Opening it again where it is open keeps its ticks and pill.
    m.picker_tick(alice, true);
    m.picker_choose(PathKind::Multisig);
    m.open_picker(r4);
    assert_eq!(m.picker_ticked(), [alice]);
    assert_eq!(m.picker_chosen(), Some(PathKind::Multisig));
    // On an offer's own refuge it keeps the offer, so Cancel still removes the refuge.
    m.picker_cancel();
    let r7 = m.offer_press(Offer::M3).unwrap();
    m.open_picker(r7);
    assert_eq!(m.picker_ticked(), [alice]);
    m.picker_cancel();
    assert!(!m.refuges().contains(&r7));
    // Plan leg (architect s4-build-choices-3 Q5): an offer pressed over an open picker cancels it.
    let before = m.refuges();
    let r8 = m.offer_press(Offer::M2).unwrap();
    let r9 = m.offer_press(Offer::M3).unwrap();
    assert!(!m.refuges().contains(&r8));
    assert_eq!(m.refuges().len(), before.len() + 1);
    assert_eq!(m.picker_refuge(), Some(r9));
    assert_eq!(m.picker_ticked(), [alice]);
    // A plain picker is only moved: its refuge stays.
    m.picker_cancel();
    m.open_picker(r4);
    let n = m.refuges().len();
    let r10 = m.offer_press(Offer::M2).unwrap();
    assert!(m.refuges().contains(&r4));
    assert_eq!(m.refuges().len(), n + 1);
    assert_eq!(m.picker_refuge(), Some(r10));
    // Everyday over M2's picker adds its refuge and path and leaves the picker open.
    let n = m.refuges().len();
    let e2 = m.offer_press(Offer::Everyday).unwrap();
    assert_eq!(m.refuges().len(), n + 1);
    assert_eq!(m.paths(e2).len(), 1);
    assert_eq!(m.picker_refuge(), Some(r10));
    assert!(m.refuges().contains(&r10));
}

#[test]
fn s4_eight_refuges_cap() {
    let mut w = world();
    let m = &mut w.m;
    // One refuge already (the Vault); seven more are allowed.
    for _ in 0..6 {
        m.add_refuge(Band::Middle).unwrap();
    }
    assert_eq!(m.refuges().len(), 7);
    assert_eq!(m.refuge_cap_reason(), None);
    assert!(m.add_refuge_enabled());
    assert!(m.offer_enabled(Offer::M1));
    let eighth = m.offer_press(Offer::Everyday);
    assert!(eighth.is_some());
    assert_eq!(m.refuges().len(), 8);
    // The ninth is refused, with one reason for every offer and Add a refuge here.
    assert_eq!(m.refuge_cap_reason(), Some(CAP_REASON));
    assert_eq!(CAP_REASON, "A Refugium holds at most 8 refuges.");
    assert!(!m.add_refuge_enabled());
    for o in Offer::ALL {
        assert!(!m.offer_enabled(o));
        assert_eq!(m.offer_press(o), None);
    }
    assert_eq!(m.add_refuge(Band::Vault), None);
    assert_eq!(m.refuges().len(), 8);
    // Removing a refuge lifts the cap.
    m.remove_refuge(eighth.unwrap());
    assert_eq!(m.refuge_cap_reason(), None);
    assert!(m.add_refuge(Band::Vault).is_some());
}

// ---- G4: derivation (S4-7 seeds, S4-8) -----------------------------------------

use mr_codec::api::{self as mr_api, KeyRequest, ScriptedIo};
use refugium_node::node::Tip;
use refugium_view::create::menu::RefugeId;
use refugium_view::create::menu::seeds::{SeedId, SeedKind};

/// The tip of the spec's rows: block 324,700 and its median time.
const G4_TIP: Tip = Tip {
    blocks: 324_700,
    mediantime: 1_790_985_704,
};

fn creator_seed(p: RowId) -> SeedId {
    SeedId {
        n: 1,
        person: p,
        kind: SeedKind::Creator,
    }
}

fn cosigner_seed(p: RowId) -> SeedId {
    SeedId {
        n: 1,
        person: p,
        kind: SeedKind::Cosigner,
    }
}

fn heir_seed(p: RowId) -> SeedId {
    SeedId {
        n: 1,
        person: p,
        kind: SeedKind::Heir,
    }
}

fn emerg(p: RowId) -> SeedId {
    SeedId {
        n: 1,
        person: p,
        kind: SeedKind::Emergency,
    }
}

/// Give each seed its letter, through spare letters so no move meets a taken one.
fn letters(m: &mut CreateModel, want: &[(SeedId, char)]) {
    for (i, (s, _)) in want.iter().enumerate() {
        m.set_seed_letter(*s, ['H', 'I', 'J', 'K', 'L', 'N'][i]);
    }
    for (s, l) in want {
        m.set_seed_letter(*s, *l);
        assert_eq!(m.seed_letter(*s), Some(*l));
    }
}

/// Alice (Creator) alone, with the clock set.
fn alice_only() -> (CreateModel, RowId) {
    let mut m = bmo();
    m.set_now(NOW);
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    (m, a)
}

/// The example's Vault (S4-8): Alice's Multisig, Alice's Emergency key, Bob
/// Primary heir, Carol Secondary heir; letters B, F, G, P.
struct Ex {
    m: CreateModel,
    a: RowId,
    b: RowId,
    c: RowId,
    vault: RefugeId,
}

fn example() -> Ex {
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Heir]);
    let c = person(&mut m, "Carol", &[Role::Heir]);
    let vault = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, vault, &[a], PathKind::Multisig);
    add_path(&mut m, vault, &[a], PathKind::Emergency);
    add_path(&mut m, vault, &[b], PathKind::PrimaryHeir);
    add_path(&mut m, vault, &[c], PathKind::SecondaryHeir);
    letters(
        &mut m,
        &[
            (creator_seed(a), 'B'),
            (emerg(a), 'F'),
            (heir_seed(b), 'G'),
            (heir_seed(c), 'P'),
        ],
    );
    Ex { m, a, b, c, vault }
}

const VAULT_TEMPLATE: &str = "wsh(or_i(pk(@0),or_i(and_v(v:pkh(@1),older(61215)),or_i(and_v(v:pkh(@2),older(26280)),and_v(v:pkh(@3),and_v(v:after(429820),older(65535)))))))";

/// S5-4's reason a letter is disabled, verbatim, with `<L>` and the other seed's title put in.
fn taken(l: char, title: &str) -> String {
    format!(
        "{l} is already {title}'s letter. The letter is engraved on each plate so people can tell plates apart; two seeds with one letter could be mixed up, the wrong plate picked up and the wrong seed restored, so a Refugium never holds two seeds with the same letter. Choose a free letter, and make this seed to fit it."
    )
}

/// S5-4's help under the pills, verbatim.
const LETTER_HELP_S5: &str = "The first word of a seed identifies its backup label. Each label from A to P covers 128 words in the English seed word list. The sitting handles this when it creates a seed. When choosing a label, use one this person hasn’t used for another seed. The words below are possible first words for this label.";

#[test]
fn s4_seed_letters() {
    let mut w = world();
    let (a, b, c, d) = (w.alice, w.bob, w.carol, w.dan);
    let v = w.vault;
    let m = &mut w.m;
    assert!(m.build_seeds().is_empty(), "no path, no seed");
    add_path(m, v, &[a], PathKind::Multisig);
    add_path(m, v, &[a], PathKind::Emergency);
    add_path(m, v, &[b], PathKind::PrimaryHeir);
    add_path(m, v, &[c], PathKind::SecondaryHeir);
    // Main seeds in row order, then emergency keys; Dan and Eve (on no path) have none.
    assert_eq!(
        m.build_seeds(),
        [creator_seed(a), heir_seed(b), heir_seed(c), emerg(a)]
    );
    let titles: Vec<String> = m
        .build_seeds()
        .into_iter()
        .map(|s| m.seed_title(s))
        .collect();
    assert_eq!(
        titles,
        [
            "Alice's seed",
            "Bob's seed",
            "Carol's seed",
            "Alice's emergency key"
        ]
    );
    // Defaults: the first letter, from B (E-W2-7), that no other seed has.
    // (each seed took its letter when it appeared: Alice's seed, her emergency key, Bob, Carol)
    assert_eq!(
        [creator_seed(a), heir_seed(b), heir_seed(c), emerg(a)].map(|s| m.seed_letter(s)),
        [Some('B'), Some('D'), Some('E'), Some('C')]
    );
    // A letter another seed has is disabled, with its reason, and refused.
    assert_eq!(
        m.seed_letter_refusal(creator_seed(a), 'D').as_deref(),
        Some(taken('D', "Bob's seed").as_str())
    );
    assert_eq!(
        m.seed_letter_refusal(emerg(a), 'E').as_deref(),
        Some(taken('E', "Carol's seed").as_str())
    );
    assert_eq!(
        m.seed_letter_refusal(heir_seed(b), 'C').as_deref(),
        Some(taken('C', "Alice's emergency key").as_str())
    );
    assert_eq!(
        m.seed_letter_refusal(creator_seed(a), 'B'),
        None,
        "its own letter"
    );
    assert_eq!(m.seed_letter_refusal(creator_seed(a), 'G'), None);
    assert!(!m.set_seed_letter(creator_seed(a), 'D'));
    assert_eq!(m.seed_letter(creator_seed(a)), Some('B'));
    // A seed keeps its letter when others appear; a new seed takes the first free one.
    assert!(m.set_seed_letter(creator_seed(a), 'F'));
    let mid = m.add_refuge(Band::Middle).unwrap();
    let p = add_path(m, mid, &[a, d], PathKind::Multisig);
    assert_eq!(
        m.build_seeds(),
        [
            creator_seed(a),
            heir_seed(b),
            heir_seed(c),
            cosigner_seed(d),
            emerg(a)
        ]
    );
    assert_eq!(m.seed_letter(cosigner_seed(d)), Some('B'));
    assert_eq!(
        [creator_seed(a), heir_seed(b), heir_seed(c), emerg(a)].map(|s| m.seed_letter(s)),
        [Some('F'), Some('D'), Some('E'), Some('C')]
    );
    // ... and keeps it when another goes.
    m.remove_path(p);
    assert_eq!(
        m.build_seeds(),
        [creator_seed(a), heir_seed(b), heir_seed(c), emerg(a)]
    );
    assert_eq!(m.seed_letter(cosigner_seed(d)), None);
    assert_eq!(m.seed_letter(heir_seed(b)), Some('D'));
    // The help's shared-letter sentences.
    assert_eq!(m.seed_letter_help(), LETTER_HELP_S5);
    // A Creator whose only path is an Emergency key has only an emergency seed.
    let (mut m2, a2) = alice_only();
    let v2 = m2.add_refuge(Band::Vault).unwrap();
    add_path(&mut m2, v2, &[a2], PathKind::Emergency);
    assert_eq!(m2.build_seeds(), [emerg(a2)]);
    assert_eq!(m2.seed_title(emerg(a2)), "Alice's emergency key");
    // S5-3: a Co-signer and Heir on a Multisig and a Primary heir path has two
    // seeds, the Co-signer seed first, titled by kind; the Creator's is as before.
    let (mut m3, a3) = alice_only();
    let dave = person(&mut m3, "Dave", &[Role::Cosigner, Role::Heir]);
    let v3 = m3.add_refuge(Band::Vault).unwrap();
    add_path(&mut m3, v3, &[a3, dave], PathKind::Multisig);
    add_path(&mut m3, v3, &[dave], PathKind::PrimaryHeir);
    assert_eq!(
        m3.build_seeds(),
        [creator_seed(a3), cosigner_seed(dave), heir_seed(dave)]
    );
    let titles: Vec<String> = m3
        .build_seeds()
        .into_iter()
        .map(|s| m3.seed_title(s))
        .collect();
    assert_eq!(
        titles,
        ["Alice's seed", "Dave's Co-signer seed", "Dave's Heir seed"]
    );
}

/// The key records of the seats, then `api::create` as `mr create` calls it
/// (in-memory I/O, no node): `(exit code, stderr)`. `words` names the test
/// wallet of each seed (its letter must be that wallet's block).
fn mr_run(m: &CreateModel, words: &[(SeedId, &str)], hot: bool) -> (u8, String, String) {
    let mut r = m.mint_request(G4_TIP);
    let recs: Vec<String> = m
        .seat_seeds()
        .iter()
        .enumerate()
        .map(|(s, sd)| {
            let word = words
                .iter()
                .find(|(x, _)| x == sd)
                .expect("a word per seed")
                .1;
            let rec = menu_records::RECORDS
                .iter()
                .find(|(w, j, _)| *w == word && *j as usize == s)
                .expect("a record per seat");
            rec.2.to_owned()
        })
        .collect();
    r.keys = KeyRequest {
        keys: recs,
        ..KeyRequest::default()
    };
    r.hot_cold_seed = hot;
    let file = r.shapes.clone();
    let mut io = ScriptedIo::new("");
    let o = mr_api::create(r, mr_api::Network::Signet, &mut io);
    if let Some(f) = file {
        let _ = std::fs::remove_file(f);
    }
    let err = o.stderr().to_string();
    (o.code(), err, o.stdout().to_string())
}

#[test]
fn s4_request_fields() {
    let ex = example();
    let c = ex.c;
    let a = ex.a;
    let mut m = ex.m.clone();
    let eve = person(&mut m, "Eve", &[Role::Helper]);
    m.set_person_heir_card(c, HeirCard::Executor(Some(eve)));
    let r = m.mint_request(G4_TIP);
    assert_eq!(
        r.role,
        [
            "creator=creator:B,F",
            "heir1=heir:G",
            "heir2=heir:P",
            "helper1=helper"
        ]
    );
    assert_eq!(r.heir_card, ["heir1=sealed", "heir2=executor:helper1"]);
    assert_eq!(r.seat_map.as_deref(), Some("B,F,G,P"));
    assert_eq!(
        (r.preset.as_deref(), r.template_preset.as_deref()),
        (None, None)
    );
    assert_eq!(r.template, None);
    assert!(r.no_other_cards_on_these_paths && !r.hot_cold_seed);
    assert_eq!((r.height, r.time), (Some(324_700), Some(1_790_985_704)));
    // `shapes` is a file holding the shapes text.
    let f = r.shapes.clone().expect("a shapes file");
    assert_eq!(std::fs::read_to_string(&f).unwrap(), m.shapes_text(G4_TIP));
    let _ = std::fs::remove_file(&f);
    // (E3) main letter P, emergency letter F: `creator:P,F`, not sorted.
    let mut m = ex.m.clone();
    letters(
        &mut m,
        &[(heir_seed(c), 'C'), (creator_seed(a), 'P'), (emerg(a), 'F')],
    );
    let r = m.mint_request(G4_TIP);
    assert_eq!(r.role[0], "creator=creator:P,F");
    if let Some(f) = r.shapes.clone() {
        let _ = std::fs::remove_file(f);
    }
    // (E4) a Creator whose only path is an Emergency key: `creator:F`.
    let (mut m, a2) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a2], PathKind::Emergency);
    letters(&mut m, &[(emerg(a2), 'F')]);
    let r = m.mint_request(G4_TIP);
    assert_eq!(r.role, ["creator=creator:F"]);
    assert_eq!(r.seat_map.as_deref(), Some("F"));
    if let Some(f) = r.shapes.clone() {
        let _ = std::fs::remove_file(f);
    }
    // Co-signer and Heir on one row; Heir and Executor on another; numbers by
    // role: Bob Heir, then Dan Co-signer, then Bob Co-signer.
    let (mut m, a) = alice_only();
    let bob = person(&mut m, "Bob", &[Role::Heir]);
    let dan = person(&mut m, "Dan", &[Role::Cosigner]);
    m.tick_role(bob, Role::Cosigner, true);
    let eve = person(&mut m, "Eve", &[Role::Heir, Role::Helper]);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a, bob, dan], PathKind::Multisig);
    add_path(&mut m, v, &[eve], PathKind::PrimaryHeir);
    letters(
        &mut m,
        &[
            (creator_seed(a), 'B'),
            (cosigner_seed(bob), 'G'),
            (cosigner_seed(dan), 'M'),
            (heir_seed(eve), 'P'),
        ],
    );
    let r = m.mint_request(G4_TIP);
    assert_eq!(
        r.role,
        [
            "creator=creator:B",
            "cosigner2=cosigner:G",
            "cosigner2=heir:G",
            "cosigner1=cosigner:M",
            "heir2=heir:P",
            "heir2=helper"
        ]
    );
    assert_eq!(r.heir_card, ["cosigner2=sealed", "heir2=sealed"]);
    assert_eq!(r.seat_map.as_deref(), Some("B,G,M,P"));
    if let Some(f) = r.shapes.clone() {
        let _ = std::fs::remove_file(f);
    }
    // S5-3: Bob on a Primary heir path too has a Co-signer seed (G) and an Heir
    // seed (N): each role value lists its own seed's letter.
    let mid = m.add_refuge(Band::Middle).unwrap();
    add_path(&mut m, mid, &[bob], PathKind::PrimaryHeir);
    letters(&mut m, &[(heir_seed(bob), 'N')]);
    let r = m.mint_request(G4_TIP);
    assert_eq!(
        r.role,
        [
            "creator=creator:B",
            "cosigner2=cosigner:G",
            "cosigner2=heir:N",
            "cosigner1=cosigner:M",
            "heir2=heir:P",
            "heir2=helper"
        ]
    );
    if let Some(f) = r.shapes.clone() {
        let _ = std::fs::remove_file(f);
    }
}

/// Seat numbers mr's `--hot-cold-seed` warnings name ("seat @N's seed alone spends").
fn named_seats(err: &str) -> Vec<usize> {
    let mut v = Vec::new();
    for l in err
        .lines()
        .filter(|l| l.contains("`--hot-cold-seed`: seat @"))
    {
        let rest = l
            .split("`--hot-cold-seed`: seat @")
            .nth(1)
            .unwrap_or_else(|| panic!("a seat in: {err}"));
        let n: String = rest.chars().take_while(char::is_ascii_digit).collect();
        v.push(n.parse().unwrap());
    }
    v
}

const ONE_SEED: &str =
    "can spend alone at once or within about 15 days, and is also one key of a multisig.";
const MANY_SEEDS: &str =
    "can each spend alone at once or within about 15 days, and each is also one key of a multisig.";

/// Run `api::create` without and with the consent: the seeds the model names
/// are the seats mr's warning lines name, and mr refuses without the consent
/// exactly when it names one. Returns the seeds named and the refusal line.
fn hc_check(
    m: &CreateModel,
    words: &[(SeedId, &str)],
    what: &str,
) -> (Vec<SeedId>, Option<String>) {
    let (code, err, _) = mr_run(m, words, true);
    assert_eq!(code, 0, "{what}: with the consent: {err}");
    let seats = m.seat_seeds();
    let mut named: Vec<SeedId> = Vec::new();
    for n in named_seats(&err) {
        let s = seats[n];
        if !named.contains(&s) {
            named.push(s);
        }
    }
    named.sort_by_key(|s| (s.person.0, s.is_emergency()));
    let mut ours = m.hot_cold_seeds(G4_TIP);
    ours.sort_by_key(|s| (s.person.0, s.is_emergency()));
    assert_eq!(ours, named, "{what}: the seeds named");
    let (code, err, _) = mr_run(m, words, false);
    let mut refusal = None;
    if named.is_empty() {
        assert_eq!(code, 0, "{what}: no refusal: {err}");
        assert_eq!(m.hot_cold_label(G4_TIP), None, "{what}: no label");
    } else {
        // The hot-cold refusal is a guardrail `--hot-cold-seed` waives: REFUSED (8),
        // the constellation exit codes' test 5 (mr-codec E105).
        assert_eq!(code, 8, "{what}: refused: {err}");
        let line = err
            .lines()
            .find(|l| l.contains("--hot-cold-seed"))
            .unwrap_or_else(|| panic!("{what}: a refusal line: {err}"));
        refusal = Some(line.to_owned());
        let titles: Vec<String> = m
            .hot_cold_seeds(G4_TIP)
            .into_iter()
            .map(|s| m.seed_title(s))
            .collect();
        let want = if titles.len() == 1 {
            format!("I accept: {} {ONE_SEED}", titles[0])
        } else {
            let (last, rest) = titles.split_last().unwrap();
            format!("I accept: {} and {last} {MANY_SEEDS}", rest.join(", "))
        };
        assert_eq!(m.hot_cold_label(G4_TIP), Some(want), "{what}: label");
    }
    (named, refusal)
}

/// Alice (Creator) and, when asked, Dan (Co-signer) and Bob (Heir).
fn hc_model(dan: bool, bob: bool) -> (CreateModel, RowId, Option<RowId>, Option<RowId>) {
    let (mut m, a) = alice_only();
    let b = bob.then(|| person(&mut m, "Bob", &[Role::Cosigner]));
    let d = dan.then(|| person(&mut m, "Dan", &[Role::Cosigner]));
    (m, a, d, b)
}

fn hc_words(a: RowId, d: Option<RowId>, b: Option<RowId>) -> Vec<(SeedId, &'static str)> {
    let mut w = vec![(creator_seed(a), "bacon")];
    if let Some(d) = d {
        w.push((cosigner_seed(d), "slice"));
    }
    if let Some(b) = b {
        w.push((cosigner_seed(b), "gas"));
    }
    w
}

fn hc_letters(m: &mut CreateModel, a: RowId, d: Option<RowId>, b: Option<RowId>) {
    let mut want = vec![(creator_seed(a), 'B')];
    if let Some(d) = d {
        want.push((cosigner_seed(d), 'M'));
    }
    if let Some(b) = b {
        want.push((cosigner_seed(b), 'G'));
    }
    letters(m, &want);
}

#[derive(Clone, Copy)]
enum Lock {
    Free,
    Wait(&'static str, bool),
    Nb(&'static str),
}

fn hc_lock(m: &mut CreateModel, p: PathId, decaying: bool, lock: Lock) {
    match lock {
        Lock::Free => {}
        Lock::Wait(n, days) => {
            if days {
                m.set_path_unit(p, Unit::Days);
            }
            m.set_wait_on(p, true);
            m.set_field(p, Field::Wait, n);
            assert_eq!(m.field_refusal(p, Field::Wait), None);
            if decaying {
                m.set_field(p, Field::DecayWait, n);
                assert_eq!(m.field_refusal(p, Field::DecayWait), None);
            }
        }
        Lock::Nb(n) => {
            m.set_nb_on(p, true);
            m.set_field(p, Field::NotBefore, n);
            assert_eq!(m.field_refusal(p, Field::NotBefore), None);
        }
    }
}

#[test]
fn s4_hot_cold_consent() {
    use refugium_view::create::{Consent, menu::Band as B};
    assert_eq!(
        Consent::from_flag("--hot-cold-seed"),
        Some(Consent::HotColdSeed)
    );
    // The grid: a one-person path, a Multisig with k = 1 and a Decaying
    // multisig with k1 = 1, each with every lock, with and without a Multisig
    // with k = 2 holding the same seed.
    let locks = [
        ("no lock", Lock::Free),
        ("wait 2,016 blocks", Lock::Wait("2016", false)),
        ("wait 2,017 blocks", Lock::Wait("2017", false)),
        ("wait 15 days", Lock::Wait("15", true)),
        ("wait 16 days", Lock::Wait("16", true)),
        ("Not before +1", Lock::Nb("1")),
        ("Not before +10,000", Lock::Nb("10000")),
    ];
    let (mut some, mut none) = (0, 0);
    for (kind, name) in ["one person", "multisig k=1", "decaying k1=1"]
        .into_iter()
        .enumerate()
    {
        for (lname, lock) in locks {
            for quorum in [false, true] {
                let two = kind > 0 || quorum;
                let (mut m, a, d, _) = hc_model(two, false);
                let e = m.add_refuge(B::Everyday).unwrap();
                let p = match kind {
                    0 => add_path(&mut m, e, &[a], PathKind::Multisig),
                    1 => {
                        let p = add_path(&mut m, e, &[a, d.unwrap()], PathKind::Multisig);
                        m.set_path_keys(p, 1);
                        p
                    }
                    _ => add_path(&mut m, e, &[a, d.unwrap()], PathKind::Decaying),
                };
                hc_lock(&mut m, p, kind == 2, lock);
                if quorum {
                    let q = m.add_refuge(B::Middle).unwrap();
                    add_path(&mut m, q, &[a, d.unwrap()], PathKind::Multisig);
                }
                hc_letters(&mut m, a, d, None);
                let what = format!("{name}, {lname}, quorum {quorum}");
                let (named, _) = hc_check(&m, &hc_words(a, d, None), &what);
                if named.is_empty() {
                    none += 1;
                } else {
                    some += 1;
                }
            }
        }
    }
    assert!(
        some >= 6 && none >= 6,
        "the grid has both outcomes: {some} named, {none} not"
    );
    // S4-M03: Everyday plus M2.
    let (mut m, a, d, _) = hc_model(true, false);
    let e = m.add_refuge(B::Everyday).unwrap();
    add_path(&mut m, e, &[a], PathKind::Multisig);
    let q = m.add_refuge(B::Middle).unwrap();
    add_path(&mut m, q, &[a, d.unwrap()], PathKind::Multisig);
    hc_letters(&mut m, a, d, None);
    let (named, refusal) = hc_check(&m, &hc_words(a, d, None), "S4-M03");
    assert_eq!(named, [creator_seed(a)]);
    assert_eq!(
        m.hot_cold_label(G4_TIP).as_deref(),
        Some(
            "I accept: Alice's seed can spend alone at once or within about 15 days, and is also one key of a multisig."
        )
    );
    // mr's refusal maps to the tick; Guided shows it, Advanced too.
    let (node, _sc) = connected(324_700);
    let line = refusal.unwrap();
    assert!(m.consent_offers(&node).is_empty());
    m.note_refusal(&[line], G4_TIP);
    let label = m.hot_cold_label(G4_TIP).unwrap();
    for level in [Level::Guided, Level::Advanced] {
        m.set_level(level);
        let offers = m.consent_offers(&node);
        assert_eq!(offers.len(), 1, "{level:?}");
        assert_eq!(offers[0].consent, Consent::HotColdSeed);
        assert_eq!(offers[0].label.to_string(), label);
        assert!(!offers[0].ticked);
    }
    // A consent only Advanced shows stays unshown in Guided.
    m.note_refusal(&["mr: x; pass `--same-seed` to accept".to_owned()], G4_TIP);
    m.set_level(Level::Guided);
    assert_eq!(m.consent_offers(&node).len(), 1);
    m.set_level(Level::Advanced);
    assert_eq!(m.consent_offers(&node).len(), 2);
    // S4-M03c: Everyday plus a Decaying multisig with the Creator.
    let (mut m, a, d, b) = hc_model(true, true);
    let e = m.add_refuge(B::Everyday).unwrap();
    add_path(&mut m, e, &[a], PathKind::Multisig);
    let q = m.add_refuge(B::Middle).unwrap();
    add_path(&mut m, q, &[a, b.unwrap(), d.unwrap()], PathKind::Decaying);
    hc_letters(&mut m, a, d, b);
    let (named, _) = hc_check(&m, &hc_words(a, d, b), "S4-M03c");
    assert_eq!(named, [creator_seed(a)]);
    // S4-M03d: a wait of 2,016 blocks and a multisig, one refuge, two seats of Alice.
    let (mut m, a, d, _) = hc_model(true, false);
    let q = m.add_refuge(B::Middle).unwrap();
    let p = add_path(&mut m, q, &[a], PathKind::Multisig);
    hc_lock(&mut m, p, false, Lock::Wait("2016", false));
    add_path(&mut m, q, &[a, d.unwrap()], PathKind::Multisig);
    hc_letters(&mut m, a, d, None);
    assert_eq!(
        m.seat_seeds(),
        [creator_seed(a), creator_seed(a), cosigner_seed(d.unwrap())]
    );
    let (named, _) = hc_check(&m, &hc_words(a, d, None), "S4-M03d");
    assert_eq!(named, [creator_seed(a)]);
    // S4-M03e: a Not before 1 block out, plus a multisig, in two refuges: no consent.
    let (mut m, a, d, _) = hc_model(true, false);
    let q = m.add_refuge(B::Middle).unwrap();
    let p = add_path(&mut m, q, &[a], PathKind::Multisig);
    hc_lock(&mut m, p, false, Lock::Nb("1"));
    let q2 = m.add_refuge(B::Middle).unwrap();
    add_path(&mut m, q2, &[a, d.unwrap()], PathKind::Multisig);
    hc_letters(&mut m, a, d, None);
    let (named, _) = hc_check(&m, &hc_words(a, d, None), "S4-M03e");
    assert!(named.is_empty());
    // S4-M03f and g: a Decaying multisig with a Not before later or earlier than its decay wait.
    for (nb, want) in [("105120", false), ("10000", true)] {
        let (mut m, a, d, _) = hc_model(true, false);
        let e = m.add_refuge(B::Everyday).unwrap();
        add_path(&mut m, e, &[a], PathKind::Multisig);
        let v = m.add_refuge(B::Vault).unwrap();
        let p = add_path(&mut m, v, &[a, d.unwrap()], PathKind::Decaying);
        hc_lock(&mut m, p, true, Lock::Nb(nb));
        hc_letters(&mut m, a, d, None);
        let (named, _) = hc_check(&m, &hc_words(a, d, None), &format!("S4-M03f/g {nb}"));
        assert_eq!(!named.is_empty(), want, "{nb}");
    }
    // S4-M03h: a Decaying multisig alone, to 1 key after 2,016 blocks.
    let (mut m, a, d, _) = hc_model(true, false);
    let q = m.add_refuge(B::Middle).unwrap();
    let p = add_path(&mut m, q, &[a, d.unwrap()], PathKind::Decaying);
    m.set_field(p, Field::DecayWait, "2016");
    hc_letters(&mut m, a, d, None);
    let (named, _) = hc_check(&m, &hc_words(a, d, None), "S4-M03h");
    // Both seeds sign alone after the decay wait and both are keys of the quorum.
    assert_eq!(named, [creator_seed(a), cosigner_seed(d.unwrap())]);
    // Two and three seeds: the plural label, joined by ', ' and ' and '.
    let (mut m, a, d, b) = hc_model(true, true);
    for who in [a, d.unwrap(), b.unwrap()] {
        let e = m.add_refuge(B::Everyday).unwrap();
        add_path(&mut m, e, &[who], PathKind::Multisig);
    }
    let q = m.add_refuge(B::Middle).unwrap();
    add_path(&mut m, q, &[a, b.unwrap(), d.unwrap()], PathKind::Multisig);
    hc_letters(&mut m, a, d, b);
    let (named, _) = hc_check(&m, &hc_words(a, d, b), "three seeds");
    assert_eq!(named.len(), 3);
    assert_eq!(
        m.hot_cold_label(G4_TIP).as_deref(),
        Some(
            "I accept: Alice's seed, Dan's seed and Bob's seed can each spend alone at once or within about 15 days, and each is also one key of a multisig."
        )
    );
}

// ---- G5: warnings and gate (S4-6) --------------------------------------------

use refugium_view::create::menu::RefugePart as Part;

fn set_wait(m: &mut CreateModel, p: PathId, n: &str) {
    m.set_wait_on(p, true);
    m.set_field(p, Field::Wait, n);
    assert_eq!(m.field_refusal(p, Field::Wait), None, "wait {n}");
}

fn never_opens(j: usize, i: usize) -> String {
    format!(
        "Spending path {j} never opens first: spending path {i} lets the same people spend as soon or sooner. Move it to a refuge of its own, or remove it."
    )
}

/// A refuge's Warning A lines.
fn dom(m: &CreateModel, r: RefugeId) -> Vec<String> {
    m.refuge_warnings(r)
        .into_iter()
        .filter(|t| t.contains("never opens"))
        .collect()
}

#[test]
fn s4_dominated_path_warning() {
    let mut w = world();
    let (alice, bob, v) = (w.alice, w.bob, w.vault);
    let m = &mut w.m;
    // A Primary heir and a Secondary heir path for the same heir: the secondary is dominated.
    add_path(m, v, &[bob], PathKind::PrimaryHeir);
    add_path(m, v, &[bob], PathKind::SecondaryHeir);
    assert_eq!(dom(m, v), [never_opens(2, 1)]);
    // The Secondary heir added before the Primary heir: path 1 is warned, naming path 2.
    let e = m.add_refuge(Band::Middle).unwrap();
    add_path(m, e, &[bob], PathKind::SecondaryHeir);
    add_path(m, e, &[bob], PathKind::PrimaryHeir);
    assert_eq!(dom(m, e), [never_opens(1, 2)]);
    // The Creator alone any time with the Creator in a multisig: the multisig is dominated.
    let c = m.add_refuge(Band::Everyday).unwrap();
    add_path(m, c, &[alice], PathKind::Multisig);
    add_path(m, c, &[alice, bob], PathKind::Multisig);
    assert_eq!(dom(m, c), [never_opens(2, 1)]);
    // An emergency key is another seed from the main one: no warning.
    let x = m.add_refuge(Band::Vault).unwrap();
    add_path(m, x, &[alice], PathKind::Multisig);
    add_path(m, x, &[alice], PathKind::Emergency);
    assert!(dom(m, x).is_empty());
    // Two equal paths: only the later is warned.
    let y = m.add_refuge(Band::Middle).unwrap();
    add_path(m, y, &[bob], PathKind::PrimaryHeir);
    add_path(m, y, &[bob], PathKind::PrimaryHeir);
    assert_eq!(dom(m, y), [never_opens(2, 1)]);
}

#[test]
fn s4p_domination_phases() {
    let mut w = world();
    let (alice, bob, dan, v) = (w.alice, w.bob, w.dan, w.vault);
    let m = &mut w.m;
    // Units must match: 10 days against 20 blocks is no domination.
    let p1 = add_path(m, v, &[bob], PathKind::PrimaryHeir);
    m.set_path_unit(p1, Unit::Days);
    set_wait(m, p1, "10");
    let p2 = add_path(m, v, &[bob], PathKind::PrimaryHeir);
    set_wait(m, p2, "20");
    assert!(
        !m.refuge_warnings(v)
            .iter()
            .any(|t| t.contains("never opens"))
    );
    // The same unit: 10 days dominates 20 days.
    m.set_path_unit(p2, Unit::Days);
    set_wait(m, p2, "20");
    assert_eq!(
        m.refuge_warnings(v)
            .iter()
            .filter(|t| t.contains("never opens"))
            .collect::<Vec<_>>(),
        [&never_opens(2, 1)]
    );
    // Not before kinds must match: a Blocks one does not dominate a Date one.
    let e = m.add_refuge(Band::Middle).unwrap();
    let q1 = add_path(m, e, &[bob], PathKind::SecondaryHeir);
    let q2 = add_path(m, e, &[bob], PathKind::SecondaryHeir);
    m.set_nb_mode(q1, NbMode::Blocks);
    m.set_field(q1, Field::NotBefore, "100000");
    m.set_nb_mode(q2, NbMode::Date);
    m.set_field(q2, Field::NotBefore, "2038-01-01");
    assert_eq!(m.field_refusal(q2, Field::NotBefore), None);
    assert!(
        m.refuge_warnings(e)
            .iter()
            .all(|t| !t.contains("never opens"))
    );
    // A Decaying multisig has two phases; it names the lowest dominating path.
    let d = m.add_refuge(Band::Vault).unwrap();
    let who = [alice, bob, dan];
    let m1 = add_path(m, d, &who, PathKind::Multisig);
    m.set_path_keys(m1, 1);
    let m2 = add_path(m, d, &who, PathKind::Multisig);
    m.set_path_keys(m2, 2);
    add_path(m, d, &who, PathKind::Decaying);
    let ws: Vec<String> = m
        .refuge_warnings(d)
        .into_iter()
        .filter(|t| t.contains("never opens"))
        .collect();
    assert_eq!(ws, [never_opens(2, 1), never_opens(3, 1)]);
}

#[test]
fn s4_short_heir_wait_warning() {
    use refugium_view::dashboard::format::wait_text;
    let mut w = world();
    let (alice, bob, carol, v) = (w.alice, w.bob, w.carol, w.vault);
    let m = &mut w.m;
    let short = |name: &str, b: u32| {
        format!(
            "{name} can spend alone {} after each deposit or refresh ({} blocks), under the suggested 13,140 blocks (about 3 months).",
            wait_text(b),
            if b >= 1000 {
                format!("{},{:03}", b / 1000, b % 1000)
            } else {
                b.to_string()
            }
        )
    };
    let warn = |m: &CreateModel| -> Vec<String> {
        m.refuge_warnings(v)
            .into_iter()
            .filter(|t| t.contains("can spend alone"))
            .collect()
    };
    let p = add_path(m, v, &[bob], PathKind::PrimaryHeir);
    set_wait(m, p, "13139");
    assert_eq!(warn(m), [short("Bob", 13139)]);
    set_wait(m, p, "13140");
    assert!(warn(m).is_empty());
    // Days: 90 warns, 91 does not.
    m.set_path_unit(p, Unit::Days);
    set_wait(m, p, "90");
    assert_eq!(
        warn(m),
        [
            "Bob can spend alone 90 days after each deposit or refresh, under the suggested 91 days (about 3 months)."
        ]
    );
    set_wait(m, p, "91");
    assert!(warn(m).is_empty());
    m.remove_path(p);
    // A Multisig with k = 1 and two heirs: one warning per heir, in step 2's order.
    let q = add_path(m, v, &[bob, carol], PathKind::Multisig);
    m.set_path_keys(q, 1);
    set_wait(m, q, "1000");
    assert_eq!(warn(m), [short("Bob", 1000), short("Carol", 1000)]);
    // A Not before ends the warning.
    m.set_nb_on(q, true);
    m.set_field(q, Field::NotBefore, "1");
    assert!(warn(m).is_empty());
    m.remove_path(q);
    // A Decaying multisig with k1 = 1 tests the second phase's wait (the larger).
    let d = add_path(m, v, &[alice, bob, carol], PathKind::Decaying);
    m.set_path_keys(d, 3);
    m.set_path_keys_after(d, 1);
    set_wait(m, d, "100");
    m.set_field(d, Field::DecayWait, "5000");
    assert_eq!(warn(m), [short("Bob", 5000), short("Carol", 5000)]);
    // Two keys after the wait: Bob and Carol do not spend alone.
    m.set_path_keys_after(d, 2);
    assert!(warn(m).is_empty());
    m.remove_path(d);
    // A 1-day wait reads "1 day" (architect s4-build-choices-4 Q3.9).
    let one = add_path(m, v, &[bob], PathKind::PrimaryHeir);
    m.set_path_unit(one, Unit::Days);
    set_wait(m, one, "1");
    assert_eq!(
        warn(m),
        [
            "Bob can spend alone 1 day after each deposit or refresh, under the suggested 91 days (about 3 months)."
        ]
    );
    m.remove_path(one);
    // Warning A's come before B's and D's, whatever the path order (Q3.8).
    let e = m.add_refuge(Band::Middle).unwrap();
    let first = add_path(m, e, &[bob], PathKind::PrimaryHeir);
    set_wait(m, first, "100");
    add_path(m, e, &[bob], PathKind::SecondaryHeir);
    assert_eq!(
        m.refuge_warnings(e),
        [
            never_opens(2, 1),
            short("Bob", 100),
            "Alice is on no spending path of this refuge: once it is funded, Alice can never spend it or take it back.".to_owned(),refugium_words::create::LW_20.replace("{firsts}","Bob alone, 100 blocks (15 to 19 hours) after each deposit")
        ]
    );
}

#[test]
fn s4_creator_never_spends_warning() {
    let mut w = world();
    let (alice, bob, v) = (w.alice, w.bob, w.vault);
    let m = &mut w.m;
    let e = m.add_refuge(Band::Everyday).unwrap();
    add_path(m, e, &[alice], PathKind::Multisig);
    add_path(m, v, &[bob], PathKind::PrimaryHeir);
    // Carol, Dan and Eve are on paths (gate item 9): in a refuge of their own.
    let x = m.add_refuge(Band::Middle).unwrap();
    add_path(m, x, &[w.carol, w.dan, w.eve], PathKind::Multisig);
    let text = "Alice is on no spending path of this refuge: once it is funded, Alice can never spend it or take it back.";
    let lock = refugium_words::create::LW_20.replace(
        "{firsts}",
        "Bob alone, 26,280 blocks (164 to 201 days) after each deposit",
    );
    assert_eq!(m.refuge_warnings(v), [text, &lock]);
    // The warned refuge's parts: Name, Paths, Warnings, the add button, Remove.
    assert_eq!(
        m.refuge_parts(v),
        [
            Part::Name,
            Part::Paths,
            Part::Warnings,
            Part::AddPath,
            Part::Remove
        ]
    );
    // A refuge with no warning has no Warnings part.
    assert!(m.refuge_warnings(e).is_empty());
    assert_eq!(
        m.refuge_parts(e),
        [Part::Name, Part::Paths, Part::AddPath, Part::Remove]
    );
    // Continue stays enabled (the refuge of Carol and Dan needs both: Warning F's tick).
    m.set_locked_tick(v, true);
    m.set_needs_tick(x, true);
    assert_eq!(
        m.refuges_gate().reason,
        None,
        "{:?}",
        m.refuges_gate_items()
    );
    assert!(m.step_open(4));
    // An Emergency key path of the Creator counts.
    add_path(m, v, &[alice], PathKind::Emergency);
    assert_eq!(m.refuge_warnings(v), [lock]);
    assert_eq!(
        m.refuge_parts(v),
        [
            Part::Name,
            Part::Paths,
            Part::Warnings,
            Part::AddPath,
            Part::Remove
        ]
    );
}

fn gate_n(m: &CreateModel) -> Vec<u8> {
    m.refuges_gate_items().iter().map(|i| i.n).collect()
}

/// Where gate item `n` shows (S4-6): items 9, 10, 11 and 13 at the top of the
/// plane, items 2 to 8 and 12 under the refuge or path they name.
fn placed(m: &CreateModel, n: u8) {
    let items: Vec<_> = m
        .refuges_gate_items()
        .into_iter()
        .filter(|i| i.n == n)
        .collect();
    assert!(!items.is_empty(), "item {n} is not in the gate");
    let top = matches!(n, 9 | 10 | 11 | 13);
    for i in items {
        assert_eq!(i.at_top(), top, "item {n} placement: {i:?}");
    }
}

fn gate_text(m: &CreateModel) -> Option<String> {
    m.refuges_gate().reason
}

/// Whether `api::create` refuses the model's request with its work-limit line.
fn mr_too_many(m: &CreateModel) -> bool {
    const W: [&str; 7] = ["bacon", "flag", "gas", "slice", "summer", "they", "zebra"];
    let mut r = m.mint_request(G4_TIP);
    let seeds = m.seat_seeds();
    let mut first = Vec::new();
    for sd in &seeds {
        if !first.contains(sd) {
            first.push(*sd);
        }
    }
    let wallet = |sd| W[first.iter().position(|x| *x == sd).unwrap() % 7];
    r.keys = KeyRequest {
        keys: seeds
            .iter()
            .enumerate()
            .map(|(s, sd)| menu_records::record(wallet(*sd), s as u32).to_owned())
            .collect(),
        ..KeyRequest::default()
    };
    let file = r.shapes.clone();
    let mut io = ScriptedIo::new("");
    let o = mr_api::create(r, mr_api::Network::Signet, &mut io);
    if let Some(f) = file {
        let _ = std::fs::remove_file(f);
    }
    let e = o.stderr().to_string();
    if e.contains("more than 4,096 spending paths") {
        return true;
    }
    assert!(
        o.code() == 0
            || e.contains("equal master fingerprints need one letter")
            || e.contains("alone spends after"),
        "mr refused before its path check: {e}"
    );
    false
}

/// `n` Co-signers named P1.. and a Vault holding one Decaying multisig of the
/// Creator and them, at `k0` keys and then `k1`.
fn decaying_world(n: usize, k0: u32, k1: u32) -> CreateModel {
    let (mut m, a) = alice_only();
    let mut who = vec![a];
    for i in 1..n {
        who.push(person(&mut m, &format!("P{i}"), &[Role::Cosigner]));
    }
    let v = m.add_refuge(Band::Vault).unwrap();
    let p = add_path(&mut m, v, &who, PathKind::Decaying);
    m.set_path_keys(p, k0);
    m.set_path_keys_after(p, k1);
    m.set_field(p, Field::DecayWait, "1000");
    m
}

#[test]
fn s4_refuges_gate_order() {
    // Item 1, then 2, 3, 4 in plane order.
    let mut w = world();
    let (alice, bob, carol, dan, v) = (w.alice, w.bob, w.carol, w.dan, w.vault);
    let m = &mut w.m;
    m.remove_refuge(v);
    assert_eq!(gate_text(m).as_deref(), Some("Add a refuge first."));
    // Architect s4-build-choices-6 Q1: item 1 is the bar's reason and is not at the top.
    placed(m, 1);
    assert!(!m.step_open(4));
    let v = m.add_refuge(Band::Vault).unwrap();
    m.set_refuge_name(v, "");
    assert_eq!(gate_n(m)[0], 2);
    placed(m, 2);
    m.set_refuge_name(v, "Vault");
    assert_eq!(
        gate_text(m).as_deref(),
        Some("Vault has no spending path: add one, or remove the refuge.")
    );
    placed(m, 3);
    // Item 4: a path with a refusing wait and a refusing Not before reports the wait (E7).
    let p = add_path(m, v, &[bob], PathKind::SecondaryHeir);
    set_wait(m, p, "1");
    m.set_field(p, Field::Wait, "0");
    m.set_field(p, Field::NotBefore, "");
    let t = gate_text(m).unwrap();
    assert!(t.starts_with("Spending path 1 of Vault: "), "{t}");
    assert_eq!(gate_n(m)[0], 4);
    placed(m, 4);
    let wait_refusal = m.field_refusal(p, Field::Wait).unwrap();
    assert_eq!(t, format!("Spending path 1 of Vault: {wait_refusal}"));
    m.remove_path(p);
    // Items 5, 6 (stale paths).
    let p = add_path(m, v, &[bob], PathKind::PrimaryHeir);
    m.tick_role(bob, Role::Heir, false);
    m.tick_role(bob, Role::Cosigner, true);
    placed(m, gate_n(m)[0]);
    assert_eq!(
        gate_text(m).as_deref(),
        Some(
            "Spending path 1 of Vault: Bob is no longer an heir. Remove this path, or make them an heir again at step 2."
        )
    );
    m.remove_path(p);
    m.tick_role(bob, Role::Cosigner, false);
    m.tick_role(bob, Role::Heir, true);
    let p = add_path(m, v, &[alice], PathKind::Emergency);
    set_wait(m, p, "61215");
    m.tick_role(alice, Role::Creator, false);
    m.tick_role(dan, Role::Creator, true);
    placed(m, gate_n(m)[0]);
    let t = gate_text(m).unwrap();
    assert!(
        t.contains("emergency keys are yours alone. Remove this path, or make Alice the Creator again at step 2."),
        "{t}"
    );
    m.tick_role(dan, Role::Creator, false);
    m.tick_role(alice, Role::Creator, true);
    // Item 7: a path with no lock that lets an heir spend alone; the first such heir.
    let q = add_path(m, v, &[bob, carol], PathKind::Multisig);
    m.set_path_keys(q, 1);
    assert_eq!(
        gate_n(m).iter().copied().min(),
        Some(7),
        "{:?}",
        m.refuges_gate_items()
    );
    placed(m, 7);
    assert_eq!(
        gate_text(m).as_deref(),
        Some(
            "Spending path 2 of Vault: Bob is an heir, and this path lets them spend alone any time. Give it a wait or a Not before."
        )
    );
    m.remove_path(q);
    // Item 8: an Emergency key with no lock.
    m.set_wait_on(p, false);
    placed(m, 8);
    let t = gate_text(m).unwrap();
    assert_eq!(
        t,
        "Spending path 1 of Vault: an emergency key needs a wait or a Not before; without one it is a second key that spends any time."
    );
    set_wait(m, p, "61215");
    // Item 9: a person on no path; the Creator's variant has no "or remove them".
    placed(m, 9);
    assert_eq!(
        gate_text(m).as_deref(),
        Some("Bob is on no spending path: add them to one, or remove them at step 2.")
    );
    // The Creator's variant: Alice on no path.
    m.remove_path(p);
    let t = add_path(m, v, &[bob], PathKind::PrimaryHeir);
    let _ = t;
    let g = gate_text(m).unwrap();
    assert_eq!(g, "Alice is on no spending path: add them to one.");
    gate_limit_legs();
}

fn gate_limit_legs() {
    // Item 10: 17 seeds, with and without an emergency key path.
    let (mut m, a) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    let mut who = vec![a];
    for i in 0..15 {
        who.push(person(&mut m, &format!("C{i}"), &[Role::Cosigner]));
    }
    for x in &who {
        add_path(&mut m, v, &[*x], PathKind::Multisig);
    }
    // 16 seeds are told apart by letter: no item 10.
    assert!(m.refuges_gate_items().iter().all(|i| i.n != 10));
    let last = person(&mut m, "C15", &[Role::Cosigner]);
    add_path(&mut m, v, &[last], PathKind::Multisig);
    let want = "This Refugium needs 17 seeds, and one Refugium tells at most 16 seeds apart by letter: remove people who hold a key at step 2, or give a person fewer keys on a path, until it needs 16 or fewer.";
    let items = m.refuges_gate_items();
    assert!(
        items.iter().any(|i| i.n == 10 && i.text == want),
        "{items:?}"
    );
    placed(&m, 10);
    let em = add_path(&mut m, v, &[a], PathKind::Emergency);
    set_wait(&mut m, em, "61215");
    let items = m.refuges_gate_items();
    assert!(
        items.iter().any(|i| i.n == 10 && i.text == "This Refugium needs 18 seeds, and one Refugium tells at most 16 seeds apart by letter: remove people who hold a key at step 2, or give a person fewer keys on a path, until it needs 16 or fewer."),
        "{items:?}"
    );
    // A12: the emergency key remedy only at 17 seeds, with the Creator's emergency key.
    let (mut m, a) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a], PathKind::Multisig);
    for i in 0..14 {
        let c = person(&mut m, &format!("E{i}"), &[Role::Cosigner]);
        add_path(&mut m, v, &[c], PathKind::Multisig);
    }
    let em = add_path(&mut m, v, &[a], PathKind::Emergency);
    set_wait(&mut m, em, "61215");
    assert_eq!(m.build_seeds().len(), 16);
    assert!(m.refuges_gate_items().iter().all(|i| i.n != 10));
    let last = person(&mut m, "E14", &[Role::Cosigner]);
    add_path(&mut m, v, &[last], PathKind::Multisig);
    assert_eq!(m.build_seeds().len(), 17);
    let items = m.refuges_gate_items();
    assert!(
        items.iter().any(|i| i.n == 10 && i.text == "This Refugium needs 17 seeds, and one Refugium tells at most 16 seeds apart by letter: remove people who hold a key at step 2, or give a person fewer keys on a path, until it needs 16 or fewer, or remove every emergency key path."),
        "{items:?}"
    );
    // Item 13: row S4-M22's refuge (33 seats) and not row S4-M22b's (32), nor two
    // refuges with M22b's first four paths (28 seats on the card).
    let item13 = |m: &CreateModel| m.refuges_gate_items().into_iter().find(|i| i.n == 13);
    let seven = |m: &mut CreateModel, a: RowId| -> Vec<RowId> {
        let mut who = vec![a];
        for i in 1..7 {
            who.push(person(m, &format!("P{i}"), &[Role::Cosigner]));
        }
        who
    };
    let m22 = |m: &mut CreateModel, r: RefugeId, who: &[RowId], last: usize, wait2: &str| {
        for (j, (len, w)) in [
            (7, "0"),
            (7, wait2),
            (7, "13140"),
            (7, "26280"),
            (last, "52560"),
        ]
        .into_iter()
        .enumerate()
        {
            if j == 4 && last == 0 {
                break;
            }
            let p = add_path(m, r, &who[..len], PathKind::Multisig);
            if j > 0 {
                set_wait(m, p, w);
            }
        }
    };
    let (mut m, a) = alice_only();
    let who = seven(&mut m, a);
    let v = m.add_refuge(Band::Vault).unwrap();
    m22(&mut m, v, &who, 5, "4320");
    let it = item13(&m).expect("33 seats");
    assert_eq!(
        it.text,
        "This Refugium needs 33 seats, and one Refugium holds at most 32: put fewer people on one refuge's spending paths, or remove a person who holds a key at step 2."
    );
    assert!(it.refuge.is_none());
    placed(&m, 13);
    let (mut m, a) = alice_only();
    let who = seven(&mut m, a);
    let v = m.add_refuge(Band::Vault).unwrap();
    m22(&mut m, v, &who, 4, "4320");
    assert!(item13(&m).is_none(), "32 seats");
    let (mut m, a) = alice_only();
    let who = seven(&mut m, a);
    let v1 = m.add_refuge(Band::Vault).unwrap();
    let v2 = m.add_refuge(Band::Vault).unwrap();
    m22(&mut m, v1, &who, 0, "4320");
    m22(&mut m, v2, &who, 0, "4321");
    assert!(item13(&m).is_none(), "28 seats on the card");
    // Item 11: the Everyday offer pressed twice; slot tables none against classic differ.
    let (mut m, a) = alice_only();
    let e1 = m.add_refuge(Band::Everyday).unwrap();
    let e2 = m.add_refuge(Band::Everyday).unwrap();
    // Each has a lock, so classic can be chosen (A2).
    let p1 = add_path(&mut m, e1, &[a], PathKind::Multisig);
    set_wait(&mut m, p1, "1000");
    let p2 = add_path(&mut m, e2, &[a], PathKind::Multisig);
    set_wait(&mut m, p2, "1000");
    placed(&m, 11);
    let name1 = m.refuge_name(e1);
    let name2 = m.refuge_name(e2);
    assert_eq!(
        m.refuges_gate().reason,
        Some(format!(
            "{name2} is the same as {name1}: a Refugium cannot hold two refuges with the same spending paths. Change one of them, or remove one."
        ))
    );
    m.set_level(Level::Advanced);
    m.set_refuge_classic(e2, true);
    m.set_locked_tick(e1, true);
    m.set_locked_tick(e2, true);
    assert_eq!(m.refuges_gate().reason, None);
    // Item 12 agrees with mr over n = 2 to 12 at every k0 and k1.
    for n in 2..=12usize {
        for k0 in 1..=n as u32 {
            for k1 in 1..=k0 {
                let m = decaying_world(n, k0, k1);
                let ours = m.refuges_gate_items().iter().any(|i| i.n == 12);
                assert_eq!(ours, mr_too_many(&m), "n={n} k0={k0} k1={k1}");
            }
        }
    }
    let m = decaying_world(10, 6, 1);
    let t = m.refuges_gate().reason.unwrap();
    assert_eq!(
        t,
        "Vault has more ways to sign than mr can check (over 4,096 spending paths). Give its Decaying multisig fewer people or fewer keys at first, or use a Multisig instead."
    );
    assert!(m.refuges_gate_items().iter().any(|i| i.n == 12));
    placed(&m, 12);
    // With a Blocks after Mint Not before (the gate's height 0 against mr at the tip).
    for (n, k0) in [(8usize, 8u32), (8, 7)] {
        let mut m = decaying_world(n, k0, 1);
        let v = m.refuges()[0];
        let p = m.paths(v)[0];
        m.set_nb_on(p, true);
        m.set_field(p, Field::NotBefore, "100");
        let ours = m.refuges_gate_items().iter().any(|i| i.n == 12);
        assert_eq!(ours, mr_too_many(&m), "nb {n} {k0}");
    }
    // Two Decaying multisigs in one refuge: the whole template counts.
    for (a, b, want) in [(8usize, 7u32, true), (7, 7, false)] {
        let (mut m, al) = alice_only();
        let mut who = vec![al];
        for i in 1..a {
            who.push(person(&mut m, &format!("P{i}"), &[Role::Cosigner]));
        }
        let v = m.add_refuge(Band::Vault).unwrap();
        for (n, k0, w) in [(a, b, "1000"), (7, 7, "2000")] {
            let p = add_path(&mut m, v, &who[..n], PathKind::Decaying);
            m.set_path_keys(p, k0);
            m.set_path_keys_after(p, 1);
            m.set_field(p, Field::DecayWait, w);
        }
        let ours = m.refuges_gate_items().iter().any(|i| i.n == 12);
        assert_eq!(ours, want, "two multisigs {a}");
        assert_eq!(ours, mr_too_many(&m), "two multisigs {a}");
    }
    assert!(
        decaying_world(9, 5, 1)
            .refuges_gate_items()
            .iter()
            .all(|i| i.n != 12)
    );
}

#[test]
fn s4p_page_intros_and_statuses() {
    let mut w = world();
    let (alice, bob, carol, dan, v) = (w.alice, w.bob, w.carol, w.dan, w.vault);
    let m = &mut w.m;
    assert!(
        m.page_intro(2).starts_with(
            "Add everyone who will hold a key or be an executor, starting with yourself"
        )
    );
    assert!(
        m.page_intro(3)
            .starts_with("A refuge is one wallet with its own coins.")
    );
    assert!(
        m.page_intro(5)
            .contains("what you entered at steps 1 to 4.")
    );
    let status = |m: &CreateModel, n: u8| m.rail()[usize::from(n) - 1].status;
    // Step 3 is not done while the refuges gate fails; step 4 cannot open.
    assert_eq!(status(m, 3), RailStatus::None);
    assert!(!m.step_open(4));
    add_path(m, v, &[alice], PathKind::Multisig);
    add_path(m, v, &[bob], PathKind::PrimaryHeir);
    add_path(m, v, &[carol], PathKind::PrimaryHeir);
    add_path(m, v, &[dan], PathKind::Multisig);
    assert_eq!(m.refuges_gate().reason, None);
    assert_eq!(status(m, 3), RailStatus::Done);
    assert!(m.step_open(4));
}

// ---- G6: step 4's page (S4-7) ----------------------------------------------------

/// Fill every seat's key field with the test wallet's record for it.
fn fill_keys(m: &mut CreateModel) {
    const W: [&str; 7] = ["bacon", "flag", "gas", "slice", "summer", "they", "zebra"];
    support::records_everywhere(m);
    for s in 0..m.seat_count() {
        assert!(!m.edit_key(s, menu_records::record(W[s % 7], s as u32)));
        assert!(m.key_field(s).record().is_some(), "seat {s}");
    }
}

fn filled(m: &CreateModel) -> Vec<bool> {
    (0..m.seat_count())
        .map(|s| m.key_field(s).record().is_some())
        .collect()
}

#[test]
fn s4p_key_fields_after_change() {
    let mut ex = example();
    let (a, b, c) = (ex.a, ex.b, ex.c);
    let m = &mut ex.m;
    fill_keys(m);
    assert_eq!(filled(m), [true; 4]);
    // Changes that keep every seat's index, seed and letter keep every field.
    m.set_person_name(a, "Alicia");
    m.set_person_heir_card(b, HeirCard::Open);
    m.set_refuge_name(ex.vault, "Vault 1");
    let p1 = m.paths(ex.vault)[2];
    set_wait(m, p1, "26281");
    let e = m.add_refuge(Band::Everyday).unwrap();
    add_path(m, e, &[a], PathKind::Multisig);
    assert_eq!(m.seat_count(), 4, "that path adds no seat");
    assert_eq!(filled(m), [true; 4]);
    assert!(m.cleared_notice().is_none());
    // A new letter clears that seed's field only, with the Cleared text.
    assert!(m.set_seed_letter(heir_seed(b), 'H'));
    assert_eq!(filled(m), [true, true, false, true]);
    assert!(
        m.key_field(2)
            .cleared_text()
            .is_some_and(|t| t.starts_with("Cleared:"))
    );
    let n = m.cleared_notice().unwrap();
    assert!(n.contains("Bob's seed"), "{n}");
    assert!(!n.contains("Carol"), "{n}");
    fill_keys(m);
    // A seat whose index now holds another seed is cleared: removing the
    // Emergency path moves Bob and Carol down one index.
    let em = m.paths(ex.vault)[1];
    m.remove_path(em);
    assert_eq!(m.seat_count(), 3);
    assert_eq!(filled(m), [true, false, false]);
    fill_keys(m);
    // Adding or removing a person clears every field, though no seat moved.
    let z = m.add_person();
    assert_eq!(filled(m), [false; 3]);
    fill_keys(m);
    m.remove_person(z);
    assert_eq!(filled(m), [false; 3]);
    let _ = c;
}

/// Runs `f` on a thread with `STACK_BYTES` of stack (UI 4.1.1).
fn big<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(s, f)
            .unwrap()
            .join()
            .unwrap()
    })
}

#[test]
fn s4p_keyless_path_call() {
    // Opening the keys step makes the keyless call of S4-8's request (shapes file,
    // no keys): code 1, mr's line naming every seat's path (row S4-M12), through `RealApi`.
    let (node, _sc) = connected(324_700);
    let mut m = example().m;
    assert!(big(
        || m.open_seat_step(&node, &refugium_view::create::RealApi)
    ));
    assert_eq!(m.current_step(), 4);
    let PathLine::Paths { line, .. } = m.path_line(&node) else {
        panic!(
            "the keyless call gave no path line: {:?}",
            m.path_line(&node)
        );
    };
    assert!(
        line.starts_with("mr: create needs a key for every seat:"),
        "{line}"
    );
    let paths: Vec<Option<String>> = m.seat_blocks(&node).into_iter().map(|b| b.path).collect();
    let want: Vec<Option<String>> = (0..4).map(|j| Some(format!("m/270028'/1'/{j}'"))).collect();
    assert_eq!(paths, want);
}

// ---- G7: step 5, Check and mint (S4-9) -------------------------------------------

use mr_codec::api::{CreateRequest, Failure as MrFailure, Io, MintedCard, Outcome, Report};
use refugium_view::create::{CreateApi, RealApi, refusal};
use refugium_view::mr_panel::{Panel, Shown};
use std::sync::Mutex;

/// What the recording fake answers instead of mr.
#[derive(Clone, Copy)]
enum Fake {
    /// Code 0 with a constructed card.
    Card,
    /// Code 0 with a constructed card and these `warning: ` lines.
    CardWarned(&'static [&'static str]),
    /// Code 1, the failure line `mr: <message>`.
    #[allow(dead_code)]
    Refused(&'static str),
}

/// `api::create`, counted; the fake answers when one is set, else mr does.
#[derive(Default)]
struct Rec {
    calls: Mutex<usize>,
    fake: Mutex<Option<Fake>>,
}

impl Rec {
    fn with(f: Fake) -> Rec {
        let r = Rec::default();
        *r.fake.lock().unwrap() = Some(f);
        r
    }
    fn calls(&self) -> usize {
        *self.calls.lock().unwrap()
    }
}

impl CreateApi for Rec {
    fn create(
        &self,
        req: CreateRequest,
        network: mr_api::Network,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        *self.calls.lock().unwrap() += 1;
        let card = || MintedCard {
            strings: vec!["mr1constructed".to_owned()],
            set_id: "0000000000000001".into(),
            digest: "0000000000000002".into(),
        };
        let fake = *self.fake.lock().unwrap();
        match fake {
            None => mr_api::create(req, network, io),
            Some(Fake::Card) => Outcome {
                report: Report::default(),
                result: Ok((0, Some(card()))),
            },
            Some(Fake::CardWarned(w)) => {
                let mut report = Report::default();
                for l in w {
                    report.warn(*l);
                }
                Outcome {
                    report,
                    result: Ok((0, Some(card()))),
                }
            }
            Some(Fake::Refused(m)) => Outcome {
                report: Report::default(),
                result: Err(MrFailure::invalid(m)),
            },
        }
    }
}

const W22: &str =
    "Dates are estimates: a block height can be reached earlier or later than the date shown.";

fn tip_reply_at(now: u64, blocks: u64, mediantime: u64) -> Value {
    let mut v = tip_reply(blocks, mediantime);
    v["time"] = json!(now);
    v
}

/// A node a Connect gave Synced at clock `now`, its tip at `blocks` / `mediantime`.
fn connected_at(now: u64, blocks: u64, mediantime: u64) -> (Node, ScriptedCore) {
    let sc = ScriptedCore::new().synced_but(
        now,
        Method::GetBlockchainInfo,
        tip_reply_at(now, blocks, mediantime),
    );
    let mut node = Node::new(Network::signet(), resolve());
    let f = sc.factory();
    node.connect_with(&f, &FixedClock(now), &resolve).unwrap();
    assert_eq!(node.state(), &NodeState::Synced);
    (node, sc)
}

/// Fill every key, tick the other-cards answer and every first-word check.
fn ready(m: &mut CreateModel) {
    fill_keys(m);
    m.set_sibling_tick(true);
}

/// Press Mint with a tip read that passes at `blocks` / `mediantime`.
fn press(
    m: &mut CreateModel,
    node: &mut Node,
    sc: &ScriptedCore,
    api: &dyn CreateApi,
    now: u64,
    blocks: u64,
    mediantime: u64,
) {
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply_at(now, blocks, mediantime),
    );
    let mut core = sc.clone();
    let clock = FixedClock(now);
    big(|| m.mint(node, &mut core, &clock, api)).unwrap();
}

/// Mint `m` through `api` at the spec rows' tip.
fn mint_now(m: &mut CreateModel, api: &dyn CreateApi) {
    let (mut node, sc) = connected(324_700);
    press(m, &mut node, &sc, api, NOW, 324_700, u64::from(TIP_TIME));
}

/// One open owner path plus two secondary heirs in the same Vault. Send
/// has no dated choice for this mix, so neither heir can get a page yet.
#[test]
fn kits_mixed_date_kinds_refuse_both_heir_pages() {
    use refugium_view::create::Consent;
    use refugium_view::kits::{
        DOWNLOAD_ADDRESS, NodeView,
        page::{NoPage, Press, make_page},
    };
    use refugium_view::saveload::items::setup_records;
    let (mut m, alice) = alice_only();
    let bob = person(&mut m, "Bob", &[Role::Heir]);
    let carol = person(&mut m, "Carol", &[Role::Heir]);
    let vault = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, vault, &[alice], PathKind::Multisig);
    add_path(&mut m, vault, &[bob], PathKind::SecondaryHeir);
    let second = add_path(&mut m, vault, &[carol], PathKind::SecondaryHeir);
    m.set_nb_mode(second, NbMode::Date);
    m.set_field(second, Field::NotBefore, "2031-12-24");
    assert_eq!(m.refuges_gate().reason, None);
    ready(&mut m);

    // Retain the public key and check records from the same real signet mint.
    let output = std::sync::Mutex::new(String::new());
    let api = Edited(|lines: &mut Vec<String>| {
        *output.lock().unwrap() = lines.join("\n");
    });
    let (mut node, sc) = connected(324_700);
    press(
        &mut m,
        &mut node,
        &sc,
        &api,
        NOW,
        324_700,
        u64::from(TIP_TIME),
    );
    assert_eq!(s4_override_offers(&m, &node), [Consent::AcceptSetEnd]);
    s4_override_tick(&mut m, Consent::AcceptSetEnd, &mut node, &sc, &api);
    let (_, mut records) = setup_records(&m).expect("a saved Create wallet");
    records.extend(
        mint::minted(&output.into_inner().unwrap())
            .into_iter()
            .filter(|r| matches!(r.kind, kits::PLATE | kits::SEAT_CHECK)),
    );
    let model = kits::model_of(&records);
    let synced = NodeView {
        state: "Synced".into(),
        tip: Some(m.minted().unwrap().tip),
        coins: None,
    };
    let press = Press {
        node: &synced,
        address: DOWNLOAD_ADDRESS,
        release: true,
    };
    for (seat, name, when) in [
        (
            1,
            "heir1",
            "block 429,820, expected between August 2028 and November 2028",
        ),
        (2, "heir2", "24 December 2031"),
    ] {
        let i = kits::who(&model, name);
        assert!(model.people()[i].seats().contains(&seat));
        let why = match make_page(&records, &model, i, &press, &|_| Some("<svg/>".into())) {
            Err(NoPage::Unwritten(lines)) => lines,
            Err(e) => panic!("{name}: expected KP-54, got {e:?}"),
            Ok(_) => panic!("{name}: a page was made for the mixed dates"),
        };
        assert_eq!(
            why,
            [format!(
                "This version cannot write the steps {name} would need for one way to spend: \
             Spend from Vault, alone, money that has rested there for 65,535 blocks \
             (409 to 501 days), but not before {when}. The page cannot be made yet. \
             Everything else on this kit can go on."
            )]
        );
    }
}

#[test]
fn s4_secondary_date_mint_refusal() {
    let now = 1_788_264_000;
    const TEXT: &str = "Spending path 2 of Vault: its date must be at least 456 days after the current block's time. Pick a later date at step 3.";
    let run = |median: u64| {
        let mut m = bmo();
        m.set_now(now);
        let a = m.people()[0];
        m.set_person_name(a, "Alice");
        let b = person(&mut m, "Bob", &[Role::Heir]);
        let v = m.add_refuge(Band::Vault).unwrap();
        add_path(&mut m, v, &[a], PathKind::Multisig);
        let p2 = add_path(&mut m, v, &[b], PathKind::SecondaryHeir);
        m.set_nb_mode(p2, NbMode::Date);
        m.set_field(p2, Field::NotBefore, "2028-01-01");
        assert_eq!(m.field_refusal(p2, Field::NotBefore), None);
        ready(&mut m);
        let (mut node, sc) = connected_at(now, 324_700, median);
        let api = Rec::with(Fake::Card);
        press(&mut m, &mut node, &sc, &api, now, 324_700, median);
        let text = m.job_text().map(str::to_owned);
        (api.calls(), m.minted().is_some(), text)
    };
    // 39,321,000 s before the date: accepted, one `create` call.
    assert_eq!(run(1_790_976_600), (1, true, None));
    // One second less: refused before the call, with the text.
    assert_eq!(
        run(1_790_976_601),
        (0, false, Some(TEXT.to_owned())),
        "39,320,999 s"
    );
    assert_eq!(
        run(1_790_982_600),
        (0, false, Some(TEXT.to_owned())),
        "39,315,000 s"
    );
}

#[test]
fn s4_mint_leads_step_four() {
    let ex = example();
    let m = ex.m;
    let lead = |lines: &[&str]| {
        let err: String = lines.iter().map(|l| format!("mr: {l}\n")).collect();
        refusal::lead_of(&m, &Shown::new(1, Panel::new("", "", &err)))
            .map(|l| (l.text.clone(), l.step, l.reason()))
    };
    let at = |text: &str| {
        Some((
            text.to_owned(),
            Some(4),
            "Correct it at step 4, then press Mint again.".to_owned(),
        ))
    };
    // Seats: 0 Alice's seed, 1 Alice's emergency key, 2 Bob's seed, 3 Carol's seed.
    assert_eq!(
        lead(&[
            "seat @0: record 1 is at m/270028'/1'/1', not at this seat's path m/270028'/1'/0'; \
             seat @2: record 3 is at m/270028'/1'/0', not at this seat's path m/270028'/1'/2'; \
             see \"If a seat's key is in doubt\" in `mr --help`"
        ]),
        at(
            "mr refused to mint this Refugium. Alice's seed, Bob's seed: the key record is not at \
            the seat's path. Export each again from its seed's hardware wallet, at the path \
            step 4 shows for its seat, and paste it there."
        ),
        "row 1"
    );
    assert_eq!(
        lead(&["seats @0 and @1: equal master fingerprints need one letter, not B and F"]),
        at(
            "mr refused to mint this Refugium. The key records for Alice's seed and Alice's \
            emergency key come from one seed (they have the same master fingerprint), but they \
            are seats of two different seeds, B and F. Paste each seat's key record from the \
            hardware wallet that holds that seat's own seed. If one seed is meant to serve \
            both, make a second seed and pick its letter at step 4."
        ),
        "row 2, with the E5 sentence before the correction"
    );
    assert_eq!(
        lead(&[
            "seat @0 and seat @2 are two different seeds with letter B: make a new seed for one \
             of them with a free letter; an heir holding both could not tell them apart"
        ]),
        at(
            "mr refused to mint this Refugium. Alice's seed and Bob's seed are both seed B, but \
            their key records come from two different seeds. Paste each seat's key record from \
            the hardware wallet that holds seed B."
        ),
        "row 3"
    );
    let none = Some((
        "mr refused to mint this Refugium.".to_owned(),
        None,
        "mr refused: correct what its text names, then try again.".to_owned(),
    ));
    assert_eq!(
        lead(&[
            "seats @0 and @2 hold one seed (equal master fingerprints) inside one `thresh`: one \
             seed then supplies several of the signatures the path requires, so the quorum is \
             weaker than it looks; pass `--same-seed` to accept"
        ]),
        none,
        "row 4"
    );
    assert_eq!(
        lead(&[
            "role heir1 lists seed O, which no seat of this card uses and no bundle entry names; \
             the seats of this card use letters B, F, G, P: …"
        ]),
        none,
        "row 5"
    );
}

/// Row S4-M15d's setup: Alice Creator, Bob Co-signer and Heir, Carol Executor keeping
/// Bob's card; one refuge "Vault": Multisig of Alice and Bob, Emergency key of Alice at
/// 61,215 blocks, Primary heir Bob at 26,280 blocks; letters B, M, F, G (Bob's
/// Co-signer seed M, his Heir seed G).
fn m15d() -> (CreateModel, RowId, RowId, RowId) {
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Cosigner, Role::Heir]);
    let c = person(&mut m, "Carol", &[Role::Helper]);
    m.set_person_heir_card(b, HeirCard::Executor(Some(c)));
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a, b], PathKind::Multisig);
    let em = add_path(&mut m, v, &[a], PathKind::Emergency);
    let pr = add_path(&mut m, v, &[b], PathKind::PrimaryHeir);
    set_wait(&mut m, em, "61215");
    set_wait(&mut m, pr, "26280");
    letters(
        &mut m,
        &[
            (creator_seed(a), 'B'),
            (cosigner_seed(b), 'M'),
            (emerg(a), 'F'),
            (heir_seed(b), 'G'),
        ],
    );
    (m, a, b, c)
}

#[test]
fn s4_what_mint_makes() {
    let (mut m, a, b, _c) = m15d();
    for s in m.build_seeds() {
        m.set_seed_make(s, refugium_view::create::menu::seeds::Make::Draws);
    }
    let s = m.mint_summary(NO).expect("the summary before Mint");
    // Item 1: the refuge, then its rows; no preset title or spending lines.
    assert!(s.title.is_empty() && s.lines.is_empty(), "{:?}", s.title);
    assert_eq!(s.refuges.len(), 1);
    assert_eq!(s.refuges[0].name, "Vault");
    let rows = [
        "Spending path 1: Multisig: Alice and Bob together, any time",
        "Spending path 2: Emergency key: Alice's emergency key alone, 61,215 blocks (382 to 468 days) after each deposit",
        "Spending path 3: Primary heir: Bob alone, 26,280 blocks (164 to 201 days) after each deposit",
    ];
    assert_eq!(s.refuges[0].rows, rows);
    // Item 2: seats, seeds, holders.
    let got: Vec<(&str, &str, &str)> = s
        .rows
        .iter()
        .map(|r| (r.seat.as_str(), r.seed.as_str(), r.held_by.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("Alice's seed", "B", "Alice"),
            ("Bob's Co-signer seed", "M", "Bob"),
            ("Alice's emergency key", "F", "Alice"),
            ("Bob's Heir seed", "G", "Bob"),
        ]
    );
    // Item 3: the Heir rows.
    assert_eq!(s.heirs, ["Bob's Refugium plate: kept by Carol"]);
    // Item 4: one kit per role; mr makes four kits for these roles.
    assert_eq!(
        s.kits,
        "Mint makes one Refugium (mr1) and the kit notes of each person at step 2, one kit per \
         role: 4 kits."
    );
    let words = [
        (creator_seed(a), "bacon"),
        (cosigner_seed(b), "slice"),
        (emerg(a), "flag"),
        (heir_seed(b), "gas"),
    ];
    let (code, out, err) = mr_full(&m, &words);
    assert_eq!(code, 0, "{err}");
    let kits: std::collections::BTreeSet<&str> = out
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("kit ") && l.ends_with(':'))
        .collect();
    assert_eq!(kits.len(), 4, "{kits:?}");
    // Item 5: Copy follows items 1 to 4.
    let mut copy = vec!["What Mint makes".to_owned(), "Vault".to_owned()];
    copy.extend(rows.iter().map(|r| (*r).to_owned()));
    for (seat, l, who) in got {
        copy.push(format!(
            "{seat}: seed {l}; held by {who}; key record not yet"
        ));
    }
    copy.push("Bob's Refugium plate: kept by Carol".to_owned());
    copy.push(s.kits.clone());
    assert_eq!(s.copy_text, copy.join("\n"));
    // Only the Creator row and one path: "1 kit."
    let (mut m, a) = alice_only();
    let e = m.add_refuge(Band::Everyday).unwrap();
    add_path(&mut m, e, &[a], PathKind::Multisig);
    let s = m.mint_summary(NO).unwrap();
    assert!(s.kits.ends_with("one kit per role: 1 kit."), "{}", s.kits);
}

/// `mr create` for `m`'s request with a record per seat from the words given per seed.
fn mr_full(m: &CreateModel, words: &[(SeedId, &str)]) -> (u8, String, String) {
    let mut r = m.mint_request(G4_TIP);
    let recs: Vec<String> = m
        .seat_seeds()
        .iter()
        .enumerate()
        .map(|(s, sd)| {
            let word = words
                .iter()
                .find(|(x, _)| x == sd)
                .expect("a word per seed")
                .1;
            menu_records::RECORDS
                .iter()
                .find(|(w, j, _)| *w == word && *j as usize == s)
                .expect("a record per seat")
                .2
                .to_owned()
        })
        .collect();
    r.keys = KeyRequest {
        keys: recs,
        ..KeyRequest::default()
    };
    let file = r.shapes.clone();
    let mut io = ScriptedIo::new("");
    let o = mr_api::create(r, mr_api::Network::Signet, &mut io);
    if let Some(f) = file {
        let _ = std::fs::remove_file(f);
    }
    (o.code(), o.stdout().to_string(), o.stderr().to_string())
}

/// The lines of the Minted card's panel, outer spaces removed.
fn panel_lines(m: &CreateModel) -> Vec<String> {
    m.minted()
        .unwrap()
        .panel
        .lines()
        .iter()
        .map(|l| l.text.trim().to_owned())
        .collect()
}

#[test]
fn s4_minted_who_can_spend() {
    // Row S4-M01's Vault, minted by mr itself.
    let ex = example();
    let mut m = ex.m;
    ready(&mut m);
    mint_now(&mut m, &RealApi);
    let w = m.minted().expect("Minted").who_can_spend.clone();
    let mr = panel_lines(&m);
    assert!(
        w[0].starts_with("refuge 0 \"Vault\" (shape 0, id "),
        "{}",
        w[0]
    );
    assert!(w[0].ends_with(": 4 spending paths"), "{}", w[0]);
    assert_eq!(w[1], "spending path 1: @0 (creator) alone, any time");
    assert_eq!(
        w[2],
        "spending path 2: @1 (creator) alone, 61,215 blocks (382 to 468 days) after each deposit"
    );
    assert_eq!(
        w[3],
        "spending path 3: @2 (heir1) alone, 26,280 blocks (164 to 201 days) after each deposit"
    );
    assert!(
        w[4].starts_with("spending path 4: @3 (heir2) alone, estimated to open between"),
        "{}",
        w[4]
    );
    assert!(
        w[5].starts_with("epoch move: from block 368,605 (estimated between"),
        "{}",
        w[5]
    );
    for l in &w[..6] {
        assert!(mr.contains(l), "not mr's line: {l}");
    }
    // The W84 sentence for Carol (Secondary heir, a Not before) and none for Bob.
    assert_eq!(
        w[6],
        "Carol can spend from Vault alone once their spending path opens, even while you \
         live. To keep that from happening, move this refuge's coins to its next epoch in \
         time: mr's epoch move line above says when."
    );
    assert!(w[7].starts_with("In mr's lines: "), "{}", w[7]);
    assert_eq!(w[8], W22);
    assert_eq!(w.len(), 9, "{w:?}");
    // Step 6's kit cards are titled from the setup's people, not the preset's rows.
    let s = m.step5().expect("Minted");
    let titles: Vec<&str> = s.cards.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Alice's kit", "Bob's kit", "Carol's kit"],
        "step 6's kit titles"
    );
    assert_eq!(s.total.as_deref(), Some("Plates to engrave: 15"));
    // A Multisig needing 1 key of the Creator and an heir, with only a Not before.
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Heir]);
    let v = m.add_refuge(Band::Vault).unwrap();
    let p = add_path(&mut m, v, &[a, b], PathKind::Multisig);
    m.set_path_keys(p, 1);
    m.set_nb_on(p, true);
    m.set_nb_mode(p, NbMode::Blocks);
    m.set_field(p, Field::NotBefore, "70000");
    assert_eq!(m.field_refusal(p, Field::NotBefore), None);
    ready(&mut m);
    let before = m.mint_request(G4_TIP);
    m.set_locked_tick(v, true);
    let after = m.mint_request(G4_TIP);
    assert_eq!(rw241_shapes_text(&before), rw241_shapes_text(&after));
    assert!(
        before.keys.keys == after.keys.keys
            && before.role == after.role
            && before.seat_map == after.seat_map
    );
    assert_eq!(
        (
            before.same_seed,
            before.reorder_slot,
            before.lockup_slot,
            before.lockup_no_window,
            before.hot_cold_seed,
            before.accept_set_end
        ),
        (
            after.same_seed,
            after.reorder_slot,
            after.lockup_slot,
            after.lockup_no_window,
            after.hot_cold_seed,
            after.accept_set_end
        )
    );
    mint_now(&mut m, &RealApi);
    let w = m.minted().expect("Minted").who_can_spend.clone();
    let mr = panel_lines(&m);
    let sentence = w
        .iter()
        .find(|l| l.starts_with("Bob can spend from Vault alone"))
        .unwrap_or_else(|| panic!("no W84 sentence: {w:?}"));
    let has_epoch = w.iter().any(|l| l.starts_with("epoch move:"));
    assert_eq!(has_epoch, mr.iter().any(|l| l.starts_with("epoch move:")));
    assert_eq!(
        sentence,
        "Bob can spend from Vault alone once their spending path opens, even while you live. You can keep that from happening only if a path of yours opens first: then send the money to a new wallet before Bob's path opens."
    );
    assert_eq!(w.iter().filter(|l| l.contains("can spend from")).count(), 1);
    // Plan leg (architect s4-build-choices-7 Q1): one W84 sentence per Heir per refuge, in
    // step 2's order, not one per path. Alice alone, then 1 of Alice and Carol at 70000,
    // 1 of Alice and Bob at 70000, 1 of Alice and Carol at 71000.
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Heir]);
    let c = person(&mut m, "Carol", &[Role::Heir]);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a], PathKind::Multisig);
    for (who, nb) in [(c, "70000"), (b, "70000"), (c, "71000")] {
        let p = add_path(&mut m, v, &[a, who], PathKind::Multisig);
        m.set_path_keys(p, 1);
        m.set_nb_on(p, true);
        m.set_nb_mode(p, NbMode::Blocks);
        m.set_field(p, Field::NotBefore, nb);
        assert_eq!(m.field_refusal(p, Field::NotBefore), None);
    }
    // One record per seed (a seed held at two seats takes one key record family).
    const W: [&str; 7] = ["bacon", "flag", "gas", "slice", "summer", "they", "zebra"];
    support::records_everywhere(&mut m);
    let seeds = m.build_seeds();
    for (s, sd) in m.seat_seeds().iter().enumerate() {
        let k = seeds.iter().position(|x| x == sd).unwrap();
        assert!(!m.edit_key(s, menu_records::record(W[k], s as u32)));
    }
    m.set_sibling_tick(true);
    mint_now(&mut m, &RealApi);
    let ws = m.minted().expect("Minted").who_can_spend.clone();
    let sentences: Vec<&String> = ws.iter().filter(|l| l.contains("can spend from")).collect();
    assert_eq!(sentences.len(), 2, "{ws:?}");
    assert!(
        sentences[0].starts_with("Bob can spend from Vault alone"),
        "{ws:?}"
    );
    assert!(
        sentences[1].starts_with("Carol can spend from Vault alone"),
        "{ws:?}"
    );
}

#[test]
fn s4p_who_is_who() {
    // The example's Vault (S4-9).
    let mut m = example().m;
    ready(&mut m);
    mint_now(&mut m, &Rec::with(Fake::Card));
    let line = |m: &CreateModel| {
        m.minted()
            .unwrap()
            .who_can_spend
            .iter()
            .filter(|l| l.starts_with("In mr's lines: "))
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(
        line(&m),
        [
            "In mr's lines: creator is Alice, heir1 is Bob, heir2 is Carol; @1 is Alice's emergency key."
        ]
    );
    // Only people on a spending path, in step 2's row order, by token: Eve, an
    // Executor, is on none. Carol goes, since an Heir on no path stops step 3
    // and so Mint (S4-9 "Step 3's gate at steps 4 and 5").
    let mut w = world();
    w.m.remove_person(w.carol);
    let (a, d) = (w.alice, w.dan);
    add_path(&mut w.m, w.vault, &[a, d], PathKind::Multisig);
    add_path(&mut w.m, w.vault, &[w.bob], PathKind::PrimaryHeir);
    let mut m = w.m;
    ready(&mut m);
    mint_now(&mut m, &Rec::with(Fake::Card));
    assert_eq!(
        line(&m),
        ["In mr's lines: creator is Alice, heir1 is Bob, cosigner1 is Dan."]
    );
}

#[test]
fn s4p_mr_warnings_shown() {
    // W-LOUD (row S4-M16): a refuge with no Creator seat, from mr itself.
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Cosigner]);
    let e = m.add_refuge(Band::Everyday).unwrap();
    add_path(&mut m, e, &[a], PathKind::Multisig);
    let mid = m.add_refuge(Band::Middle).unwrap();
    let p = add_path(&mut m, mid, &[b], PathKind::Multisig);
    set_wait(&mut m, p, "13140");
    m.set_locked_tick(mid, true);
    ready(&mut m);
    mint_now(&mut m, &RealApi);
    let shown: Vec<String> = m
        .minted()
        .unwrap()
        .warnings
        .iter()
        .map(|w| w.text.clone())
        .collect();
    let loud = shown
        .iter()
        .find(|t| t.contains("can never spend it or take it back"))
        .unwrap_or_else(|| panic!("W-LOUD not shown: {shown:?}"));
    // S4-M16's line in full, once among the card's warnings, and a line of mr's panel.
    const WLOUD: &str = "warning: refuge 1 \"Middle\" has no seat of creator creator's, and no spending path of it has only seeds creator can regrow from a plate in creator's kit: once it is funded, creator can never spend it or take it back";
    assert_eq!(loud, WLOUD);
    assert_eq!(
        shown.iter().filter(|t| t.as_str() == WLOUD).count(),
        1,
        "{shown:?}"
    );
    assert!(panel_lines(&m).contains(loud), "verbatim");
    // The alone line (row S4-M10), constructed: mr prints it when one person holds two
    // seeds of one multi-key path, which the menu cannot build.
    const ALONE: &str = "spending path 1 of refuge 0 \"Vault\" needs 2 keys, yet creator alone can spend it: creator holds seeds B and F";
    let mut m = example().m;
    ready(&mut m);
    mint_now(&mut m, &Rec::with(Fake::CardWarned(&[ALONE])));
    let shown: Vec<String> = m
        .minted()
        .unwrap()
        .warnings
        .iter()
        .map(|w| w.text.clone())
        .collect();
    assert_eq!(shown, [format!("warning: {ALONE}")]);
}

#[test]
fn s4_model_reads_the_clock() {
    use refugium_view::create::menu::path::{Field, NbMode, PathKind};
    let mut m = CreateModel::new();
    let a = m.people()[0];
    let v = m
        .add_refuge(refugium_view::create::menu::Band::Vault)
        .unwrap();
    let p = add_path(&mut m, v, &[a], PathKind::Multisig);
    m.set_nb_on(p, true);
    m.set_nb_mode(p, NbMode::Date);
    m.set_field(p, Field::NotBefore, "2020-01-01");
    assert_eq!(
        m.field_refusal(p, Field::NotBefore).as_deref(),
        Some("Enter a date as YYYY-MM-DD, after today and no later than 2038-01-19.")
    );
}

#[test]
fn rv_refused_lock_dropped() {
    // A date that passes while step 5 is open: the clock moves past a Not before date
    // after step 3 let it through. Mint and the path call refuse with step 3's reason
    // instead of minting the path without its lock.
    let mut ex = example();
    let p = ex.m.paths(ex.vault)[0];
    ex.m.set_nb_on(p, true);
    ex.m.set_nb_mode(p, NbMode::Date);
    ex.m.set_field(p, Field::NotBefore, "2026-10-10");
    assert_eq!(ex.m.field_refusal(p, Field::NotBefore), None);
    ready(&mut ex.m);
    let (mut node, _sc) = connected(324_700);
    ex.m.set_locked_tick(ex.vault, true);
    assert!(ex.m.refuges_gate().enabled);
    assert!(ex.m.mint_gate(&node).enabled);
    assert!(ex.m.path_call(&node).is_some());
    ex.m.set_now(NOW + 400 * 86_400);
    let gate = ex.m.refuges_gate();
    assert!(!gate.enabled);
    let reason = gate.reason.clone().expect("the step 3 reason");
    assert!(reason.contains("after today"), "{reason}");
    assert_eq!(
        ex.m.mint_gate(&node).reason.as_deref(),
        Some(reason.as_str())
    );
    assert!(ex.m.path_call(&node).is_none());
    assert_eq!(ex.m.path_line(&node), PathLine::Waiting(reason.clone()));
    // Before a node is synced too: step 3's reason comes first.
    let unsynced = Node::new(Network::signet(), resolve());
    assert_eq!(ex.m.path_line(&unsynced), PathLine::Waiting(reason.clone()));
    let err = ex.m.begin_mint(&mut node).expect_err("Mint refused");
    assert_eq!(err.reason.as_deref(), Some(reason.as_str()));
    // r2-m2: a Secondary heir's date at its earliest allowed day (today + 457)
    // passes step 3; a day later it is under the floor, and Mint and the path
    // call refuse with the Secondary heir date text, naming the new floor.
    let mut ex = example();
    let s = ex.m.paths(ex.vault)[3];
    ex.m.set_nb_mode(s, NbMode::Date);
    let first = i64::try_from(NOW / 86_400).unwrap() + 457;
    ex.m.set_field(
        s,
        Field::NotBefore,
        &refugium_view::create::menu::path::date_text(first),
    );
    assert_eq!(ex.m.field_refusal(s, Field::NotBefore), None);
    ready(&mut ex.m);
    let (mut node, _sc) = connected(324_700);
    assert!(ex.m.refuges_gate().enabled);
    assert!(ex.m.mint_gate(&node).enabled);
    assert!(ex.m.path_call(&node).is_some());
    ex.m.set_now(NOW + 86_400);
    let reason = ex.m.refuges_gate().reason.expect("the step 3 reason");
    assert_eq!(
        reason,
        "Spending path 4 of Vault: Enter a date as YYYY-MM-DD, from 2028-01-04 to 2038-01-19: a secondary heir's date is at least 455 days after Mint."
    );
    assert_eq!(
        ex.m.mint_gate(&node).reason.as_deref(),
        Some(reason.as_str())
    );
    assert!(ex.m.path_call(&node).is_none());
    assert_eq!(ex.m.path_line(&node), PathLine::Waiting(reason.clone()));
    let err = ex.m.begin_mint(&mut node).expect_err("Mint refused");
    assert_eq!(err.reason.as_deref(), Some(reason.as_str()));
}

// ---- whole-diff s2: tests for the mutation survivors -------------------------------

#[test]
fn s2_unchanged_setters_keep_minted_card() {
    // A setter given the value it already holds changes nothing, so a Minted card
    // stays (S4-3, S4-4: "whether it changed").
    let ex = example();
    let (mut m, a, b, v) = (ex.m, ex.a, ex.b, ex.vault);
    ready(&mut m);
    mint_now(&mut m, &Rec::with(Fake::Card));
    assert!(m.minted().is_some());
    m.set_person_name(a, "Alice");
    let name = m.refuge_name(v);
    m.set_refuge_name(v, &name);
    m.set_refuge_classic(v, false);
    let mode = m.person_heir_card(b);
    m.set_person_heir_card(b, mode);
    assert!(!m.set_seed_letter(creator_seed(a), 'B'));
    assert!(
        m.minted().is_some(),
        "a setter given its own value cleared the card"
    );
    // A real change clears it.
    m.set_person_name(a, "Alicia");
    assert!(m.minted().is_none());
}

#[test]
fn s2_person_name_is_as_typed() {
    let (mut m, a) = alice_only();
    m.set_person_name(a, "  Al  ");
    assert_eq!(m.person_name(a), "  Al  ");
    assert_eq!(m.person_title(a), "Al");
}

#[test]
fn s2_picker_sanitising_reason_and_editor() {
    let mut w = world();
    let (alice, bob, carol, v) = (w.alice, w.bob, w.carol, w.vault);
    let m = &mut w.m;
    // MOH T4 (D1): Build my own keeps Drawn as the default of every seed kind.
    for s in m.build_seeds() {
        assert_eq!(
            m.seed_make(s),
            Some(refugium_view::create::menu::seeds::Make::Draws)
        );
    }
    // The add button's reason: none with no panel open or with a type chosen.
    assert_eq!(m.picker_add_reason(), None);
    m.open_picker(v);
    assert!(m.picker_add_reason().is_some());
    m.picker_tick(alice, true);
    m.picker_choose(PathKind::Multisig);
    assert_eq!(m.picker_chosen(), Some(PathKind::Multisig));
    assert_eq!(m.picker_add_reason(), None);
    m.picker_cancel();
    assert_eq!(m.picker_add_reason(), None);
    // A person removed leaves the open panel's ticks.
    m.open_picker(v);
    m.picker_tick(bob, true);
    m.picker_tick(carol, true);
    assert_eq!(m.picker_ticked(), [bob, carol]);
    m.remove_person(bob);
    assert_eq!(m.picker_ticked(), [carol]);
    m.picker_cancel();
    // Removing a path closes the editor only when it is that path's.
    let p1 = add_path(m, v, &[alice], PathKind::Multisig);
    let p2 = add_path(m, v, &[carol], PathKind::PrimaryHeir);
    m.open_editor(p1);
    m.remove_path(p2);
    assert_eq!(m.editor_open(), Some(p1));
    m.remove_path(p1);
    assert_eq!(m.editor_open(), None);
}

/// A row about the root's custody sentences: every seed but a Co-signer's is set to Grown (Build
/// my own keeps W2_S_01 as every seed's default, MOH D1, so these rows ask for the root; a preset
/// card's Creator and Heir seeds start Grown already).
fn grow_non_cosigners(m: &mut CreateModel) {
    for s in m.build_seeds() {
        if s.kind != SeedKind::Cosigner {
            assert!(
                m.set_seed_make(s, refugium_view::create::menu::seeds::Make::Grown),
                "this row is about grown seeds"
            );
        }
    }
}

/// The custody sentence counts what root 1's holder has on the path, however each seed is made:
/// the seeds grown from the root, and the holder's own key when it is drawn or brought.
#[test]
fn path_row_counts_the_root_holders_own_key() {
    use refugium_view::create::menu::seeds::Make;
    const ALONE: &str = ", and Alice also holds Alice's own key. Once this path opens, Alice alone meets the threshold.";
    let mut wrong = Vec::new();
    for alice in Make::RADIOS {
        for bob in Make::RADIOS {
            let (mut m, a) = alice_only();
            let b = person(&mut m, "Bob", &[Role::Cosigner]);
            let r = m.add_refuge(Band::Vault).unwrap();
            let p = add_path(&mut m, r, &[a, b], PathKind::Multisig);
            assert!(m.path_summary(p).contains("Alice and Bob together"));
            for s in m.build_seeds() {
                let make = if s.person == a { alice } else { bob };
                m.set_seed_make(s, make);
                assert_eq!(m.seed_make(s), Some(make));
            }
            let row = m.path_row(p);
            let want = match (alice, bob) {
                (Make::Grown, Make::Grown) => {
                    "can sign for Alice, Bob. Once this path opens, the root alone meets the threshold."
                }
                (_, Make::Grown) => ALONE,
                (Make::Grown, _) => {
                    "can sign for Alice. Once this path opens, one additional signature is needed."
                }
                // No key of the path comes from the root: no sentence about it.
                _ => "any time",
            };
            if !row.ends_with(want) {
                wrong.push(format!("{alice:?}, {bob:?}: {row}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // Three people, one of them grown: Alice's drawn key makes two of the three.
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Cosigner]);
    let c = person(&mut m, "Carol", &[Role::Cosigner]);
    let r = m.add_refuge(Band::Vault).unwrap();
    let p = add_path(&mut m, r, &[a, b, c], PathKind::Multisig);
    m.set_path_keys(p, 3);
    for s in m.build_seeds() {
        let make = if s.person == b {
            Make::Grown
        } else {
            Make::Draws
        };
        m.set_seed_make(s, make);
    }
    assert!(
        m.path_row(p).ends_with(
            "root 1 (Alice) can sign for Bob, and Alice also holds Alice's own key. Once this path opens, one additional signature is needed."
        ),
        "{}",
        m.path_row(p)
    );
}

/// The root's own warning stays when the grown seeds alone are enough, at first and after the
/// decay wait; the holder is named only when it takes the holder's own key too.
#[test]
fn path_row_says_the_root_alone_when_the_grown_seeds_are_enough() {
    use refugium_view::create::menu::seeds::Make;
    const BOTH: &str = "root 1 (Alice) can sign for Bob, Carol, and Alice also holds Alice's own key. Once this path opens, ";
    // Alice's key is drawn, Bob's and Carol's grow from her root.
    let row = |kind: PathKind, keys: u32, after: Option<u32>| {
        let (mut m, a) = alice_only();
        let b = person(&mut m, "Bob", &[Role::Cosigner]);
        let c = person(&mut m, "Carol", &[Role::Cosigner]);
        let r = m.add_refuge(Band::Vault).unwrap();
        let p = add_path(&mut m, r, &[a, b, c], kind);
        m.set_path_keys(p, keys);
        if let Some(k) = after {
            m.set_path_keys_after(p, k);
        }
        for s in m.build_seeds() {
            let make = if s.person == a {
                Make::Draws
            } else {
                Make::Grown
            };
            m.set_seed_make(s, make);
        }
        m.path_row(p)
    };
    for (kind, keys, after, end) in [
        (
            PathKind::Multisig,
            2,
            None,
            "the root alone meets the threshold.",
        ),
        (
            PathKind::Multisig,
            3,
            None,
            "Alice alone meets the threshold.",
        ),
        (
            PathKind::Decaying,
            3,
            Some(2),
            "Alice alone meets the threshold. After the decay wait, the root alone meets the threshold.",
        ),
    ] {
        let row = row(kind, keys, after);
        assert!(row.ends_with(&format!("{BOTH}{end}")), "{keys}: {row}");
    }
}

#[test]
fn s2_second_refuge_rows_numbers_and_templates() {
    let ex = example();
    let (mut m, a, v) = (ex.m, ex.a, ex.vault);
    let before = m.template_text(v, G4_TIP);
    grow_non_cosigners(&mut m);
    assert_eq!(before, VAULT_TEMPLATE);
    let e = m.add_refuge(Band::Everyday).unwrap();
    let pe = add_path(&mut m, e, &[a], PathKind::Multisig);
    // The Vault's template and shapes block do not move with an Everyday before it.
    assert_eq!(m.template_text(v, G4_TIP), VAULT_TEMPLATE);
    // Alice's seed grows from root 1: the row carries the shared-root custody sentence.
    assert_eq!(
        m.path_row(pe),
        format!(
            "Spending path 1: {}. With the applicable root and child passphrases, root 1 (Alice) can sign for Alice. Once this path opens, the root alone meets the threshold.",
            m.path_summary(pe)
        )
    );
    let ps = m.paths(v);
    for (j, p) in ps.iter().enumerate() {
        assert!(
            m.path_row(*p)
                .starts_with(&format!("Spending path {}: ", j + 1)),
            "{}",
            m.path_row(*p)
        );
    }
    // A refuge with one path ahead of a refuge with two.
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Heir]);
    let r1 = m.add_refuge(Band::Everyday).unwrap();
    let r2 = m.add_refuge(Band::Vault).unwrap();
    let q1 = add_path(&mut m, r1, &[a], PathKind::Multisig);
    let q2 = add_path(&mut m, r2, &[a], PathKind::Multisig);
    let q3 = add_path(&mut m, r2, &[b], PathKind::PrimaryHeir);
    assert!(
        m.path_row(q1).starts_with("Spending path 1: "),
        "{}",
        m.path_row(q1)
    );
    assert!(
        m.path_row(q2).starts_with("Spending path 1: "),
        "{}",
        m.path_row(q2)
    );
    assert!(
        m.path_row(q3).starts_with("Spending path 2: "),
        "{}",
        m.path_row(q3)
    );
}

#[test]
fn s2_advanced_shapes_reach_the_request() {
    let ex = example();
    let (mut m, v) = (ex.m, ex.vault);
    m.set_level(Level::Advanced);
    m.set_refuge_classic(v, true);
    let r = m.mint_request(G4_TIP);
    let file = r.shapes.clone().expect("a shapes file");
    let text = std::fs::read_to_string(&file).unwrap();
    let _ = std::fs::remove_file(&file);
    assert!(text.contains("\nslots classic\n"), "{text}");
    m.set_refuge_classic(v, false);
    let r = m.mint_request(G4_TIP);
    let file = r.shapes.clone().expect("a shapes file");
    let text = std::fs::read_to_string(&file).unwrap();
    let _ = std::fs::remove_file(&file);
    assert!(text.contains("\nslots none\n"), "{text}");
}

#[test]
fn s2_empty_refuge_has_no_shapes_block() {
    let ex = example();
    let mut m = ex.m;
    let before = m.shapes_text(G4_TIP);
    let e = m.add_refuge(Band::Everyday).unwrap();
    let _ = e;
    assert_eq!(
        m.shapes_text(G4_TIP),
        before,
        "an empty refuge writes no block"
    );
}

#[test]
fn s2_path_call_is_due_only_at_the_seat_step_without_a_result() {
    let (node, _sc) = connected(324_700);
    let mut m = example().m;
    // Not at the seat step: none.
    assert_eq!(m.current_step(), 1);
    assert!(m.path_call_due(&node).is_none());
    assert!(m.open_step(3));
    assert!(m.path_call_due(&node).is_none());
    // At the seat step with a result: none.
    assert!(big(
        || m.open_seat_step(&node, &refugium_view::create::RealApi)
    ));
    assert_eq!(m.current_step(), 4);
    assert!(matches!(m.path_line(&node), PathLine::Paths { .. }));
    assert!(
        m.path_call_due(&node).is_none(),
        "a result is already there"
    );
    // A change drops the result: the call is due again.
    m.set_person_name(m.people()[0], "Alicia");
    assert!(m.path_call_due(&node).is_some());
}

#[test]
fn s2_w84_names_the_right_refuge_of_two() {
    // Everyday first, then a Vault where Bob (Secondary heir) can spend alone: mr's
    // block for refuge 1 is matched with the Vault, not with refuge 0 (S4-9 item 3).
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Heir]);
    let e = m.add_refuge(Band::Everyday).unwrap();
    add_path(&mut m, e, &[a], PathKind::Multisig);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a], PathKind::Multisig);
    let p = add_path(&mut m, v, &[b], PathKind::SecondaryHeir);
    assert_eq!(m.field_refusal(p, Field::NotBefore), None);
    ready(&mut m);
    mint_now(&mut m, &RealApi);
    let w = m.minted().expect("Minted").who_can_spend.clone();
    let heads: Vec<&String> = w.iter().filter(|l| l.starts_with("refuge ")).collect();
    assert_eq!(heads.len(), 2, "{w:?}");
    assert!(
        heads[0].starts_with("refuge 0 \"Everyday\""),
        "{}",
        heads[0]
    );
    assert!(heads[1].starts_with("refuge 1 \"Vault\""), "{}", heads[1]);
    let sentences: Vec<&String> = w.iter().filter(|l| l.contains("can spend from")).collect();
    assert_eq!(sentences.len(), 1, "{w:?}");
    assert!(
        sentences[0].starts_with("Bob can spend from Vault alone"),
        "{}",
        sentences[0]
    );
    // It follows its refuge's own block.
    let at = |s: &str| w.iter().position(|l| l.starts_with(s)).unwrap();
    assert!(at("Bob can spend from Vault") > at("refuge 1 \"Vault\""));
}

#[test]
fn s2_dates_round_trip_and_known_days() {
    use refugium_view::create::menu::path::{date_text, days_from_civil, parse_date};
    let known: [(i64, i64, i64, i64); 9] = [
        (1970, 1, 1, 0),
        (1970, 3, 1, 59),
        (2000, 2, 29, 11_016),
        (2000, 3, 1, 11_017),
        (2024, 12, 31, 20_088),
        (2026, 10, 2, 20_728),
        (2038, 1, 19, 24_855),
        (1900, 3, 1, -25_508),
        (2100, 1, 1, 47_482),
    ];
    for (y, mo, d, days) in known {
        assert_eq!(days_from_civil(y, mo, d), days, "{y}-{mo}-{d}");
        let s = format!("{y:04}-{mo:02}-{d:02}");
        assert_eq!(date_text(days), s);
        assert_eq!(parse_date(&s), Some(days), "{s}");
    }
    for days in -3_000..30_000 {
        let s = date_text(days);
        assert_eq!(parse_date(&s), Some(days), "{s}");
    }
    for bad in [
        "",
        "2030-1-1",
        "2030/01/01",
        "2030-01/01",
        "2030/01-01",
        "2023-02-29",
        "2100-02-29",
        "2030-13-01",
        "2030-00-10",
        "2030-01-00",
        "2030-01-32",
        "2030-04-31",
        "20x0-01-01",
        "2030-0a-01",
        "2030-01-0b",
        "2030-01-011",
        " 030-01-01",
        "2030-0é-0",
        "2030é-01-",
        "é030-01-01",
        "2030-01-0é",
    ] {
        assert_eq!(parse_date(bad), None, "{bad:?}");
    }
    assert_eq!(parse_date("2024-02-29"), Some(19_782));
}

#[test]
fn s2_keys_after_stepper_and_hints() {
    let (mut m, a) = alice_only();
    let ids: Vec<RowId> = (1..4)
        .map(|i| person(&mut m, &format!("P{i}"), &[Role::Cosigner]))
        .collect();
    let mut who = vec![a];
    who.extend(ids);
    let v = m.add_refuge(Band::Vault).unwrap();
    // A Multisig's first stepper never moves the second.
    let ms = add_path(&mut m, v, &who, PathKind::Multisig);
    let before = m.path_keys_after(ms);
    m.set_path_keys(ms, 1);
    assert_eq!(m.path_keys_after(ms), before);
    m.set_path_keys(ms, 3);
    assert_eq!(m.path_keys_after(ms), before);
    // A Decaying multisig's second stepper: 1 to keys - 1.
    let p = add_path(&mut m, v, &who, PathKind::Decaying);
    m.set_path_keys(p, 4);
    assert_eq!(m.keys_after_range(p), Some((1, 3)));
    m.set_path_keys_after(p, 3);
    assert_eq!(m.path_keys_after(p), 3);
    m.set_path_keys_after(p, 4);
    assert_eq!(m.path_keys_after(p), 3, "above the range");
    m.set_path_keys_after(p, 0);
    assert_eq!(m.path_keys_after(p), 3, "below the range");
    m.set_path_keys_after(p, 1);
    assert_eq!(m.path_keys_after(p), 1, "the low end");
    m.set_path_keys_after(p, 2);
    assert_eq!(m.path_keys_after(p), 2);
    // Lowering the first stepper pulls the second down with it.
    m.set_path_keys(p, 2);
    assert_eq!(m.path_keys(p), 2);
    assert_eq!(m.path_keys_after(p), 1);
}

#[test]
fn s2_hints_refusals_and_a_ticked_off_not_before() {
    let mut w = world();
    let (alice, bob, v) = (w.alice, w.bob, w.vault);
    let m = &mut w.m;
    let p = add_path(m, v, &[bob], PathKind::PrimaryHeir);
    set_wait(m, p, "2016");
    assert!(m.field_hint(p, Field::Wait).is_some());
    // A refused field has no hint.
    m.set_field(p, Field::Wait, "0");
    assert!(m.field_refusal(p, Field::Wait).is_some());
    assert_eq!(m.field_hint(p, Field::Wait), None);
    // A field that is not shown has none either.
    m.set_wait_on(p, false);
    m.set_field(p, Field::Wait, "2016");
    assert_eq!(m.field_hint(p, Field::Wait), None);
    // A Not before ticked off: valid text but it counts for nothing.
    let q = add_path(m, v, &[alice], PathKind::Multisig);
    let plain = m.path_summary(q);
    let tpl = m.template_text(v, G4_TIP);
    m.set_nb_on(q, true);
    m.set_nb_mode(q, NbMode::Blocks);
    m.set_field(q, Field::NotBefore, "70000");
    assert_eq!(m.field_refusal(q, Field::NotBefore), None);
    assert!(
        m.path_summary(q).contains("from 70,000 blocks after Mint"),
        "{}",
        m.path_summary(q)
    );
    assert!(m.template_text(v, G4_TIP).contains("after("));
    m.set_nb_on(q, false);
    assert_eq!(m.path_summary(q), plain);
    assert_eq!(m.template_text(v, G4_TIP), tpl);
    assert!(!m.template_text(v, G4_TIP).contains("after("));
    // A Not before ticked on with text mr would refuse counts for nothing too.
    m.set_nb_on(q, true);
    m.set_field(q, Field::NotBefore, "0");
    assert!(m.field_refusal(q, Field::NotBefore).is_some());
    assert_eq!(m.path_summary(q), plain);
    assert_eq!(m.template_text(v, G4_TIP), tpl);
}

#[test]
fn s2_dominated_by_not_before_and_decaying_phases() {
    let mut w = world();
    let (alice, bob, carol, dan, v) = (w.alice, w.bob, w.carol, w.dan, w.vault);
    let m = &mut w.m;
    // The earlier Not before dominates the later one, in either order of adding.
    for (first, second, want) in [
        ("100000", "200000", never_opens(2, 1)),
        ("200000", "100000", never_opens(1, 2)),
    ] {
        let r = m.add_refuge(Band::Middle).unwrap();
        let p = add_path(m, r, &[bob], PathKind::PrimaryHeir);
        let q = add_path(m, r, &[bob], PathKind::PrimaryHeir);
        for (x, nb) in [(p, first), (q, second)] {
            m.set_nb_on(x, true);
            m.set_nb_mode(x, NbMode::Blocks);
            m.set_field(x, Field::NotBefore, nb);
            assert_eq!(m.field_refusal(x, Field::NotBefore), None);
        }
        assert_eq!(dom(m, r), [want], "{first} then {second}");
    }
    // A Decaying multisig is two phases: 3 keys, then 2, against a 2 of 3 Multisig.
    let d = m.add_refuge(Band::Everyday).unwrap();
    let who = [alice, carol, dan];
    let m2 = add_path(m, d, &who, PathKind::Multisig);
    m.set_path_keys(m2, 2);
    let dec = add_path(m, d, &who, PathKind::Decaying);
    m.set_path_keys(dec, 3);
    m.set_path_keys_after(dec, 2);
    assert_eq!(dom(m, d), [never_opens(2, 1)]);
    let _ = bob;
    let _ = v;
}

#[test]
fn s2_hot_cold_openings_follow_the_not_before_and_unit() {
    use refugium_view::create::menu::Band as B;
    // Alice alone at once (soon) plus a Vault Decaying multisig of Alice and Dan to one
    // key, with a Not before and a decay wait: Alice is named iff the decay wait is longer
    // than the Not before's distance after the tip at mr's first receivable epoch.
    let today = (NOW / 86_400) as i64;
    let soon_date = refugium_view::create::menu::path::date_text(today + 2);
    type Case<'a> = (NbMode, &'a str, Unit, &'a str, Option<&'a str>, bool);
    let cases: [Case<'_>; 14] = [
        // Blocks, 1 block out: epoch 1, so 52,561 blocks out.
        (NbMode::Blocks, "1", Unit::Blocks, "52561", None, false),
        (NbMode::Blocks, "1", Unit::Blocks, "52562", None, true),
        (NbMode::Blocks, "1", Unit::Blocks, "52000", None, false),
        (NbMode::Blocks, "1", Unit::Blocks, "65535", None, true),
        (NbMode::Blocks, "1", Unit::Days, "388", None, false),
        // Blocks, far out: epoch 0.
        (NbMode::Blocks, "10000", Unit::Blocks, "9999", None, false),
        (NbMode::Blocks, "10000", Unit::Blocks, "10001", None, true),
        (NbMode::Blocks, "10000", Unit::Days, "76", None, false),
        (NbMode::Blocks, "10000", Unit::Days, "77", None, true),
        (NbMode::Blocks, "10000", Unit::Days, "200", None, true),
        // A wait larger than the Not before's distance sets the opening.
        (
            NbMode::Blocks,
            "10000",
            Unit::Blocks,
            "20000",
            Some("30000"),
            false,
        ),
        (
            NbMode::Blocks,
            "10000",
            Unit::Blocks,
            "40000",
            Some("30000"),
            true,
        ),
        // Date a day or two out: epoch 1, a year and a bit later.
        (NbMode::Date, "@", Unit::Days, "365", None, false),
        (NbMode::Date, "@", Unit::Days, "380", None, true),
    ];
    for (mode, nb, unit, decay, wait, want) in cases {
        let (mut m, a, d, _) = hc_model(true, false);
        let e = m.add_refuge(B::Everyday).unwrap();
        add_path(&mut m, e, &[a], PathKind::Multisig);
        let v = m.add_refuge(B::Vault).unwrap();
        let p = add_path(&mut m, v, &[a, d.unwrap()], PathKind::Decaying);
        m.set_path_unit(p, unit);
        m.set_field(p, Field::DecayWait, decay);
        assert_eq!(m.field_refusal(p, Field::DecayWait), None, "{decay}");
        if let Some(w) = wait {
            m.set_wait_on(p, true);
            m.set_field(p, Field::Wait, w);
            assert_eq!(m.field_refusal(p, Field::Wait), None, "{w}");
        }
        m.set_nb_on(p, true);
        m.set_nb_mode(p, mode);
        let text = if nb == "@" {
            soon_date.clone()
        } else {
            nb.to_owned()
        };
        m.set_field(p, Field::NotBefore, &text);
        assert_eq!(m.field_refusal(p, Field::NotBefore), None, "{text}");
        hc_letters(&mut m, a, d, None);
        let what = format!("{mode:?} {text} {unit:?} {decay} {wait:?}");
        let (named, _) = hc_check(&m, &hc_words(a, d, None), &what);
        assert_eq!(!named.is_empty(), want, "{what}");
    }
}

#[test]
fn s2_hot_cold_a_refused_not_before_counts_for_nothing() {
    use refugium_view::create::menu::Band as B;
    let (mut m, a, d, _) = hc_model(true, false);
    let e = m.add_refuge(B::Everyday).unwrap();
    let p = add_path(&mut m, e, &[a], PathKind::Multisig);
    m.set_nb_on(p, true);
    assert!(m.field_refusal(p, Field::NotBefore).is_some());
    let q = m.add_refuge(B::Middle).unwrap();
    add_path(&mut m, q, &[a, d.unwrap()], PathKind::Multisig);
    hc_letters(&mut m, a, d, None);
    let (named, _) = hc_check(&m, &hc_words(a, d, None), "refused Not before");
    assert_eq!(named, [creator_seed(a)]);
}

#[test]
fn s2_role_numbers_are_taken_and_freed() {
    use refugium_view::create::menu::people::People;
    let mut p = People::new();
    let a = p.ids()[0];
    let b = p.add();
    let c = p.add();
    assert!(p.tick(b, Role::Heir, true));
    assert!(p.tick(c, Role::Heir, true));
    assert_eq!((p.number(b, Role::Heir), p.number(c, Role::Heir)), (1, 2));
    // Unticking frees the number and leaves 0 on the row.
    assert!(p.tick(b, Role::Heir, false));
    assert_eq!(p.number(b, Role::Heir), 0);
    assert_eq!(p.number(c, Role::Heir), 2);
    // The next tick takes the lowest free number.
    assert!(p.tick(a, Role::Heir, true));
    assert_eq!(p.number(a, Role::Heir), 1);
    // A Creator has no number.
    assert!(p.tick(b, Role::Creator, true));
    assert_eq!(p.number(b, Role::Creator), 0);
    assert!(p.tick(b, Role::Creator, false));
    assert_eq!(p.number(b, Role::Creator), 0);
}

#[test]
fn s2_executor_who_is_no_longer_a_helper_names_no_mode() {
    let (mut m, _a, b, c) = m15d();
    assert_eq!(
        m.mint_summary(NO).unwrap().heirs,
        ["Bob's Refugium plate: kept by Carol"]
    );
    m.tick_role(c, Role::Helper, false);
    assert_eq!(
        m.mint_summary(NO).unwrap().heirs,
        ["Bob's Refugium plate: no way of keeping it is chosen (step 2)"]
    );
    let _ = b;
}

#[test]
fn s2_closed_steps_show_no_status_and_an_ineligible_person_leaves_the_picker() {
    let status = |m: &CreateModel, n: usize| m.rail()[n - 1].status;
    // No Creator: step 2's gate fails, so step 2 is not done and step 3 cannot open.
    let (mut m, a) = alice_only();
    m.tick_role(a, Role::Creator, false);
    assert!(!m.people_gate().enabled);
    assert_eq!(status(&m, 2), RailStatus::None);
    assert!(!m.step_open(3));
    // Step 4 closed (no refuge): not done, whatever the other-cards tick says.
    let (mut m, _a) = alice_only();
    m.set_sibling_tick(true);
    assert!(!m.step_open(4));
    assert_eq!(status(&m, 4), RailStatus::None);
    assert_eq!(status(&m, 5), RailStatus::None);
    // A ticked person who becomes an Executor only leaves the open panel for good.
    let mut w = world();
    let (bob, v) = (w.bob, w.vault);
    let m = &mut w.m;
    m.open_picker(v);
    m.picker_tick(bob, true);
    assert_eq!(m.picker_ticked(), [bob]);
    m.tick_role(bob, Role::Helper, true);
    m.tick_role(bob, Role::Heir, false);
    assert_eq!(m.picker_ticked(), []);
    m.tick_role(bob, Role::Heir, true);
    assert_eq!(m.picker_ticked(), [], "the tick does not come back");
}

#[test]
fn s2_step_four_shows_no_status_once_closed() {
    // Every key filled and the other-cards tick given, then a refuge with no path is
    // added: the refuges gate fails, step 4 cannot open and shows no status.
    let ex = example();
    let mut m = ex.m;
    ready(&mut m);
    let status = |m: &CreateModel, n: usize| m.rail()[n - 1].status;
    assert!(m.step_open(4));
    assert_eq!(status(&m, 4), RailStatus::Done);
    m.add_refuge(Band::Everyday).unwrap();
    assert!(!m.refuges_gate().enabled);
    assert!(!m.step_open(4));
    assert!(
        m.rail()[3].status == RailStatus::None,
        "{:?}",
        m.rail()[3].status
    );
}

/// S4-8 hot/cold rule, a date Not before far out (>= 30 days past the tip): the
/// Not before's distance after the tip is the date's own, with no year added
/// (consent.rs `nb_distance`). Alice signs alone at once; the Decaying
/// multisig (Alice, Dan) with a 388-day wait against a Not before 90 days out
/// names her, as mr does.
#[test]
fn s2_decaying_wait_against_a_date_not_before_far_out() {
    use refugium_view::create::menu::path::{Field, NbMode, Unit, date_text};
    let (mut m, a, d, _) = hc_model(true, false);
    let d = d.unwrap();
    let e = m.add_refuge(Band::Everyday).unwrap();
    add_path(&mut m, e, &[a], PathKind::Multisig);
    let q = m.add_refuge(Band::Middle).unwrap();
    let p = add_path(&mut m, q, &[a, d], PathKind::Decaying);
    assert_eq!(m.path_keys_after(p), 1);
    m.set_path_unit(p, Unit::Days);
    m.set_field(p, Field::DecayWait, "388");
    assert_eq!(m.field_refusal(p, Field::DecayWait), None);
    m.set_nb_on(p, true);
    m.set_nb_mode(p, NbMode::Date);
    let day = i64::try_from(NOW / 86_400).unwrap() + 90;
    m.set_field(p, Field::NotBefore, &date_text(day));
    assert_eq!(m.field_refusal(p, Field::NotBefore), None);
    hc_letters(&mut m, a, Some(d), None);
    let (named, _) = hc_check(
        &m,
        &hc_words(a, Some(d), None),
        "decaying 388 days, date +90",
    );
    assert!(!named.is_empty(), "mr names a seed here");
}

/// S4-5 "whole numbers": digits only, or digits with a comma before each group
/// of three from the right. A leading "+" is not a digit: the three fields
/// refuse it (path.rs `parse_whole`).
#[test]
fn s2_a_plus_sign_is_not_a_whole_number() {
    use refugium_view::create::menu::path::{Field, NbMode};
    let (mut m, a) = alice_only();
    let e = m.add_refuge(Band::Everyday).unwrap();
    let p = add_path(&mut m, e, &[a], PathKind::Multisig);
    m.set_wait_on(p, true);
    m.set_nb_on(p, true);
    m.set_nb_mode(p, NbMode::Blocks);
    for (f, ok) in [(Field::Wait, "5"), (Field::NotBefore, "5")] {
        m.set_field(p, f, ok);
        assert_eq!(m.field_refusal(p, f), None, "{ok:?} is accepted");
        for bad in ["+5", "+1,234", "5,00", "1234,567", ""] {
            m.set_field(p, f, bad);
            assert!(m.field_refusal(p, f).is_some(), "{f:?}: {bad:?} is refused");
        }
    }
    for ok in ["1,234", "12,345"] {
        m.set_field(p, Field::Wait, ok);
        assert_eq!(m.field_refusal(p, Field::Wait), None, "{ok:?} is accepted");
    }
}

/// S4-3 the action bar: "Back" from Seeds and keys stays enabled when a date
/// Not before that was fine at step 3 has gone by (the clock moved on), so the
/// holder can go back and mend it (mod.rs `action_bar`).
#[test]
fn s2_back_from_step_four_when_a_date_has_gone_by() {
    use refugium_view::create::menu::path::{Field, NbMode};
    let (mut m, a) = alice_only();
    let e = m.add_refuge(Band::Everyday).unwrap();
    let p = add_path(&mut m, e, &[a], PathKind::Multisig);
    m.set_nb_on(p, true);
    m.set_nb_mode(p, NbMode::Date);
    let day = i64::try_from(NOW / 86_400).unwrap() + 2;
    m.set_field(
        p,
        Field::NotBefore,
        &refugium_view::create::menu::path::date_text(day),
    );
    assert_eq!(m.field_refusal(p, Field::NotBefore), None);
    assert!(m.open_step(3));
    m.set_locked_tick(e, true);
    assert!(m.open_step(4), "{:?}", m.refuges_gate());
    let (node, _sc) = connected(100);
    let back = m.action_bar(&node).back.expect("a Back button");
    assert!(back.enabled, "Back is enabled while the date is ahead");
    m.set_now(NOW + 5 * 86_400);
    assert!(
        m.field_refusal(p, Field::NotBefore).is_some(),
        "the date has gone by"
    );
    assert!(!m.refuges_gate().enabled);
    let back = m.action_bar(&node).back.expect("a Back button");
    assert_eq!(back.opens, Some(3));
    assert!(
        back.enabled,
        "Back to Refuges is enabled, so the holder can mend the date"
    );
}

/// Row S4-M15d minted by mr itself (B1, triage two-role-kit-lines): Bob is Co-signer and
/// Heir, so mr names his two kits "cosigner1 (co-signer)" and "cosigner1 (heir)" in its
/// later plate lines (mr-codec kits.rs `RoleDecl::label`). Each kit card keeps its own
/// lines and none of the other's, and holds one engrave line per seed plate and one
/// `mk encode` line per key plate it counts.
#[test]
fn s4_two_role_kit_lines() {
    use refugium_view::create::kits::TileKind;
    let (mut m, a, b, _c) = m15d();
    let words = [
        (creator_seed(a), "bacon"),
        (cosigner_seed(b), "slice"),
        (emerg(a), "flag"),
        (heir_seed(b), "gas"),
    ];
    support::records_everywhere(&mut m);
    for (s, sd) in m.seat_seeds().iter().enumerate() {
        let w = words
            .iter()
            .find(|(x, _)| x == sd)
            .expect("a word per seed")
            .1;
        assert!(!m.edit_key(s, menu_records::record(w, s as u32)));
    }
    m.set_sibling_tick(true);
    mint_now(&mut m, &RealApi);
    let s = m.step5().expect("Minted");
    let heads: Vec<&str> = s.cards.iter().map(|c| c.notes[0].as_str()).collect();
    assert_eq!(
        heads,
        [
            "kit creator (creator):",
            "kit cosigner1 (co-signer):",
            "kit cosigner1 (heir):",
            "kit helper1 (helper):"
        ]
    );
    let stray: Vec<&String> = s
        .other_lines
        .iter()
        .filter(|l| l.starts_with("kit "))
        .collect();
    assert!(stray.is_empty(), "kit lines in no kit card: {stray:?}");
    let has = |i: usize, p: &str| s.cards[i].notes.iter().any(|n| n.starts_with(p));
    let cs = "kit cosigner1 (co-signer), ms1 plate of seed M: engrave letter M as a plain label";
    let heir = "kit cosigner1 (heir), ms1 plate of seed G: engrave letter G as a plain label";
    assert!(
        has(1, cs) && !has(1, "kit cosigner1 (heir), "),
        "{:?}",
        s.cards[1].notes
    );
    assert!(
        has(2, heir) && !has(2, "kit cosigner1 (co-signer), "),
        "{:?}",
        s.cards[2].notes
    );
    // Each card's "<n> plates" has its lines: an engrave line per seed plate, an
    // `mk encode` line per key plate.
    for c in &s.cards {
        assert!(!c.plain, "{}", c.notes[0]);
        let n = |k: TileKind| c.tiles.iter().filter(|t| t.kind == k).count();
        let engrave = c
            .notes
            .iter()
            .filter(|l| l.contains(": engrave letter "))
            .count();
        let mk = c
            .notes
            .iter()
            .filter(|l| l.starts_with("kit mk1 plate for seat "))
            .count();
        assert_eq!(
            (engrave, mk),
            (n(TileKind::Seed), n(TileKind::Key)),
            "{}",
            c.notes[0]
        );
    }
}

/// mr's plate-line contract names a kit as "<token> (<role>)" also in a lone "(kit …)"
/// owner (mr-codec api/typed.rs `KitView::plate_lines`): that line goes to that kit only.
#[test]
fn s4_two_role_kit_lone_owner() {
    use refugium_view::create::kits::{KitContext, read};
    let ctx = KitContext {
        titles: vec![
            ("creator".to_owned(), "Alice".to_owned()),
            ("heir1".to_owned(), "Bob".to_owned()),
        ],
        seat_names: vec!["Alice's seed".into(), "Bob's seed".into()],
        seat_letters: vec![Some('B'), Some('G')],
    };
    let lone = "kit mk1 plate for seat @1: `mk encode …` (kit heir1 (helper))";
    let lines: Vec<String> = [
        "kit creator (creator):",
        "  ms1 plates: seed B",
        "  mk1 plates: none",
        "kit heir1 (heir):",
        "  ms1 plates: seed G",
        "  mk1 plates: none",
        "kit heir1 (helper):",
        "  ms1 plates: none",
        "  mk1 plates: seat @1",
        "kit heir1 (helper): label the plate \"x\"",
        lone,
    ]
    .iter()
    .map(|l| (*l).to_owned())
    .collect();
    let k = read(&lines, &ctx);
    assert!(k.other_lines.is_empty(), "{:?}", k.other_lines);
    assert!(
        !k.cards[1].notes.iter().any(|n| n == lone),
        "{:?}",
        k.cards[1].notes
    );
    assert!(
        k.cards[2].notes.iter().any(|n| n == lone),
        "{:?}",
        k.cards[2].notes
    );
    assert_eq!(k.cards[2].notes.last().map(String::as_str), Some(lone));
}

// ---- S5-3: one seed per role (G1) -------------------------------------------

/// A person with a Co-signer and an Heir role, on a Multisig and a Primary heir
/// path of `v`, or on one of them.
fn dave_on(m: &mut CreateModel, v: RefugeId, kinds: &[PathKind]) -> RowId {
    let d = person(m, "Dave", &[Role::Cosigner, Role::Heir]);
    for k in kinds {
        add_path(m, v, &[d], *k);
    }
    d
}

#[test]
fn s5_role_seeds() {
    // The table, row by row: Emergency key, Primary heir, Secondary heir, Multisig, Decaying.
    let (mut m, a) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a], PathKind::Emergency);
    assert_eq!(m.seat_seeds(), [emerg(a)]);
    for kind in [PathKind::PrimaryHeir, PathKind::SecondaryHeir] {
        // An Heir path: the person's Heir seed, even for a Co-signer, with today's title.
        let (mut m, _a) = alice_only();
        let v = m.add_refuge(Band::Vault).unwrap();
        let d = dave_on(&mut m, v, &[kind]);
        assert_eq!(m.seat_seeds(), [heir_seed(d)], "{kind:?}");
        assert_eq!(m.build_seeds(), [heir_seed(d)], "{kind:?}");
        assert_eq!(m.seed_title(heir_seed(d)), "Dave's seed", "{kind:?}");
    }
    for kind in [PathKind::Multisig, PathKind::Decaying] {
        let (mut m, a) = alice_only();
        let v = m.add_refuge(Band::Vault).unwrap();
        let d = person(&mut m, "Dave", &[Role::Cosigner, Role::Heir]);
        let h = person(&mut m, "Hal", &[Role::Heir]);
        let x = person(&mut m, "Xia", &[Role::Cosigner]);
        add_path(&mut m, v, &[a, d, h, x], kind);
        // The Creator's seed; a Co-signer's Co-signer seed (also for one who is an Heir
        // too); an Heir-only person's Heir seed.
        assert_eq!(
            m.seat_seeds(),
            [
                creator_seed(a),
                cosigner_seed(d),
                heir_seed(h),
                cosigner_seed(x)
            ],
            "{kind:?}"
        );
    }
    // Order: per person in row order the Co-signer seed, then the Heir seed; then the
    // emergency keys; titles by kind for two seeds, today's for one.
    let (mut m, a) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    let d = dave_on(&mut m, v, &[PathKind::PrimaryHeir]);
    let b = person(&mut m, "Bob", &[Role::Heir]);
    add_path(&mut m, v, &[a, d], PathKind::Multisig);
    add_path(&mut m, v, &[a], PathKind::Emergency);
    add_path(&mut m, v, &[b], PathKind::SecondaryHeir);
    assert_eq!(
        m.build_seeds(),
        [
            creator_seed(a),
            cosigner_seed(d),
            heir_seed(d),
            heir_seed(b),
            emerg(a)
        ]
    );
    let titles: Vec<String> = m
        .build_seeds()
        .into_iter()
        .map(|s| m.seed_title(s))
        .collect();
    assert_eq!(
        titles,
        [
            "Alice's seed",
            "Dave's Co-signer seed",
            "Dave's Heir seed",
            "Bob's seed",
            "Alice's emergency key"
        ]
    );
    // An Executor (a Helper) has no seed.
    let e = person(&mut m, "Eve", &[Role::Helper]);
    m.set_person_heir_card(b, HeirCard::Executor(Some(e)));
    assert!(m.build_seeds().iter().all(|s| s.person != e));
    assert_eq!(m.build_seeds().len(), 5);

    // Identity (S5-E8): Alice and Dave (an Heir) on one Multisig; Dave's seed is G and
    // seat 1's field is filled; ticking Co-signer changes only the kind of his one seed.
    let (mut m, a) = alice_only();
    let d = person(&mut m, "Dave", &[Role::Heir]);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a, d], PathKind::Multisig);
    assert_eq!(m.seat_seeds(), [creator_seed(a), heir_seed(d)]);
    support::records_everywhere(&mut m);
    assert!(m.set_seed_letter(heir_seed(d), 'G'));
    assert!(!m.edit_key(1, menu_records::record("gas", 1)));
    assert_eq!(filled(&m), [false, true]);
    m.tick_role(d, Role::Cosigner, true);
    assert_eq!(m.build_seeds(), [creator_seed(a), cosigner_seed(d)]);
    assert_eq!(m.seed_title(cosigner_seed(d)), "Dave's seed");
    assert_eq!(m.seed_letter(cosigner_seed(d)), Some('G'));
    assert_eq!(filled(&m), [false, true], "seat 1's field is kept");
    m.tick_role(d, Role::Cosigner, false);
    assert_eq!(m.build_seeds(), [creator_seed(a), heir_seed(d)]);
    assert_eq!(m.seed_title(heir_seed(d)), "Dave's seed");
    assert_eq!(m.seed_letter(heir_seed(d)), Some('G'));
    assert_eq!(filled(&m), [false, true], "the same after the tick goes");
    // ... with a Primary heir path of the refuge holding Dave too (his Heir seed fills
    // seats 1 and 2) and seat 2's field filled: the tick splits his seed in two.
    add_path(&mut m, v, &[d], PathKind::PrimaryHeir);
    assert_eq!(
        m.seat_seeds(),
        [creator_seed(a), heir_seed(d), heir_seed(d)]
    );
    assert!(!m.edit_key(2, menu_records::record("gas", 2)));
    assert_eq!(filled(&m), [false, true, true]);
    m.tick_role(d, Role::Cosigner, true);
    support::records_everywhere(&mut m);
    assert_eq!(
        m.build_seeds(),
        [creator_seed(a), cosigner_seed(d), heir_seed(d)]
    );
    assert_eq!(m.seed_title(cosigner_seed(d)), "Dave's Co-signer seed");
    assert_eq!(m.seed_title(heir_seed(d)), "Dave's Heir seed");
    assert_eq!(m.seed_letter(cosigner_seed(d)), Some('C'));
    assert_eq!(m.seed_letter(heir_seed(d)), Some('G'));
    assert_eq!(
        m.seat_seeds(),
        [creator_seed(a), cosigner_seed(d), heir_seed(d)]
    );
    assert_eq!(
        filled(&m),
        [false, false, true],
        "seat 1 cleared, seat 2 kept"
    );
    // Leg (a), the Co-signer seed is the one that stays: it keeps its letter when an
    // Heir seed joins and when it goes.
    let (mut m, a) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    let d = dave_on(&mut m, v, &[PathKind::Multisig]);
    add_path(&mut m, v, &[a, d], PathKind::Multisig);
    assert_eq!(m.build_seeds(), [creator_seed(a), cosigner_seed(d)]);
    assert!(m.set_seed_letter(cosigner_seed(d), 'M'));
    let p = add_path(&mut m, v, &[d], PathKind::PrimaryHeir);
    assert_eq!(m.seed_letter(cosigner_seed(d)), Some('M'));
    assert_eq!(m.seed_letter(heir_seed(d)), Some('B'));
    m.remove_path(p);
    assert_eq!(m.build_seeds(), [creator_seed(a), cosigner_seed(d)]);
    assert_eq!(m.seed_letter(cosigner_seed(d)), Some('M'));
    assert_eq!(m.seed_letter(heir_seed(d)), None);
}

#[test]
fn s5_role_values() {
    // Row S5-M04: Alice, and Dave (Co-signer and Heir) on a Multisig with her and on a
    // Primary heir path: two seeds, M and G, seat map B,M,G.
    let (mut m, a) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    let d = person(&mut m, "Dave", &[Role::Cosigner, Role::Heir]);
    add_path(&mut m, v, &[a, d], PathKind::Multisig);
    let pr = add_path(&mut m, v, &[d], PathKind::PrimaryHeir);
    set_wait(&mut m, pr, "26280");
    letters(
        &mut m,
        &[
            (creator_seed(a), 'B'),
            (cosigner_seed(d), 'M'),
            (heir_seed(d), 'G'),
        ],
    );
    let r = m.mint_request(G4_TIP);
    assert_eq!(
        r.role,
        [
            "creator=creator:B",
            "cosigner1=cosigner:M",
            "cosigner1=heir:G"
        ]
    );
    assert_eq!(r.seat_map.as_deref(), Some("B,M,G"));
    if let Some(f) = r.shapes.clone() {
        let _ = std::fs::remove_file(f);
    }
    let words = [
        (creator_seed(a), "bacon"),
        (cosigner_seed(d), "slice"),
        (heir_seed(d), "gas"),
    ];
    let (code, err, _) = mr_run(&m, &words, false);
    assert_eq!(code, 0, "{err}");
    // A one-seed person lists their one seed in each role's value, as before.
    let (mut m, a) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    let d = person(&mut m, "Dave", &[Role::Cosigner, Role::Heir]);
    add_path(&mut m, v, &[a, d], PathKind::Multisig);
    letters(&mut m, &[(creator_seed(a), 'B'), (cosigner_seed(d), 'M')]);
    let r = m.mint_request(G4_TIP);
    assert_eq!(
        r.role,
        [
            "creator=creator:B",
            "cosigner1=cosigner:M",
            "cosigner1=heir:M"
        ]
    );
    if let Some(f) = r.shapes.clone() {
        let _ = std::fs::remove_file(f);
    }
}

/// A person with a Co-signer seed, an Heir seed and an emergency key keeps the emergency
/// key in each role's value passed to Mint and in each of their kits: it is theirs in both
/// roles (`listed_seeds`), so a kit never asks for a public key plate of the key it holds.
/// The shape comes only from the public calls below (an emergency path made while Dave is
/// the Creator, then Dave's roles changed); the Refuges gate refuses it afterwards (the
/// reason is asserted), so this row pins the model, not a state a holder can mint.
#[test]
fn s5_role_values_keep_emergency_seed() {
    let (mut m, a) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    let d = person(&mut m, "Dave", &[Role::Creator]);
    let em = add_path(&mut m, v, &[d], PathKind::Emergency);
    m.tick_role(d, Role::Creator, false);
    m.tick_role(d, Role::Cosigner, true);
    m.tick_role(d, Role::Heir, true);
    add_path(&mut m, v, &[a, d], PathKind::Multisig);
    let pr = add_path(&mut m, v, &[d], PathKind::PrimaryHeir);
    set_wait(&mut m, em, "61215");
    set_wait(&mut m, pr, "26280");
    assert_eq!(
        m.refuges_gate().reason.as_deref(),
        Some(
            "Spending path 1 of Vault: emergency keys are yours alone. Remove this path, or make Dave the Creator again at step 2."
        )
    );
    // Seats follow the paths: Dave's emergency key, Alice's seed, Dave's two seeds.
    assert_eq!(
        m.seat_seeds(),
        [emerg(d), creator_seed(a), cosigner_seed(d), heir_seed(d)]
    );
    letters(
        &mut m,
        &[
            (creator_seed(a), 'B'),
            (cosigner_seed(d), 'M'),
            (heir_seed(d), 'G'),
            (emerg(d), 'F'),
        ],
    );
    let r = m.mint_request(G4_TIP);
    if let Some(f) = r.shapes.clone() {
        let _ = std::fs::remove_file(f);
    }
    assert_eq!(
        r.role,
        [
            "creator=creator:B",
            "cosigner1=cosigner:M,F",
            "cosigner1=heir:G,F"
        ]
    );
    assert_eq!(
        m.sitting_public_kits(),
        [
            ("Alice".to_owned(), vec![0, 2, 3]),
            ("Dave (Co-signer)".to_owned(), vec![1, 3]),
            ("Dave (Heir)".to_owned(), vec![1, 2]),
        ]
    );
    // A helper's kit holds none of a person's own seeds, so it needs every key plate.
    m.tick_role(d, Role::Helper, true);
    assert!(
        m.sitting_public_kits()
            .contains(&("Dave (Executor)".to_owned(), vec![0, 1, 2, 3]))
    );
}

#[test]
fn s5p_too_many_seeds() {
    // Alice, seven people with a Co-signer and an Heir seed each, and one Heir: 16 role
    // seeds from nine people, then a tenth person: 17.
    let (mut m, a) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a], PathKind::Multisig);
    for i in 0..7 {
        let d = person(&mut m, &format!("D{i}"), &[Role::Cosigner, Role::Heir]);
        add_path(&mut m, v, &[d], PathKind::Multisig);
        add_path(&mut m, v, &[d], PathKind::PrimaryHeir);
    }
    let h = person(&mut m, "H", &[Role::Heir]);
    add_path(&mut m, v, &[h], PathKind::SecondaryHeir);
    assert_eq!(m.build_seeds().len(), 16);
    assert_eq!(m.people().len(), 9);
    assert!(m.refuges_gate_items().iter().all(|i| i.n != 10));
    let h2 = person(&mut m, "H2", &[Role::Heir]);
    add_path(&mut m, v, &[h2], PathKind::SecondaryHeir);
    assert_eq!(m.build_seeds().len(), 17);
    let want = "This Refugium needs 17 seeds, and one Refugium tells at most 16 seeds apart by letter: remove people who hold a key at step 2, or give a person fewer keys on a path, until it needs 16 or fewer.";
    let items = m.refuges_gate_items();
    assert!(
        items.iter().any(|i| i.n == 10 && i.text == want),
        "{items:?}"
    );
}

// ---- S5-4: letters (G2) -------------------------------------------------------

#[test]
fn s5_shared_letter_refused() {
    // The pill of a letter another seed has is disabled with S5-4's reason, and the
    // letter is refused and left as it was.
    let mut ex = example();
    let (a, b) = (ex.a, ex.b);
    let m = &mut ex.m;
    assert_eq!(
        m.seed_letter_refusal(creator_seed(a), 'G').as_deref(),
        Some(taken('G', "Bob's seed").as_str())
    );
    assert_eq!(
        m.seed_letter_refusal(heir_seed(b), 'F').as_deref(),
        Some(taken('F', "Alice's emergency key").as_str())
    );
    assert!(!m.set_seed_letter(creator_seed(a), 'G'));
    assert_eq!(m.seed_letter(creator_seed(a)), Some('B'));
    assert_eq!(m.seed_letter(heir_seed(b)), Some('G'));
    // Its own letter and a free one are not refused.
    assert_eq!(m.seed_letter_refusal(creator_seed(a), 'B'), None);
    assert_eq!(m.seed_letter_refusal(creator_seed(a), 'E'), None);
    // Two seeds of one person cannot share a letter either.
    let (mut m, a) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    let d = person(&mut m, "Dave", &[Role::Cosigner, Role::Heir]);
    add_path(&mut m, v, &[a, d], PathKind::Multisig);
    add_path(&mut m, v, &[d], PathKind::PrimaryHeir);
    letters(&mut m, &[(cosigner_seed(d), 'M'), (heir_seed(d), 'G')]);
    assert_eq!(
        m.seed_letter_refusal(heir_seed(d), 'M').as_deref(),
        Some(taken('M', "Dave's Co-signer seed").as_str())
    );
    assert!(!m.set_seed_letter(heir_seed(d), 'M'));
    assert_eq!(m.seed_letter(heir_seed(d)), Some('G'));
}

#[test]
fn s5_letter_help() {
    let (m, _a) = alice_only();
    assert_eq!(m.seed_letter_help(), LETTER_HELP_S5);
}

// ---- S5-8: the sorted shape (G3) ----------------------------------------------

/// A model of `n` people (Alice and n - 1 Co-signers) with a Vault refuge; the seat of
/// person `i` is `@i` once one Multisig of them all is added.
fn crowd(n: usize) -> (CreateModel, Vec<RowId>, RefugeId) {
    let (mut m, a) = alice_only();
    let mut who = vec![a];
    for i in 1..n {
        who.push(person(&mut m, &format!("C{i}"), &[Role::Cosigner]));
    }
    let v = m.add_refuge(Band::Vault).unwrap();
    (m, who, v)
}

fn at_list(n: usize) -> String {
    (0..n)
        .map(|i| format!("@{i}"))
        .collect::<Vec<_>>()
        .join(",")
}

#[test]
fn s5_sorted_shape() {
    // n = 2 and n = 15 sort; n = 16 stays multi.
    for (n, sorted) in [(2, true), (3, true), (15, true), (16, false)] {
        let (mut m, who, v) = crowd(n);
        let k = {
            let p = add_path(&mut m, v, &who, PathKind::Multisig);
            m.path_keys(p)
        };
        let want = if sorted {
            format!("wsh(sortedmulti({k},{}))", at_list(n))
        } else {
            format!("wsh(multi({k},{}))", at_list(n))
        };
        assert_eq!(m.template_text(v, G4_TIP), want, "n = {n}");
    }
    // A second path, a wait alone, a Not before alone: each unsorts; taking it away sorts again.
    let (mut m, who, v) = crowd(3);
    let p = add_path(&mut m, v, &who, PathKind::Multisig);
    let t = |m: &CreateModel| m.template_text(v, G4_TIP);
    assert_eq!(t(&m), "wsh(sortedmulti(2,@0,@1,@2))");
    let q = add_path(&mut m, v, &who[..2], PathKind::Multisig);
    assert_eq!(t(&m), "wsh(or_i(multi(2,@0,@1,@2),multi(2,@3,@4)))");
    m.remove_path(q);
    assert_eq!(t(&m), "wsh(sortedmulti(2,@0,@1,@2))");
    m.set_wait_on(p, true);
    m.set_field(p, Field::Wait, "1000");
    assert_eq!(t(&m), "wsh(and_v(v:multi(2,@0,@1,@2),older(1000)))");
    m.set_wait_on(p, false);
    assert_eq!(t(&m), "wsh(sortedmulti(2,@0,@1,@2))");
    m.set_nb_on(p, true);
    m.set_field(p, Field::NotBefore, "5000");
    assert_eq!(t(&m), "wsh(and_v(v:multi(2,@0,@1,@2),after(329700)))");
    m.set_nb_on(p, false);
    assert_eq!(t(&m), "wsh(sortedmulti(2,@0,@1,@2))");
    // A Decaying multisig, a Primary heir and an Emergency key are never sorted.
    m.remove_path(p);
    let d = add_path(&mut m, v, &who, PathKind::Decaying);
    assert!(!t(&m).contains("sortedmulti"), "{}", t(&m));
    m.remove_path(d);
    let e = add_path(&mut m, v, &who[..1], PathKind::Emergency);
    assert!(!t(&m).contains("sortedmulti"), "{}", t(&m));
    m.remove_path(e);
    m.tick_role(who[1], Role::Heir, true);
    let h = add_path(&mut m, v, &who[1..2], PathKind::PrimaryHeir);
    assert!(!t(&m).contains("sortedmulti"), "{}", t(&m));
    m.remove_path(h);
    // Seats not ascending keep the path's order: Bob's seat is @0 (an Everyday refuge
    // sorts first), Alice's @1, and the Vault's Multisig of Alice and Bob lists @1,@0.
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Cosigner]);
    let ev = m.add_refuge(Band::Everyday).unwrap();
    add_path(&mut m, ev, &[b], PathKind::Multisig);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a, b], PathKind::Multisig);
    assert_eq!(m.template_text(v, G4_TIP), "wsh(sortedmulti(2,@1,@0))");
}

#[test]
fn s5p_sorted_mint() {
    // Row S5-M01's Refugium plate: Alice (B), Bob (G), Carol (M) on one 2-of-3 Multisig.
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Cosigner]);
    let c = person(&mut m, "Carol", &[Role::Cosigner]);
    let v = m.add_refuge(Band::Vault).unwrap();
    m.set_refuge_name(v, "Joint");
    let _p = add_path(&mut m, v, &[a, b, c], PathKind::Multisig);
    letters(
        &mut m,
        &[
            (creator_seed(a), 'B'),
            (cosigner_seed(b), 'G'),
            (cosigner_seed(c), 'M'),
        ],
    );
    let words = [
        (creator_seed(a), "bacon"),
        (cosigner_seed(b), "gas"),
        (cosigner_seed(c), "slice"),
    ];
    let line = |out: &str| {
        out.lines()
            .find(|l| l.starts_with("template, in the stored numbering: "))
            .map(str::to_owned)
            .unwrap_or_default()
    };
    let (code, err, out) = mr_run(&m, &words, false);
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        line(&out),
        "template, in the stored numbering: wsh(sortedmulti(2,@0,@1,@2))"
    );
    // A second Multisig path of two of its seats: the unsorted card.
    add_path(&mut m, v, &[a, b], PathKind::Multisig);
    let (code, err, out) = mr_run(&m, &words, false);
    assert_eq!(code, 0, "{err}");
    let l = line(&out);
    assert!(l.contains("multi(") && !l.contains("sortedmulti("), "{l}");
    // The sole path given a wait is never requested sorted.
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Cosigner]);
    let v = m.add_refuge(Band::Vault).unwrap();
    let p = add_path(&mut m, v, &[a, b], PathKind::Multisig);
    set_wait(&mut m, p, "1000");
    letters(&mut m, &[(creator_seed(a), 'B'), (cosigner_seed(b), 'G')]);
    assert!(!m.template_text(v, G4_TIP).contains("sortedmulti("));
    let words = [(creator_seed(a), "bacon"), (cosigner_seed(b), "gas")];
    let (code, err, _) = mr_run(&m, &words, false);
    assert_eq!(code, 0, "{err}");
    let _ = p;
}

use refugium_view::create::record_command;

#[test]
fn s5_block_disclosure() {
    let mut ex = example();
    // W2-26: pill A is open to a seed that is not grown from root 1, so the seeds are drawn.
    for s in ex.m.build_seeds() {
        ex.m.set_seed_make(s, refugium_view::create::menu::seeds::Make::Draws);
    }
    let s = creator_seed(ex.a);
    let w = ex.m.seed_words(s).expect("Alice's seed is on the card");
    assert_eq!(w.title, "Alice’s backup label: Seed B");
    assert_eq!(w.flip, "");
    assert_eq!(w.lines.len(), 128);
    assert_eq!(w.lines[0], "0000000 avoid");
    assert_eq!(w.lines[1], "0000001 awake");
    assert_eq!(w.lines[127], "1111111 cable");
    // A letter change redraws it: A starts at the first word of the list, P ends at the last.
    assert!(ex.m.set_seed_letter(s, 'A'));
    let w = ex.m.seed_words(s).unwrap();
    assert_eq!(w.title, "Alice’s backup label: Seed A");
    assert_eq!(w.lines[0], "0000000 abandon");
    assert_eq!(w.lines[127], "1111111 avocado");
    let p = ex.m.seed_words(heir_seed(ex.c)).unwrap();
    assert_eq!(p.title, "Carol’s backup label: Seed P");
    assert_eq!(p.lines[127], "1111111 zoo");
    // A seed that is not on the card has none.
    assert!(ex.m.seed_words(cosigner_seed(ex.b)).is_none());
}

const RECORD_MAIN: &str = r#"[ "$(wc -w < seed-B.txt)" -eq 24 ] && mnemonic convert --from phrase=- --to fingerprint,xpub --path "m/270028'/0'/0'" --network mainnet < seed-B.txt | awk '/^fingerprint:/{f=$2} /^xpub:/{x=$2} END{if(f==""||x==""){exit 1}; print "[" f "/270028h/0h/0h]" x}'"#;
const RECORD_SIGNET: &str = r#"[ "$(wc -w < seed-G.txt)" -eq 24 ] && mnemonic convert --from phrase=- --to fingerprint,xpub --path "m/270028'/1'/2'" --network signet < seed-G.txt | awk '/^fingerprint:/{f=$2} /^xpub:/{x=$2} END{if(f==""||x==""){exit 1}; print "[" f "/270028h/1h/2h]" x}'"#;

/// R7: the purpose in the record command comes from mr's constant, with the
/// same bytes as the old literal.
#[test]
fn r7_record_command_purpose_from_mr_constant() {
    assert_eq!(mr_codec::layout::PURPOSE_NUMBER, 270_028);
    let p = mr_codec::layout::PURPOSE_NUMBER.to_string();
    let cmd = record_command(2, 'G', mr_api::Network::Signet);
    assert!(cmd.contains(&format!("m/{p}'/1'/2'")));
    assert!(cmd.contains(&format!("/{p}h/1h/2h]")));
    assert_eq!(cmd, RECORD_SIGNET);
}

#[test]
fn s5_record_command() {
    assert_eq!(record_command(0, 'B', mr_api::Network::Main), RECORD_MAIN);
    assert_eq!(
        record_command(2, 'G', mr_api::Network::Signet),
        RECORD_SIGNET
    );
    assert_eq!(
        record_command(2, 'G', mr_api::Network::Testnet),
        RECORD_SIGNET.replace("--network signet", "--network testnet")
    );
    assert_eq!(
        record_command(2, 'G', mr_api::Network::Regtest),
        RECORD_SIGNET.replace("--network signet", "--network regtest")
    );
}

#[test]
fn s5p_no_bitbox_line() {
    let mut ex = example();
    support::records_everywhere(&mut ex.m);
    let (node, _sc) = connected(324_700);
    let blocks = ex.m.seat_blocks(&node);
    assert!(!blocks.is_empty());
    for b in &blocks {
        assert!(!format!("{b:?}").contains("BitBox02"), "{b:?}");
    }
}

// ---- Preset G2: the S4 Minors (PM-13 A2, A15) ---------------------------------

#[test]
fn pm_s4_classic_needs_lock() {
    const A2: &str =
        "Classic needs a lock: give one of this refuge's spending paths a wait or a Not before.";
    let (mut m, a) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    m.set_level(Level::Advanced);
    // A refuge with no path, then one whose only path has neither box ticked.
    assert_eq!(m.refuge_classic_reason(v), Some(A2));
    assert_eq!(refugium_view::create::menu::CLASSIC_NEEDS_LOCK, A2);
    let p = add_path(&mut m, v, &[a], PathKind::Multisig);
    assert_eq!(m.refuge_classic_reason(v), Some(A2));
    // A click on the disabled pill is ignored.
    m.set_refuge_classic(v, true);
    assert!(!m.refuge_classic(v));
    // An unknown refuge has no reason.
    let gone = m.add_refuge(Band::Middle).unwrap();
    m.remove_refuge(gone);
    assert_eq!(m.refuge_classic_reason(gone), None);
    // Ticking a wait box enables it, whatever the field holds.
    m.set_wait_on(p, true);
    m.set_field(p, Field::Wait, "");
    assert_eq!(m.refuge_classic_reason(v), None);
    m.set_refuge_classic(v, true);
    assert!(m.refuge_classic(v));
    // Switching Waits counted in, or emptying the wait field, keeps classic.
    m.set_path_unit(p, Unit::Days);
    assert!(m.refuge_classic(v));
    m.set_field(p, Field::Wait, "30");
    m.set_field(p, Field::Wait, "");
    assert!(m.refuge_classic(v));
    // Unticking the last box makes the pill none, a step 3 change.
    m.set_wait_on(p, false);
    assert_eq!(m.refuge_classic_reason(v), Some(A2));
    assert!(!m.refuge_classic(v));
    assert!(m.plane_notices().is_empty());
    // A Not before counts; so does a Decaying multisig, a Primary heir and a Secondary heir.
    m.set_nb_on(p, true);
    assert_eq!(m.refuge_classic_reason(v), None);
    m.set_nb_on(p, false);
    for kind in [
        PathKind::PrimaryHeir,
        PathKind::SecondaryHeir,
        PathKind::Decaying,
    ] {
        let h = person(&mut m, "Hal", &[Role::Heir, Role::Cosigner]);
        let r = m.add_refuge(Band::Everyday).unwrap();
        let who: Vec<RowId> = if kind == PathKind::Decaying {
            vec![a, h]
        } else {
            vec![h]
        };
        add_path(&mut m, r, &who, kind);
        assert_eq!(m.refuge_classic_reason(r), None, "{kind:?}");
    }
    // Removing the last lock's path, and a person who held it, also makes it none.
    let (mut m, a) = alice_only();
    let h = person(&mut m, "Hal", &[Role::Heir]);
    let r = m.add_refuge(Band::Vault).unwrap();
    m.set_level(Level::Advanced);
    add_path(&mut m, r, &[a], PathKind::Multisig);
    let hp = add_path(&mut m, r, &[h], PathKind::PrimaryHeir);
    m.set_refuge_classic(r, true);
    assert!(m.refuge_classic(r));
    m.remove_path(hp);
    assert!(!m.refuge_classic(r));
    let hp = add_path(&mut m, r, &[h], PathKind::PrimaryHeir);
    m.set_refuge_classic(r, true);
    assert!(m.refuge_classic(r));
    m.remove_person(h);
    assert!(!m.refuge_classic(r));
    let _ = hp;
    assert!(!m.shapes_text(G4_TIP).contains("slots classic"));
}

#[test]
fn pm_s4_picker_reason_lines() {
    let mut w = world();
    let (a, b) = (w.alice, w.bob);
    let m = &mut w.m;
    m.open_picker(w.vault);
    assert_eq!(
        m.picker_reason_lines(),
        [
            "Primary heir and Secondary heir: Tick one person, an heir.",
            "Multisig: Tick at least one person.",
            "Decaying multisig: Choose at least two keys: tick two people, or give one person two keys.",
            "Emergency key: For you alone: tick only Alice.",
        ]
    );
    m.picker_tick(b, true);
    assert_eq!(
        m.picker_reason_lines(),
        [
            "Decaying multisig: Choose at least two keys: tick two people, or give one person two keys.",
            "Emergency key: For you alone: tick only Alice.",
        ]
    );
    assert_eq!(m.picker_pill_reason(PathKind::PrimaryHeir).as_deref(), None);
    m.picker_tick(b, false);
    assert_eq!(
        m.picker_pill_reason(PathKind::PrimaryHeir).as_deref(),
        Some("Tick one person, an heir.")
    );
    let _ = a;
}

// ---- S6: backup kits (Build my own's step 6) ---------------------------------------

/// Row S6-M01's setup (`m15d()`'s) without `m15d()`'s `set_person_heir_card` call: Bob's
/// Heir mode is never touched. Letters B, M, F, G.
fn m15d_untouched() -> (CreateModel, RowId, RowId, RowId) {
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Cosigner, Role::Heir]);
    let c = person(&mut m, "Carol", &[Role::Helper]);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a, b], PathKind::Multisig);
    let em = add_path(&mut m, v, &[a], PathKind::Emergency);
    let pr = add_path(&mut m, v, &[b], PathKind::PrimaryHeir);
    set_wait(&mut m, em, "61215");
    set_wait(&mut m, pr, "26280");
    letters(
        &mut m,
        &[
            (creator_seed(a), 'B'),
            (cosigner_seed(b), 'M'),
            (emerg(a), 'F'),
            (heir_seed(b), 'G'),
        ],
    );
    (m, a, b, c)
}

/// Row S6-M04's setup: Alice Creator (B), Bob and Carol Co-signers (M, G) on a Decaying
/// multisig that falls to 1 of 3 after 52,560 blocks.
fn m04() -> CreateModel {
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Cosigner]);
    let c = person(&mut m, "Carol", &[Role::Cosigner]);
    let v = m.add_refuge(Band::Vault).unwrap();
    let p = add_path(&mut m, v, &[a, b, c], PathKind::Decaying);
    m.set_path_keys(p, 2);
    m.set_path_keys_after(p, 1);
    m.set_field(p, Field::DecayWait, "52560");
    assert_eq!(m.field_refusal(p, Field::DecayWait), None);
    letters(
        &mut m,
        &[
            (creator_seed(a), 'B'),
            (cosigner_seed(b), 'M'),
            (cosigner_seed(c), 'G'),
        ],
    );
    m
}

/// Whether the panel holds the line `want` (outer spaces removed).
fn has_line(m: &CreateModel, want: &str) -> bool {
    panel_lines(m).iter().any(|l| l == want)
}

const SEALED_BAG: &str = "sealed in a tamper-evident bag";

#[test]
fn s6_sealing_follows_heir() {
    // Bob's Heir row is never touched: it sends `heir-card cosigner1=sealed` and the
    // Heir kit holds the bag.
    let (mut m, _a, b, _c) = m15d_untouched();
    assert_eq!(m.person_heir_card(b), HeirCard::Sealed);
    assert!(
        m.mint_request(G4_TIP)
            .heir_card
            .contains(&"cosigner1=sealed".to_owned()),
        "{:?}",
        m.mint_request(G4_TIP).heir_card
    );
    ready(&mut m);
    mint_now(&mut m, &RealApi);
    assert!(has_line(&m, "kit cosigner1 (heir):"));
    assert!(panel_lines(&m).iter().any(|l| l.contains(SEALED_BAG)));
    let s = m.step5().expect("Minted");
    let heir = s
        .cards
        .iter()
        .find(|c| c.notes[0] == "kit cosigner1 (heir):")
        .expect("Bob's Heir kit");
    assert!(heir.sealed, "Bob's Heir kit holds the bag");
    let cosigner = s
        .cards
        .iter()
        .find(|c| c.notes[0] == "kit cosigner1 (co-signer):")
        .expect("Bob's Co-signer kit");
    assert!(!cosigner.sealed);
    // A Co-signer on a Decaying multisig (row S6-M04) gets no bag.
    let mut m = m04();
    ready(&mut m);
    mint_now(&mut m, &RealApi);
    assert!(has_line(&m, "kit cosigner1 (co-signer):"));
    assert!(has_line(&m, "kit cosigner2 (co-signer):"));
    let s = m.step5().expect("Minted");
    assert!(s.cards.iter().all(|c| !c.sealed), "no kit is sealed");
    assert!(
        s.cards
            .iter()
            .all(|c| !c.notes.iter().any(|l| l.contains(SEALED_BAG))),
        "no line holds the bag"
    );
    assert!(!panel_lines(&m).iter().any(|l| l.contains(SEALED_BAG)));
}

/// The kit lines of the Minted card's panel, as step 6 reads them (indents kept).
fn kit_lines(m: &CreateModel) -> Vec<String> {
    let all: Vec<String> = m
        .minted()
        .unwrap()
        .panel
        .lines()
        .iter()
        .map(|l| l.text.clone())
        .collect();
    let s = all.iter().position(|l| l.starts_with("kit ")).unwrap();
    let e = all
        .iter()
        .position(|l| l == "closing checklist:")
        .unwrap_or(all.len());
    all[s..e].to_vec()
}

/// Row S6-M09's setup (F-M09): Alice Creator B; Bob Heir M with his card kept by Carol;
/// Carol Heir G, Sealed, and Executor; both heirs on 26,280-block paths.
fn m09() -> CreateModel {
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Heir]);
    let c = person(&mut m, "Carol", &[Role::Heir, Role::Helper]);
    m.set_person_heir_card(b, HeirCard::Executor(Some(c)));
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a], PathKind::Multisig);
    let pb = add_path(&mut m, v, &[b], PathKind::PrimaryHeir);
    let pc = add_path(&mut m, v, &[c], PathKind::PrimaryHeir);
    set_wait(&mut m, pb, "26280");
    set_wait(&mut m, pc, "26280");
    letters(
        &mut m,
        &[
            (creator_seed(a), 'B'),
            (heir_seed(b), 'M'),
            (heir_seed(c), 'G'),
        ],
    );
    m
}

fn minted_cards(mut m: CreateModel) -> (CreateModel, Vec<refugium_view::create::kits::KitCard>) {
    ready(&mut m);
    mint_now(&mut m, &RealApi);
    let cards = m.step5().expect("Minted").cards;
    (m, cards)
}

#[test]
fn s6_two_kit_titles() {
    use refugium_view::create::kits::{KitContext, read};
    // F-M01: the model is the row's.
    let (m, ..) = m15d();
    let (m, cards) = minted_cards(m);
    for h in [
        "kit creator (creator):",
        "kit cosigner1 (co-signer):",
        "kit cosigner1 (heir):",
        "card: none (the card and the mk1 plates are with executor helper1)",
        "kit helper1 (helper):",
    ] {
        assert!(has_line(&m, h), "{h}");
    }
    let titles: Vec<&str> = cards.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Alice's kit",
            "Bob's kit (Co-signer)",
            "Bob's kit (Heir)",
            "Carol's kit"
        ]
    );
    // Plan leg (a): the role line under a two-kit person's title is unchanged.
    assert_eq!(cards[1].role_line, "Co-signer · cosigner1 in mr's text");
    assert_eq!(cards[2].role_line, "Heir · cosigner1 in mr's text");
    // mr's header word, and whether the person has more than one kit.
    let roles: Vec<(&str, bool)> = cards.iter().map(|c| (c.role.as_str(), c.multi)).collect();
    assert_eq!(
        roles,
        [
            ("creator", false),
            ("co-signer", true),
            ("heir", true),
            ("helper", false)
        ]
    );
    // The Executor has one kit: Bob's Heir no-card line is today's.
    assert_eq!(
        cards[2].no_card_line.as_deref(),
        Some("The Refugium plate and this heir's key plates are in Carol's kit.")
    );
    // Bob only Heir (one kit): "Bob's kit".
    let ex = example();
    let (_m, cards) = minted_cards(ex.m);
    assert_eq!(cards[1].title, "Bob's kit");
    assert_eq!(cards[1].role, "heir");
    assert!(!cards[1].multi);
    // F-M09: Carol is Heir and Executor, so her two cards carry the role.
    let (m, cards) = minted_cards(m09());
    for h in [
        "kit heir1 (heir):",
        "card: none (the card and the mk1 plates are with executor heir2)",
        "kit heir2 (heir):",
        "kit heir2 (helper):",
    ] {
        assert!(has_line(&m, h), "{h}");
    }
    let titles: Vec<&str> = cards.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Alice's kit",
            "Bob's kit",
            "Carol's kit (Heir)",
            "Carol's kit (Executor)"
        ]
    );
    assert_eq!(
        cards[1].no_card_line.as_deref(),
        Some("The Refugium plate and this heir's key plates are in Carol's kit (Executor).")
    );
    // A plain card stays "Kit" (its header's token is no row's), with its role set.
    let ctx = KitContext {
        titles: vec![("creator".to_owned(), "Alice".to_owned())],
        seat_names: vec!["Alice's seed".into()],
        seat_letters: vec![Some('B')],
    };
    let lines: Vec<String> = [
        "kit heir1 (heir):",
        "  ms1 plates: seed G",
        "kit heir1 (co-signer):",
        "  ms1 plates: seed M",
    ]
    .iter()
    .map(|l| (*l).to_owned())
    .collect();
    let k = read(&lines, &ctx);
    let got: Vec<(&str, &str, bool, bool)> = k
        .cards
        .iter()
        .map(|c| (c.title.as_str(), c.role.as_str(), c.multi, c.plain))
        .collect();
    assert_eq!(
        got,
        [
            ("Kit", "heir", true, true),
            ("Kit", "co-signer", true, true)
        ]
    );
}

#[test]
fn s6_executor_kit_plain() {
    use refugium_view::create::kits::{KitCard, KitContext, read};
    let (m, ..) = m15d();
    let (m, _) = minted_cards(m);
    let ctx = KitContext {
        titles: vec![
            ("creator".to_owned(), "Alice".to_owned()),
            ("cosigner1".to_owned(), "Bob".to_owned()),
            ("helper1".to_owned(), "Carol".to_owned()),
        ],
        seat_names: vec![
            "Alice's seed".into(),
            "Bob's seed".into(),
            "Alice's emergency key".into(),
            "Bob's seed".into(),
        ],
        seat_letters: vec![Some('B'), Some('M'), Some('F'), Some('G')],
    };
    let real = kit_lines(&m);
    let mk = "  mk1 plates: seats @0, @1, @2, @3";
    assert!(real.iter().any(|l| l == mk), "{real:?}");
    let card = |cards: &[KitCard], head: &str| -> KitCard {
        cards
            .iter()
            .find(|c| c.notes[0] == head)
            .unwrap_or_else(|| panic!("no card {head}"))
            .clone()
    };
    // The helper1 kit names seat @7 (no such seat): it is plain, and so is Bob's Heir card.
    let bad: Vec<String> = real
        .iter()
        .map(|l| {
            if l == mk {
                "  mk1 plates: seats @0, @1, @2, @7".to_owned()
            } else {
                l.clone()
            }
        })
        .collect();
    let k = read(&bad, &ctx);
    let carol = card(&k.cards, "kit helper1 (helper):");
    let bob = card(&k.cards, "kit cosigner1 (heir):");
    assert!(
        bob.plain && bob.title == "Kit",
        "Bob's card reads: {:?}",
        bob.notes
    );
    assert!(carol.plain && carol.title == "Kit", "{:?}", carol.title);
    assert!(bob.tiles.is_empty() && bob.no_card_line.is_none());
    assert!(
        bob.notes.iter().any(|l| l.starts_with("  card: none (")),
        "{:?}",
        bob.notes
    );
    assert!(!card(&k.cards, "kit creator (creator):").plain);
    assert!(!card(&k.cards, "kit cosigner1 (co-signer):").plain);
    assert!(k.total.is_none());
    // The helper1 kit reads: Bob's Heir card reads, no-card line today's.
    let k = read(&real, &ctx);
    let bob = card(&k.cards, "kit cosigner1 (heir):");
    assert!(!bob.plain, "Bob's card reads: {:?}", bob.notes);
    assert_eq!(
        bob.no_card_line.as_deref(),
        Some("The Refugium plate and this heir's key plates are in Carol's kit.")
    );
    assert!(k.total.is_some());
    // No `(helper)` kit at all: Bob's card is plain.
    let start = real
        .iter()
        .position(|l| l == "kit helper1 (helper):")
        .unwrap();
    let end = real[start + 1..]
        .iter()
        .position(|l| !l.starts_with("  "))
        .map_or(real.len(), |i| start + 1 + i);
    let mut none = real.clone();
    none.drain(start..end);
    let k = read(&none, &ctx);
    assert!(card(&k.cards, "kit cosigner1 (heir):").plain);
    // A `(heir)` kit of the same token is not the Executor's kit (match on `(helper)` only).
    let mut wrong = real.clone();
    wrong[start] = "kit helper1 (heir):".to_owned();
    let k = read(&wrong, &ctx);
    assert!(card(&k.cards, "kit cosigner1 (heir):").plain);
    // F-M09: Carol's Heir card still reads when her Executor card is plain.
    let (m9, _) = minted_cards(m09());
    let ctx9 = KitContext {
        titles: vec![
            ("creator".to_owned(), "Alice".to_owned()),
            ("heir1".to_owned(), "Bob".to_owned()),
            ("heir2".to_owned(), "Carol".to_owned()),
        ],
        seat_names: vec![
            "Alice's seed".into(),
            "Bob's seed".into(),
            "Carol's seed".into(),
        ],
        seat_letters: vec![Some('B'), Some('M'), Some('G')],
    };
    let real9 = kit_lines(&m9);
    let bad9: Vec<String> = real9
        .iter()
        .map(|l| {
            if l == "  mk1 plates: seats @0, @1, @2" {
                "  mk1 plates: seats @0, @1, @7".to_owned()
            } else {
                l.clone()
            }
        })
        .collect();
    assert_ne!(real9, bad9, "{real9:?}");
    let k = read(&bad9, &ctx9);
    assert!(card(&k.cards, "kit heir2 (helper):").plain);
    assert!(card(&k.cards, "kit heir1 (heir):").plain);
    let carol_heir = card(&k.cards, "kit heir2 (heir):");
    assert!(!carol_heir.plain);
    assert_eq!(carol_heir.title, "Carol's kit (Heir)");
    assert!(k.total.is_none());
}

/// S6-T4 with `<E>` and `<M>` put in.
fn s6_t4(e: char, m: char) -> String {
    format!(
        "Keep seed plate {e} in a different place from seed plate {m}; an emergency key kept with your main seed adds no safety."
    )
}

#[test]
fn s6_emergency_plate_line() {
    use refugium_view::create::kits::{KitContext, read};
    // F-M01 with letters C (Alice's seed) and K (her emergency key) picked at step 4.
    let mut ex = example();
    letters(&mut ex.m, &[(creator_seed(ex.a), 'C'), (emerg(ex.a), 'K')]);
    let (_m, cards) = minted_cards(ex.m);
    let line = s6_t4('K', 'C');
    assert!(line.starts_with("Keep seed plate K in a different place from seed plate C; "));
    assert_eq!(cards[0].title, "Alice's kit");
    assert_eq!(
        cards[0].emergency_line.as_deref(),
        Some(line.as_str()),
        "{:?}",
        cards[0]
    );
    // In her spoken description, after the count line.
    assert!(
        cards[0]
            .spoken
            .ends_with(&format!("{}\n{line}", cards[0].count_line)),
        "{:?}",
        cards[0].spoken
    );
    // Plan leg (b): none on Bob's or Carol's cards.
    for c in &cards[1..] {
        assert_eq!(c.emergency_line, None, "{}", c.title);
        assert!(!c.spoken.contains("Keep seed plate"), "{}", c.title);
    }
    // F-M01's own letters (B, F).
    let ex = example();
    let (_m, cards) = minted_cards(ex.m);
    assert_eq!(cards[0].emergency_line, Some(s6_t4('F', 'B')));
    // None with no emergency key.
    let (m, a) = alice_only();
    let mut m = m;
    let b = person(&mut m, "Bob", &[Role::Heir]);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a], PathKind::Multisig);
    add_path(&mut m, v, &[b], PathKind::PrimaryHeir);
    let (_m, cards) = minted_cards(m);
    assert_eq!(cards[0].title, "Alice's kit");
    assert_eq!(cards[0].emergency_line, None);
    assert!(!cards[0].spoken.contains("Keep seed plate"));
    // None when Alice's only seed is the emergency key (S6-M08).
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Heir]);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a], PathKind::Emergency);
    add_path(&mut m, v, &[b], PathKind::PrimaryHeir);
    letters(&mut m, &[(emerg(a), 'F'), (heir_seed(b), 'G')]);
    m.set_locked_tick(v, true);
    let (m, cards) = minted_cards(m);
    assert!(has_line(&m, "ms1 plates: seed F"), "{:?}", kit_lines(&m));
    assert_eq!(cards[0].emergency_line, None);
    // Plan leg (a): a plain Creator card (mr's lines only) shows no such line.
    let ctx = KitContext {
        titles: vec![("creator".to_owned(), "Alice".to_owned())],
        seat_names: vec!["Alice's seed".into()],
        seat_letters: vec![Some('B')],
    };
    let lines: Vec<String> = ["kit creator (creator):", "  ms1 plates: seed B, seed F"]
        .iter()
        .map(|l| (*l).to_owned())
        .collect();
    let k = read(&lines, &ctx);
    assert!(k.cards[0].plain);
    assert_eq!(k.cards[0].emergency_line, None);
    // Mutation-gate legs (S6-4 "when, and only when, that kit's `ms1 plates:` line lists
    // both `seed <E>` and `seed <M>`" and "It shows on no other kit"): mr's lines edited
    // through a `CreateApi` that runs the real call.
    let (_m, cards) = minted_with(example().m, |out| {
        edit_creator_ms1(out, "  ms1 plates: seed B");
    });
    assert_eq!(cards[0].title, "Alice's kit");
    assert_eq!(
        cards[0].emergency_line, None,
        "only the main seed's plate is listed"
    );
    assert!(!cards[0].spoken.contains("Keep seed plate"));
    let (_m, cards) = minted_with(example().m, |out| {
        edit_creator_ms1(out, "  ms1 plates: seed G");
    });
    assert_eq!(
        cards[0].emergency_line, None,
        "neither of the Creator's seed plates is listed"
    );
    // An earlier non-plain kit of the Creator's token and another role takes no line; the
    // Creator's own kit still does.
    let (_m, cards) = minted_with(example().m, |out| {
        let at = out
            .iter()
            .position(|l| l == "kit creator (creator):")
            .unwrap();
        for (i, l) in [
            "kit creator (co-signer):",
            "  ms1 plates: seed B, seed F",
            "  mk1 plates: seats @0",
        ]
        .iter()
        .enumerate()
        {
            out.insert(at + i, (*l).to_owned());
        }
    });
    let other = cards
        .iter()
        .find(|c| c.token == "creator" && c.role == "co-signer")
        .expect("the inserted kit reads");
    assert!(!other.plain, "{other:?}");
    assert_eq!(other.emergency_line, None);
    let own = cards
        .iter()
        .find(|c| c.token == "creator" && c.role == "creator")
        .expect("the Creator's kit");
    assert_eq!(own.emergency_line, Some(s6_t4('F', 'B')));
}

/// Replace the Creator's kit's `ms1 plates:` line in mr's output lines.
fn edit_creator_ms1(out: &mut [String], with: &str) {
    let at = out
        .iter()
        .position(|l| l == "kit creator (creator):")
        .unwrap();
    let i = (at..out.len())
        .find(|i| out[*i].starts_with("  ms1 plates:"))
        .unwrap();
    out[i] = with.to_owned();
}

/// The real `api::create`, its stdout lines edited by `f`.
struct Edited<F: Fn(&mut Vec<String>) + Send + Sync>(F);

impl<F: Fn(&mut Vec<String>) + Send + Sync> CreateApi for Edited<F> {
    fn create(
        &self,
        req: CreateRequest,
        network: mr_api::Network,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        let mut o = mr_api::create(req, network, io);
        (self.0)(&mut o.report.out);
        o
    }
}

fn minted_with<F: Fn(&mut Vec<String>) + Send + Sync>(
    mut m: CreateModel,
    f: F,
) -> (CreateModel, Vec<refugium_view::create::kits::KitCard>) {
    ready(&mut m);
    mint_now(&mut m, &Edited(f));
    let cards = m.step5().expect("Minted").cards;
    (m, cards)
}

/// A scratch directory under the test target directory.
fn s6_scratch(name: &str) -> std::path::PathBuf {
    let d = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("create_menu_s6")
        .join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

const SAVE_KIT: &str = "Save this kit's notes";
const SAVED_KIT: &str = "Saved. Save again";

#[test]
fn s6_kit_save_writes_notes() {
    use refugium_view::create::{Consent, SaveResult};
    let home = s6_scratch("kit");
    let (m, ..) = m15d();
    let (mut m, cards) = minted_cards(m);
    let set = m.minted().unwrap().set_id.clone();
    let titles: Vec<&str> = cards.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Alice's kit",
            "Bob's kit (Co-signer)",
            "Bob's kit (Heir)",
            "Carol's kit"
        ]
    );
    // (a) The starting path: the token, and the role as the header prints it for a person
    // with more than one kit.
    let start = |m: &CreateModel, i: usize| m.kit_save_dialog_path(&home, i).unwrap();
    assert_eq!(
        start(&m, 0),
        home.join(format!("kit-notes-{set}-creator.txt"))
    );
    assert_eq!(
        start(&m, 1),
        home.join(format!("kit-notes-{set}-cosigner1-co-signer.txt"))
    );
    assert_eq!(
        start(&m, 2),
        home.join(format!("kit-notes-{set}-cosigner1-heir.txt"))
    );
    assert_eq!(
        start(&m, 3),
        home.join(format!("kit-notes-{set}-helper1.txt"))
    );
    assert_eq!(m.kit_save_dialog_path(&home, 4), None);
    // (e) The text is the notes: the kit's lines then the later lines, each ended by a line break.
    for (i, c) in cards.iter().enumerate() {
        let want: String = c.notes.iter().map(|l| format!("{l}\n")).collect();
        assert_eq!(m.kit_save_text(i), Some(want), "{}", c.title);
    }
    assert!(m.kit_save_text(1).unwrap().ends_with('\n'));
    // Before any save: every card reads "Save this kit's notes", with no "Saved to" line.
    for i in 0..4 {
        assert_eq!(m.kit_save_label(i), SAVE_KIT, "{i}");
        assert_eq!(m.kit_saved_to(i), None, "{i}");
    }
    // (c) A write that fails: the failure text, the label stays, no "Saved to" line.
    let bad = home.join("no-such-dir").join("k.txt");
    assert_eq!(
        m.save_kit(1, &bad, false),
        SaveResult::Failed(format!(
            "Refugium Wallet could not write {}: {}.",
            bad.display(),
            std::fs::write(&bad, b"").unwrap_err()
        ))
    );
    assert_eq!(m.kit_save_label(1), SAVE_KIT);
    assert_eq!(m.kit_saved_to(1), None);
    // (b) Saving Bob's Co-signer kit leaves his Heir kit alone.
    let p1 = home.join("cosigner.txt");
    assert_eq!(m.save_kit(1, &p1, false), SaveResult::Saved);
    assert_eq!(
        std::fs::read_to_string(&p1).unwrap(),
        m.kit_save_text(1).unwrap()
    );
    assert_eq!(m.kit_save_label(1), SAVED_KIT);
    assert_eq!(
        m.kit_saved_to(1),
        Some(format!("Saved to {}.", p1.display()))
    );
    for i in [0, 2, 3] {
        assert_eq!(m.kit_save_label(i), SAVE_KIT, "{i}");
        assert_eq!(m.kit_saved_to(i), None, "{i}");
    }
    // A per-kit save does not save the card: the whole-file state is as it was.
    assert_eq!(m.save_label(), "Save as text file…");
    assert_eq!(m.saved_to(), None);
    assert!(m.needs_close_question());
    // (d) An existing path asks the replace question and writes nothing; with replace it writes.
    std::fs::write(&p1, "older").unwrap();
    assert_eq!(m.save_kit(1, &p1, false), SaveResult::AskReplace);
    assert_eq!(std::fs::read_to_string(&p1).unwrap(), "older");
    assert_eq!(m.save_kit(1, &p1, true), SaveResult::Saved);
    assert_eq!(
        std::fs::read_to_string(&p1).unwrap(),
        m.kit_save_text(1).unwrap()
    );
    #[cfg(unix)]
    mode600(&p1);
    // A later save replaces the path; the label stays.
    let p2 = home.join("cosigner2.txt");
    assert_eq!(m.save_kit(1, &p2, false), SaveResult::Saved);
    assert_eq!(
        m.kit_saved_to(1),
        Some(format!("Saved to {}.", p2.display()))
    );
    // No such card.
    assert_eq!(
        m.save_kit(9, &home.join("x.txt"), false),
        SaveResult::NothingToSave
    );
    // A Mint that gives the same card keeps each kit's state; a change clears them.
    mint_now(&mut m, &RealApi);
    assert_eq!(m.kit_save_label(1), SAVED_KIT);
    assert_eq!(
        m.kit_saved_to(1),
        Some(format!("Saved to {}.", p2.display()))
    );
    let a = m.people()[0];
    m.set_person_name(a, "Alicia");
    assert!(m.minted().is_none());
    assert_eq!(m.kit_save_label(1), SAVE_KIT);
    assert_eq!(m.kit_saved_to(1), None);
    // The gate is the whole-file Save's: a consent the card was minted under, unticked.
    let (m2, ..) = m15d();
    let (mut m2, _) = minted_cards(m2);
    let (mut node, sc) = connected(324_700);
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply_at(NOW, 324_700, u64::from(TIP_TIME)),
    );
    let mut core = sc.clone();
    big(|| {
        m2.tick_consent(
            Consent::SameSeed,
            &mut node,
            &mut core,
            &FixedClock(NOW),
            &RealApi,
        )
    })
    .unwrap();
    assert!(m2.minted().is_some(), "{:?}", m2.job_text());
    assert_eq!(
        m2.save_kit(0, &home.join("g.txt"), false),
        SaveResult::Saved
    );
    m2.untick_consent(Consent::SameSeed);
    assert_eq!(m2.kit_save_gate(), m2.save_gate());
    assert!(!m2.kit_save_gate().enabled);
    assert_eq!(
        m2.save_kit(0, &home.join("h.txt"), false),
        SaveResult::Waits
    );
    assert!(!home.join("h.txt").exists());
    assert_eq!(m2.kit_save_label(0), SAVED_KIT, "the saved label stays");
}

#[test]
fn s6_creator_only_kit_save_holds_extra_plates() {
    // S6-6 (S6-E11): on a Creator-only set mr mints extra plates stored with the
    // creator's copy of a seed; the Creator's kit notes (shown and saved) hold mr's
    // extra-plate lines, in mr's order, and "Show mr's other plate lines" no longer does.
    let (mut m, a) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a], PathKind::Multisig);
    let em = add_path(&mut m, v, &[a], PathKind::Emergency);
    set_wait(&mut m, em, "61215");
    letters(&mut m, &[(creator_seed(a), 'B'), (emerg(a), 'F')]);
    let (m, _) = minted_cards(m);
    let text = m.kit_save_text(0).expect("Alice's kit");
    let want = [
        "extra plate, set ",
        "extra mk1 plate for seat @0 (seed B): store it with the creator's copy of seed F's ms1 plate",
        "extra plate, set ",
        "extra mk1 plate for seat @1 (seed F): store it with the creator's copy of seed B's ms1 plate",
        "for seed B: run `mr verify",
        "for seed F: run `mr verify",
        "extra plate for seat @0: `mk encode",
        "extra plate for seat @1: `mk encode",
    ];
    let lines: Vec<&str> = text.lines().collect();
    let mut at = 0;
    for w in want {
        let i = lines[at..]
            .iter()
            .position(|l| l.starts_with(w))
            .unwrap_or_else(|| panic!("Alice's kit notes lack {w:?} (in mr's order)"));
        at += i + 1;
    }
    let s = m.step5().expect("Minted");
    assert_eq!(
        s.cards[0]
            .notes
            .iter()
            .map(|l| format!("{l}\n"))
            .collect::<String>(),
        text
    );
    for l in &s.other_lines {
        assert!(
            !(l.starts_with("extra plate")
                || l.starts_with("extra mk1 plate for seat ")
                || l.starts_with("for seed ")),
            "mr's other plate lines still hold {l:?}"
        );
    }
    assert!(
        s.other_lines
            .iter()
            .any(|l| l == "0 kit mk1 plates + 2 extra plates")
    );
    // The preset entry's reader (`kits::read`) keeps them in `other_lines` (S6-0: preset unchanged).
    use refugium_view::create::kits::{KitContext, read};
    let ctx = KitContext {
        titles: vec![("creator".to_owned(), "Alice".to_owned())],
        seat_names: vec!["Alice".to_owned(), "Alice's emergency key".to_owned()],
        seat_letters: vec![Some('B'), Some('F')],
    };
    let k = read(&kit_lines(&m), &ctx);
    assert!(
        k.other_lines
            .iter()
            .any(|l| l.starts_with("for seed B: run `mr verify")),
        "{:?}",
        k.other_lines
    );
    assert!(
        !k.cards[0]
            .notes
            .iter()
            .any(|l| l.starts_with("extra ") || l.starts_with("for seed "))
    );
}

// ---- xr-2026-11-11 slice 10, I-1: the shapes file cannot be written -------------

/// Runs test `name` of this binary again, in a child whose temporary folder
/// (`TMPDIR`; `TMP` and `TEMP` on Windows) names a directory that does not
/// exist. True in the parent, once the child has passed; false in the child.
fn in_child_without_temp_dir(name: &str) -> bool {
    if std::env::var_os("XR_S10_NO_TEMP_DIR").is_some() {
        assert!(
            !std::env::temp_dir().exists(),
            "the child's temp dir exists"
        );
        return false;
    }
    let missing = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("xr-s10-no-such-dir");
    assert!(!missing.exists());
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("TMPDIR", &missing)
        .env("TMP", &missing)
        .env("TEMP", &missing)
        .env("XR_S10_NO_TEMP_DIR", "1")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{name} without a temp dir:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        String::from_utf8_lossy(&out.stdout).contains(" 1 passed;"),
        "{name}: the child ran no test"
    );
    true
}

/// Mint: no `api::create` call without the shapes file, and a text of the wallet's.
#[test]
fn xr_s10_red_shapes_unwritable_mint() {
    if in_child_without_temp_dir("xr_s10_red_shapes_unwritable_mint") {
        return;
    }
    refugium_view::create::set_memory_files(false);
    let mut m = example().m;
    ready(&mut m);
    let api = Rec::with(Fake::Card);
    let (mut node, sc) = connected(324_700);
    press(
        &mut m,
        &mut node,
        &sc,
        &api,
        NOW,
        324_700,
        u64::from(TIP_TIME),
    );
    assert_eq!(
        (api.calls(), m.minted().is_some()),
        (0, false),
        "a create call was made with no shapes file: job text {:?}",
        m.job_text()
    );
    let text = m.job_text().expect("the wallet says why");
    assert!(text.contains("temporary folder"), "{text}");
}

/// The keys step's path line: the wallet's text, not mr's "create needs a template".
#[test]
fn xr_s10_red_shapes_unwritable_path_line() {
    if in_child_without_temp_dir("xr_s10_red_shapes_unwritable_path_line") {
        return;
    }
    refugium_view::create::set_memory_files(false);
    let (node, _sc) = connected(324_700);
    let mut m = example().m;
    assert!(big(
        || m.open_seat_step(&node, &refugium_view::create::RealApi)
    ));
    let line = m.path_line(&node);
    let shown = format!("{line:?}");
    assert!(
        !shown.contains("create needs a template"),
        "the path line blames a missing template: {shown}"
    );
    let PathLine::Waiting(text) = line else {
        panic!("{shown}");
    };
    assert!(text.contains("temporary folder"), "{text}");
    // A change at step 1 or 2 takes the text away: the call is made again later.
    m.add_person();
    let after = format!("{:?}", m.path_line(&node));
    assert!(
        !after.contains("temporary folder"),
        "the path line call text stayed after a step change: {after}"
    );
}

/// s10 N-1: a shapes file whose write fails after the file is made is removed,
/// not left half-written. The row runs itself again in a child whose temporary
/// folder is a new empty directory and whose file size limit is 0 (`ulimit -f
/// 0`, with SIGXFSZ ignored): the file is made, and its first write fails.
#[cfg(unix)]
#[test]
fn xr_s10_shapes_write_fails_after_create_leaves_no_file() {
    const NAME: &str = "xr_s10_shapes_write_fails_after_create_leaves_no_file";
    if std::env::var_os("XR_S10_NO_FILE_ROOM").is_some() {
        let req = example().m.path_request(G4_TIP);
        assert_eq!(
            req.shapes, None,
            "a shapes file was named though its write failed"
        );
        return;
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("xr-s10-no-file-room-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let out = std::process::Command::new("/bin/sh")
        .args([
            "-c",
            "trap '' XFSZ; ulimit -f 0 && exec \"$0\" --exact \"$1\" --nocapture",
        ])
        .arg(std::env::current_exe().unwrap())
        .arg(NAME)
        .env("TMPDIR", &dir)
        .env("XR_S10_NO_FILE_ROOM", "1")
        .output()
        .unwrap();
    let left: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "{NAME} with no room for a file:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        String::from_utf8_lossy(&out.stdout).contains(" 1 passed;"),
        "{NAME}: the child ran no test"
    );
    assert_eq!(
        left,
        Vec::<String>::new(),
        "a half-written shapes file was left behind"
    );
}

/// An Advanced refuge whose Slot table is classic writes `slots classic`, and
/// mr-codec from 3815bb4e warns on its repeated rows as it does for
/// `--preset classic`; the pin 32dab049 printed no such warning for a
/// shapes file.
#[test]
fn s4_advanced_classic_refuge_warns_repeated_rows() {
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Cosigner]);
    let v = m.add_refuge(Band::Vault).unwrap();
    let p = add_path(&mut m, v, &[a, b], PathKind::Multisig);
    set_wait(&mut m, p, "1000");
    letters(&mut m, &[(creator_seed(a), 'B'), (cosigner_seed(b), 'G')]);
    m.set_level(Level::Advanced);
    m.set_refuge_classic(v, true);
    let words = [(creator_seed(a), "bacon"), (cosigner_seed(b), "gas")];
    let (code, err, _) = mr_run(&m, &words, false);
    assert_eq!(code, 0, "{err}");
    let w: Vec<&str> = err
        .lines()
        .filter(|l| l.starts_with("warning: `slots classic` repeats rows on this template:"))
        .collect();
    assert_eq!(w.len(), 1, "{err}");
}

// ---- UI §8.3 consents named on mr's `override: ` line --------------------

/// The example's Vault at Advanced, every key and tick in place.
fn s4_override_ready() -> (CreateModel, RefugeId) {
    let ex = example();
    let (mut m, v) = (ex.m, ex.vault);
    m.set_level(Level::Advanced);
    support::records_everywhere(&mut m);
    for (s, w) in ["bacon", "flag", "gas", "slice"].iter().enumerate() {
        m.edit_key(s, menu_records::record(w, s as u32));
    }
    m.set_sibling_tick(true);
    (m, v)
}

fn s4_override_panel(m: &CreateModel) -> Vec<String> {
    let s = m.mint_shown().or(m.refused()).expect("a refusal is shown");
    s.panel().lines().iter().map(|l| l.text.clone()).collect()
}

fn s4_override_offers(m: &CreateModel, node: &Node) -> Vec<refugium_view::create::Consent> {
    m.consent_offers(node).iter().map(|o| o.consent).collect()
}

fn s4_override_tick(
    m: &mut CreateModel,
    c: refugium_view::create::Consent,
    node: &mut Node,
    sc: &ScriptedCore,
    api: &dyn CreateApi,
) {
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply_at(NOW, 324_700, u64::from(TIP_TIME)),
    );
    let mut core = sc.clone();
    big(|| m.tick_consent(c, node, &mut core, &FixedClock(NOW), api)).unwrap();
}

/// mr itself, with each refuge's `slots` line replaced by a rows file: no
/// input of rw writes a lock-up row (its `classic` rows only keep, scale and
/// open), so this is the only way to draw mr's lock-up refusals.
struct OverrideRows(&'static str, &'static str);

impl CreateApi for OverrideRows {
    fn create(
        &self,
        req: CreateRequest,
        network: mr_api::Network,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        let rows = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(self.0);
        std::fs::write(&rows, self.1).unwrap();
        let f = req
            .shapes
            .clone()
            .expect("Build my own writes a shapes file");
        let text = std::fs::read_to_string(&f).unwrap();
        let text: String = text
            .lines()
            .map(|l| {
                if l.starts_with("slots ") {
                    format!("slots {}\n", rows.display())
                } else {
                    format!("{l}\n")
                }
            })
            .collect();
        std::fs::write(&f, text).unwrap();
        mr_api::create(req, network, io)
    }
}

/// Build my own, Advanced, classic: mr refuses for the order of paths and
/// names `--reorder-slot` on its `override: ` line; the tick is offered.
#[test]
fn s4_override_bmo_classic_offers_reorder_slot() {
    use refugium_view::create::Consent;
    let (mut m, v) = s4_override_ready();
    m.set_refuge_classic(v, true);
    let (mut node, sc) = connected(324_700);
    press(
        &mut m,
        &mut node,
        &sc,
        &RealApi,
        NOW,
        324_700,
        u64::from(TIP_TIME),
    );
    let lines = s4_override_panel(&m);
    eprintln!("PANEL {lines:#?}");
    assert!(
        lines
            .iter()
            .any(|l| l.contains("the order of paths changes")),
        "{lines:?}"
    );
    assert!(
        lines.iter().any(|l| l == "override: --reorder-slot"),
        "{lines:?}"
    );
    assert_eq!(
        s4_override_offers(&m, &node),
        [Consent::ReorderSlot],
        "reorder tick"
    );
    s4_override_tick(&mut m, Consent::ReorderSlot, &mut node, &sc, &RealApi);
    assert!(m.minted().is_some(), "{:?}", s4_override_panel(&m));
}

/// A lock-up row (rows file, real mr): `--lockup-slot` is offered, then
/// `--lockup-no-window`, each from its `override: ` line, and the ticks mint.
#[test]
fn s4_override_lockup_consents_offered() {
    use refugium_view::create::Consent;
    let api = OverrideRows("s4-override-lockup.txt", "add-wait:26000 keep keep keep\n");
    let (mut m, _v) = s4_override_ready();
    let (mut node, sc) = connected(324_700);
    press(
        &mut m,
        &mut node,
        &sc,
        &api,
        NOW,
        324_700,
        u64::from(TIP_TIME),
    );
    let lines = s4_override_panel(&m);
    eprintln!("PANEL1 {lines:#?}");
    assert!(
        lines.iter().any(|l| l.contains("is a lock-up")),
        "{lines:?}"
    );
    assert!(
        lines.iter().any(|l| l == "override: --lockup-slot"),
        "{lines:?}"
    );
    assert_eq!(
        s4_override_offers(&m, &node),
        [Consent::LockupSlot],
        "lock-up tick"
    );
    s4_override_tick(&mut m, Consent::LockupSlot, &mut node, &sc, &api);
    let lines = s4_override_panel(&m);
    eprintln!("PANEL2 {lines:#?}");
    assert!(
        lines.iter().any(|l| l.contains("less than --min-lead")),
        "{lines:?}"
    );
    assert!(
        lines.iter().any(|l| l == "override: --lockup-no-window"),
        "{lines:?}"
    );
    assert_eq!(
        s4_override_offers(&m, &node),
        [Consent::LockupSlot, Consent::LockupNoWindow],
        "window tick"
    );
    s4_override_tick(&mut m, Consent::LockupNoWindow, &mut node, &sc, &api);
    assert!(m.minted().is_some(), "{:?}", s4_override_panel(&m));
}

/// `hot_cold_seed` through Mint (S4-M03, real mr): its flag is on the `mr: `
/// line, so the tick is offered today, in Guided and Advanced.
#[test]
fn s4_override_hot_cold_offered_through_mint() {
    use refugium_view::create::{Consent, menu::Band as B};
    for level in [Level::Guided, Level::Advanced] {
        let (mut m, a, d, _) = hc_model(true, false);
        m.set_level(level);
        let e = m.add_refuge(B::Everyday).unwrap();
        add_path(&mut m, e, &[a], PathKind::Multisig);
        let q = m.add_refuge(B::Middle).unwrap();
        add_path(&mut m, q, &[a, d.unwrap()], PathKind::Multisig);
        m.set_needs_tick(q, true);
        hc_letters(&mut m, a, d, None);
        let words = hc_words(a, d, None);
        support::records_everywhere(&mut m);
        for (s, sd) in m.seat_seeds().into_iter().enumerate() {
            let w = words.iter().find(|(x, _)| *x == sd).unwrap().1;
            m.edit_key(s, menu_records::record(w, s as u32));
        }
        m.set_sibling_tick(true);
        let (mut node, sc) = connected(324_700);
        press(
            &mut m,
            &mut node,
            &sc,
            &RealApi,
            NOW,
            324_700,
            u64::from(TIP_TIME),
        );
        let lines = s4_override_panel(&m);
        eprintln!("PANEL {level:?} {lines:#?}");
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with("mr: ") && l.contains("--hot-cold-seed")),
            "{lines:?}"
        );
        assert_eq!(
            s4_override_offers(&m, &node),
            [Consent::HotColdSeed],
            "{level:?}"
        );
    }
}

/// Every seat's key, from its seed's word.
fn hc_keys_in(m: &mut CreateModel, words: &[(SeedId, &'static str)]) {
    support::records_everywhere(m);
    for (s, sd) in m.seat_seeds().into_iter().enumerate() {
        let w = words.iter().find(|(x, _)| *x == sd).unwrap().1;
        m.edit_key(s, menu_records::record(w, s as u32));
    }
    m.set_sibling_tick(true);
}

/// No card, and the hot/cold box unticked with the seeds `mr` refuses for now.
fn hc_asks(m: &CreateModel, node: &Node) -> String {
    use refugium_view::create::Consent;
    assert!(m.minted().is_none(), "no card is made or kept");
    let lines = s4_override_panel(m);
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("mr: ") && l.contains("--hot-cold-seed")),
        "{lines:?}"
    );
    let offers = m.consent_offers(node);
    assert_eq!(
        offers.iter().map(|o| o.consent).collect::<Vec<_>>(),
        [Consent::HotColdSeed]
    );
    assert!(!offers[0].ticked, "the box is offered again, unticked");
    let label = offers[0].label.to_string();
    assert_eq!(Some(&label), m.hot_cold_label(G4_TIP).as_ref());
    label
}

/// The box names the seeds that can spend alone. A tick covers those: a seed that joins
/// them is asked about, and `mr`'s refusal, which names one pair, does not show it.
#[test]
fn hot_cold_tick_covers_the_seeds_its_box_named() {
    use refugium_view::create::{Consent, menu::Band as B};
    let (mut m, a, d, _) = hc_model(true, false);
    let d = d.unwrap();
    let everyday = m.add_refuge(B::Everyday).unwrap();
    add_path(&mut m, everyday, &[a], PathKind::Multisig);
    let middle = m.add_refuge(B::Middle).unwrap();
    let quorum = add_path(&mut m, middle, &[a, d], PathKind::Multisig);
    m.set_needs_tick(middle, true);
    hc_letters(&mut m, a, Some(d), None);
    let words = hc_words(a, Some(d), None);
    hc_keys_in(&mut m, &words);
    let (mut node, sc) = connected(324_700);
    let press_at_g4 = |m: &mut CreateModel, node: &mut Node| {
        press(m, node, &sc, &RealApi, NOW, 324_700, u64::from(TIP_TIME))
    };
    press_at_g4(&mut m, &mut node);
    let one = hc_asks(&m, &node);
    assert!(one.contains("Alice") && !one.contains("Dan"), "{one}");
    s4_override_tick(&mut m, Consent::HotColdSeed, &mut node, &sc, &RealApi);
    assert!(m.minted().is_some(), "made with the tick");

    // Dan's seed now spends alone too.
    let vault = m.add_refuge(B::Vault).unwrap();
    add_path(&mut m, vault, &[d], PathKind::Multisig);
    m.set_needs_tick(vault, true);
    hc_keys_in(&mut m, &words);
    let offers = m.consent_offers(&node);
    assert_eq!(offers[0].label, one, "a ticked box keeps its words");
    press_at_g4(&mut m, &mut node);
    let both = hc_asks(&m, &node);
    assert!(both.contains("Alice") && both.contains("Dan"), "{both}");
    s4_override_tick(&mut m, Consent::HotColdSeed, &mut node, &sc, &RealApi);
    assert!(m.minted().is_some(), "{:?}", s4_override_panel(&m));
    assert_eq!(m.consent_offers(&node)[0].label, both);

    // The same seeds after another change: no second question.
    set_wait(&mut m, quorum, "26280");
    m.set_needs_tick(middle, true);
    m.set_locked_tick(middle, true);
    assert!(m.minted().is_none(), "a change clears the card");
    hc_keys_in(&mut m, &words);
    press_at_g4(&mut m, &mut node);
    assert!(m.minted().is_some(), "{:?}", s4_override_panel(&m));
    assert!(m.consent_ticked(Consent::HotColdSeed));
    assert_eq!(m.consent_offers(&node)[0].label, both);
    assert!(m.mint_replay().unwrap().consents[4]);

    // A save opened again keeps the ticked words and does not ask for them again.
    let replay = m.mint_replay().unwrap();
    let draft = m.to_draft();
    let notes = m.save_text().unwrap();
    let minted = m.minted().unwrap();
    let (card, digest) = (minted.strings.join("\n"), minted.digest.clone());
    let call = CreateModel::replay_call(&draft, &replay).expect("the draft loads");
    let done = big(|| refugium_view::create::run_replay(call, &RealApi));
    let mut again = CreateModel::new()
        .replayed(&draft, &replay, done, &card, &digest, &notes)
        .expect("the card is made again");
    assert_eq!(again.consent_offers(&node)[0].label, both);
    press_at_g4(&mut again, &mut node);
    assert!(
        again.consent_ticked(Consent::HotColdSeed),
        "{:?}",
        again.job_text()
    );
    assert_eq!(again.minted().expect("made").strings.join("\n"), card);

    // No seed spends alone: the card is made and the box goes.
    m.remove_refuge(everyday);
    m.remove_refuge(vault);
    hc_keys_in(&mut m, &words);
    press_at_g4(&mut m, &mut node);
    assert!(m.minted().is_some(), "{:?}", s4_override_panel(&m));
    assert!(m.consent_offers(&node).is_empty(), "the box goes away");
    assert!(!m.mint_replay().unwrap().consents[4]);
}

/// Dan's key in the decaying multisig counts once its second wait outlasts the time left
/// to the date. As the tip moves on the box then names him too, and the card made for Alice
/// alone is not taken back by a tick.
#[test]
fn hot_cold_kept_card_of_other_words_is_made_again() {
    use refugium_view::create::{Consent, menu::Band as B};
    let (mut m, a, d, b) = hc_model(true, true);
    let (d, b) = (d.unwrap(), b.unwrap());
    let everyday = m.add_refuge(B::Everyday).unwrap();
    add_path(&mut m, everyday, &[a], PathKind::Multisig);
    add_path(&mut m, everyday, &[d], PathKind::Multisig);
    let middle = m.add_refuge(B::Middle).unwrap();
    add_path(&mut m, middle, &[a, b], PathKind::Multisig);
    let vault = m.add_refuge(B::Vault).unwrap();
    let decaying = add_path(&mut m, vault, &[d, b], PathKind::Decaying);
    m.set_path_unit(decaying, Unit::Days);
    m.set_wait_on(decaying, true);
    m.set_field(decaying, Field::Wait, "10");
    assert_eq!(m.field_refusal(decaying, Field::Wait), None);
    m.set_field(decaying, Field::DecayWait, "100");
    assert_eq!(m.field_refusal(decaying, Field::DecayWait), None);
    m.set_nb_on(decaying, true);
    m.set_nb_mode(decaying, NbMode::Date);
    m.set_field(decaying, Field::NotBefore, "2027-10-03");
    assert_eq!(m.field_refusal(decaying, Field::NotBefore), None);
    for r in [everyday, middle, vault] {
        m.set_needs_tick(r, true);
    }
    hc_letters(&mut m, a, Some(d), Some(b));
    hc_keys_in(&mut m, &hc_words(a, Some(d), Some(b)));
    m.set_locked_tick(vault, true);
    // Forty days before the date.
    let later = Tip {
        blocks: 371_500,
        mediantime: G4_TIP.mediantime + 325 * 86_400,
    };
    let later_now = NOW + 325 * 86_400;
    let (mut node, sc) = connected(324_700);
    let press_at = |m: &mut CreateModel, node: &mut Node, tip: Tip, now: u64| {
        press(m, node, &sc, &RealApi, now, tip.blocks, tip.mediantime)
    };
    press_at(&mut m, &mut node, G4_TIP, NOW);
    let one = m.consent_offers(&node)[0].label.to_string();
    assert!(one.contains("Alice") && !one.contains("Dan"), "{one}");
    s4_override_tick(&mut m, Consent::HotColdSeed, &mut node, &sc, &RealApi);
    assert!(m.minted().is_some(), "{:?}", s4_override_panel(&m));
    m.untick_consent(Consent::HotColdSeed);
    press_at(&mut m, &mut node, later, later_now);
    assert!(m.minted().is_some(), "an unticked refusal keeps the card");
    let both = m.consent_offers(&node)[0].label.to_string();
    assert!(both.contains("Alice") && both.contains("Dan"), "{both}");
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply_at(later_now, later.blocks, later.mediantime),
    );
    let mut core = sc.clone();
    big(|| {
        m.tick_consent(
            Consent::HotColdSeed,
            &mut node,
            &mut core,
            &FixedClock(later_now),
            &RealApi,
        )
    })
    .unwrap();
    assert_eq!(
        m.minted().expect("a card").tip,
        later,
        "the tick is for the new words, not for the old card: {:?}",
        s4_override_panel(&m)
    );
}

#[cfg(unix)]
fn mode600(p: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(
        std::fs::metadata(p).unwrap().permissions().mode() & 0o777,
        0o600,
        "{}",
        p.display()
    );
}

// ---- rw#241 review fold (s2 I1 to I5): the rules of a combined preset set ----------------------

#[test]
fn u10_export_reconstructs_each_recipient_from_saved_mint_notes() {
    use refugium_view::create::{finish, public_kit::PublicKit};
    let (original, ..) = m15d();
    let (model, cards) = minted_cards(original);
    let src = model.finish_source().unwrap();
    let mut held = finish::held_inputs(&src).unwrap();
    held.plates.clear();
    held.seat_checks.clear();
    let notes = model.save_text().unwrap();
    let saved = PublicKit::from_saved(&notes, &held);
    assert_eq!(saved.len(), cards.len());
    // F-M01: the heir copy has no card or key plates. The executor has both.
    for (i, has_card) in [(2, false), (3, true)] {
        for prefix in ["mr1", "mk1", "card digest: "] {
            assert_eq!(
                saved[i].records.iter().any(|r| r.value.starts_with(prefix)),
                has_card,
                "recipient {i}, {prefix}"
            );
        }
    }
    let header = "kit creator (creator):";
    assert!(notes.contains(header));
    let duplicate = notes.replacen(header, &format!("{header}\n{header}"), 1);
    assert!(PublicKit::from_saved(&duplicate, &held).is_empty());
    let keys = "  mk1 plates: seats @0, @1, @2, @3";
    assert!(notes.contains(keys));
    let plain = notes.replacen(keys, "  mk1 plates: unreadable", 1);
    assert!(PublicKit::from_saved(&plain, &held).is_empty());
    let dir = s6_scratch("public-kits");
    for (i, kit) in saved.iter().enumerate() {
        let live = model.public_kit(i).unwrap();
        let values = |kit: &PublicKit| {
            kit.records
                .iter()
                .map(|r| r.value.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(values(kit), values(&live), "recipient {i}");
        for row in &kit.records {
            assert!(
                ["mr1", "mk1", "card digest: ", "--seat-check ", "seat key: "]
                    .iter()
                    .any(|t| row.value.starts_with(t))
            );
        }
        assert!(!kit.text().contains("mk encode"));
        let mut restore = refugium_view::restore::RestoreModel::new();
        restore
            .scan_public_records(&Node::new(Network::signet(), resolve()), &kit.text())
            .unwrap_or_else(|e| panic!("recipient {i} could not scan its public export: {e}"));
        assert_eq!(
            restore.card_values().len(),
            kit.records
                .iter()
                .filter(|r| r.value.starts_with("mr1"))
                .count()
        );
        assert_eq!(
            restore.seat_check_values().len(),
            kit.records
                .iter()
                .filter(|r| r.value.starts_with("--seat-check "))
                .count()
        );
        let path = dir.join(format!("recipient-{i}.txt"));
        kit.save_new(&path).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), kit.text());
        assert_eq!(
            kit.save_new(&path).unwrap_err().kind(),
            std::io::ErrorKind::AlreadyExists
        );
    }
    held.digest = "0000000000000000".into();
    assert!(PublicKit::from_saved(&notes, &held).is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn s2_red_saved_notes_of_another_wallet_rebuild_nothing() {
    use refugium_view::create::{finish, public_kit::PublicKit};
    let (original, ..) = m15d();
    let (model, _cards) = minted_cards(original);
    let src = model.finish_source().unwrap();
    let mut held = finish::held_inputs(&src).unwrap();
    held.plates.clear();
    held.seat_checks.clear();
    let notes = model.save_text().unwrap();
    assert!(!PublicKit::from_saved(&notes, &held).is_empty(), "control");
    let set: Vec<_> = notes
        .lines()
        .filter(|l| l.trim().starts_with("set id "))
        .collect();
    let bad_set = notes.replace(set[0].trim(), "set id 0000000000000000");
    assert!(
        PublicKit::from_saved(&bad_set, &held).is_empty(),
        "notes naming another set id accepted"
    );
}
#[test]
fn s2_red_saved_notes_with_another_card_digest_rebuild_nothing() {
    use refugium_view::create::{finish, public_kit::PublicKit};
    let (original, ..) = m15d();
    let (model, _cards) = minted_cards(original);
    let src = model.finish_source().unwrap();
    let mut held = finish::held_inputs(&src).unwrap();
    held.plates.clear();
    held.seat_checks.clear();
    let notes = model.save_text().unwrap();
    let bad = notes.replace(
        &format!("card digest {}:", held.digest),
        "card digest 0000000000000000:",
    );
    assert_ne!(bad, notes, "fixture has a digest line");
    assert!(
        PublicKit::from_saved(&bad, &held).is_empty(),
        "notes naming another card digest accepted"
    );
}

#[test]
fn s2_i1_key_plate_of_another_wallet_policy_refused_at_intake() {
    use refugium_view::restore::RestoreModel;
    // Another wallet: the four-recipient Vault of `m15d`, a different policy from the
    // restore set's card.
    let (original, ..) = m15d();
    let (model, _cards) = minted_cards(original);
    let kit = model.public_kit(0).unwrap();
    let first = kit
        .records
        .iter()
        .find(|r| r.value.starts_with("mk1"))
        .expect("Alice's kit holds a key plate");
    // All parts of that one plate, joined as a plate is typed.
    let plate = kit
        .records
        .iter()
        .filter(|r| r.value.starts_with("mk1") && r.seat == first.seat)
        .map(|r| r.value.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let n = Node::new(Network::signet(), resolve());
    let mut m = RestoreModel::new();
    m.scan_public_records(&n, support::CARD).unwrap();
    let e = m
        .scan_public_records(&n, &format!("@0={plate}"))
        .unwrap_err();
    // Its key is refused by the fingerprint that this card declares. One plate alone is not
    // compared with the wallet: that waits for every key (`plate_ties.rs`).
    assert!(
        e.contains("This key plate fits no seat on the current card."),
        "{e}"
    );
    assert!(m.plates().is_empty());
}

#[test]
fn walk1205_p1_public_kit_file_holds_the_role_title_never_the_name() {
    use refugium_view::create::{finish, public_kit::PublicKit};
    let (original, ..) = m15d();
    let (model, cards) = minted_cards(original);
    let src = model.finish_source().unwrap();
    let mut held = finish::held_inputs(&src).unwrap();
    held.plates.clear();
    held.seat_checks.clear();
    let notes = model.save_text().unwrap();
    let saved = PublicKit::from_saved(&notes, &held);
    for (i, card) in cards.iter().enumerate() {
        let live = model.public_kit(i).unwrap();
        // on screen the title stays the holder's name
        assert_eq!(live.title, card.title, "recipient {i}");
        for kit in [&live, &saved[i]] {
            let text = kit.text();
            let line2 = text.lines().nth(1).unwrap();
            let want = format!("# {}'s kit", card.token);
            assert!(line2.starts_with(&want), "recipient {i}: {line2}");
            for name in ["Alice", "Bob", "Carol", "Dave"] {
                assert!(
                    !text.contains(name),
                    "recipient {i} file holds {name}: {text}"
                );
            }
        }
    }
}

/// rw-s5-seed-file-umask (Q5, Brian 2026-11-23; architect-secmn-stops-rw-1206 E4): the printed
/// command that makes a seed's file, run as printed under the usual umask 022, makes it 0600.
#[cfg(unix)]
#[test]
fn s5_seed_file_owner_only() {
    use refugium_view::create::menu::seedpage::{Piece, seed_pieces};
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::process::CommandExt;
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("s5-seed-file-owner-only");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let make = match &seed_pieces('B')[1] {
        Piece::Command(c) => c.text.clone(),
        other => panic!("not the make command: {other:?}"),
    };
    let mut sh = std::process::Command::new("sh")
        .arg("-c")
        .arg(format!("umask 022; {make}"))
        .current_dir(&dir)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    sh.stdin
        .take()
        .unwrap()
        .write_all(b"bacon flag gas\n")
        .unwrap();
    assert!(sh.wait().unwrap().success(), "{make}");
    let mode = std::fs::metadata(dir.join("seed-B.txt"))
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600, "`{make}` made seed-B.txt {mode:o}");
    let path = dir.join("seed-B.txt");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    let status = std::process::Command::new("sh")
        .arg("-c")
        .arg(format!("umask 022; {make} </dev/null && : > after"))
        .current_dir(&dir)
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(
        std::fs::metadata(dir.join("after"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o644
    );
    // Ctrl-C while typing: the good older file stays and no part holding words is left.
    // No GNU-only option: Apple's mv has no -T.
    assert!(!make.contains("-fT"), "{make}");
    let mut typing = std::process::Command::new("sh")
        .arg("-c")
        .arg(&make)
        .current_dir(&dir)
        .stdin(std::process::Stdio::piped())
        .process_group(0)
        .spawn()
        .unwrap();
    let parts = || {
        std::fs::read_dir(&dir)
            .unwrap()
            .filter(|e| {
                let name = e.as_ref().unwrap().file_name();
                name != "seed-B.txt" && name.to_string_lossy().starts_with("seed-B.")
            })
            .count()
    };
    let mut keys = typing.stdin.take().unwrap();
    keys.write_all(b"bacon flag").unwrap();
    while parts() == 0 {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    std::thread::sleep(std::time::Duration::from_millis(200));
    let group = std::process::Command::new("kill")
        .args(["-INT", "--", &format!("-{}", typing.id())])
        .status()
        .unwrap();
    assert!(group.success());
    assert!(!typing.wait().unwrap().success());
    drop(keys);
    assert_eq!(parts(), 0, "a part with words is left");
}

// ---- RW-0 (backup workflow, SH-1a, SH-3, RF-S3) -----------------------------------------------

use refugium_view::create::StartFrom;

/// RF-S3 (spec 5): "<refuge> has <n> spending paths, and a refuge holds at most 16: remove a
/// spending path, or move some to a new refuge."
fn rf_s3(refuge: &str, n: usize) -> String {
    format!(
        "{refuge} has {n} spending paths, and a refuge holds at most 16: remove a spending path, or move some to a new refuge."
    )
}

/// R24: the gate lists RF-S3 for a refuge of 17 or more spending paths, and not for 16.
#[test]
fn rv_refuges_gate_refuses_17_paths() {
    let (mut m, alice) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    for _ in 0..16 {
        add_path(&mut m, v, &[alice], PathKind::Multisig);
    }
    assert_eq!(m.paths(v).len(), 16);
    let texts = |m: &CreateModel| -> Vec<String> {
        m.refuges_gate_items().into_iter().map(|i| i.text).collect()
    };
    assert!(
        texts(&m)
            .iter()
            .all(|t| !t.contains("spending paths, and a refuge holds")),
        "16 paths pass: {:?}",
        texts(&m)
    );
    add_path(&mut m, v, &[alice], PathKind::Multisig);
    assert_eq!(m.paths(v).len(), 17);
    let item = m
        .refuges_gate_items()
        .into_iter()
        .find(|i| i.text.contains("spending paths, and a refuge holds"))
        .expect("RF-S3 at 17 paths");
    assert_eq!(item.text, rf_s3("Vault", 17));
    assert_eq!(item.n, 14, "RF-S3 is item 14");
    assert_eq!(item.refuge, Some(v), "the item names its refuge");
    assert!(
        !m.refuges_gate().enabled,
        "Next waits while the item is listed"
    );
    let node = Node::new(Network::signet(), resolve());
    assert!(matches!(
        m.export_plan(&node, &RealApi),
        refugium_view::create::sitting::ExportOutcome::Refused(lines)
            if lines.contains(&rf_s3("Vault", 17))
    ));
    // The count follows the paths: 18 says 18; back to 16 the item goes.
    add_path(&mut m, v, &[alice], PathKind::Multisig);
    assert!(texts(&m).contains(&rf_s3("Vault", 18)), "{:?}", texts(&m));
    // A second, small refuge is not named.
    let w = m.add_refuge(Band::Middle).unwrap();
    add_path(&mut m, w, &[alice], PathKind::Multisig);
    assert!(texts(&m).iter().all(|t| !t.starts_with("Middle ")));
    // The gate checks every refuge, not the first: a second oversized refuge is named too.
    for _ in 0..16 {
        add_path(&mut m, w, &[alice], PathKind::Multisig);
    }
    assert_eq!(m.paths(w).len(), 17);
    assert!(texts(&m).contains(&rf_s3("Middle", 17)), "{:?}", texts(&m));
    assert!(texts(&m).contains(&rf_s3("Vault", 18)), "{:?}", texts(&m));
    // Only the other refuge oversized: back to 16 on the Vault, the Middle is still named alone.
    for p in m.paths(v).into_iter().take(2) {
        m.remove_path(p);
    }
    assert_eq!(m.paths(v).len(), 16);
    assert!(texts(&m).contains(&rf_s3("Middle", 17)), "{:?}", texts(&m));
    assert!(
        texts(&m).iter().all(|t| !t.starts_with("Vault ")),
        "{:?}",
        texts(&m)
    );
    let one = m.paths(w)[0];
    m.remove_path(one);
    assert_eq!(m.paths(w).len(), 16);
    assert!(
        texts(&m)
            .iter()
            .all(|t| !t.contains("spending paths, and a refuge holds")),
        "{:?}",
        texts(&m)
    );
}

/// R25: a preset is added after an own refuge (FH-26 removed), with its paths.
#[test]
fn rv_add_preset_after_own_refuge() {
    let (mut m, alice) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[alice], PathKind::Multisig);
    assert!(
        m.add_choices().contains(&StartFrom::Preset("2of3-heir")),
        "{:?}",
        m.add_choices()
    );
    assert_eq!(m.add_gate(), None);
    let id = m
        .add_refuge_as("Family", StartFrom::Preset("2of3-heir"), Band::Middle)
        .expect("the preset's refuge is added");
    assert_eq!(m.refuge_name(id), "Family");
    let unchanged = m.to_draft();
    assert!(
        m.add_refuge_as("Another", StartFrom::Preset("2of3-heir"), Band::Vault)
            .is_err()
    );
    assert_eq!(m.to_draft(), unchanged);
    assert!(m.refuge_is_preset(id));
    assert_eq!(m.refuge_band(id), Some(Band::Middle));
    let paths = m.paths(id);
    assert_eq!(paths.len(), 2, "the preset's two paths");
    assert_eq!(m.path_kind(paths[0]), Some(PathKind::Multisig));
    assert_eq!(m.path_people(paths[0]).len(), 3);
    assert_eq!(m.path_kind(paths[1]), Some(PathKind::PrimaryHeir));
    assert_eq!(m.path_people(paths[1]).len(), 1);
    // The paths carry the catalog's terms (the quorum threshold; the heir's block deadline).
    assert_eq!(m.catalog_field(paths[0]), Some(("Required signatures", 2)));
    assert_eq!(
        m.catalog_field(paths[1]).map(|f| f.0),
        Some("Earliest spending block at Origin")
    );
    // The own refuge is untouched, and both are in the plane.
    assert_eq!(m.paths(v).len(), 1);
    assert!(m.refuges().contains(&v) && m.refuges().contains(&id));
}

/// R47: signers by first use across the catalog refuges (SH-1a).
#[test]
fn rv_second_preset_reuses_signers_by_first_use() {
    let (mut m, alice) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[alice], PathKind::Multisig);
    let a = m
        .add_refuge_as("Two of three", StartFrom::Preset("2of3-heir"), Band::Middle)
        .unwrap();
    let a_paths = m.paths(a);
    let a_owners = m.path_people(a_paths[0]);
    // The creator takes Quorum key 1, not the own refuge's path.
    assert_eq!(a_owners[0], alice, "the creator holds Quorum key 1");
    assert_eq!(m.person_roles(alice), vec![Role::Creator]);
    assert_eq!(m.people().len(), 4, "Alice and three new people");
    // Typed names are kept through the next add.
    m.set_person_name(a_owners[1], "Bea");
    m.set_person_name(m.path_people(a_paths[1])[0], "Hal");
    let b = m
        .add_refuge_as("Five", StartFrom::Preset("3of5-2heirs"), Band::Vault)
        .unwrap();
    let b_paths = m.paths(b);
    assert_eq!(b_paths.len(), 3);
    let b_owners = m.path_people(b_paths[0]);
    assert_eq!(b_owners.len(), 5);
    assert_eq!(
        b_owners[..3],
        a_owners[..3],
        "Quorum key n is the same person"
    );
    assert_eq!(
        m.path_people(b_paths[2]),
        m.path_people(a_paths[1]),
        "the epoch-deadline heir is the same person"
    );
    assert_eq!(m.path_people(b_paths[1]).len(), 1);
    assert!(
        !a_owners.contains(&m.path_people(b_paths[1])[0]),
        "the relative heir is new"
    );
    assert_eq!(m.person_name(a_owners[1]), "Bea");
    assert_eq!(m.person_name(m.path_people(a_paths[1])[0]), "Hal");
    // Alice and the three of the first preset, plus Quorum keys 4 and 5 and the relative heir.
    assert_eq!(m.people().len(), 7);
    assert!(m.person_roles(b_owners[3]).contains(&Role::Cosigner));
    assert!(
        m.person_roles(m.path_people(b_paths[1])[0])
            .contains(&Role::Heir)
    );
    // Nobody but the creator is a Creator.
    assert_eq!(m.person_roles(b_owners[0]), vec![Role::Creator]);
}

/// Pw01: the add dialog lists only presets not yet in the Shape (DS-2).
#[test]
fn rv_preset_not_offered_twice() {
    let mut m = bmo();
    let presets = |m: &CreateModel| -> Vec<&'static str> {
        m.add_choices()
            .into_iter()
            .filter_map(|c| match c {
                StartFrom::Preset(p) => Some(p),
                _ => None,
            })
            .collect()
    };
    let all = m.offered_presets();
    assert!(!all.is_empty());
    assert_eq!(presets(&m), all, "every offered preset before any is added");
    m.add_refuge_as("Family", StartFrom::Preset("2of3-heir"), Band::Middle)
        .unwrap();
    let want: Vec<&str> = all.iter().copied().filter(|p| *p != "2of3-heir").collect();
    assert_eq!(presets(&m), want, "the added preset is gone");
    assert!(m.add_choices().contains(&StartFrom::BuildMyOwn));
    // Removing the refuge offers it again.
    let id = m.refuges()[0];
    assert_eq!(m.refuge_name(id), "Family");
    m.remove_refuge(id);
    assert_eq!(presets(&m), all);
}

/// RW-0 (SH-3, review-rw278-s2 I3): a preset refuge added while the slot table is classic is
/// built on the classic slot table.
#[test]
fn rv_add_preset_keeps_slot_table() {
    use refugium_view::create::SlotTable;
    let mut m = CreateModel::new();
    m.set_level(Level::Advanced);
    assert!(m.choose_slot_table(SlotTable::Classic));
    let id = m
        .add_refuge_as("Family", StartFrom::Preset("2of3-heir"), Band::Middle)
        .expect("the preset's refuge is added");
    assert!(m.refuge_classic(id), "the added preset refuge is classic");
    let own = m
        .add_refuge_as("Own", StartFrom::BuildMyOwn, Band::Vault)
        .unwrap();
    assert!(
        !m.refuge_classic(own),
        "an own refuge is not made classic by the add"
    );
}

/// RW-0 (review-rw278-s2 I1): the add refuses a name another refuge has, for Build my own and
/// for a preset.
#[test]
fn rv_add_refuge_refuses_duplicate_name() {
    let mut m = bmo();
    m.add_refuge_as("Family", StartFrom::Preset("2of3-heir"), Band::Middle)
        .unwrap();
    let before = m.refuges();
    for from in [StartFrom::BuildMyOwn, StartFrom::Preset("owner-heir")] {
        let err = m
            .add_refuge_as("Family", from, Band::Vault)
            .expect_err("a duplicate name is refused");
        assert!(err.contains("Another refuge is named"), "{err}");
        assert_eq!(m.refuges(), before, "nothing was added");
    }
}

// ---- RW-1 group A: the Shape's seeds (SH-4), draft schema 6 (4.7) --------------------------

/// SH-4: every seed has three radios (W2_S_01, W2_S_02, W2_S_03), W2_S_01 the default; the
/// record radio W2_S_00 is gone with `Make::Record`.
#[test]
fn rv_seed_radios_have_no_record() {
    use refugium_view::create::texts as tx;
    let mut ex = example();
    let dan = person(&mut ex.m, "Dan", &[Role::Cosigner]);
    add_path(&mut ex.m, ex.vault, &[ex.a, dan], PathKind::Multisig);
    let seeds = ex.m.build_seeds();
    assert!(
        seeds.iter().any(|s| s.kind == SeedKind::Creator),
        "{seeds:?}"
    );
    assert!(
        seeds.iter().any(|s| s.kind == SeedKind::Cosigner),
        "{seeds:?}"
    );
    assert!(seeds.iter().any(|s| s.kind == SeedKind::Heir), "{seeds:?}");
    assert!(
        seeds.iter().any(|s| s.kind == SeedKind::Emergency),
        "{seeds:?}"
    );
    for s in seeds {
        let choices = ex.m.seed_make_choices(s);
        let labels: Vec<&str> = choices.iter().map(|c| c.label).collect();
        assert_eq!(labels, [tx::W2_S_01, tx::W2_S_02, tx::W2_S_03], "{s:?}");
        let chosen: Vec<&str> = choices
            .iter()
            .filter(|c| c.chosen)
            .map(|c| c.label)
            .collect();
        assert_eq!(
            chosen,
            [tx::W2_S_01],
            "W2_S_01 is every seed's default: {s:?}"
        );
    }
}

/// SH-4 (DS-13): the phone wallet's plate is always made; W2_H_06 is replaced by the spec's
/// text, and a draft whose plate setting is off is not a Shape draft.
#[test]
fn rv_phone_plate_always_on_and_w2_h_06_replaced() {
    let mut ex = example();
    assert!(ex.m.set_phone_wallet(true));
    let s = ex.m.phone_section().expect("the phone section is shown");
    assert_eq!(
        s.plate_hint,
        "The phone wallet's words go on a backup made and checked in the sitting, like every seed's."
    );
    let v: Value = serde_json::from_slice(&ex.m.to_draft()).unwrap();
    assert_eq!(v["sitting"]["hot"]["plate"], json!(true));
    let mut off = v.clone();
    off["sitting"]["hot"]["plate"] = json!(false);
    let mut m = CreateModel::new();
    assert!(
        !m.from_draft(off.to_string().as_bytes()),
        "a draft with the phone plate off is refused"
    );
}

// ---- RW-1 group B: Start collects the Shape (SH-1, SH-1a) -------------------------------

const RF_S1: &str = "A Refugium holds at most 8 refuges.";

fn start_names(m: &CreateModel) -> Vec<String> {
    m.refuges().into_iter().map(|r| m.refuge_name(r)).collect()
}

/// R26 (RF-S1): at 8 refuges every add control on Start is disabled with RF-S1, the preset cards
/// not yet added and Build my own alike; the added card stays a removal toggle.
#[test]
fn rv_add_disabled_at_8_refuges_incl_presets() {
    let mut m = CreateModel::new();
    m.start_toggle_preset("owner-heir").unwrap();
    for _ in 0..7 {
        m.start_build_my_own().unwrap();
    }
    assert_eq!(m.refuges().len(), 8);
    assert_eq!(m.add_gate(), Some(RF_S1));
    assert_eq!(m.start_add_reason("2of3-heir"), Some(RF_S1));
    assert_eq!(m.start_add_reason("3of5-2heirs"), Some(RF_S1));
    assert_eq!(m.start_add_reason("build-my-own"), Some(RF_S1));
    assert_eq!(m.start_add_reason("owner-heir"), None, "removal stays");
    let cards = m.step1_cards(NO);
    for c in &cards {
        let want = (c.name != "owner-heir").then_some(RF_S1);
        assert_eq!(c.disabled, want, "{}", c.name);
    }
    let before = m.refuges();
    assert_eq!(m.start_toggle_preset("2of3-heir"), Err(RF_S1.to_owned()));
    assert_eq!(m.start_build_my_own(), Err(RF_S1.to_owned()));
    assert_eq!(m.refuges(), before, "nothing was added");
    // Removing the preset's refuge frees every control again.
    m.start_toggle_preset("owner-heir").unwrap();
    assert_eq!(m.refuges().len(), 7);
    assert!(m.step1_cards(NO).iter().all(|c| c.disabled.is_none()));
    assert_eq!(m.start_add_reason("2of3-heir"), None);
}

/// R38 (D16, D27): two presets and two own refuges are all collected on Start; step 2 is next
/// and the empty own refuges are not dropped.
#[test]
fn rv_start_collects_presets_and_two_own_refuges() {
    let mut m = CreateModel::new();
    m.start_toggle_preset("owner-heir").unwrap();
    m.start_toggle_preset("2of3-heir").unwrap();
    let a = m.start_build_my_own().unwrap();
    let b = m.start_build_my_own().unwrap();
    let all = m.refuges();
    assert_eq!(all.len(), 4);
    assert_eq!(m.current_step(), 1, "Build my own stays on Start");
    let presets: Vec<bool> = all.iter().map(|r| m.refuge_is_preset(*r)).collect();
    assert_eq!(presets, [true, true, false, false]);
    assert_eq!(&all[2..], &[a, b]);
    assert!(m.paths(a).is_empty() && m.paths(b).is_empty());
    assert_eq!(m.paths(all[0]).len(), 2);
    assert!(m.step_open(2));
    assert!(m.open_step(2));
    assert_eq!(m.current_step(), 2);
    assert_eq!(m.refuges(), all, "the empty own refuges stay");
    assert_eq!(m.entry(), Entry::BuildMyOwn);
}

/// Pw02 (SH-1): a preset card shows "Added"; a second click removes that preset's refuge only,
/// no person goes; Build my own adds an own refuge.
#[test]
fn rv_start_added_pill_toggles_preset_refuge() {
    let mut m = CreateModel::new();
    let added = |m: &CreateModel, name: &str| {
        m.step1_cards(NO)
            .into_iter()
            .find(|c| c.name == name)
            .unwrap()
            .selected
    };
    assert!(!added(&m, "2of3-heir") && !added(&m, "owner-heir"));
    m.start_toggle_preset("2of3-heir").unwrap();
    assert!(added(&m, "2of3-heir") && !added(&m, "owner-heir"));
    assert_eq!(m.refuges().len(), 1);
    m.start_toggle_preset("owner-heir").unwrap();
    let own = m.start_build_my_own().unwrap();
    assert_eq!(m.refuges().len(), 3);
    assert!(!m.refuge_is_preset(own));
    assert!(
        m.step1_cards(NO)
            .iter()
            .filter(|c| c.name == "build-my-own")
            .all(|c| !c.selected),
        "Build my own is an add control: it is never 'Added'"
    );
    let people = m.people();
    m.start_toggle_preset("2of3-heir").unwrap();
    assert!(!added(&m, "2of3-heir") && added(&m, "owner-heir"));
    assert_eq!(m.refuges().len(), 2, "that preset's refuge only");
    assert!(m.refuges().contains(&own));
    assert_eq!(m.people(), people, "no person goes with a refuge");
    m.start_toggle_preset("2of3-heir").unwrap();
    assert_eq!(m.refuges().len(), 3, "a click adds it again, once");
}

/// Pw03 (SH-1): coming back to Start after step 2 keeps the names and the refuges.
#[test]
fn rv_start_back_to_start_keeps_names_and_refuges() {
    let mut m = CreateModel::new();
    m.start_toggle_preset("owner-heir").unwrap();
    m.start_build_my_own().unwrap();
    assert!(m.open_step(2));
    let ids = m.people();
    m.set_person_name(ids[0], "Alice");
    m.set_person_name(ids[1], "Hal");
    let refuges = m.refuges();
    assert!(m.open_step(1));
    assert_eq!(m.refuges(), refuges);
    assert_eq!(m.person_name(ids[0]), "Alice");
    m.start_toggle_preset("2of3-heir").unwrap();
    m.start_build_my_own().unwrap();
    assert_eq!(m.refuges().len(), 4);
    assert_eq!(&m.refuges()[..2], &refuges[..]);
    assert!(m.open_step(2));
    assert_eq!(m.person_name(ids[0]), "Alice");
    assert_eq!(m.person_name(ids[1]), "Hal");
}

/// Pw04 (SH-1): Next waits until at least one refuge exists (PICK_SHAPE_FIRST).
#[test]
fn rv_start_next_waits_for_a_refuge() {
    let mut m = CreateModel::new();
    let (node, _sc) = connected(100);
    assert!(!m.step_open(2));
    assert!(!m.open_step(2));
    assert_eq!(m.current_step(), 1);
    let bar = m.action_bar(&node);
    let next = bar.primary.unwrap();
    assert_eq!((next.opens, next.enabled), (Some(2), false));
    assert_eq!(
        bar.reason.as_deref(),
        Some("Pick a refuge for this Refugium first.")
    );
    m.start_build_my_own().unwrap();
    let bar = m.action_bar(&node);
    assert!(bar.primary.unwrap().enabled);
    // MOH A2: Continue is enabled, and while Owner and heir is not the picked card the bar says so.
    assert_eq!(
        bar.reason.as_deref(),
        Some("Pick a ready-made refuge, then press Continue.")
    );
    // Removing the only refuge waits again.
    let only = m.refuges()[0];
    m.remove_refuge(only);
    assert!(!m.step_open(2));
}

/// Pw06 (SH-1, D27): the intro and the list title.
#[test]
fn rv_start_intro_and_list_title_texts() {
    let m = CreateModel::new();
    assert_eq!(m.page_title(1), "Who can spend, and when?");
    assert_eq!(
        m.page_intro(1),
        "Pick a ready-made refuge, or build your own. One Refugium can hold several, mixed: each refuge has its own addresses and its own rules for who can spend. Up to 8 refuges in one Refugium."
    );
    assert_eq!(m.start_list_title(), "Refuges in this Refugium");
}

/// Pw16 (DS-20): no Shape page shows a line that counts the backups the Refugium will need.
#[test]
fn rv_shape_shows_no_backup_count_preview() {
    let mut m = CreateModel::new();
    m.start_toggle_preset("3of5-2heirs").unwrap();
    m.start_build_my_own().unwrap();
    let mut lines: Vec<String> = Vec::new();
    for n in 1..=6u8 {
        lines.push(m.page_title(n).to_owned());
        lines.push(m.page_intro(n).to_owned());
        lines.extend(m.bar_labels(n).0);
        lines.extend(m.bar_labels(n).1);
    }
    for c in m.step1_cards(NO) {
        lines.push(c.blurb.to_owned());
        lines.extend(c.lines.into_iter().map(|l| l.text));
        lines.extend(c.heir_note);
    }
    lines.extend(m.step1_details());
    lines.push(m.start_list_title().to_owned());
    lines.extend(m.overview_rows().into_iter().map(|r| r.text()));
    lines.push(m.refugium_line());
    for l in &lines {
        let l = l.to_lowercase();
        assert!(
            !(l.contains("backup") && l.chars().any(|c| c.is_ascii_digit())),
            "a backup-count line: {l}"
        );
        assert!(!l.contains("backups you will need"), "{l}");
    }
}

/// Pw44 (SH-1a): refuges are listed, numbered and minted in the order added: a Middle refuge
/// added after a Vault one comes second.
#[test]
fn rv_refuges_listed_in_order_added() {
    let (mut m, alice) = alice_only();
    let v = m
        .add_refuge_as("Deep", StartFrom::BuildMyOwn, Band::Vault)
        .unwrap();
    add_path(&mut m, v, &[alice], PathKind::Multisig);
    let mid = m
        .add_refuge_as("Family", StartFrom::Preset("2of3-heir"), Band::Middle)
        .unwrap();
    assert_eq!(m.refuges(), [v, mid], "listed in the order added");
    let rows: Vec<String> = m.overview_rows().into_iter().map(|r| r.name).collect();
    assert_eq!(rows, ["Deep", "Family"]);
    assert_eq!(start_names(&m), ["Deep", "Family"]);
    let shapes = m.shapes_text(G4_TIP);
    let at = |name: &str| shapes.find(&format!("name {name}")).unwrap();
    assert!(at("Deep") < at("Family"), "minted in that order:\n{shapes}");
}

/// Pw05 (SH-3): removing a refuge removes its paths and keeps its people.
#[test]
fn rv_remove_refuge_removes_paths_not_people() {
    let (mut m, alice) = alice_only();
    let bob = person(&mut m, "Bob", &[Role::Heir]);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[alice], PathKind::Multisig);
    add_path(&mut m, v, &[bob], PathKind::PrimaryHeir);
    let people = m.people();
    let paths = m.paths(v);
    assert_eq!(paths.len(), 2);
    m.remove_refuge(v);
    assert!(m.refuges().is_empty(), "the refuge is gone");
    assert!(m.paths(v).is_empty(), "its paths went with it");
    assert_eq!(m.people(), people, "no person goes with a refuge");
    assert_eq!(m.person_name(bob), "Bob");
}

/// Pw07 (SH-2): page 2's title, and the RF-S2 gate item (17 seeds) keeps its wording.
#[test]
fn rv_people_page_title_and_gate_items_kept() {
    let m = CreateModel::new();
    assert_eq!(m.page_title(2), "Who is in this Refugium?");
    let (mut m, a) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    let mut who = vec![a];
    for i in 0..16 {
        who.push(person(&mut m, &format!("C{i}"), &[Role::Cosigner]));
    }
    for x in &who {
        add_path(&mut m, v, &[*x], PathKind::Multisig);
    }
    let want = "This Refugium needs 17 seeds, and one Refugium tells at most 16 seeds apart by letter: remove people who hold a key at step 2, or give a person fewer keys on a path, until it needs 16 or fewer.";
    let items = m.refuges_gate_items();
    assert!(
        items.iter().any(|i| i.n == 10 && i.text == want),
        "{items:?}"
    );
}

/// Pw08 (SH-4): step 4 is titled "How each seed is made", has the new intro, and shows no first-word
/// line and no "Mint waits" line.
#[test]
fn rv_seeds_page_intro_title_and_no_first_word_lines() {
    const INTRO: &str = "Here you choose how each seed this Refugium needs is made. Every seed is made, or typed in, at the sitting: mr-sitting, a program that runs in a terminal on the offline computer, makes or reads it there. Refugium Wallet never sees a seed's words.";
    let mut ex = example();
    assert_eq!(ex.m.page_title(4), "How each seed is made");
    assert_eq!(ex.m.step4_page().unwrap().intro, INTRO);
    let node = Node::new(
        Network::signet(),
        std::path::PathBuf::from("/nonexistent/signet/.cookie"),
    );
    let b = creator_seed(ex.a);
    assert!(ex.m.set_seed_make(b, refugium_view::create::menu::seeds::Make::Existing));
    let items = ex.m.check_all(&node, false);
    assert!(
        items
            .iter()
            .all(|i| !i.text.contains("backup of the seed I supplied")
                && !i.text.contains("Mint waits for your answer")),
        "{items:?}"
    );
}

/// Pw09 (SH-4, DS-14, DS-15): the other-cards question only when a seed is Brought; RF-S4 is its text.
#[test]
fn rv_other_cards_text_and_rf_s4_for_brought_seed() {
    const RF_S4: &str = "The sitting waits for your answer about other cards (step 4).";
    let mut ex = example();
    let node = Node::new(
        Network::signet(),
        std::path::PathBuf::from("/nonexistent/signet/.cookie"),
    );
    assert!(!ex.m.other_cards_asked());
    assert!(
        ex.m.check_all(&node, false)
            .iter()
            .all(|i| !i.text.contains("other cards"))
    );
    assert!(refugium_view::create::OTHER_CARDS_TEXT.ends_with("This version cannot take a list of your other cards, so it can make this card only when you have none."));
    let b = creator_seed(ex.a);
    assert!(ex.m.set_seed_make(b, refugium_view::create::menu::seeds::Make::Existing));
    assert!(ex.m.other_cards_asked());
    assert!(ex.m.check_all(&node, false).iter().any(|i| i.text == RF_S4));
    ex.m.set_sibling_tick(true);
    assert!(ex.m.check_all(&node, false).iter().all(|i| i.text != RF_S4));
}

// restored imports (RW-1 port)
use refugium_view::create::menu::ADD_FIRST_PATH;
use refugium_view::create::menu::ADD_PATH;
use refugium_view::create::menu::REFUGE_NAME_LABEL;
use refugium_view::create::menu::RefugePart;
use refugium_view::create::menu::W22_WARNING;

// ---- restored from 12e93ea5 (RW-1 port) ----

/// DS-1: the kicker reads "STEP <n> OF 6" and the rail is Start, People and roles, Refuges,
/// Seeds, Sitting, Open (six steps, every Shape).
#[test]
fn rv_kicker_six_steps_and_rail_titles() {
    for m in [CreateModel::new(), {
        let mut b = CreateModel::new();
        assert!(b.choose_build_my_own());
        b
    }] {
        let rail = m.rail();
        let titles: Vec<&str> = rail.iter().map(|r| r.title).collect();
        assert_eq!(
            titles,
            [
                "Start",
                "People and roles",
                "Refuges",
                "Seeds",
                "Sitting",
                "Open"
            ]
        );
        let numerals: Vec<&str> = rail.iter().map(|r| r.numeral.as_str()).collect();
        assert_eq!(numerals, ["1", "2", "3", "4", "5", "6"]);
        assert_eq!(m.kicker(3), "CREATE A REFUGIUM · STEP 3 OF 6");
        assert_eq!(m.kicker(6), "CREATE A REFUGIUM · STEP 6 OF 6");
        assert_eq!(m.kicker_spoken(3), "Step 3 of 6");
    }
}

#[test]
fn s4_action_bar_texts() {
    let mut m = CreateModel::new();
    assert!(m.choose_build_my_own());
    let back: Vec<Option<String>> = (1..=6).map(|n| m.bar_labels(n).0).collect();
    assert_eq!(
        back,
        [
            None,
            Some("Back to step 1: Start".to_owned()),
            Some("Back to People and roles".to_owned()),
            Some("Back to Refuges".to_owned()),
            Some("Back to Seeds".to_owned()),
            Some("Back to Sitting".to_owned()),
        ]
    );
    let next: Vec<Option<String>> = (1..=6).map(|n| m.bar_labels(n).1).collect();
    assert_eq!(
        next,
        [
            Some("Continue to People and roles".to_owned()),
            Some("Continue to Refuges".to_owned()),
            Some("Continue to Seeds".to_owned()),
            Some("Continue to Sitting".to_owned()),
            None,
            None,
        ]
    );
    // The bar itself, at the steps that can be reached.
    let (node, _sc) = connected(100);
    let bar = m.action_bar(&node);
    assert_eq!(bar.back, None);
    let p = bar.primary.unwrap();
    assert_eq!(
        (p.label.as_str(), p.opens, p.enabled),
        // The plane's step 1 waits for a refuge (RW-1): the fresh page has none.
        ("Continue to People and roles", Some(2), false)
    );
    // The plane's step 2 opens with the first refuge (RW-1).
    assert!(m.add_refuge(Band::Vault).is_some());
    assert!(m.open_step(2));
    let bar = m.action_bar(&node);
    let b = bar.back.unwrap();
    assert_eq!(
        (b.label.as_str(), b.opens),
        ("Back to step 1: Start", Some(1))
    );
    assert_eq!(bar.primary.unwrap().label, "Continue to Refuges");
    // The plane has one set of texts (RW-1): the Template's step n is the plane's step n + 1.
    let p = CreateModel::new();
    assert_eq!(
        p.bar_labels(3).0.as_deref(),
        Some("Back to People and roles")
    );
    assert_eq!(p.bar_labels(3).1.as_deref(), Some("Continue to Seeds"));
    assert_eq!(p.bar_labels(6).1, None);
}

#[test]
fn s4_refuge_name_refusals() {
    let mut m = bmo();
    // Default names: the first of "<band>", "<band> 2", ... no refuge is named.
    let v1 = m.add_refuge(Band::Vault).unwrap();
    let v2 = m.add_refuge(Band::Vault).unwrap();
    let e1 = m.add_refuge(Band::Everyday).unwrap();
    assert_eq!(m.refuge_name(v1), "Vault");
    assert_eq!(m.refuge_name(v2), "Vault 2");
    assert_eq!(m.refuge_name(e1), "Everyday");
    // The plane lists refuges in the order they were added (RW-1; the Template sorted by band).
    let mid = m.add_refuge(Band::Middle).unwrap();
    assert_eq!(m.refuges(), [v1, v2, e1, mid]);
    for id in m.refuges() {
        assert_eq!(m.refuge_name_refusal(id), None);
    }
    let name = |m: &mut CreateModel, s: &str| {
        m.set_refuge_name(v1, s);
        m.refuge_name_refusal(v1)
    };
    // 1: empty.
    assert_eq!(
        name(&mut m, "").as_deref(),
        Some("Type a name for this refuge.")
    );
    // 2: over 40 characters; 40 is fine; characters, not bytes.
    let over = "A refuge name has at most 40 characters.";
    assert_eq!(name(&mut m, &"x".repeat(41)).as_deref(), Some(over));
    assert_eq!(name(&mut m, &"x".repeat(40)), None);
    assert_eq!(name(&mut m, &"\u{e9}".repeat(40)), None);
    assert_eq!(name(&mut m, &"\u{e9}".repeat(41)).as_deref(), Some(over));
    // 3: outer space (Rust's trim, so U+00A0 counts; item 3 before item 4).
    let outer = "A refuge name cannot start or end with a space.";
    for n in [" a", "a ", "\u{a0}a", "a\u{a0}", "\ta", "a\n"] {
        assert_eq!(name(&mut m, n).as_deref(), Some(outer), "{n:?}");
    }
    // 4: a control character inside (U+0085 and tab).
    let ctl = "A refuge name cannot hold a tab, a line break or another control character.";
    for n in ["a\u{85}b", "a\tb", "a\u{7f}b", "a\nb"] {
        assert_eq!(name(&mut m, n).as_deref(), Some(ctl), "{n:?}");
    }
    // Accepted: zero-width space and line separator are not control characters.
    assert_eq!(name(&mut m, "a\u{200b}b"), None);
    assert_eq!(name(&mut m, "a\u{2028}b"), None);
    // 5: a later refuge with an equal name is named; the earlier is not.
    m.set_refuge_name(v1, "Same");
    m.set_refuge_name(v2, "Same");
    let dup = "Another refuge is named \"Same\": give each its own name.";
    assert_eq!(m.refuge_name_refusal(v2).as_deref(), Some(dup));
    assert_eq!(m.refuge_name_refusal(v1), None);
    // The order the refuges were added decides which is later: Everyday was added after the Vaults.
    m.set_refuge_name(e1, "Same");
    assert_eq!(m.refuge_name_refusal(e1).as_deref(), Some(dup));
    assert_eq!(m.refuge_name_refusal(v1), None);
    // Mutant guard: only ' ' trimmed would let an outer NBSP through; an
    // ASCII-only control test would let U+0085 through (both asserted above).
}

#[test]
fn s4_remove_person_removes_paths() {
    let mut w = world();
    let (a, b, c, d, e) = (w.alice, w.bob, w.carol, w.dan, w.eve);
    let v = w.vault;
    let mid = w.m.add_refuge(Band::Middle).unwrap();
    let m = &mut w.m;
    // n = 0 shows nothing.
    m.remove_person(e);
    assert_eq!(m.plane_notices(), Vec::<String>::new());
    let p1 = add_path(m, v, &[b], PathKind::PrimaryHeir);
    let p2 = add_path(m, v, &[b, d], PathKind::Multisig);
    let p3 = add_path(m, mid, &[b, c], PathKind::Multisig);
    let keep = add_path(m, v, &[a], PathKind::Multisig);
    // Removing a row: every path the person is on goes, in every refuge.
    m.remove_person(b);
    assert_eq!(m.paths(v), [keep]);
    assert!(m.paths(mid).is_empty());
    let _ = (p1, p2, p3);
    assert_eq!(
        m.plane_notices(),
        ["Removing Bob removed 3 spending paths, from Vault, Middle."]
    );
    // n = 1, singular.
    let _ = add_path(m, v, &[c], PathKind::PrimaryHeir);
    // A step 3 change (the add) cleared the notices.
    assert!(m.plane_notices().is_empty());
    let z = person(m, "Zoe", &[Role::Heir]);
    let _ = add_path(m, v, &[z], PathKind::PrimaryHeir);
    m.remove_person(c);
    assert_eq!(
        m.plane_notices(),
        ["Removing Carol removed 1 spending path, from Vault."]
    );
    // Two removals in a row stack, in order; all go at the next step 3 change.
    m.remove_person(d);
    m.remove_person(z);
    assert_eq!(
        m.plane_notices(),
        [
            "Removing Carol removed 1 spending path, from Vault.",
            "Removing Zoe removed 1 spending path, from Vault."
        ]
    );
    m.set_refuge_name(v, "Vault 1");
    assert!(m.plane_notices().is_empty());
    executor_only_cases();
    slot_table_notice_legs();
}

/// The Slot table pill is a step 3 change and clears step 2's notices; the
/// Advanced to Guided switch is not made at step 3 and keeps them.
fn slot_table_notice_legs() {
    let notice = ["Removing Bob removed 1 spending path, from Vault."];
    let mut w = world();
    let (b, v) = (w.bob, w.vault);
    let m = &mut w.m;
    m.set_level(Level::Advanced);
    let keep = add_path(m, v, &[w.alice], PathKind::Multisig);
    set_wait(m, keep, "1000");
    add_path(m, v, &[b], PathKind::PrimaryHeir);
    m.remove_person(b);
    assert_eq!(m.plane_notices(), notice);
    m.set_refuge_classic(v, true);
    assert!(m.refuge_classic(v));
    assert!(m.plane_notices().is_empty(), "the pill is a step 3 change");
    let mut w = world();
    let (b, v) = (w.bob, w.vault);
    let m = &mut w.m;
    m.set_level(Level::Advanced);
    let keep = add_path(m, v, &[w.alice], PathKind::Multisig);
    set_wait(m, keep, "1000");
    m.set_refuge_classic(v, true);
    add_path(m, v, &[b], PathKind::PrimaryHeir);
    m.remove_person(b);
    assert!(m.refuge_classic(v), "the refuge keeps a lock");
    assert_eq!(m.plane_notices(), notice);
    m.set_level(Level::Guided);
    assert!(!m.refuge_classic(v));
    assert_eq!(m.plane_notices(), notice, "the switch keeps the notices");
}

fn executor_only_cases() {
    // Leaving Executor as a row's only role removes its paths: "was" for 1, "were" for 2.
    let mut w = world();
    let (a, b, c) = (w.alice, w.bob, w.carol);
    let v = w.vault;
    let m = &mut w.m;
    let _ = add_path(m, v, &[b], PathKind::PrimaryHeir);
    let _ = add_path(m, v, &[a, b], PathKind::Multisig);
    let keep = add_path(m, v, &[c], PathKind::PrimaryHeir);
    m.tick_role(b, Role::Heir, false);
    assert_eq!(m.person_roles(b), Vec::<Role>::new());
    m.tick_role(b, Role::Helper, true);
    assert_eq!(
        m.plane_notices(),
        ["Bob is now only an executor, so 2 spending paths were removed, from Vault."]
    );
    assert_eq!(m.paths(v), [keep]);
    let _ = add_path(m, v, &[c], PathKind::SecondaryHeir);
    m.tick_role(c, Role::Heir, false);
    m.tick_role(c, Role::Cosigner, false);
    m.tick_role(c, Role::Helper, true);
    // Carol had two paths (primary and secondary): "were".
    assert_eq!(m.plane_notices().len(), 1);
    assert_eq!(
        m.plane_notices()[0],
        "Carol is now only an executor, so 2 spending paths were removed, from Vault."
    );
    // n = 1: "was removed".
    let mut w = world();
    let (b, v) = (w.bob, w.vault);
    let m = &mut w.m;
    let _ = add_path(m, v, &[b], PathKind::PrimaryHeir);
    m.tick_role(b, Role::Heir, false);
    m.tick_role(b, Role::Helper, true);
    assert_eq!(
        m.plane_notices(),
        ["Bob is now only an executor, so 1 spending path was removed, from Vault."]
    );
}

#[test]
fn s4p_plane_card_parts() {
    let mut w = world();
    let (alice, v1) = (w.alice, w.vault);
    let m = &mut w.m;
    // A refuge with no path: name, add-first, remove.
    assert_eq!(
        m.refuge_parts(v1),
        [RefugePart::Name, RefugePart::AddPath, RefugePart::Remove]
    );
    assert_eq!(REFUGE_NAME_LABEL, "Refuge name");
    assert_eq!(m.add_path_label(v1), ADD_FIRST_PATH);
    assert_eq!(ADD_FIRST_PATH, "Add the first spending path");
    // With a path: the rows come between, and the button reads "Add a spending path".
    add_path(m, v1, &[alice], PathKind::Multisig);
    assert_eq!(
        m.refuge_parts(v1),
        [
            RefugePart::Name,
            RefugePart::Paths,
            RefugePart::AddPath,
            RefugePart::Remove
        ]
    );
    assert_eq!(m.add_path_label(v1), ADD_PATH);
    assert_eq!(ADD_PATH, "Add a spending path");
    assert_eq!(refugium_view::create::menu::REMOVE_REFUGE, "Remove refuge");
    assert_eq!(m.remove_refuge_spoken(v1), "Remove Vault");
    m.set_refuge_name(v1, "Deep");
    assert_eq!(m.remove_refuge_spoken(v1), "Remove Deep");
    // W22 once.
    assert_eq!(
        W22_WARNING,
        "Dates are estimates: a block height can be reached earlier or later than the date shown."
    );
    assert_eq!(m.w22_warning(), W22_WARNING);
    // The plane lists refuges in the order they were added (RW-1; the Template sorted by band).
    let v2 = m.add_refuge(Band::Vault).unwrap();
    let mid = m.add_refuge(Band::Middle).unwrap();
    let ev = m.add_refuge(Band::Everyday).unwrap();
    let mid2 = m.add_refuge(Band::Middle).unwrap();
    assert_eq!(m.refuges(), [v1, v2, mid, ev, mid2]);
    assert_eq!(m.band_refuges(Band::Middle), [mid, mid2]);
    // Default names: the first of "<band>", "<band> 2", ... no refuge is named.
    assert_eq!(m.refuge_name(mid), "Middle");
    assert_eq!(m.refuge_name(mid2), "Middle 2");
    assert_eq!(m.refuge_name(v2), "Vault");
    let v3 = m.add_refuge(Band::Vault).unwrap();
    let v4 = m.add_refuge(Band::Vault).unwrap();
    assert_eq!(m.refuge_name(v3), "Vault 2");
    assert_eq!(m.refuge_name(v4), "Vault 3");
    // Remove Vault 2: the next add is "Vault 2", not "Vault 4".
    m.remove_refuge(v3);
    let v5 = m.add_refuge(Band::Vault).unwrap();
    assert_eq!(m.refuge_name(v5), "Vault 2");
    // Plan leg (architect s4-build-choices-3 Q4): removal closes the picker or editor in it only.
    let p = add_path(m, v5, &[alice], PathKind::Multisig);
    m.open_editor(p);
    m.open_picker(mid);
    m.remove_refuge(v5);
    assert_eq!(m.editor_open(), None);
    assert_eq!(m.picker_refuge(), Some(mid));
    m.remove_refuge(mid);
    assert_eq!(m.picker_refuge(), None);
}

#[test]
fn s4_seat_derivation() {
    let mut ex = example();
    let (a, b, c) = (ex.a, ex.b, ex.c);
    // The Vault: seats B, F, G, P.
    assert_eq!(
        ex.m.seat_seeds(),
        [creator_seed(a), emerg(a), heir_seed(b), heir_seed(c)]
    );
    assert_eq!(ex.m.seat_map_text(), "B,F,G,P");
    // A seed shared across refuges is one seat.
    let e = ex.m.add_refuge(Band::Everyday).unwrap();
    add_path(&mut ex.m, e, &[a], PathKind::Multisig);
    assert_eq!(
        ex.m.seat_seeds(),
        [creator_seed(a), emerg(a), heir_seed(b), heir_seed(c)]
    );
    assert_eq!(ex.m.seat_map_text(), "B,F,G,P");
    // A second seat within one refuge: both paths of the Middle refuge need Alice. The plane
    // numbers seats in first-use order across the Refugium (RW-1; the Template went by band).
    let d = person(&mut ex.m, "Dan", &[Role::Cosigner]);
    let mid = ex.m.add_refuge(Band::Middle).unwrap();
    add_path(&mut ex.m, mid, &[a, d], PathKind::Multisig);
    add_path(&mut ex.m, mid, &[a, b], PathKind::Multisig);
    assert_eq!(
        ex.m.seat_seeds(),
        [
            creator_seed(a),
            emerg(a),
            heir_seed(b),
            heir_seed(c),
            cosigner_seed(d),
            creator_seed(a)
        ]
    );
    letters(&mut ex.m, &[(cosigner_seed(d), 'M')]);
    assert_eq!(ex.m.seat_map_text(), "B,F,G,P,M,B");
    // S5-3: Bob a Co-signer too: his seat on the Middle Multisig is his Co-signer
    // seed, his seat on the Vault's Primary heir path stays his Heir seed.
    ex.m.tick_role(b, Role::Cosigner, true);
    assert_eq!(
        ex.m.seat_seeds(),
        [
            creator_seed(a),
            emerg(a),
            heir_seed(b),
            heir_seed(c),
            cosigner_seed(d),
            creator_seed(a),
            cosigner_seed(b)
        ]
    );
}

#[test]
fn s4_templates() {
    let mut ex = example();
    let (a, b, c) = (ex.a, ex.b, ex.c);
    // The Vault template at tip 324,700.
    assert_eq!(ex.m.template_text(ex.vault, G4_TIP), VAULT_TEMPLATE);
    // Each lock form, on a two-person Multisig and on one person.
    let d = person(&mut ex.m, "Dan", &[Role::Cosigner]);
    let mid = ex.m.add_refuge(Band::Middle).unwrap();
    let m = &mut ex.m;
    let t = |m: &CreateModel| m.template_text(mid, G4_TIP);
    let p = add_path(m, mid, &[a, d], PathKind::Multisig);
    assert_eq!(t(m), "wsh(sortedmulti(2,@0,@4))");
    m.set_wait_on(p, true);
    m.set_field(p, Field::Wait, "1000");
    assert_eq!(t(m), "wsh(and_v(v:multi(2,@0,@4),older(1000)))");
    m.set_nb_on(p, true);
    m.set_field(p, Field::NotBefore, "5000");
    assert_eq!(
        t(m),
        "wsh(and_v(v:multi(2,@0,@4),and_v(v:after(329700),older(1000))))"
    );
    m.set_wait_on(p, false);
    assert_eq!(t(m), "wsh(and_v(v:multi(2,@0,@4),after(329700)))");
    m.set_nb_mode(p, NbMode::Date);
    m.set_field(p, Field::NotBefore, "2030-05-01");
    assert_eq!(t(m), "wsh(and_v(v:multi(2,@0,@4),after(1903824000)))");
    m.remove_path(p);
    let p = add_path(m, mid, &[a, d], PathKind::Multisig);
    m.set_path_unit(p, Unit::Days);
    m.set_wait_on(p, true);
    m.set_field(p, Field::Wait, "91");
    assert_eq!(t(m), "wsh(and_v(v:multi(2,@0,@4),older(4209661)))");
    m.remove_path(p);
    let p = add_path(m, mid, &[a], PathKind::Multisig);
    assert_eq!(t(m), "wsh(pk(@0))");
    m.set_wait_on(p, true);
    m.set_field(p, Field::Wait, "1000");
    assert_eq!(t(m), "wsh(and_v(v:pkh(@0),older(1000)))");
    m.remove_path(p);
    // Decaying with two timers (3 of 4, then 1) and with one (3 of 4, then 2).
    let p = add_path(m, mid, &[a, b, c, d], PathKind::Decaying);
    assert_eq!(m.path_keys(p), 3);
    assert_eq!(
        t(m),
        "wsh(thresh(3,pk(@0),s:pk(@2),s:pk(@3),s:pk(@4),sln:older(52560),sln:older(52560)))"
    );
    m.set_path_keys_after(p, 2);
    m.set_field(p, Field::DecayWait, "20000");
    assert_eq!(
        t(m),
        "wsh(thresh(3,pk(@0),s:pk(@2),s:pk(@3),s:pk(@4),sln:older(20000)))"
    );
    m.set_wait_on(p, true);
    m.set_field(p, Field::Wait, "1000");
    assert_eq!(
        t(m),
        "wsh(and_v(v:thresh(3,pk(@0),s:pk(@2),s:pk(@3),s:pk(@4),sln:older(20000)),older(1000)))"
    );
    // Several paths nest as or_i (the Vault above).
    let q = add_path(m, mid, &[a, d], PathKind::Multisig);
    assert_eq!(m.paths(mid).len(), 2);
    assert!(t(m).starts_with("wsh(or_i(and_v(v:thresh(3,"));
    m.remove_path(p);
    m.remove_path(q);
    assert_eq!(t(m), "");
}

#[test]
fn s4_shapes_file() {
    let mut ex = example();
    let e = ex.m.add_refuge(Band::Everyday).unwrap();
    add_path(&mut ex.m, e, &[ex.a], PathKind::Multisig);
    // Blocks separated by an empty line, in the order the refuges were added (S4-M02, RW-1).
    let want = format!(
        "template {VAULT_TEMPLATE}\nslots none\ndelta-blocks 52560\nname Vault\n\ntemplate wsh(pk(@0))\nslots none\nname Everyday"
    );
    assert_eq!(ex.m.shapes_text(G4_TIP).trim_end_matches('\n'), want);
    // Delta lines per lock kind: blocks, seconds, both (blocks first), neither.
    let (mut m, a) = alice_only();
    let d = person(&mut m, "Dan", &[Role::Cosigner]);
    let r1 = m.add_refuge(Band::Everyday).unwrap();
    let r2 = m.add_refuge(Band::Middle).unwrap();
    let r3 = m.add_refuge(Band::Middle).unwrap();
    let r4 = m.add_refuge(Band::Vault).unwrap();
    let nb = |m: &mut CreateModel, p: PathId, mode: NbMode, text: &str| {
        m.set_nb_on(p, true);
        m.set_nb_mode(p, mode);
        m.set_field(p, Field::NotBefore, text);
        assert_eq!(m.field_refusal(p, Field::NotBefore), None);
    };
    let p = add_path(&mut m, r1, &[a], PathKind::Multisig);
    nb(&mut m, p, NbMode::Blocks, "5000");
    let p = add_path(&mut m, r2, &[a], PathKind::Multisig);
    nb(&mut m, p, NbMode::Date, "2030-05-01");
    let p = add_path(&mut m, r3, &[a], PathKind::Multisig);
    nb(&mut m, p, NbMode::Blocks, "5000");
    let p = add_path(&mut m, r3, &[d], PathKind::Multisig);
    nb(&mut m, p, NbMode::Date, "2030-05-01");
    add_path(&mut m, r4, &[a], PathKind::Multisig);
    let want = "template wsh(and_v(v:pkh(@0),after(329700)))\nslots none\ndelta-blocks 52560\nname Everyday\n\
\n\
template wsh(and_v(v:pkh(@0),after(1903824000)))\nslots none\ndelta-seconds 31536000\nname Middle\n\
\n\
template wsh(or_i(and_v(v:pkh(@0),after(329700)),and_v(v:pkh(@1),after(1903824000))))\nslots none\ndelta-blocks 52560\ndelta-seconds 31536000\nname Middle 2\n\
\n\
template wsh(pk(@0))\nslots none\nname Vault";
    assert_eq!(m.shapes_text(G4_TIP).trim_end_matches('\n'), want);
    // Advanced's Slot table: classic writes `slots classic`.
    m.set_level(Level::Advanced);
    // A2: a refuge with no lock cannot be classic; one with a lock can.
    m.set_refuge_classic(r4, true);
    assert!(!m.refuge_classic(r4), "r4 has no lock");
    m.set_refuge_classic(r1, true);
    assert!(m.refuge_classic(r1) && !m.refuge_classic(r4));
    let text = m.shapes_text(G4_TIP);
    assert!(text.contains("slots classic\ndelta-blocks 52560\nname Everyday"));
    assert_eq!(text.matches("slots classic").count(), 1);
    // Advanced to Guided and back: the Slot table is none (architect
    // s4-build-choices-4 Q3.2). The switch clearing a Minted card cannot be seen yet: a
    // Build my own model has no seat to key until step 4 is built (round h report).
    let (mut m, a) = alice_only();
    let v = m.add_refuge(Band::Vault).unwrap();
    let lp = add_path(&mut m, v, &[a], PathKind::Multisig);
    set_wait(&mut m, lp, "1000");
    letters(&mut m, &[(creator_seed(a), 'B')]);
    m.set_level(Level::Advanced);
    m.set_refuge_classic(v, true);
    assert!(m.shapes_text(G4_TIP).contains("slots classic\nname Vault"));
    m.set_level(Level::Guided);
    assert!(!m.refuge_classic(v), "the pill reads none");
    assert!(m.shapes_text(G4_TIP).contains("slots none\nname Vault"));
    m.set_level(Level::Advanced);
    assert!(!m.refuge_classic(v));
    assert!(!m.shapes_text(G4_TIP).contains("slots classic"));
    // E10: names with U+200B and U+2028 are accepted and mint through `api::create`.
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Cosigner]);
    let r1 = m.add_refuge(Band::Everyday).unwrap();
    let r2 = m.add_refuge(Band::Vault).unwrap();
    m.set_refuge_name(r1, "a\u{200B}b");
    m.set_refuge_name(r2, "a\u{2028}b");
    assert_eq!(m.refuge_name_refusal(r1), None);
    assert_eq!(m.refuge_name_refusal(r2), None);
    add_path(&mut m, r1, &[a], PathKind::Multisig);
    add_path(&mut m, r2, &[b], PathKind::Multisig);
    letters(&mut m, &[(creator_seed(a), 'B'), (cosigner_seed(b), 'G')]);
    let text = m.shapes_text(G4_TIP);
    assert!(text.contains("name a\u{200B}b\n") && text.contains("name a\u{2028}b\n"));
    let (code, err, _) = mr_run(
        &m,
        &[(creator_seed(a), "bacon"), (cosigner_seed(b), "gas")],
        false,
    );
    assert_eq!(code, 0, "{err}");
}

// ---- G6: step 4's page (S4-7) ----------------------------------------------------

/// Seat `s`'s block line and Spends line.
fn seat_lines(m: &CreateModel, node: &Node) -> Vec<(String, Option<String>)> {
    m.seat_blocks(node)
        .into_iter()
        .map(|b| (b.line, b.spends))
        .collect()
}

#[test]
fn s4p_seat_blocks() {
    let (node, _sc) = connected(324_700);
    // The example: four seeds, one seat each, named by their seeds.
    let ex = example();
    assert_eq!(ex.m.seat_count(), 4);
    assert_eq!(
        ex.m.seat_names(),
        [
            "Alice's seed",
            "Alice's emergency key",
            "Bob's seed",
            "Carol's seed"
        ]
    );
    assert_eq!(
        seat_lines(&ex.m, &node),
        [
            (
                "Alice's seed \u{b7} seed B \u{b7} Alice",
                Some("Signs: Vault path 1")
            ),
            (
                "Alice's emergency key \u{b7} seed F \u{b7} Alice",
                Some("Signs: Vault path 2")
            ),
            (
                "Bob's seed \u{b7} seed G \u{b7} Bob",
                Some("Signs: Vault path 3")
            ),
            (
                "Carol's seed \u{b7} seed P \u{b7} Carol",
                Some("Signs: Vault path 4")
            ),
        ]
        .map(|(l, s)| (l.to_owned(), s.map(str::to_owned)))
    );
    assert_eq!(
        ex.m.seat_blocks(&node)[2].key_spoken,
        "Key record for Bob's seed"
    );
    // A seed with several seats: "<seed title>, key <m>", m counting that
    // seed's seats from 1 (not seats overall); Spends lists plane then path order.
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Heir]);
    let c = person(&mut m, "Carol", &[Role::Heir]);
    let v = m.add_refuge(Band::Vault).unwrap();
    let e = m.add_refuge(Band::Everyday).unwrap();
    add_path(&mut m, v, &[a, b], PathKind::Multisig);
    add_path(&mut m, v, &[a, c], PathKind::Multisig);
    add_path(&mut m, e, &[a], PathKind::Multisig);
    assert_eq!(m.seat_count(), 4);
    assert_eq!(
        m.seat_names(),
        [
            "Alice's seed, key 1",
            "Bob's seed",
            "Alice's seed, key 2",
            "Carol's seed"
        ]
    );
    let spends: Vec<Option<String>> = m.seat_blocks(&node).into_iter().map(|b| b.spends).collect();
    assert_eq!(
        spends,
        [
            Some("Signs: Vault path 1, Everyday path 1".to_owned()),
            Some("Signs: Vault path 1".to_owned()),
            Some("Signs: Vault path 2".to_owned()),
            Some("Signs: Vault path 2".to_owned()),
        ]
    );
    let lines: Vec<String> = m.seat_blocks(&node).into_iter().map(|b| b.line).collect();
    assert_eq!(lines[2], "Alice's seed, key 2 \u{b7} seed B \u{b7} Alice");
    assert_eq!(
        m.seat_blocks(&node)[2].key_spoken,
        "Key record for Alice's seed, key 2"
    );
}

#[test]
fn s4p_inherited_texts() {
    // The cleared-keys notice after a step 1 change reads "at step 4".
    let mut m = CreateModel::new();
    // The plane has no preset-to-Build-my-own switch (RW-1); a step 1 change that clears a typed
    // key is a slot-table change at the Advanced level.
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    support::records_everywhere(&mut m);
    assert!(!m.edit_key(0, menu_records::record("bacon", 0)));
    assert!(m.key_field(0).record().is_some());
    m.set_level(Level::Advanced);
    assert!(m.choose_slot_table(refugium_view::create::SlotTable::Classic));
    assert_eq!(
        m.cleared_notice().as_deref(),
        Some("A change at step 1 cleared every key record at step 4: paste each again there.")
    );
    // After a change to one seat's seed, it names the seat and shows at steps 1 to 3 until
    // step 4 is next opened.
    let mut ex = example();
    let b = ex.b;
    ready(&mut ex.m);
    assert!(ex.m.set_seed_letter(heir_seed(b), 'H'));
    let want = "A change cleared the key record of Bob's seed at step 4: paste each again there.";
    assert_eq!(ex.m.cleared_notice().as_deref(), Some(want));
    for n in [1, 2, 3] {
        assert!(ex.m.open_step(n));
        assert_eq!(ex.m.cleared_notice().as_deref(), Some(want), "at step {n}");
    }
    assert!(ex.m.open_step(4));
    assert_eq!(ex.m.cleared_notice(), None);
    // Mint's gate reason names step 4.
    let (node, _sc) = connected(324_700);
    // The plane asks the question only while a seed is Brought (DS-14) and the keys come from the
    // sitting: bring the first seed, paste the records again, then lift the typed-record seam.
    ready(&mut ex.m);
    ex.m.set_sibling_tick(false);
    let vals = ex.m.keys_values();
    let seed = ex.m.build_seeds()[0];
    ex.m.set_seed_make(seed, refugium_view::create::menu::seeds::Make::Existing);
    ex.m.type_keys_by_hand();
    for (i, v) in vals.iter().enumerate() {
        ex.m.edit_key(i, v);
    }
    ex.m.keys_by_sitting();
    let g = ex.m.mint_gate(&node);
    assert_eq!(
        g.reason.as_deref(),
        Some("The sitting waits for your answer about other cards (step 4).")
    );
    ex.m.type_keys_by_hand();
    // Architect s4-build-choices-5 Q1: Advanced to Guided with a classic refuge is a
    // change at step 3: it clears a Minted card (step 5 then needs attention) and a
    // code 1 result.
    let status = |m: &CreateModel| m.rail().into_iter().find(|r| r.number == 5).unwrap().status;
    let classic = || {
        let ex = example();
        let mut m = ex.m;
        m.set_level(Level::Advanced);
        m.set_refuge_classic(ex.vault, true);
        ready(&mut m);
        m
    };
    let mut m = classic();
    mint_now(&mut m, &Rec::with(Fake::Card));
    assert!(m.minted().is_some());
    assert_eq!(status(&m), RailStatus::Done);
    m.set_level(Level::Guided);
    assert!(m.minted().is_none(), "the switch clears the card");
    assert_eq!(status(&m), RailStatus::Attention);
    let mut m = classic();
    mint_now(
        &mut m,
        &Rec::with(Fake::Refused("create refused (constructed)")),
    );
    assert!(m.mint_shown().is_some());
    m.set_level(Level::Guided);
    assert!(
        m.mint_shown().is_none(),
        "the switch clears a code 1 result"
    );
    // The same card with no classic refuge stays Minted after the switch.
    let ex = example();
    let mut m = ex.m;
    m.set_level(Level::Advanced);
    ready(&mut m);
    mint_now(&mut m, &Rec::with(Fake::Card));
    m.set_level(Level::Guided);
    assert!(m.minted().is_some(), "no classic refuge: no change");
    assert_eq!(status(&m), RailStatus::Done);
    // A key field edit at step 4 keeps a code 1 result, as today's step 3 does.
    let mut m = example().m;
    ready(&mut m);
    mint_now(
        &mut m,
        &Rec::with(Fake::Refused("create refused (constructed)")),
    );
    assert!(m.mint_shown().is_some());
    assert!(!m.edit_key(0, menu_records::record("summer", 0)));
    assert!(m.mint_shown().is_some());
    // Architect s4-build-choices-6 Q2: a seat a later change removes leaves the
    // cleared-keys notice, and the notice goes when it names no seat.
    let mut ex = example();
    let (c, vault) = (ex.c, ex.vault);
    fill_keys(&mut ex.m);
    assert!(ex.m.set_seed_letter(heir_seed(c), 'H'));
    assert_eq!(
        ex.m.cleared_notice().as_deref(),
        Some("A change cleared the key record of Carol's seed at step 4: paste each again there.")
    );
    let carol_path = *ex.m.paths(vault).last().unwrap();
    ex.m.remove_path(carol_path);
    assert_eq!(ex.m.seat_count(), 3);
    assert_eq!(ex.m.cleared_notice(), None, "the notice names no seat");
}

#[test]
fn s2_too_many_paths_in_a_refuge_after_another() {
    // Item 12 for a refuge that is not the first: its paths are numbered after the first's.
    let mut m = decaying_world(10, 6, 1);
    let a = m.people()[0];
    let e = m.add_refuge(Band::Everyday).unwrap();
    add_path(&mut m, e, &[a], PathKind::Multisig);
    assert_eq!(
        m.refuges()[1],
        e,
        "Everyday follows the first refuge (insertion order)"
    );
    let ours = m.refuges_gate_items().iter().any(|i| i.n == 12);
    assert!(ours);
    assert_eq!(ours, mr_too_many(&m));
}

/// W2-P-01's text under step 4's title, verbatim (W2-1, in place of S5-1's).
const STEP4_INTRO: &str = "Here you choose how each seed this Refugium needs is made. Every seed is made, or typed in, at the sitting: mr-sitting, a program that runs in a terminal on the offline computer, makes or reads it there. Refugium Wallet never sees a seed's words.";

#[test]
fn s5_page_parts_order() {
    let ex = example();
    let page =
        ex.m.step4_page()
            .expect("a Build my own card has the S5 parts");
    assert_eq!(page.intro, STEP4_INTRO);
    // W2-1 with the example's defaults (SH-4: every seed drawn in the sitting, so no root part).
    assert_eq!(
        page.headings,
        [
            "Letters and key order",
            "Your seeds",
            "Phone wallet",
            "Plates",
            "The sitting",
            "Each seat's key"
        ]
    );
    // The plane has no preset card without the S5 parts (RW-1): every start has the page.
    assert!(CreateModel::new().step4_page().is_some());
}

/// T-CE-42 (C9-16 row 7), in place of Q-7.
const S6_T8: &str = "Next, verify each selected backup, check each kit, register your signers and show the first address. Each is a step of its own, in the rail.";

#[test]
fn s6_closing_line() {
    // Build my own's step 6 (Minted) shows T-CE-42 (S6_T8), once; there is no end note.
    let (m, ..) = m15d();
    assert!(m.step5().is_none(), "no step 6 data before Mint");
    let (m, _) = minted_cards(m);
    let s = m.step5().expect("Minted");
    assert_eq!(s.closing_line, Some(S6_T8));
    assert!(!format!("{s:?}").contains("Create ends here"));
    assert!(!s.other_lines.iter().any(|l| l.contains("offline computer")));
    // Plan leg: the Preset entry's step 6 data.
    let mut p = CreateModel::new();
    assert!(p.start_toggle_preset("owner-heir").is_ok());
    let a = p.people()[0];
    p.tick_row_role(a, Role::Creator, true);
    p.set_person_name(a, "Ann");
    p.toggle_kit_letter(a, Role::Creator, 'B');
    let b = p.add_person();
    p.tick_row_role(b, Role::Heir, true);
    p.set_person_name(b, "Ben");
    p.toggle_kit_letter(b, Role::Heir, 'P');
    ready(&mut p);
    mint_now(&mut p, &RealApi);
    // The plane has one flow (RW-1): the Preset entry shows the same closing line.
    let s = p.step5().expect("the Preset entry is Minted");
    assert_eq!(s.closing_line, Some(S6_T8));
}

const SAVED_WHOLE: &str = "Saved. Save again…";

#[test]
fn s6_whole_save_saved_state() {
    use refugium_view::create::{Consent, SaveResult};
    let home = s6_scratch("whole");
    let (m, ..) = m15d();
    let (mut m, _) = minted_cards(m);
    let (mut node, sc) = connected(324_700);
    // Before the first save: today's label.
    assert_eq!(m.save_label(), "Save as text file…");
    // A save that fails leaves the label as it was.
    let bad = home.join("no-such-dir").join("kit.txt");
    assert!(matches!(m.save(&bad, false), SaveResult::Failed(_)));
    assert_eq!(m.save_label(), "Save as text file…");
    assert_eq!(m.saved_to(), None);
    // The first save.
    let p1 = home.join("one.txt");
    assert_eq!(m.save(&p1, false), SaveResult::Saved);
    assert_eq!(m.save_label(), SAVED_WHOLE);
    assert_eq!(m.saved_to(), Some(format!("Saved to {}.", p1.display())));
    // (b) A second save to a new path replaces the path; the label stays.
    let p2 = home.join("two.txt");
    assert_eq!(m.save(&p2, false), SaveResult::Saved);
    assert_eq!(m.save_label(), SAVED_WHOLE);
    assert_eq!(m.saved_to(), Some(format!("Saved to {}.", p2.display())));
    // A Mint that gives the same card keeps the saved state.
    mint_now(&mut m, &RealApi);
    assert_eq!(m.save_label(), SAVED_WHOLE);
    assert_eq!(m.saved_to(), Some(format!("Saved to {}.", p2.display())));
    // A change clears the card, and the saved state with it.
    let a = m.people()[0];
    m.set_person_name(a, "Alicia");
    assert!(m.minted().is_none());
    assert_eq!(m.save_label(), "Save as text file…");
    // (a) A consent the card was minted under, unticked after a save: disabled with today's
    // reason, and the saved label stays.
    let (m, ..) = m15d();
    let (mut m, _) = minted_cards(m);
    let c = Consent::SameSeed;
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply_at(NOW, 324_700, u64::from(TIP_TIME)),
    );
    let mut core = sc.clone();
    big(|| m.tick_consent(c, &mut node, &mut core, &FixedClock(NOW), &RealApi)).unwrap();
    assert!(m.minted().is_some(), "{:?}", m.job_text());
    let p3 = home.join("three.txt");
    assert_eq!(m.save(&p3, false), SaveResult::Saved);
    m.untick_consent(c);
    assert!(m.save_gate().reason.is_some());
    assert_eq!(m.save(&home.join("four.txt"), false), SaveResult::Waits);
    assert_eq!(m.save_label(), SAVED_WHOLE);
    // The plane has one flow (RW-1): the Preset entry shows the saved label too.
    let mut p = CreateModel::new();
    assert!(p.start_toggle_preset("owner-heir").is_ok());
    ready(&mut p);
    mint_now(&mut p, &RealApi);
    assert_eq!(p.save(&home.join("preset.txt"), false), SaveResult::Saved);
    assert_eq!(p.save_label(), SAVED_WHOLE);
}

/// The preset path: Advanced, `3of5-2heirs`, Slot table classic (mr-cli
/// m13a_create_classic_3of5_needs_reorder): the same refusal, the same tick.
#[test]
fn s4_override_preset_3of5_classic_offers_reorder_slot() {
    use refugium_view::create::{Consent, SlotTable};
    let mut m = CreateModel::new();
    m.set_level(Level::Advanced);
    assert!(m.choose_slot_table(SlotTable::Classic));
    assert!(m.start_toggle_preset("3of5-2heirs").is_ok());
    fill_keys(&mut m);
    m.set_sibling_tick(true);
    let (mut node, sc) = connected(324_700);
    press(
        &mut m,
        &mut node,
        &sc,
        &RealApi,
        NOW,
        324_700,
        u64::from(TIP_TIME),
    );
    let lines = s4_override_panel(&m);
    eprintln!("PANEL {lines:#?}");
    assert!(
        lines
            .iter()
            .any(|l| l.contains("the order of paths changes")),
        "{lines:?}"
    );
    assert!(
        lines.iter().any(|l| l == "override: --reorder-slot"),
        "{lines:?}"
    );
    assert_eq!(
        s4_override_offers(&m, &node),
        [Consent::ReorderSlot],
        "reorder tick"
    );
    s4_override_tick(&mut m, Consent::ReorderSlot, &mut node, &sc, &RealApi);
    assert!(m.minted().is_some(), "{:?}", s4_override_panel(&m));
}

#[test]
fn named_preset_set_keeps_taproot_heirs_and_key_assignments() {
    let mut m = CreateModel::new();
    m.set_level(Level::Advanced);
    // Create offers no -tr preset (Brian 2026-12-24): a draft brings the two.
    assert!(m.choose_preset("3of5-2heirs"));
    assert!(m.toggle_extra_preset("2of3-heir"));
    let m = taproot::as_taproot(&m, "3of5-2heirs");
    let mut m = taproot::as_taproot(&m, "2of3-heir");
    assert!(m.toggle_extra_preset("2of3-heir"));
    assert_eq!(m.seat_count(), 7);
    let mut guided = m.clone();
    guided.set_level(Level::Guided);
    // The plane keeps every added refuge across the level switch, so the first one in the catalog is
    // "2of3-heir" (the Template swapped each taproot preset for its plain twin).
    assert_eq!(guided.preset(), Some("2of3-heir"));
    assert!(guided.includes_extra_preset("2of3-heir"));
    // Create mints no card of this Shape now; the card of such a set is read in
    // `create/taproot_tests.rs`.
}

// ---- rw#241 review fold (s2 I1 to I5): the rules of a combined preset set ----------------------

/// `owner-heir` with `2of3-heir`: five seats (solo owner, heir, quorum keys 1 to 3), each
/// seat's kit letter and word chosen so `ready` fills every key.
fn rw241_two_presets() -> CreateModel {
    let mut m = CreateModel::new();
    assert!(m.choose_preset("owner-heir"));
    assert!(m.toggle_extra_preset("2of3-heir"));
    assert_eq!(m.seat_count(), 5);
    // The plane gives every seat its seed by first use (SH-1a): no letter is chosen.
    m
}

/// The seat letters of `m`, in seat order.
fn rw241_letters(m: &CreateModel) -> Vec<Option<char>> {
    (0..m.seat_count()).map(|s| m.seat_letter(s)).collect()
}

#[test]
fn rw241_s2_i1_seat_letters_stay_with_their_signer_across_add_and_remove() {
    // Adding a preset keeps each old seat's seed; a new seat gets a seed of its own, by first use
    // (SH-1a), never an old seat's seed.
    let mut m = CreateModel::new();
    assert!(m.choose_preset("owner-heir"));
    let old = rw241_letters(&m);
    assert_eq!(old.len(), 2);
    assert!(old.iter().all(Option::is_some));
    assert!(m.toggle_extra_preset("2of3-heir"));
    let added = rw241_letters(&m);
    assert_eq!(added.len(), 5);
    assert_eq!(added[..2], old[..], "old seats keep their seeds");
    let mut all: Vec<char> = added.iter().map(|l| l.expect("a seed")).collect();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), 5, "new seats hold seeds of their own: {added:?}");
    // Removing it again keeps the two old seats' seeds.
    assert!(m.toggle_extra_preset("2of3-heir"));
    assert_eq!(rw241_letters(&m), old);

    // Removing a preset in the middle moves later seats down: each keeps its own seed.
    let mut m = CreateModel::new();
    assert!(m.choose_preset("2of3-heir"));
    assert!(m.toggle_extra_preset("owner-heir"));
    assert!(m.toggle_extra_preset("3of5-2heirs"));
    // Seats: quorum 1 to 3, heir, solo owner, quorum 4, quorum 5, heir after the deposit wait.
    assert_eq!(m.seat_count(), 8);
    let before: Vec<char> = rw241_letters(&m).into_iter().flatten().collect();
    assert_eq!(before.len(), 8);
    assert!(m.toggle_extra_preset("owner-heir"));
    assert_eq!(m.seat_count(), 7);
    let after: Vec<char> = rw241_letters(&m).into_iter().flatten().collect();
    assert_eq!(after.len(), 7);
    let gone: Vec<&char> = before.iter().filter(|l| !after.contains(l)).collect();
    assert_eq!(
        gone.len(),
        1,
        "only the solo owner's seed is gone: {before:?} -> {after:?}"
    );
    assert!(
        after.iter().all(|l| before.contains(l)),
        "every other seat keeps its own seed: {before:?} -> {after:?}"
    );
}

#[test]
fn rw241_s2_i2_keys_are_cleared_when_the_set_changes() {
    // The plane keeps each key record with its seed (SH-1a): a change of the set clears no key
    // (the Template cleared them all), and a new seat starts with none.
    let mut m = rw241_two_presets();
    fill_keys(&mut m);
    assert_eq!(filled(&m), [true; 5]);
    assert_eq!(m.cleared_notice(), None);
    // Removing a preset keeps the keys of the seats that stay.
    assert!(m.toggle_extra_preset("2of3-heir"));
    assert_eq!(filled(&m), [true; 2]);
    assert_eq!(m.cleared_notice(), None);
    // Adding one gives the new seats empty keys and keeps the old ones.
    assert!(m.toggle_extra_preset("2of3-heir"));
    assert_eq!(filled(&m), [true, true, false, false, false]);
    assert_eq!(m.cleared_notice(), None);
}

/// The draft of `m` with `edit` applied, loaded into a fresh model: whether it loads.
fn rw241_loads(m: &CreateModel, edit: impl FnOnce(&mut Value)) -> bool {
    let mut v: Value = serde_json::from_slice(&m.to_draft()).unwrap();
    edit(&mut v);
    CreateModel::new().from_draft(&serde_json::to_vec(&v).unwrap())
}

#[test]
fn rw241_s2_i3_a_combined_draft_load_refuses_each_inconsistency() {
    let m = rw241_two_presets();
    let d: Value = serde_json::from_slice(&m.to_draft()).unwrap();
    assert_eq!(d["schema"], 6, "{d}");
    assert!(rw241_loads(&m, |_| {}), "the unedited draft loads");
    // A Shape draft has no preset entry (SH-1a): the Template's preset fields refuse.
    assert!(!rw241_loads(&m, |v| {
        v["extra_presets"] = json!(["2of3-heir"]);
    }));
    assert!(!rw241_loads(&m, |v| {
        v["extra_presets"] = json!([]);
    }));
    assert!(!rw241_loads(&m, |v| {
        v["preset"] = json!("owner-heir");
    }));
    assert!(!rw241_loads(&m, |v| {
        v["sitting_preset"] = json!("owner-heir");
    }));
    // An entry, level or slot table the model does not have.
    assert!(!rw241_loads(&m, |v| {
        v["entry"] = json!("preset");
    }));
    assert!(!rw241_loads(&m, |v| {
        v["level"] = json!("expert");
    }));
    assert!(!rw241_loads(&m, |v| {
        v["slot"] = json!("odd");
    }));
    // The network and the schema range are checked as before.
    assert!(!rw241_loads(&m, |v| {
        v["network"] = json!("main");
    }));
    assert!(!rw241_loads(&m, |v| {
        v["schema"] = json!(4);
    }));
    // A key record that is not text.
    assert!(!rw241_loads(&m, |v| {
        v["keys"] = json!([1]);
    }));
}

/// The shapes file of `req`, read and removed.
fn rw241_shapes_text(req: &CreateRequest) -> String {
    let path = req.shapes.as_ref().expect("a combined set writes shapes");
    let text = std::fs::read_to_string(path).unwrap();
    let _ = std::fs::remove_file(path);
    text
}

#[test]
fn rw241_s2_i5_a_combined_request_carries_shapes_and_no_single_preset_fields() {
    let mut m = rw241_two_presets();
    let req = m.mint_request(G4_TIP);
    assert_eq!(req.template_preset, None);
    assert_eq!(req.preset, None);
    let text = rw241_shapes_text(&req);
    assert_eq!(text.matches("slots none").count(), 2, "{text}");
    // Back to one preset: the single-preset fields return and no shapes file is written.
    // The plane always sends its refuges as a shapes file, even for one refuge (RW-1).
    assert!(m.toggle_extra_preset("2of3-heir"));
    let req = m.mint_request(G4_TIP);
    assert_eq!(req.template_preset, None);
    assert_eq!(req.preset, None);
    let text = rw241_shapes_text(&req);
    assert_eq!(text.matches("slots none").count(), 1, "{text}");
}

#[test]
fn rw241_s2_i5_a_combined_request_carries_the_chosen_slot_table() {
    let mut m = CreateModel::new();
    m.set_level(Level::Advanced);
    assert!(m.choose_slot_table(refugium_view::create::SlotTable::Classic));
    assert!(m.choose_preset("owner-heir"));
    assert!(m.toggle_extra_preset("2of3-heir"));
    let text = rw241_shapes_text(&m.mint_request(G4_TIP));
    assert_eq!(text.matches("slots classic").count(), 2, "{text}");
    assert!(!text.contains("slots none"), "{text}");
}

/// Its own process (nextest): the temporary folder cannot be written.
#[test]
fn rw241_s2_i5_a_combined_mint_is_refused_when_the_shapes_file_cannot_be_written() {
    const TEXT: &str = "Refugium Wallet could not write its working file in this computer's temporary folder, so mr was not asked and nothing was minted. Free some space there, or make it writable, then try again.";
    let mut m = rw241_two_presets();
    ready(&mut m);
    refugium_view::create::set_memory_files(false);
    let (mut node, sc) = connected(324_700);
    // SAFETY: nextest runs each test in its own process, and nothing else runs here.
    unsafe {
        std::env::set_var("TMPDIR", "/nonexistent/rw241-unwritable-tmp");
        std::env::set_var("TMP", "/nonexistent/rw241-unwritable-tmp");
        std::env::set_var("TEMP", "/nonexistent/rw241-unwritable-tmp");
    }
    let api = Rec::with(Fake::Card);
    press(
        &mut m,
        &mut node,
        &sc,
        &api,
        NOW,
        324_700,
        u64::from(TIP_TIME),
    );
    assert_eq!(api.calls(), 0, "mr was not asked");
    assert_eq!(m.job_text(), Some(TEXT));
    assert!(m.minted().is_none());
}

#[test]
fn rw241_s2_i6_a_combined_draft_load_refuses_a_forged_sitting_block() {
    // rw#240's resume checks run on a combined draft too: a preset entry has no sitting, so a
    // hand-back or a half-written export in its draft is refused (the whole draft).
    let m = rw241_two_presets();
    let d: Value = serde_json::from_slice(&m.to_draft()).unwrap();
    assert_eq!(d["sitting"]["exported_to"], Value::Null, "{d}");
    assert!(rw241_loads(&m, |_| {}));
    assert!(!rw241_loads(&m, |v| {
        v["sitting"]["exported_to"] = json!("/somewhere/plan.txt");
    }));
    assert!(!rw241_loads(&m, |v| {
        v["sitting"]["handback"] = json!("not a hand-back");
    }));
    assert!(!rw241_loads(&m, |v| {
        v["sitting"]["plan"] = json!("not a plan");
        v["sitting"]["exported_to"] = json!("/somewhere/plan.txt");
    }));
}

#[test]
fn walkthrough_catalog_edits_preserve_wallet_terms_and_drafts() {
    for (name, original, _) in mr_codec::app::create::TEMPLATE_PRESETS {
        let mut model = CreateModel::new();
        model.set_level(Level::Advanced);
        // Create offers no -tr preset (Brian 2026-12-24): a draft brings one.
        let wsh = name.strip_suffix("-tr");
        assert!(model.select_preset_for_sitting(wsh.unwrap_or(name)));
        if let Some(wsh) = wsh {
            model = taproot::as_taproot(&model, wsh);
        }
        assert!(model.open_step(2));
        let refuge = model.refuges()[0];
        let paths = model.paths(refuge);
        let baseline = model.shapes_text(G4_TIP);
        assert_eq!(model.template_text(refuge, G4_TIP), original);
        for &path in &paths {
            model.open_editor(path);
            assert_eq!(model.editor_open(), Some(path));
            model.close_editor();
            assert_eq!(model.shapes_text(G4_TIP), baseline);
        }

        let heir = *paths.last().unwrap();
        assert!(model.set_catalog_field(heir, "1250000").is_err());
        model.open_editor(heir);
        for invalid in ["", "-1", "0", "500000000", "2048-02-30"] {
            assert!(model.set_catalog_field(heir, invalid).is_err());
            assert_eq!(model.shapes_text(G4_TIP), baseline);
        }
        model.set_catalog_field(heir, "1250000").unwrap();
        let mut expected = original.replace("after(1260000)", "after(1250000)");
        assert_eq!(model.template_text(refuge, G4_TIP), expected);
        let later = Tip {
            blocks: G4_TIP.blocks + 2500,
            ..G4_TIP
        };
        assert_eq!(model.template_text(refuge, later), expected);
        assert!(
            model
                .shapes_text(later)
                .starts_with(&format!("template {expected}\n"))
        );
        model.open_editor(paths[0]);
        if name.starts_with("owner-heir") {
            assert!(model.set_catalog_field(paths[0], "65536").is_err());
            model.set_catalog_field(paths[0], "1234").unwrap();
            expected = if name.ends_with("-tr") {
                expected.replacen("{pk(@0),", "{and_v(v:pk(@0),older(1234)),", 1)
            } else {
                expected.replacen("or_d(pk(@0),", "or_i(and_v(v:pk(@0),older(1234)),", 1)
            };
        } else {
            assert!(model.set_catalog_field(paths[0], "0").is_err());
            assert!(model.set_catalog_field(paths[0], "6").is_err());
            model.set_catalog_field(paths[0], "1").unwrap();
            expected = expected
                .replace("thresh(2,", "thresh(1,")
                .replace("thresh(3,", "thresh(1,");
            if name.starts_with("3of5") {
                model.open_editor(paths[1]);
                assert!(model.set_catalog_field(paths[1], "0").is_err());
                assert!(model.set_catalog_field(paths[1], "65536").is_err());
                model.set_catalog_field(paths[1], "65534").unwrap();
                expected = expected.replace("older(65535)", "older(65534)");
            }
        }
        assert_eq!(model.template_text(refuge, G4_TIP), expected, "{name}");
        let draft = model.to_draft();
        let mut saved = CreateModel::new();
        assert!(saved.from_draft(&draft));
        assert_eq!(saved.shapes_text(G4_TIP), model.shapes_text(G4_TIP));
        assert_eq!(saved.template_text(refuge, G4_TIP), expected);
        let mut invalid: Value = serde_json::from_slice(&draft).unwrap();
        invalid["plane"]["refuges"][0]["catalog_terms"][0] = json!(100_000);
        assert!(!saved.from_draft(&serde_json::to_vec(&invalid).unwrap()));
        assert_eq!(saved.template_text(refuge, G4_TIP), expected);
        // A -tr card is not minted now (Brian 2026-12-24).
        if name == "owner-heir" {
            let second = saved.seat_seeds()[1];
            assert!(saved.set_seed_letter(second, 'F'));
            ready(&mut saved);
            saved.set_locked_tick(refuge, true);
            mint_now(&mut saved, &RealApi);
            assert!(
                saved.minted().is_some(),
                "{name}: {:?}",
                saved.mint_shown().map(|s| s.panel().copy_all())
            );
        }
    }
}

/// Brian 2026-12-24: an approval that names a taproot preset (one made before the presets
/// were greyed) gives no sitting and no wallet.
#[test]
fn taproot_approval_refused_with_the_reason() {
    use refugium_view::create::sitting::ExportOutcome;
    let mut model = CreateModel::new();
    model.set_now(NOW);
    assert!(model.select_preset_for_sitting("owner-heir"));
    assert!(model.open_step(2));
    let directory = tempfile::tempdir().unwrap();
    model.choose_sitting_folder(directory.path().to_path_buf());
    let node = Node::new(Network::signet(), resolve());
    assert!(matches!(
        model.export_plan(&node, &RealApi),
        ExportOutcome::Written(_)
    ));
    let approval = model.preview_offline_sitting(G4_TIP).unwrap();
    assert_eq!(
        CreateModel::offline_request(&approval, None).unwrap(),
        "ready"
    );
    let mut a = approval;
    a["configuration"]["plane"]["refuges"][0]["catalog"] = "owner-heir-tr".into();
    assert_eq!(
        CreateModel::offline_request(&a, None).unwrap_err(),
        "Not in this version: no signing device has been tried with a taproot wallet yet."
    );
}

#[test]
fn walkthrough_catalog_edit_keeps_the_offline_approval_and_refuses_a_new_one() {
    use refugium_view::create::sitting::ExportOutcome;
    let mut model = CreateModel::new();
    model.set_now(NOW);
    assert!(model.select_preset_for_sitting("owner-heir"));
    assert!(model.open_step(2));
    let directory = tempfile::tempdir().unwrap();
    model.choose_sitting_folder(directory.path().to_path_buf());
    let node = Node::new(Network::signet(), resolve());
    assert!(matches!(
        model.export_plan(&node, &RealApi),
        ExportOutcome::Written(_)
    ));
    let old = model.preview_offline_sitting(G4_TIP).unwrap();
    model.accept_offline_preview(&old).unwrap();
    assert!(model.retained_offline_approval().is_some());
    let heir = model.paths(model.refuges()[0])[1];
    model.open_editor(heir);
    model.set_catalog_field(heir, "1250000").unwrap();
    // Brian 12-06: the edit does not drop the approval (a sitting may already have made backups);
    // its result is refused at import until the edit is undone.
    assert_eq!(model.retained_offline_approval(), Some(&old));
    // A changed wallet is not approved by pressing Next again.
    assert!(model.accept_offline_preview(&old).is_err());
    assert!(model.preview_offline_sitting(G4_TIP).is_err());
    assert_eq!(model.retained_offline_approval(), Some(&old));
}

/// Brian 12-06: an heir path spendable at (or before) the wallet's tip is never made quietly.
/// A preset's editable "Earliest spending block at Origin" at or below the tip is refused,
/// as a custom path's Not before is.
#[test]
fn catalog_heir_deadline_at_or_below_the_tip_is_refused() {
    for value in ["1", "324700"] {
        let mut model = CreateModel::new();
        model.set_level(Level::Advanced);
        assert!(model.select_preset_for_sitting("owner-heir"));
        assert!(model.open_step(2));
        let refuge = model.refuges()[0];
        let heir = *model.paths(refuge).last().unwrap();
        model.open_editor(heir);
        let set = model.set_catalog_field(heir, value);
        model.close_editor();
        if set.is_ok() {
            let second = model.seat_seeds()[1];
            assert!(model.set_seed_letter(second, 'F'));
            ready(&mut model);
            mint_now(&mut model, &RealApi);
            assert!(
                model.minted().is_none(),
                "after({value}) at tip 324700 minted: {}",
                model.template_text(refuge, G4_TIP)
            );
            let shown = model.job_text().map(str::to_owned);
            assert!(
                shown
                    .as_deref()
                    .is_some_and(|t| t.contains("current block 324700")),
                "{value}: {shown:?}"
            );
        }
    }
}

/// Brian 12-06: past the custom-path refusals, a deadline less than 144 blocks past the tip
/// mints with a LOUD warning; 144 or more, and the default, carry none.
#[test]
fn catalog_heir_deadline_within_144_blocks_of_the_tip_warns() {
    let warned = |value: &str| {
        let mut model = CreateModel::new();
        model.set_level(Level::Advanced);
        assert!(model.select_preset_for_sitting("owner-heir"));
        assert!(model.open_step(2));
        let refuge = model.refuges()[0];
        let heir = *model.paths(refuge).last().unwrap();
        model.open_editor(heir);
        model.set_catalog_field(heir, value).unwrap();
        model.close_editor();
        let second = model.seat_seeds()[1];
        assert!(model.set_seed_letter(second, 'F'));
        ready(&mut model);
        mint_now(&mut model, &RealApi);
        let minted = model.minted().unwrap_or_else(|| {
            panic!(
                "after({value}) refused: {:?}",
                model.mint_shown().map(|s| s.panel().copy_all())
            )
        });
        minted
            .warnings
            .iter()
            .filter(|w| w.text.contains("blocks after the current block"))
            .map(|w| w.text.clone())
            .collect::<Vec<_>>()
    };
    let ten = warned("324710");
    assert_eq!(ten.len(), 1, "{ten:?}");
    assert!(ten[0].starts_with("warning: "), "{ten:?}");
    assert!(
        ten[0].contains("324710") && ten[0].contains("324700"),
        "{ten:?}"
    );
    assert_eq!(warned("324843").len(), 1);
    assert!(warned("324844").is_empty());
    assert!(warned("1260000").is_empty());
}

/// The same refusal stands at the offline approval, before any seed is made.
#[test]
fn catalog_heir_deadline_at_the_tip_is_refused_at_the_offline_approval() {
    use refugium_view::create::sitting::ExportOutcome;
    let mut model = CreateModel::new();
    model.set_now(NOW);
    model.set_level(Level::Advanced);
    assert!(model.select_preset_for_sitting("owner-heir"));
    assert!(model.open_step(2));
    let heir = model.paths(model.refuges()[0])[1];
    model.open_editor(heir);
    model.set_catalog_field(heir, "324700").unwrap();
    model.close_editor();
    let directory = tempfile::tempdir().unwrap();
    model.choose_sitting_folder(directory.path().to_path_buf());
    let node = Node::new(Network::signet(), resolve());
    assert!(matches!(
        model.export_plan(&node, &RealApi),
        ExportOutcome::Written(_)
    ));
    let err = model.preview_offline_sitting(G4_TIP).unwrap_err();
    assert!(err.contains("current block 324700"), "{err}");
}

#[test]
fn walkthrough_catalog_edit_keeps_remapped_seats_in_combined_wallet() {
    let mut model = CreateModel::new();
    model.set_level(Level::Advanced);
    assert!(model.select_preset_for_sitting("2of3-heir"));
    assert!(model.toggle_extra_preset("owner-heir"));
    let mut model = taproot::as_taproot(&model, "2of3-heir");
    assert!(model.open_step(2));
    let refuges = model.refuges();
    assert_eq!(refuges.len(), 2);
    let quorum = model.template_text(refuges[0], G4_TIP);
    let owner_original = model.template_text(refuges[1], G4_TIP);
    assert_eq!(
        owner_original,
        "wsh(or_d(pk(@4),and_v(v:pkh(@3),after(1260000))))"
    );
    let heir = model.paths(refuges[1])[1];
    model.open_editor(heir);
    model.set_catalog_field(heir, "1300100").unwrap();
    assert_eq!(model.template_text(refuges[0], G4_TIP), quorum);
    assert_eq!(
        model.template_text(refuges[1], G4_TIP),
        owner_original.replace("1260000", "1300100")
    );
}

#[test]
fn offline_replacement_notice_names_a_preset_lock() {
    use refugium_view::create::sitting::ExportOutcome;
    let mut model = CreateModel::new();
    model.set_now(NOW);
    model.set_level(Level::Advanced);
    assert!(model.select_preset_for_sitting("owner-heir"));
    assert!(model.open_step(2));
    let directory = tempfile::tempdir().unwrap();
    model.choose_sitting_folder(directory.path().to_path_buf());
    let node = Node::new(Network::signet(), resolve());
    assert!(matches!(
        model.export_plan(&node, &RealApi),
        ExportOutcome::Written(_)
    ));
    let old = model.preview_offline_sitting(G4_TIP).unwrap();
    model.accept_offline_preview(&old).unwrap();
    assert!(
        old["policy"]
            .as_str()
            .unwrap()
            .starts_with("preset owner-heir")
    );
    model.discard_offline_approval().unwrap();
    let heir = model.paths(model.refuges()[0])[1];
    model.open_editor(heir);
    model.set_catalog_field(heir, "1300100").unwrap();
    model.close_editor();
    let _ = model.export_plan(&node, &RealApi);
    let new = model.preview_offline_sitting(G4_TIP).unwrap();
    let n = model.offline_replacement_notice(&new).unwrap();
    assert!(
        n.contains("1,260,000") || n.contains("1260000"),
        "notice never names the old lock 1260000: {n}"
    );
}

#[test]
fn s2_bmo_rail_gates_pages_and_bar() {
    let preset = CreateModel::new();
    let mut m = CreateModel::new();
    assert!(m.choose_build_my_own());
    let status = |m: &CreateModel, n: usize| m.rail()[n - 1].status;
    // Intros of steps 1 and 4 are today's steps 1 and 3.
    assert_eq!(m.page_intro(1), preset.page_intro(1));
    assert_eq!(m.page_intro(4), preset.page_intro(4));
    assert!(!m.page_intro(1).is_empty() && !m.page_intro(4).is_empty());
    // A fresh setup: no people gate, no step 3 to 6.
    let node = connected(324_700).0;
    let people_ok = m.people_gate().enabled;
    assert_eq!(status(&m, 2) == RailStatus::Done, people_ok);
    // Name the Creator and add a refuge with a path: the gates pass.
    let (mut m, a) = alice_only();
    assert!(m.people_gate().enabled);
    assert_eq!(status(&m, 2), RailStatus::Done);
    assert!(m.step_open(3) && !m.step_open(4) && !m.step_open(5) && !m.step_open(6));
    assert_eq!(status(&m, 3), RailStatus::None, "no refuge yet");
    assert_eq!(status(&m, 4), RailStatus::None);
    assert_eq!(status(&m, 5), RailStatus::None);
    let e = m.add_refuge(Band::Everyday).unwrap();
    assert!(!m.refuges_gate().enabled);
    assert_eq!(status(&m, 3), RailStatus::None);
    assert!(!m.step_open(4) && !m.step_open(5));
    // The bar at step 3 with the refuges gate failing.
    assert!(m.open_step(3));
    let bar = m.action_bar(&node);
    let p = bar.primary.unwrap();
    assert_eq!(p.label, "Continue to Seeds");
    assert_eq!(p.opens, Some(4));
    assert!(!p.enabled);
    assert_eq!(bar.reason, m.refuges_gate().reason);
    add_path(&mut m, e, &[a], PathKind::Multisig);
    assert!(m.refuges_gate().enabled);
    assert_eq!(status(&m, 3), RailStatus::Done);
    assert!(m.step_open(4) && !m.step_open(6));
    assert!(m.open_step(4));
    assert_eq!(status(&m, 4), RailStatus::None);
    // Step 4's bar: Back to Refuges; with no record the sitting export is offered.
    let bar = m.action_bar(&node);
    let b = bar.back.unwrap();
    assert_eq!(
        (b.label.as_str(), b.opens, b.enabled),
        ("Back to Refuges", Some(3), true)
    );
    let p = bar.primary.unwrap();
    assert_eq!(
        (p.label.as_str(), p.opens),
        ("Export the plan and start the sitting", None)
    );
    assert!(p.enabled);
    assert_eq!(bar.reason, None);
    assert!(bar.mint_secondary.is_none());
    // Records filled but the other-cards answer not given: still not done.
    fill_keys(&mut m);
    assert_eq!(status(&m, 4), RailStatus::None);
    m.set_sibling_tick(true);
    assert_eq!(status(&m, 4), RailStatus::Done);
    // Step 5 before Mint.
    assert!(m.open_step(5));
    assert_eq!(status(&m, 5), RailStatus::None);
    let bar = m.action_bar(&node);
    let b = bar.back.unwrap();
    assert_eq!(
        (b.label.as_str(), b.opens, b.enabled),
        ("Back to Seeds", Some(4), true)
    );
    let p = bar.primary.unwrap();
    assert_eq!((p.label.as_str(), p.opens), ("Mint", None));
    assert!(bar.mint_secondary.is_none());
    // Minted.
    mint_now(&mut m, &Rec::with(Fake::Card));
    assert!(m.minted().is_some());
    assert_eq!(status(&m, 5), RailStatus::Done);
    assert!(m.step_open(6));
    assert_eq!(status(&m, 6), RailStatus::None);
    let bar = m.action_bar(&node);
    let p = bar.primary.unwrap();
    assert_eq!((p.label.as_str(), p.opens), ("Continue to Open", Some(6)));
    assert!(p.enabled);
    assert_eq!(bar.mint_secondary.unwrap().label, "Minted");
    // Step 6: Back goes to step 5.
    assert!(m.open_step(6));
    assert_eq!(m.current_step(), 6);
    let bar = m.action_bar(&node);
    let b = bar.back.unwrap();
    assert_eq!(
        (b.label.as_str(), b.opens, b.enabled),
        ("Back to Sitting", Some(5), true)
    );
    assert_eq!(bar.primary.unwrap().label, "Open your Refugium");
    assert!(bar.mint_secondary.is_none());
    // A change clears the card: step 5 needs attention until the next Mint, 6 closes.
    assert!(m.open_step(5));
    m.set_person_name(a, "Alicia");
    assert!(m.minted().is_none());
    assert_eq!(status(&m, 5), RailStatus::Attention);
    assert!(!m.step_open(6));
}

#[test]
fn named_preset_set_round_trips_and_mints_both_policies() {
    let mut m = CreateModel::new();
    assert!(m.choose_preset("owner-heir"));
    assert!(m.toggle_extra_preset("2of3-heir"));
    assert_eq!(m.seat_count(), 5);
    // The plane gives every seat its seed by first use (SH-1a): no letter is chosen.
    assert!(m.people_gate().enabled, "{:?}", m.people_gate().reason);
    let mut loaded = CreateModel::new();
    assert!(loaded.from_draft(&m.to_draft()));
    assert!(loaded.includes_extra_preset("2of3-heir"));
    let shapes_of = |m: &CreateModel| {
        let req = m.mint_request(G4_TIP);
        let path = req.shapes.as_ref().unwrap();
        let shapes = std::fs::read_to_string(path).unwrap();
        let _ = std::fs::remove_file(path);
        shapes
    };
    let shapes = shapes_of(&loaded);
    assert_eq!(
        shapes,
        shapes_of(&m),
        "the loaded set mints the saved shapes"
    );
    assert!(shapes.contains("thresh(2,pk(@2),s:pk(@3),s:pk(@4)),and_v(v:pkh(@1),after(1260000))"));
    // A fresh load must accept all five test records before any other edit.
    let mut pristine = CreateModel::new();
    assert!(pristine.from_draft(&m.to_draft()));
    assert_eq!(pristine.seat_count(), 5);
    fill_keys(&mut pristine);
    assert_eq!(pristine.keys_values().len(), 5);
    // Keep the rename-before-Mint path as a separate control.
    let first = loaded.people()[0];
    loaded.set_person_name(first, "Loaded");
    ready(&mut loaded);
    mint_now(&mut loaded, &RealApi);
    let minted = loaded.minted().unwrap_or_else(|| {
        panic!(
            "mint refused: {:?}",
            loaded.mint_shown().map(|s| s.panel().copy_all())
        )
    });
    let output = minted.panel.copy_all();
    // mr prints the plane's refuges as shapes, and names the catalog preset a shape follows.
    assert!(output.contains("template preset owner-heir"), "{output}");
    assert!(output.contains("shape 0 (id "), "{output}");
    assert!(output.contains("shape 1 (id "), "{output}");
    assert!(m.toggle_extra_preset("2of3-heir"));
    assert_eq!(m.seat_count(), 2);
    assert_eq!(m.mint_request(G4_TIP).template_preset, None);
}

#[test]
fn shared_preset_sitting_mints_mixed_policies_with_the_same_named_holders() {
    let mut m = CreateModel::new();
    m.set_level(Level::Advanced);
    assert!(m.select_preset_for_sitting("owner-heir"));
    assert!(m.toggle_extra_preset("2of3-heir"));
    assert!(m.open_step(2));
    ready(&mut m);
    mint_now(&mut m, &RealApi);
    let minted = m.minted().unwrap_or_else(|| {
        panic!(
            "refused: {:?}",
            m.mint_shown().map(|s| s.panel().copy_all())
        )
    });
    let printed = minted.panel.copy_all();
    assert!(printed.contains("template preset owner-heir"), "{printed}");
    assert!(
        printed.contains("shape 0 (id ") && printed.contains("shape 1 (id "),
        "{printed}"
    );
    // The same named holders fill both policies: the heir-and-owner refuge's 2 seats and the
    // 2-of-3's 3 seats make 5 seats of one Refugium.
    assert_eq!(m.seat_count(), 5);
}

#[path = "support/port_compat.rs"]
mod port_compat;
use port_compat::PortCompat as _;

fn live(height: i64) -> Dating {
    Dating::Live(mr_codec::eval::Tip {
        height,
        time: 1_790_985_704,
    })
}

fn preset_model(name: &str) -> CreateModel {
    // Create offers no -tr preset (Brian 2026-12-24): a draft brings one.
    if let Some(wsh) = name.strip_suffix("-tr") {
        return taproot::as_taproot(&preset_model(wsh), wsh);
    }
    let mut m = CreateModel::new();
    m.set_now(NOW);
    m.set_level(Level::Advanced);
    assert!(m.select_preset_for_sitting(name));
    m
}

fn deadline(m: &CreateModel, r: RefugeId) -> u32 {
    m.catalog_field(*m.paths(r).last().unwrap()).unwrap().1
}

#[test]
fn pqp_w1_far_note_texts() {
    let m = preset_model("owner-heir");
    let refuge = m.refuges()[0];
    assert!(m.refuge_is_preset(refuge));
    let heir = *m.paths(refuge).last().unwrap();
    assert_eq!(
        m.path_date_note(heir),
        None,
        "no second question on a preset"
    );
    let n = m.start_date_note(live(324_700)).unwrap();
    assert_eq!(
        n.text,
        [
            "The heir's date is far away: block 1,260,000, estimated between 2043-08-25 and \
             2045-06-04. Until then that heir cannot move the coins, even if Bitcoin by then \
             needs a new kind of address.",
            "A nearer date is block 471,600, estimated between 2029-05-29 and 2029-09-08. Then \
             open the wallet once a year and choose Move forward: it moves the coins and sets \
             the heir's date about a year later, with the same keys and backups. Each move costs \
             a network fee. If you stop, the heir can spend each coin from that coin's own date. \
             Coins received later can have an earlier date than coins you moved: Receive shows it.",
        ]
    );
    assert_eq!(n.take, "Use block 471,600");
    assert_eq!(n.keep, "Keep block 1,260,000");
    assert_eq!(m.start_date_note(Dating::Unknown), None);
    for (tip, near) in [
        (324_700, Some("Use block 471,600")),
        (981_123, Some("Use block 1,102,320")),
        (1_020_927, Some("Use block 1,154,880")),
        (1_020_928, None),
    ] {
        assert_eq!(
            m.start_date_note(live(tip)).map(|n| n.take).as_deref(),
            near,
            "{tip}"
        );
    }
}

#[test]
fn pqp_w2_take_and_keep() {
    for name in [
        "owner-heir",
        "2of3-heir",
        "3of5-2heirs",
        "owner-heir-tr",
        "2of3-heir-tr",
        "3of5-2heirs-tr",
    ] {
        let mut m = preset_model(name);
        let r = m.refuges()[0];
        assert_eq!(m.start_date_line(r, live(324_700)), None);
        m.answer_start_date(live(324_700), true);
        assert_eq!(deadline(&m, r), 471_600, "{name}");
        assert_eq!(
            m.start_date_line(r, live(324_700)).as_deref(),
            Some("Heir from block 471,600, estimated between 2029-05-29 and 2029-09-08")
        );
        assert_eq!(m.start_date_note(live(324_700)), None);
        // Saved and opened again: the same date, no second question.
        let mut n = CreateModel::new();
        assert!(n.from_draft(&m.to_draft()));
        assert_eq!(deadline(&n, n.refuges()[0]), 471_600);
        assert_eq!(n.start_date_note(live(324_700)), None);
    }
    let mut m = preset_model("owner-heir");
    m.answer_start_date(live(324_700), true);
    m.start_toggle_preset("2of3-heir").unwrap();
    assert_eq!(deadline(&m, m.refuges()[1]), 471_600);
    assert_eq!(m.start_date_note(live(324_700)), None);
    // Editing the date is an answer, also when the edit ends far away.
    let mut m = preset_model("owner-heir");
    let heir = m.paths(m.refuges()[0])[1];
    m.open_editor(heir);
    m.set_catalog_field(heir, "1260001").unwrap();
    m.close_editor();
    assert_eq!(m.start_date_note(live(324_700)), None);
    let mut m = preset_model("owner-heir");
    m.answer_start_date(live(324_700), false);
    let mut n = CreateModel::new();
    assert!(n.from_draft(&m.to_draft()));
    n.start_toggle_preset("2of3-heir").unwrap();
    assert_eq!(deadline(&n, n.refuges()[1]), 1_260_000);
    assert_eq!(n.start_date_note(live(324_700)), None);
}

/// Step 1's settings that a preset takes when its card is pressed give the same wallet pressed
/// before the card and after it, and the screen shows what the shapes file holds.
#[test]
fn preset_settings_hold_in_either_order() {
    use refugium_view::create::SlotTable;
    type Press = fn(&mut CreateModel);
    fn classic(m: &mut CreateModel) {
        assert!(m.choose_slot_table(SlotTable::Classic));
    }
    fn none_again(m: &mut CreateModel) {
        assert!(m.choose_slot_table(SlotTable::Classic));
        assert!(m.choose_slot_table(SlotTable::None));
    }
    // The heir's date is asked for a preset on the list, so "before" is another preset's answer.
    fn nearer_date(m: &mut CreateModel) {
        let other = m.refuges().is_empty();
        if other {
            m.start_toggle_preset("2of3-heir").unwrap();
        }
        m.answer_start_date(live(324_700), true);
        if other {
            m.start_toggle_preset("2of3-heir").unwrap();
        }
    }
    fn typed_name(m: &mut CreateModel) {
        let first = m.people()[0];
        m.set_person_name(first, "Carol");
    }
    fn guided_and_back(m: &mut CreateModel) {
        m.set_level(Level::Guided);
        m.set_level(Level::Advanced);
    }
    let settings: [(&str, Press); 5] = [
        ("slot table classic", classic),
        ("slot table none again", none_again),
        ("the nearer heir date", nearer_date),
        ("a typed name", typed_name),
        ("Guided and back", guided_and_back),
    ];
    let mut wrong = Vec::new();
    // Every card that can be pressed; the taproot ones only while Create offers them.
    let pressable = |p: &&str| {
        let mut m = CreateModel::new();
        m.set_now(NOW);
        m.set_level(Level::Advanced);
        m.start_toggle_preset(p).is_ok()
    };
    let wsh = ["owner-heir", "2of3-heir", "3of5-2heirs"];
    let tr = ["owner-heir-tr", "2of3-heir-tr", "3of5-2heirs-tr"];
    assert!(wsh.iter().all(pressable));
    for preset in wsh.into_iter().chain(tr.into_iter().filter(pressable)) {
        for (what, press) in settings {
            if what == "the nearer heir date" && preset == "2of3-heir" {
                continue; // It is the other preset; `pqp_w2_take_and_keep` has its row.
            }
            let made = |before: bool| {
                let mut m = CreateModel::new();
                m.set_now(NOW);
                m.set_level(Level::Advanced);
                if before {
                    press(&mut m);
                }
                m.start_toggle_preset(preset).unwrap();
                if !before {
                    press(&mut m);
                }
                let file = m.shapes_text(G4_TIP);
                let line = format!("slots {}\n", m.slot_table().name());
                if !file.contains(&line) {
                    wrong_line(&mut m, preset, what, before, &file)
                } else {
                    (file, None)
                }
            };
            let (first, a) = made(true);
            let (after, b) = made(false);
            wrong.extend(a);
            wrong.extend(b);
            if first != after {
                wrong.push(format!(
                    "{preset}, {what}: setting then card\n{first}card then setting\n{after}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every preset refuge has the slot table the pill shows, whenever each was added and whichever
/// pill was pressed last; a refuge of the holder's own is never changed by it, and the screen
/// says so by name.
#[test]
fn slot_table_pill_shows_what_the_preset_refuges_have() {
    use refugium_view::create::SlotTable::{Classic, None as NoTable};
    let slots = |m: &CreateModel| -> Vec<String> {
        m.shapes_text(G4_TIP)
            .lines()
            .filter(|l| l.starts_with("slots "))
            .map(str::to_owned)
            .collect()
    };
    let mut m = CreateModel::new();
    m.set_now(NOW);
    m.set_level(Level::Advanced);
    // Classic, a card, then none: the refuge follows back.
    assert!(m.choose_slot_table(Classic));
    m.start_toggle_preset("owner-heir").unwrap();
    assert!(m.choose_slot_table(NoTable));
    assert_eq!(
        (m.slot_table(), slots(&m)),
        (NoTable, vec!["slots none".to_owned()])
    );
    // A second card added after the pill has the same table as the first.
    assert!(m.choose_slot_table(Classic));
    m.start_toggle_preset("2of3-heir").unwrap();
    assert_eq!(slots(&m), ["slots classic", "slots classic"]);
    assert_eq!(m.slot_table_note(), None);
    // An own refuge is made without one, and the note names it.
    let own = m.start_build_my_own().unwrap();
    m.set_refuge_name(own, "Savings");
    assert!(m.choose_slot_table(NoTable));
    assert_eq!(m.slot_table_note(), None);
    assert!(m.choose_slot_table(Classic));
    assert!(!m.refuge_classic(own));
    assert_eq!(
        m.slot_table_note().as_deref(),
        Some("The slot table is for the presets. Your own refuge Savings is made with none.")
    );
    // Guided takes it off every refuge.
    m.set_level(Level::Guided);
    m.set_level(Level::Advanced);
    assert_eq!(m.slot_table(), NoTable);
    assert_eq!(slots(&m), ["slots none", "slots none"]);
}

/// A draft saved by a program that let the pill and the refuge differ: the pill shows what the
/// file will hold, a press makes them agree, and one more preset follows what is shown.
#[test]
fn slot_table_of_an_older_draft_shows_what_is_made() {
    use refugium_view::create::SlotTable::{Classic, None as NoTable};
    let mut m = CreateModel::new();
    m.set_now(NOW);
    m.set_level(Level::Advanced);
    assert!(m.choose_slot_table(Classic));
    m.start_toggle_preset("owner-heir").unwrap();
    let r = m.refuges()[0];
    m.set_refuge_classic(r, false);
    let mut n = CreateModel::new();
    n.set_now(NOW);
    assert!(n.from_draft(&m.to_draft()));
    assert_eq!(n.slot_table(), NoTable);
    assert!(n.shapes_text(G4_TIP).contains("\nslots none\n"));
    let mut two = CreateModel::new();
    assert!(two.from_draft(&m.to_draft()));
    two.start_toggle_preset("2of3-heir").unwrap();
    assert_eq!(two.shapes_text(G4_TIP).matches("slots none").count(), 2);
    assert!(n.choose_slot_table(Classic));
    assert_eq!(n.slot_table(), Classic);
    assert!(n.shapes_text(G4_TIP).contains("\nslots classic\n"));
}

/// The screen's slot table against the file's, as one line.
fn wrong_line(
    m: &mut CreateModel,
    preset: &str,
    what: &str,
    before: bool,
    file: &str,
) -> (String, Option<String>) {
    let order = if before {
        "setting then card"
    } else {
        "card then setting"
    };
    let line = format!(
        "{preset}, {what}, {order}: the screen shows {}, the file holds {}",
        m.slot_table().name(),
        file.lines()
            .find(|l| l.starts_with("slots "))
            .unwrap_or("no slots line")
    );
    (file.to_owned(), Some(line))
}

#[test]
fn pqp_w3_own_path_note() {
    let mut w = world();
    let (alice, bob, v) = (w.alice, w.bob, w.vault);
    let m = &mut w.m;
    add_path(m, v, &[alice], PathKind::Multisig);
    let p = add_path(m, v, &[bob], PathKind::SecondaryHeir);
    assert_eq!(m.path_date_note(p), None);
    m.set_field(p, Field::NotBefore, "239072");
    assert_eq!(m.path_date_note(p), None);
    m.set_field(p, Field::NotBefore, "239073");
    m.close_editor();
    let n = m.path_date_note(p).unwrap();
    assert_eq!(
        n.text,
        [
            "Spending path 2 opens far away: 239,073 blocks after Mint. Until then nobody can use \
             it to move the coins, even if Bitcoin by then needs a new kind of address.",
            "You can choose a nearer one: 105,120 blocks after Mint. Then open the wallet once a \
             year and choose Move forward: it moves the coins and sets this date about a year \
             later, with the same keys and backups. Each move costs a network fee. If you stop, \
             the path opens for each coin at that coin's own date. Coins received later can have \
             an earlier date than coins you moved: Receive shows it.",
        ]
    );
    assert_eq!(
        (&*n.take, &*n.keep),
        ("Use 105,120 blocks", "Keep 239,073 blocks")
    );
    m.answer_path_date(p, true);
    assert_eq!(m.field_text(p, Field::NotBefore), "105120");
    m.set_field(p, Field::NotBefore, "300000");
    assert_eq!(m.path_date_note(p), None);
    let q = add_path(m, v, &[bob], PathKind::SecondaryHeir);
    m.set_nb_mode(q, refugium_view::create::menu::path::NbMode::Date);
    m.set_field(q, Field::NotBefore, "2035-01-01");
    m.close_editor();
    let n = m.path_date_note(q).unwrap();
    assert_eq!((&*n.take, &*n.keep), ("Use 2028-10-02", "Keep 2035-01-01"));
    assert!(n.text[1].starts_with("You can choose a nearer one: 2028-10-02 (UTC). "));
    // "Keep" holds for the path, for its copy and in the draft.
    m.answer_path_date(q, false);
    assert_eq!(m.field_text(q, Field::NotBefore), "2035-01-01");
    let c = m
        .add_refuge_as("Copy", StartFrom::Copy(v), Band::Vault)
        .unwrap();
    for x in m.paths(c) {
        assert_eq!(m.path_date_note(x), None);
    }
    let mut n = CreateModel::new();
    assert!(n.from_draft(&m.to_draft()));
    for r in n.refuges() {
        for x in n.paths(r) {
            assert_eq!(n.path_date_note(x), None);
        }
    }
}

#[test]
fn pqp_w4_nobody_can_move() {
    let mut w = world();
    let (alice, bob, v) = (w.alice, w.bob, w.vault);
    let m = &mut w.m;
    let p = add_path(m, v, &[bob], PathKind::SecondaryHeir);
    assert_eq!(m.refuge_warnings(v).len(), 2);
    assert_eq!(
        m.refuge_warnings(v)[1],
        "Nobody can spend from this refuge at first, not even you. The first who can: Bob alone, from 105,120 blocks after Mint, and 65,535 blocks (409 to 501 days) after each deposit. Until then the coins stay where they are, and nobody can make that sooner. To be able to spend at any time, add a spending path with no wait and no Not before. That holds even if Bitcoin by then needs a new kind of address."
    );
    let near = m.refuge_warnings(v)[1]
        .replace("105,120", "105,119")
        .replace(
            " That holds even if Bitcoin by then needs a new kind of address.",
            "",
        );
    m.set_field(p, Field::NotBefore, "105119");
    assert_eq!(m.refuge_warnings(v).len(), 2);
    assert_eq!(m.refuge_warnings(v)[1], near);
    m.set_field(p, Field::NotBefore, "300000");
    m.close_editor();
    assert_eq!(m.refuge_warnings(v).len(), 2);
    assert_eq!(m.path_date_note(p), None, "never both");
    add_path(m, v, &[alice], PathKind::Multisig);
    assert!(m.refuge_warnings(v).is_empty());
    assert!(m.path_date_note(p).is_some());
}

#[test]
fn pqp_w14_warning_e_dates_and_the_first_to_open() {
    use refugium_view::create::menu::path::NbMode;
    let mut w = world();
    let (alice, bob, v) = (w.alice, w.bob, w.vault);
    let m = &mut w.m;
    let p = add_path(m, v, &[bob], PathKind::SecondaryHeir);
    m.set_nb_mode(p, NbMode::Date);
    m.set_field(p, Field::NotBefore, "2035-01-01");
    m.close_editor();
    let has = |m: &CreateModel, s: &str| m.refuge_warnings(v).iter().any(|x| x.contains(s));
    assert!(
        has(
            m,
            "The first who can: Bob alone, from 2035-01-01 (UTC), and 65,535 blocks (409 to 501 days) after each deposit."
        ),
        "{:?}",
        m.refuge_warnings(v)
    );
    let q = add_path(m, v, &[alice], PathKind::Multisig);
    m.set_nb_on(q, true);
    m.set_field(q, Field::NotBefore, "110000");
    m.close_editor();
    assert!(
        has(
            m,
            "The first who can: Bob alone, from 2035-01-01 (UTC), and 65,535 blocks (409 to 501 days) after each deposit; or Alice alone, from 110,000 blocks after Mint, whichever comes first."
        ),
        "{:?}",
        m.refuge_warnings(v)
    );
}

#[test]
fn pqp_w15_no_path_note_while_its_editor_is_open() {
    let mut w = world();
    let (alice, bob, v) = (w.alice, w.bob, w.vault);
    let m = &mut w.m;
    add_path(m, v, &[alice], PathKind::Multisig);
    let p = add_path(m, v, &[bob], PathKind::SecondaryHeir);
    m.set_field(p, Field::NotBefore, "300000");
    m.close_editor();
    assert!(m.path_date_note(p).is_some());
    m.open_editor(p);
    assert_eq!(m.path_date_note(p), None);
}

#[test]
fn pqp_w20_a_dated_path_note_only_when_far() {
    use refugium_view::create::menu::path::NbMode;
    let mut w = world();
    let (alice, bob, v) = (w.alice, w.bob, w.vault);
    let m = &mut w.m;
    add_path(m, v, &[alice], PathKind::Multisig);
    let p = add_path(m, v, &[bob], PathKind::SecondaryHeir);
    m.set_nb_mode(p, NbMode::Date);
    m.set_field(p, Field::NotBefore, "2029-01-01");
    m.close_editor();
    assert_eq!(m.path_date_note(p), None, "a near date");
    m.open_editor(p);
    m.set_field(p, Field::NotBefore, "2035-01-01");
    m.close_editor();
    assert!(m.path_date_note(p).is_some(), "a far date");
}

// ---- rw1-port: rows RW-1 deleted that guard something no other row guards ----------------------

/// Step 4's explanation says, per refuge, whether the order of its keys changes its addresses:
/// a holder rebuilds a refuge from these words.
#[test]
fn s5_order_explanation() {
    let mut ex = example();
    let a = ex.a;
    let paragraphs = [
        "Each seed has a letter, A to P. The letter is the block of 128 words in the English word list that the seed's first word falls in: B is the block from avoid to cable. You make each seed below so that its first word falls in its letter's block. The letter is engraved next to the seed's plate, so people can tell the plates apart.",
        "Each refuge's script lists its keys in a fixed order: @0, @1, @2 and so on, one place for each seat. The Refugium plate records which seed fills each place (its seat map), so no one has to remember the order. Keep the Refugium plate: rebuilding a refuge needs the Refugium plate as well as the seeds.",
        "Whether the order changes a refuge's addresses depends on the refuge:",
    ];
    let page = ex.m.step4_page().unwrap();
    assert_eq!(page.explanation.paragraphs, paragraphs);
    assert_eq!(
        page.explanation.refuges,
        [
            "Vault: key order matters. Swapping the seeds of two of its seats would give other addresses. Its order: @0 Alice's seed, @1 Alice's emergency key, @2 Bob's seed, @3 Carol's seed"
        ]
    );
    // Plane order: Vault, Middle (sorted), Everyday (one seat); a refuge with no path has no
    // line.
    let d = person(&mut ex.m, "Dan", &[Role::Cosigner]);
    let mid = ex.m.add_refuge(Band::Middle).unwrap();
    let day = ex.m.add_refuge(Band::Everyday).unwrap();
    let _none = ex.m.add_refuge(Band::Middle).unwrap();
    assert_eq!(ex.m.step4_page().unwrap().explanation.refuges.len(), 1);
    add_path(&mut ex.m, mid, &[a, d], PathKind::Multisig);
    add_path(&mut ex.m, day, &[a], PathKind::Multisig);
    assert_eq!(
        ex.m.step4_page().unwrap().explanation.refuges[1..],
        [
            "Middle: its keys are sorted, so their order does not change its addresses. Rebuilding it still needs every one of its keys and the Refugium plate.",
            "Everyday: one key, so there is no key order.",
        ]
    );
}

#[test]
fn build_my_own_excessive_decaying_paths_are_refused() {
    // Same resource-limit check as mr's m13a_create_core.
    fn menu_create(m: &CreateModel) -> (u8, String) {
        use bitcoin::bip32::{ChildNumber, DerivationPath, Xpriv, Xpub};
        let mut req = m.mint_request(G4_TIP);
        let letters: Vec<_> = m
            .seat_map_text()
            .chars()
            .filter(char::is_ascii_uppercase)
            .collect();
        assert_eq!(letters.len(), m.seat_count());
        let secp = bitcoin::secp256k1::Secp256k1::new();
        req.keys.keys = letters
            .iter()
            .enumerate()
            .map(|(j, l)| {
                let seed = [u8::try_from(*l).unwrap(); 32];
                let m = Xpriv::new_master(bitcoin::Network::Signet, &seed).unwrap();
                let child = |n: u32| ChildNumber::from_hardened_idx(n).unwrap();
                let j32 = u32::try_from(j).unwrap();
                let path = DerivationPath::from(vec![child(270_028), child(1), child(j32)]);
                let x = Xpub::from_priv(&secp, &m.derive_priv(&secp, &path).unwrap());
                format!("@{j}=[{}/270028'/1'/{j}']{x}", m.fingerprint(&secp))
            })
            .collect();
        let mut io = ScriptedIo::new("");
        let result = mr_api::create(req, mr_api::Network::Signet, &mut io);
        (result.code(), result.stderr().to_string())
    }
    let (mut m, a) = alice_only();
    let b = person(&mut m, "P1", &[Role::Cosigner]);
    let v = m.add_refuge(Band::Vault).unwrap();
    for i in 0..16 {
        let p = add_path(&mut m, v, &[a, b], PathKind::Decaying);
        m.set_path_keys(p, 2);
        m.set_path_keys_after(p, 1);
        m.set_field(p, Field::DecayWait, "1000");
        set_wait(&mut m, p, &(100 + i).to_string());
        m.set_nb_on(p, true);
        m.set_field(p, Field::NotBefore, &(105120 - i).to_string());
        if i == 0 {
            let (code, message) = menu_create(&m);
            assert_eq!(code, 0, "{message}");
        }
    }
    let (code, message) = menu_create(&m);
    assert_eq!(code, 2, "{message}");
    assert!(message.contains("exceeds the resource limits"), "{message}");
}

#[test]
fn public_kit_file_title_disambiguates_roles_without_private_names() {
    let (original, ..) = m15d();
    let (_, cards) = minted_cards(original);
    let mut card = cards.into_iter().find(|c| !c.plain).unwrap();
    card.token = "seat B".into();
    card.role = "heir".into();
    card.multi = true;
    assert_eq!(card.file_title(), "seat B's kit (Heir)");
    card.multi = false;
    assert_eq!(card.file_title(), "seat B's kit");
}

/// Create lets one heir wait in days and the other in blocks, and mints it with the real mr: the
/// wallet of `grid_cell_with_a_wait_counted_in_time_claims_no_later_opening` can exist.
#[test]
fn create_mints_a_day_wait_beside_a_block_wait() {
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Heir]);
    let c = person(&mut m, "Carol", &[Role::Heir]);
    let vault = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, vault, &[a], PathKind::Multisig);
    let days = add_path(&mut m, vault, &[b], PathKind::PrimaryHeir);
    m.set_path_unit(days, Unit::Days);
    m.set_field(days, Field::Wait, "90");
    assert_eq!(m.field_refusal(days, Field::Wait), None);
    let blocks = add_path(&mut m, vault, &[c], PathKind::PrimaryHeir);
    m.set_field(blocks, Field::Wait, "52560");
    assert_eq!(m.field_refusal(blocks, Field::Wait), None);
    assert_eq!(
        m.template_text(vault, G4_TIP),
        "wsh(or_i(pk(@0),or_i(and_v(v:pkh(@1),older(4209492)),and_v(v:pkh(@2),older(52560)))))"
    );
    ready(&mut m);
    mint_now(&mut m, &RealApi);
    assert!(m.minted().is_some(), "{:?}", s4_override_panel(&m));
}

// ---- the set-end tick: mr refuses a wallet with two dates a year or more apart --------------------

/// Build my own's Vault at `level` with a Not before date on the Emergency key and on the
/// Primary heir, every key and tick in place.
fn set_end_model(level: Level, emergency: &str, heir: &str) -> CreateModel {
    let (mut m, a) = alice_only();
    let b = person(&mut m, "Bob", &[Role::Cosigner, Role::Heir]);
    let c = person(&mut m, "Carol", &[Role::Helper]);
    m.set_person_heir_card(b, HeirCard::Executor(Some(c)));
    m.set_level(level);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a, b], PathKind::Multisig);
    let em = add_path(&mut m, v, &[a], PathKind::Emergency);
    let pr = add_path(&mut m, v, &[b], PathKind::PrimaryHeir);
    set_wait(&mut m, em, "61215");
    set_wait(&mut m, pr, "26280");
    for (p, date) in [(em, emergency), (pr, heir)] {
        m.set_nb_on(p, true);
        m.set_nb_mode(p, NbMode::Date);
        m.set_field(p, Field::NotBefore, date);
        assert_eq!(m.field_refusal(p, Field::NotBefore), None, "{date}");
    }
    letters(
        &mut m,
        &[
            (creator_seed(a), 'B'),
            (cosigner_seed(b), 'M'),
            (emerg(a), 'F'),
            (heir_seed(b), 'G'),
        ],
    );
    fill_keys(&mut m);
    m.set_sibling_tick(true);
    m
}

/// `mr create` for the input of `m`'s Mint, with or without `--accept-set-end`.
fn set_end_mr(m: &CreateModel, accept: bool) -> (u8, Vec<String>, String) {
    set_end_mr_at(m, G4_TIP, accept)
}

/// [`set_end_mr`] at another tip.
fn set_end_mr_at(m: &CreateModel, tip: Tip, accept: bool) -> (u8, Vec<String>, String) {
    let mut r = m.mint_request(tip);
    r.accept_set_end = accept;
    let file = r.shapes.clone();
    let mut io = ScriptedIo::new("");
    let o = big(|| mr_api::create(r, mr_api::Network::Signet, &mut io));
    if let Some(f) = file {
        let _ = std::fs::remove_file(f);
    }
    let code = o.code();
    let text = format!("{}{}", o.stderr().as_str(), o.stdout().as_str());
    let card = o.result.ok().and_then(|(_, c)| c).map(|c| c.strings);
    (code, card.unwrap_or_default(), text)
}

/// The tick's label, made from the lines `mr` itself prints for this refusal.
fn set_end_label_from(mr_text: &str) -> String {
    let lines: Vec<&str> = mr_text
        .lines()
        .map(|l| l.strip_prefix("mr: ").unwrap_or(l))
        .filter(|l| l.contains("before the tip plus the horizon ("))
        .collect();
    let why = mr_text
        .lines()
        .find_map(|l| l.strip_prefix("why: "))
        .expect("mr says why");
    assert!(!lines.is_empty(), "{mr_text}");
    format!("I accept: {}; {why}.", lines.join("; "))
}

/// Mint a dated wallet, see the box, tick it and compare the card with `mr`'s.
fn set_end_refused_then_made(level: Level) {
    use refugium_view::create::Consent;
    let mut m = set_end_model(level, "2027-10-03", "2028-10-02");
    let (code, _, refusal) = set_end_mr(&m, false);
    assert_eq!(code, 8, "{refusal}");
    assert!(refusal.contains("override: --accept-set-end"), "{refusal}");
    let (mut node, sc) = connected(324_700);
    assert!(m.consent_offers(&node).is_empty(), "no box before mr says");
    press(
        &mut m,
        &mut node,
        &sc,
        &RealApi,
        NOW,
        324_700,
        u64::from(TIP_TIME),
    );
    assert!(m.minted().is_none(), "refused without the tick");
    let offers = m.consent_offers(&node);
    assert_eq!(
        offers.iter().map(|o| o.consent).collect::<Vec<_>>(),
        [Consent::AcceptSetEnd]
    );
    assert!(!offers[0].ticked, "never ticked by itself");
    let label = set_end_label_from(&refusal);
    assert_eq!(offers[0].label, label);
    assert!(label.contains("slot 0 ends at epoch "), "{label}");
    assert!(!label.contains("--"), "no flag name: {label}");
    assert_eq!(m.guided_consent_text(), None, "the box shows at this level");
    s4_override_tick(&mut m, Consent::AcceptSetEnd, &mut node, &sc, &RealApi);
    let minted = m.minted().expect("made with the tick");
    let (code, card, text) = set_end_mr(&m, true);
    assert_eq!(code, 0, "{text}");
    assert!(!card.is_empty());
    assert_eq!(
        minted.strings, card,
        "the card of `mr create --accept-set-end`"
    );
    let offers = m.consent_offers(&node);
    assert_eq!(offers[0].label, label, "the label stays after the Mint");
    assert!(offers[0].ticked && m.save_gate().enabled);
    m.untick_consent(Consent::AcceptSetEnd);
    assert!(!m.save_gate().enabled, "Save waits for the tick again");
}

#[test]
fn set_end_two_dates_offer_the_box_and_make_mr_cards_addresses() {
    set_end_refused_then_made(Level::Advanced);
}

#[test]
fn set_end_guided_offers_the_box() {
    set_end_refused_then_made(Level::Guided);
}

#[test]
fn set_end_one_date_twice_makes_and_shows_no_box() {
    for level in [Level::Guided, Level::Advanced] {
        let mut m = set_end_model(level, "2027-10-03", "2027-10-03");
        let (mut node, sc) = connected(324_700);
        press(
            &mut m,
            &mut node,
            &sc,
            &RealApi,
            NOW,
            324_700,
            u64::from(TIP_TIME),
        );
        assert!(m.minted().is_some(), "{level:?} {:?}", m.job_text());
        assert!(m.consent_offers(&node).is_empty(), "{level:?}");
    }
}

/// A year on: `mr` then also names where the time delta deadlines end.
const LATER_TIP: Tip = Tip {
    blocks: 377_260,
    mediantime: G4_TIP.mediantime + 31_536_000,
};

/// The clock at that tip.
fn set_end_now(tip: Tip) -> u64 {
    NOW + (tip.mediantime - G4_TIP.mediantime)
}

fn set_end_press(m: &mut CreateModel, node: &mut Node, sc: &ScriptedCore, tip: Tip) {
    let now = set_end_now(tip);
    press(m, node, sc, &RealApi, now, tip.blocks, tip.mediantime);
}

/// Tick the set-end box as the holder does, with the node at `tip`.
fn set_end_tick_at(m: &mut CreateModel, node: &mut Node, sc: &ScriptedCore, tip: Tip) {
    use refugium_view::create::Consent;
    let now = set_end_now(tip);
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply_at(now, tip.blocks, tip.mediantime),
    );
    let mut core = sc.clone();
    big(|| {
        m.tick_consent(
            Consent::AcceptSetEnd,
            node,
            &mut core,
            &FixedClock(now),
            &RealApi,
        )
    })
    .unwrap();
}

/// No card; `mr`'s own refusal for this input at `tip`; its box, unticked.
fn set_end_asks(m: &CreateModel, node: &Node, tip: Tip) -> String {
    use refugium_view::create::Consent;
    let (code, _, refusal) = set_end_mr_at(m, tip, false);
    assert_eq!(code, 8, "{refusal}");
    assert!(m.minted().is_none(), "no card is made or kept");
    assert!(m.mint_replay().is_none(), "nothing to save");
    let shown = s4_override_panel(m);
    for line in refusal.lines().filter(|l| !l.is_empty()) {
        assert!(shown.iter().any(|s| s == line), "{line:?} in {shown:?}");
    }
    let offers = m.consent_offers(node);
    assert_eq!(
        offers.iter().map(|o| o.consent).collect::<Vec<_>>(),
        [Consent::AcceptSetEnd]
    );
    assert!(!offers[0].ticked, "the box is offered again, unticked");
    let label = offers[0].label.to_string();
    assert_eq!(label, set_end_label_from(&refusal), "the new words");
    label
}

fn set_end_heir_date(m: &mut CreateModel, date: &str) {
    let v = m.refuges()[0];
    let heir = m.paths(v)[2];
    m.set_field(heir, Field::NotBefore, date);
    assert_eq!(m.field_refusal(heir, Field::NotBefore), None, "{date}");
}

/// The dated wallet with a second refuge: `mr`'s lines then name the shape.
fn set_end_two_refuges() -> CreateModel {
    let mut m = set_end_model(Level::Advanced, "2027-10-03", "2028-10-02");
    let people = m.people();
    let e = m.add_refuge(Band::Middle).unwrap();
    add_path(&mut m, e, &[people[0], people[1]], PathKind::Multisig);
    m.set_needs_tick(e, true);
    fill_keys(&mut m);
    m.set_sibling_tick(true);
    m
}

#[test]
fn set_end_other_words_ask_again() {
    let mut m = set_end_model(Level::Advanced, "2027-10-03", "2028-10-02");
    let (mut node, sc) = connected(324_700);
    set_end_press(&mut m, &mut node, &sc, G4_TIP);
    let first = set_end_asks(&m, &node, G4_TIP);
    set_end_tick_at(&mut m, &mut node, &sc, G4_TIP);
    assert!(m.minted().is_some(), "made with the tick");
    set_end_heir_date(&mut m, "2029-10-01");
    set_end_press(&mut m, &mut node, &sc, G4_TIP);
    let second = set_end_asks(&m, &node, G4_TIP);
    assert_ne!(first, second);
    set_end_tick_at(&mut m, &mut node, &sc, G4_TIP);
    let (code, card, text) = set_end_mr(&m, true);
    assert_eq!(code, 0, "{text}");
    assert_eq!(m.minted().expect("made with the new tick").strings, card);
    assert_eq!(m.consent_offers(&node)[0].label, second);
}

#[test]
fn set_end_same_words_make_without_asking() {
    use refugium_view::create::Consent;
    let mut m = set_end_two_refuges();
    let (mut node, sc) = connected(324_700);
    set_end_press(&mut m, &mut node, &sc, G4_TIP);
    let label = set_end_asks(&m, &node, G4_TIP);
    assert!(label.contains("shape 0: "), "{label}");
    set_end_tick_at(&mut m, &mut node, &sc, G4_TIP);
    let first = m.minted().expect("made with the tick").strings.clone();
    assert_eq!(m.consent_offers(&node)[0].label, label);
    let v = m.refuges()[0];
    let heir = m.paths(v)[2];
    set_wait(&mut m, heir, "26300");
    assert!(m.minted().is_none(), "a change clears the card");
    set_end_press(&mut m, &mut node, &sc, G4_TIP);
    let second = m.minted().expect("made with no question").strings.clone();
    assert_ne!(first, second, "another input gives another card");
    let offers = m.consent_offers(&node);
    assert_eq!(offers[0].consent, Consent::AcceptSetEnd);
    assert!(offers[0].ticked && m.save_gate().enabled);
    assert_eq!(offers[0].label, label);
    assert!(m.mint_replay().unwrap().consents[5]);
}

#[test]
fn set_end_moved_past_makes_and_drops_the_box() {
    let mut m = set_end_model(Level::Advanced, "2027-10-03", "2028-10-02");
    let (mut node, sc) = connected(324_700);
    set_end_press(&mut m, &mut node, &sc, G4_TIP);
    set_end_tick_at(&mut m, &mut node, &sc, G4_TIP);
    assert!(m.minted().is_some());
    set_end_heir_date(&mut m, "2027-10-03");
    set_end_press(&mut m, &mut node, &sc, G4_TIP);
    assert!(m.minted().is_some(), "{:?}", m.job_text());
    assert!(m.consent_offers(&node).is_empty(), "the box goes away");
    assert!(
        !m.mint_replay().unwrap().consents[5],
        "the saved record holds no sixth consent"
    );
    assert!(m.save_gate().enabled);
}

#[test]
fn set_end_later_tip_with_other_words_asks_again() {
    let mut m = set_end_model(Level::Advanced, "2027-10-03", "2028-10-02");
    let (mut node, sc) = connected(324_700);
    set_end_press(&mut m, &mut node, &sc, G4_TIP);
    let first = set_end_asks(&m, &node, G4_TIP);
    set_end_tick_at(&mut m, &mut node, &sc, G4_TIP);
    assert!(m.minted().is_some(), "made with the tick");
    set_end_press(&mut m, &mut node, &sc, LATER_TIP);
    let later = set_end_asks(&m, &node, LATER_TIP);
    assert_ne!(first, later);
    assert!(later.contains("the time delta's deadlines end"), "{later}");
    set_end_tick_at(&mut m, &mut node, &sc, LATER_TIP);
    assert_eq!(m.minted().expect("made again").tip, LATER_TIP);
}

#[test]
fn set_end_kept_card_of_other_words_is_made_again() {
    use refugium_view::create::Consent;
    let mut m = set_end_model(Level::Advanced, "2027-10-03", "2028-10-02");
    let (mut node, sc) = connected(324_700);
    set_end_press(&mut m, &mut node, &sc, G4_TIP);
    set_end_tick_at(&mut m, &mut node, &sc, G4_TIP);
    assert!(m.minted().is_some());
    m.untick_consent(Consent::AcceptSetEnd);
    set_end_press(&mut m, &mut node, &sc, LATER_TIP);
    assert!(m.minted().is_some(), "an unticked refusal keeps the card");
    set_end_tick_at(&mut m, &mut node, &sc, LATER_TIP);
    assert_eq!(
        m.minted().expect("a card").tip,
        LATER_TIP,
        "the tick is for the new words, not for the old card"
    );
}

#[test]
fn lw_create_later_path_unsaid() {
    let mut w = world();
    for (person, h) in [(w.alice, "5000"), (w.dan, "6000")] {
        let p = add_path(&mut w.m, w.vault, &[person], PathKind::Multisig);
        w.m.set_nb_on(p, true);
        w.m.set_field(p, Field::NotBefore, h);
        w.m.close_editor();
    }
    assert!(
        w.m.refuge_warnings(w.vault)
            .last()
            .unwrap()
            .contains("The first who can: Alice alone, from 5,000 blocks after Mint.")
    );
}

#[test]
fn lw_create_date_note() {
    let mut w = world();
    let a = add_path(&mut w.m, w.vault, &[w.alice], PathKind::Multisig);
    w.m.set_path_unit(a, Unit::Days);
    set_wait(&mut w.m, a, "30");
    let b = add_path(&mut w.m, w.vault, &[w.bob], PathKind::SecondaryHeir);
    w.m.set_field(b, Field::NotBefore, "300000");
    w.m.close_editor();
    let locked = w.m.path_date_note(b).unwrap();
    assert_eq!(
        locked.text[1],
        "You can choose a nearer one: 105,120 blocks after Mint."
    );
    w.m.set_wait_on(a, false);
    let normal = w.m.path_date_note(b).unwrap();
    assert_eq!(normal.text[0], locked.text[0]);
    assert_ne!(normal.text[1], locked.text[1]);
}

fn lw_preset() -> (CreateModel, RefugeId) {
    let mut m = preset_model("owner-heir");
    let r = m.refuges()[0];
    m.set_person_name(m.people()[0], "Owner");
    m.set_person_name(m.people()[1], "Heir");
    m.open_editor(m.paths(r)[0]);
    m.set_catalog_field(m.paths(r)[0], "1234").unwrap();
    m.close_editor();
    (m, r)
}
#[test]
fn lw_create_preset_wait() {
    let (mut m, r) = lw_preset();
    assert_eq!(
        m.refuge_warnings(r).last().unwrap(),
        "Nobody can spend from this refuge at first, not even you. The first who can: Owner alone, 1,234 blocks (7 to 10 days) after each deposit; or Heir alone, from block 1,260,000 at Origin, whichever comes first. Until then the coins stay where they are, and nobody can make that sooner. To be able to spend at any time, press Edit on spending path 1 and set \"Wait after each deposit (blocks)\" to 0."
    );
    assert_eq!(gate_n(&m), [17]);
    m.open_editor(m.paths(r)[0]);
    m.set_catalog_field(m.paths(r)[0], "0").unwrap();
    assert!(m.refuge_warnings(r).is_empty());
    assert!(m.step_open(4));
}
#[test]
fn lw_create_preset_step_two() {
    let (mut m, r) = lw_preset();
    let node = connected(324700).0;
    m.set_locked_tick(r, true);
    assert!(m.open_step(2));
    m.set_person_name(m.people()[1], "Fay");
    let bar = m.action_bar(&node);
    assert!(!bar.primary.unwrap().enabled);
    assert_eq!(
        bar.reason,
        Some(format!(
            "Tick on {}'s card that at first nobody can spend from it.",
            m.refuge_name(r)
        ))
    );
    m.set_locked_tick(r, true);
    let bar = m.action_bar(&node);
    assert!(bar.primary.unwrap().enabled);
    assert_eq!(bar.reason, None);
}

fn skp_wallet() -> (CreateModel, RowId, RefugeId) {
    let mut m = bmo();
    m.set_now(NOW);
    let b = m.people()[0];
    m.set_person_name(b, "Brian");
    let r = m.add_refuge(Band::Vault).unwrap();
    m.set_refuge_name(r, "Savings");
    (m, b, r)
}

fn skp_path(m: &mut CreateModel, r: RefugeId, kind: PathKind, holders: &[(RowId, u32)]) -> PathId {
    m.open_picker(r);
    for &(id, n) in holders {
        m.picker_tick(id, true);
        m.picker_set_keys(id, n);
    }
    m.picker_choose(kind);
    m.picker_add().expect("a legal choice")
}

fn skp_titles(m: &CreateModel) -> Vec<String> {
    m.build_seeds()
        .into_iter()
        .map(|s| m.seed_title(s))
        .collect()
}

#[test]
fn skp_two_of_two_alone() {
    let (mut m, b, r) = skp_wallet();
    let p = skp_path(&mut m, r, PathKind::Multisig, &[(b, 2)]);
    assert_eq!(m.keys_range(p), Some((1, 2)));
    assert_eq!(m.path_keys(p), 2);
    assert_eq!(
        m.path_row(p),
        "Spending path 1: Multisig: 2 of Brian's 2 keys, any time"
    );
    assert_eq!(m.editor_people_line(p), "People: Brian (2 keys)");
    assert_eq!(skp_titles(&m), ["Brian's seed 1", "Brian's seed 2"]);
    assert_eq!(m.seat_map_text(), "B,C");
    assert_eq!(m.template_text(r, G4_TIP), "wsh(sortedmulti(2,@0,@1))");
    assert_eq!(m.mint_request(G4_TIP).role, ["creator=creator:B,C"]);
    assert!(m.refuges_gate_items().is_empty());
    assert_eq!(
        m.refuge_warnings(r),
        [refugium_words::create::every_way_to_spend_needs_all_keys(
            "Brian", 2
        )]
    );
    // The warning's own advice clears it: one key more, and the same number signs.
    m.remove_path(p);
    let p = skp_path(&mut m, r, PathKind::Multisig, &[(b, 3)]);
    m.set_path_keys(p, 2);
    assert!(m.refuge_warnings(r).is_empty());
}

#[test]
fn skp_every_key_needed_only_when_it_is() {
    let all = |n: u32| refugium_words::create::every_way_to_spend_needs_all_keys("Brian", n);
    // 3 of 3, alone.
    let (mut m, b, r) = skp_wallet();
    let p = skp_path(&mut m, r, PathKind::Multisig, &[(b, 3)]);
    m.set_path_keys(p, 3);
    assert_eq!(m.refuge_warnings(r), [all(3)]);
    // Fewer keys once the coins have waited: one seed can be lost.
    let (mut m, b, r) = skp_wallet();
    skp_path(&mut m, r, PathKind::Decaying, &[(b, 2)]);
    assert!(!m.refuge_warnings(r).contains(&all(2)));
    // With a second person, that person's own warning stands alone.
    let (mut m, b, r) = skp_wallet();
    let a = person(&mut m, "Anna", &[Role::Cosigner]);
    let p = skp_path(&mut m, r, PathKind::Multisig, &[(b, 2), (a, 1)]);
    m.set_path_keys(p, 3);
    assert!(!m.refuge_warnings(r).contains(&all(3)));
    assert!(
        m.refuge_warnings(r)
            .contains(&refugium_words::create::every_way_to_spend_needs_both(
                "Brian", "Anna"
            ))
    );
}

#[test]
fn skp_locked_decaying_names_a_holder_once() {
    let (mut m, b, r) = skp_wallet();
    let p = skp_path(&mut m, r, PathKind::Decaying, &[(b, 3)]);
    m.set_wait_on(p, true);
    m.set_field(p, Field::Wait, "1000");
    let text = m.locked_warning(r).expect("nobody can spend at first");
    assert!(
        text.contains("The first who can: 2 of Brian's 3 keys, "),
        "{text}"
    );
}

#[test]
fn skp_two_of_three_alone() {
    let (mut m, b, r) = skp_wallet();
    let p = skp_path(&mut m, r, PathKind::Multisig, &[(b, 3)]);
    assert_eq!(m.keys_range(p), Some((1, 3)));
    assert_eq!(m.path_keys(p), 2);
    assert!(m.path_summary(p).contains("2 of Brian's 3 keys"));
    assert_eq!(m.seat_map_text(), "B,C,D");
    assert_eq!(m.template_text(r, G4_TIP), "wsh(sortedmulti(2,@0,@1,@2))");
    assert_eq!(m.mint_request(G4_TIP).role, ["creator=creator:B,C,D"]);
}

#[test]
fn skp_two_and_one() {
    let (mut m, b, r) = skp_wallet();
    let a = person(&mut m, "Anna", &[Role::Cosigner]);
    let p = skp_path(&mut m, r, PathKind::Multisig, &[(a, 1), (b, 2)]);
    assert_eq!(
        m.path_summary(p),
        "Multisig: 2 of 3 keys held by Brian (2 keys) and Anna (1 key), any time"
    );
    assert_eq!(
        m.editor_people_line(p),
        "People: Brian (2 keys) and Anna (1 key)"
    );
    assert_eq!(
        skp_titles(&m),
        ["Brian's seed 1", "Brian's seed 2", "Anna's seed"]
    );
    assert_eq!(
        m.mint_request(G4_TIP).role,
        ["creator=creator:B,C", "cosigner1=cosigner:D"]
    );
}

#[test]
fn skp_decaying_alone() {
    let (mut m, b, r) = skp_wallet();
    let p = skp_path(&mut m, r, PathKind::Decaying, &[(b, 3)]);
    assert_eq!((m.path_keys(p), m.path_keys_after(p)), (2, 1));
    assert_eq!(
        m.path_summary(p),
        "Decaying multisig: 2 of Brian's 3 keys any time, then 1 of them once a coin has waited 52,560 blocks (328 to 402 days)"
    );
    assert_eq!(
        m.template_text(r, G4_TIP),
        "wsh(thresh(2,pk(@0),s:pk(@1),s:pk(@2),sln:older(52560)))"
    );
}

#[test]
fn skp_first_seed_signs_again() {
    let (mut m, b, r) = skp_wallet();
    skp_path(&mut m, r, PathKind::Multisig, &[(b, 2)]);
    let p = skp_path(&mut m, r, PathKind::Multisig, &[(b, 1)]);
    m.set_wait_on(p, true);
    m.set_field(p, Field::Wait, "1000");
    assert_eq!(m.seat_map_text(), "B,C,B");
    assert_eq!(
        m.seat_names(),
        [
            "Brian's seed 1, key 1",
            "Brian's seed 2",
            "Brian's seed 1, key 2"
        ]
    );
    assert_eq!(m.hot_cold_seeds(G4_TIP), [m.build_seeds()[0]]);
    assert_eq!(m.mint_request(G4_TIP).role, ["creator=creator:B,C"]);
}

#[test]
fn skp_co_signer_and_heir() {
    let (mut m, b, r) = skp_wallet();
    let a = person(&mut m, "Anna", &[Role::Cosigner, Role::Heir]);
    let p = skp_path(&mut m, r, PathKind::Multisig, &[(b, 1), (a, 2)]);
    m.set_path_keys(p, 3);
    skp_path(&mut m, r, PathKind::PrimaryHeir, &[(a, 1)]);
    assert_eq!(
        skp_titles(&m),
        [
            "Brian's seed",
            "Anna's Co-signer seed 1",
            "Anna's Co-signer seed 2",
            "Anna's Heir seed"
        ]
    );
    assert_eq!(
        m.mint_request(G4_TIP).role,
        [
            "creator=creator:B",
            "cosigner1=cosigner:C,D",
            "cosigner1=heir:E"
        ]
    );
    let items = m.refuges_gate_items();
    assert_eq!(items.len(), 1);
    assert!(items[0].n == 16 && items[0].text.contains("Anna"));
    m.set_needs_tick(r, true);
    assert!(m.refuges_gate_items().is_empty());
    m.set_path_keys(p, 2);
    assert!(
        m.refuges_gate_items()
            .iter()
            .any(|i| i.n == 7 && i.text.contains("Anna"))
    );
}

#[test]
fn skp_heir_alone_needs_a_wait() {
    let (mut m, b, r) = skp_wallet();
    let h = person(&mut m, "Carl", &[Role::Heir]);
    let e = m.add_refuge(Band::Everyday).unwrap();
    skp_path(&mut m, e, PathKind::Multisig, &[(b, 1)]);
    let p = skp_path(&mut m, r, PathKind::Multisig, &[(h, 2)]);
    assert_eq!(m.path_keys(p), 2);
    assert!(
        m.refuges_gate_items()
            .iter()
            .any(|i| i.n == 7 && i.text.contains("Carl"))
    );
    m.set_wait_on(p, true);
    m.set_field(p, Field::Wait, "1000");
    assert!(m.refuge_warnings(r).iter().any(|s|s.starts_with("Carl can spend alone 1,000 blocks (6 to 8 days) after each deposit or refresh (1,000 blocks), under")));
    m.set_field(p, Field::Wait, "26280");
    assert!(!m.refuges_gate_items().iter().any(|i| i.n == 7));
    assert!(
        !m.refuge_warnings(r)
            .iter()
            .any(|s| s.contains("Carl can spend alone"))
    );
    m.remove_path(p);
    skp_path(&mut m, r, PathKind::Multisig, &[(b, 2), (h, 1)]);
    assert!(!m.refuges_gate_items().iter().any(|i| i.n == 7));
    assert!(
        !m.refuge_warnings(r)
            .iter()
            .any(|s| s.contains("Carl can spend alone"))
    );
}

#[test]
fn skp_heir_alone_at_a_decaying_paths_start() {
    let (mut m, b, r) = skp_wallet();
    let h = person(&mut m, "Carl", &[Role::Heir]);
    let p = skp_path(&mut m, r, PathKind::Decaying, &[(b, 1), (h, 2)]);
    assert!(
        m.refuges_gate_items()
            .iter()
            .any(|i| i.n == 7 && i.text.contains("Carl"))
    );
    m.set_wait_on(p, true);
    m.set_field(p, Field::Wait, "1000");
    assert!(
        m.refuge_warnings(r)
            .iter()
            .any(|s| s.starts_with("Carl can spend alone 1,000 blocks"))
    );
    m.remove_path(p);
    skp_path(&mut m, r, PathKind::Decaying, &[(b, 2), (h, 1)]);
    assert!(!m.refuges_gate_items().iter().any(|i| i.n == 7));
}

#[test]
fn skp_warning_a() {
    let (mut m, b, r) = skp_wallet();
    let a = person(&mut m, "Anna", &[Role::Cosigner]);
    skp_path(&mut m, r, PathKind::Multisig, &[(b, 2)]);
    let p = skp_path(&mut m, r, PathKind::Multisig, &[(b, 1), (a, 1)]);
    assert!(
        !m.refuge_warnings(r)
            .iter()
            .any(|s| s.contains("never opens first"))
    );
    m.remove_path(p);
    let p = skp_path(&mut m, r, PathKind::Multisig, &[(b, 3)]);
    m.set_path_keys(p, 3);
    assert!(
        m.refuge_warnings(r)
            .iter()
            .any(|s| s.contains("Spending path 2 never opens first"))
    );
}

#[test]
fn skp_too_many_seeds() {
    let (mut m, b, r) = skp_wallet();
    let h = person(&mut m, "Carl", &[Role::Heir]);
    skp_path(&mut m, r, PathKind::Multisig, &[(b, 16)]);
    skp_path(&mut m, r, PathKind::PrimaryHeir, &[(h, 1)]);
    assert!(m.refuges_gate_items().iter().any(|i| i.n == 10
        && i.text.contains("needs 17 seeds")
        && i.text.contains("give a person fewer keys")));
}

#[test]
fn skp_root_custody() {
    use refugium_view::create::menu::seeds::Make;
    let (mut m, b, r) = skp_wallet();
    let p = skp_path(&mut m, r, PathKind::Multisig, &[(b, 2)]);
    let seeds = m.build_seeds();
    assert_eq!(seeds.len(), 2);
    for &s in &seeds {
        m.set_seed_make(s, Make::Grown);
    }
    assert!(m.path_row(p).contains("root 1 (Brian) can sign for Brian (2 keys). Once this path opens, the root alone meets the threshold."));
    for &s in &seeds {
        assert_eq!(
            m.seed_warning(s).as_deref(),
            Some(
                "Brian's seed 1 and Brian's seed 2 grow from root 1: whoever holds root 1's plate holds all of these keys."
            )
        );
    }
    m.set_seed_make(seeds[1], Make::Draws);
    assert!(m.path_row(p).contains("can sign for Brian (1 key), and Brian also holds 1 key that does not grow from root 1. Once this path opens, Brian alone meets the threshold."));
    for &s in &seeds {
        assert_eq!(m.seed_warning(s), None);
    }
}

#[test]
fn skp_overview_counts_keys() {
    let (mut m, b, r) = skp_wallet();
    skp_path(&mut m, r, PathKind::Multisig, &[(b, 2)]);
    skp_path(&mut m, r, PathKind::Multisig, &[(b, 1)]);
    assert_eq!(m.overview_rows()[0].keys, 2);
}

#[test]
fn skp_pill_reasons() {
    let (mut m, b, r) = skp_wallet();
    let h = person(&mut m, "Carl", &[Role::Heir]);
    m.open_picker(r);
    m.picker_tick(b, true);
    let single = "This kind of path takes one key: set the keys to 1, or pick Multisig.";
    assert_eq!(
        m.picker_pill_reason(PathKind::Decaying).as_deref(),
        Some("Choose at least two keys: tick two people, or give one person two keys.")
    );
    let creator = m.picker_pill_reason(PathKind::PrimaryHeir);
    m.picker_set_keys(b, 2);
    assert!(creator.is_some());
    for k in [PathKind::PrimaryHeir, PathKind::SecondaryHeir] {
        assert_eq!(m.picker_pill_reason(k), creator);
    }
    assert_eq!(
        m.picker_pill_reason(PathKind::Emergency).as_deref(),
        Some(single)
    );
    for k in [PathKind::Multisig, PathKind::Decaying] {
        assert!(m.picker_pill_reason(k).is_none());
    }
    m.picker_tick(b, false);
    m.picker_tick(h, true);
    m.picker_choose(PathKind::PrimaryHeir);
    assert!(m.picker_chosen().is_some());
    m.picker_set_keys(h, 2);
    assert!(m.picker_chosen().is_none());
    for k in [PathKind::PrimaryHeir, PathKind::SecondaryHeir] {
        assert_eq!(m.picker_pill_reason(k).as_deref(), Some(single));
    }
}

#[test]
fn skp_sixteen_keys() {
    let (mut m, b, r) = skp_wallet();
    let a = person(&mut m, "Anna", &[Role::Cosigner]);
    let h = person(&mut m, "Carl", &[Role::Heir]);
    m.open_picker(r);
    m.picker_tick(b, true);
    m.picker_tick(a, true);
    m.picker_set_keys(b, 15);
    assert!(!m.picker_more(b) && !m.picker_more(a));
    m.picker_set_keys(b, 14);
    assert!(m.picker_more(b) && m.picker_more(a));
    m.picker_set_keys(b, 15);
    m.picker_set_keys(b, 16);
    m.picker_set_keys(b, u32::MAX);
    m.picker_set_keys(b, 0);
    assert_eq!(m.picker_keys(b), 15);
    assert_eq!(m.picker_holders().len(), 16);
    m.picker_tick(h, true);
    assert_eq!(m.picker_ticked(), [b, a]);
    m.picker_choose(PathKind::Multisig);
    let path = m.picker_add().unwrap();
    assert_eq!(m.keys_range(path), Some((1, 16)));
    assert_eq!(m.path_people(path), [b, a]);
}

#[test]
fn skp_tick_again_starts_at_one() {
    let (mut m, b, r) = skp_wallet();
    m.open_picker(r);
    m.picker_tick(b, true);
    m.picker_set_keys(b, 3);
    assert!(m.picker_pill_reason(PathKind::Decaying).is_none());
    m.picker_tick(b, false);
    m.picker_set_keys(b, 2);
    assert!(m.picker_ticked().is_empty());
    m.picker_tick(b, true);
    assert!(m.picker_pill_reason(PathKind::Decaying).is_some());
}

#[test]
fn skp_seeds_keep_letters() {
    for keep in [false, true] {
        let (mut m, b, r) = skp_wallet();
        let a = person(&mut m, "Anna", &[Role::Heir]);
        let p = skp_path(&mut m, r, PathKind::Multisig, &[(b, 1), (a, 2)]);
        let seeds = m.build_seeds();
        assert_eq!(seeds.len(), 3);
        m.set_seed_letter(seeds[1], 'M');
        m.set_seed_letter(seeds[2], 'N');
        m.tick_role(a, Role::Cosigner, true);
        m.tick_role(a, Role::Heir, false);
        assert_eq!(m.seat_map_text(), "B,M,N");
        if keep {
            skp_path(&mut m, r, PathKind::Multisig, &[(b, 1), (a, 1)]);
        }
        m.remove_path(p);
        if keep {
            assert_eq!(m.seat_map_text(), "B,M");
        } else {
            assert!(m.build_seeds().is_empty());
        }
        skp_path(&mut m, r, PathKind::Multisig, &[(b, 1), (a, 2)]);
        assert_eq!(m.seat_map_text(), if keep { "B,M,B,M,C" } else { "B,C,D" });
    }
}
#[test]
fn skp_second_seed_beside_a_preset_starts_drawn() {
    use refugium_view::create::menu::seeds::Make;
    let mut m = bmo();
    m.start_toggle_preset("owner-heir").unwrap();
    let b = m.people()[0];
    let r = m.start_build_my_own().unwrap();
    skp_path(&mut m, r, PathKind::Multisig, &[(b, 2)]);
    let seeds = m
        .build_seeds()
        .into_iter()
        .filter(|s| s.person == b)
        .collect::<Vec<_>>();
    assert_eq!(seeds.len(), 2);
    assert_eq!(m.seed_make(seeds[0]), Some(Make::Grown));
    assert_eq!(m.seed_make(seeds[1]), Some(Make::Draws));
    assert_eq!(m.seed_warning(seeds[0]), None);
}

#[test]
fn skp_mint_with_mr() {
    for (kind, cosigner) in [
        (PathKind::Multisig, false),
        (PathKind::Multisig, true),
        (PathKind::Decaying, false),
    ] {
        let (mut m, b, r) = skp_wallet();
        let mut holders = vec![(b, if kind == PathKind::Decaying { 3 } else { 2 })];
        if cosigner {
            holders.push((person(&mut m, "Anna", &[Role::Cosigner]), 1));
        }
        skp_path(&mut m, r, kind, &holders);
        if cosigner {
            m.set_needs_tick(r, true);
        }
        let (_, cards) = minted_cards(m);
        assert_eq!(cards.len(), 1 + usize::from(cosigner));
        for card in cards {
            let letters = card
                .tiles
                .iter()
                .filter(|t| t.kind == refugium_view::create::kits::TileKind::Seed)
                .map(|t| t.mark.clone())
                .collect::<String>();
            let expected = match (&*card.role, kind) {
                ("creator", PathKind::Decaying) => "BCD",
                ("creator", _) => "BC",
                ("co-signer", _) => "D",
                _ => panic!("unexpected kit"),
            };
            assert_eq!(letters, expected);
        }
    }
}

#[test]
fn skp_needed_for_every_spend() {
    for kind in [PathKind::Multisig, PathKind::Decaying] {
        for (bkeys, threshold, want) in [
            (1, 2, vec!["Anna"]),
            (2, 2, vec![]),
            (2, 3, vec!["Brian", "Anna"]),
        ] {
            let (mut m, b, r) = skp_wallet();
            let a = person(&mut m, "Anna", &[Role::Cosigner]);
            let p = skp_path(&mut m, r, kind, &[(b, bkeys), (a, 2)]);
            if kind == PathKind::Decaying {
                m.set_path_keys(p, threshold + 1);
                m.set_path_keys_after(p, threshold);
                assert_eq!(m.path_keys_after(p), threshold);
            } else {
                m.set_path_keys(p, threshold);
            }
            let tick = m.needs_tick(r);
            assert_eq!(
                tick.is_none(),
                want.is_empty(),
                "{kind:?} {bkeys} {threshold}"
            );
            if let Some(tick) = tick {
                for name in ["Brian", "Anna"] {
                    assert_eq!(tick.label.contains(name), want.contains(&name));
                }
            }
        }
    }
}

#[test]
fn skp_presets_unchanged() {
    for (name, template, _) in mr_codec::app::create::TEMPLATE_PRESETS {
        let mut m = preset_model(name);
        let r = m.refuges()[0];
        let (cosigners, heirs) = match name.trim_end_matches("-tr") {
            "owner-heir" => (0, 1),
            "2of3-heir" => (2, 1),
            "3of5-2heirs" => (4, 2),
            _ => panic!("cover new preset {name}"),
        };
        let ids = m.build_seeds();
        let roles = std::iter::once(Role::Creator)
            .chain(std::iter::repeat_n(Role::Cosigner, cosigners))
            .chain(std::iter::repeat_n(Role::Heir, heirs))
            .collect::<Vec<_>>();
        assert_eq!(ids.len(), roles.len(), "{name}");
        let mut wanted = Vec::new();
        for (j, (seed, role)) in ids.iter().zip(roles).enumerate() {
            assert_eq!(seed.n, 1);
            let l = char::from(b'B' + j as u8);
            assert_eq!(m.seed_letter(*seed), Some(l));
            assert_eq!(m.person_roles(seed.person), [role]);
            let who = match role {
                Role::Creator => "creator".into(),
                Role::Cosigner => format!("cosigner{j}"),
                Role::Heir => format!("heir{}", j - cosigners),
                _ => unreachable!(),
            };
            wanted.push(format!("{who}={}:{l}", role.name()));
        }
        assert_eq!(m.mint_request(G4_TIP).role, wanted);
        assert_eq!(m.template_text(r, G4_TIP), template);
        assert_eq!(
            m.shapes_text(G4_TIP),
            format!(
                "preset {name}\nslots none\ndelta-blocks 52560\nname {}\n",
                m.refuge_name(r)
            )
        );
        if name == "owner-heir" {
            assert!(m.moh_route());
            m.open_picker(r);
            assert!(m.picker_refuge().is_none());
            assert!(
                m.paths(r)
                    .iter()
                    .all(|p| m.path_kind(*p) != Some(PathKind::Emergency))
            );
        }
    }
}
