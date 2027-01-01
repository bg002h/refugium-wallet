//! The Create draft (SPEC_gui_save_load_v0 SL-4, plan D-5, D-6).
//!
//! `to_draft` builds the D-6 JSON by hand; `from_draft` parses all of it
//! before it changes the model. Each struct is destructured without `..`, so
//! a field added later breaks the build until D-5's table classes it.

use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

use super::keys::KeyField;
use super::menu::path::{NbMode, Path, PathId, PathKind, Unit};
use super::menu::people::{People, Person};
use super::menu::plane::{Plane, Refuge};
use super::menu::seeds::{Letters, Make, SeedId, SeedKind};
use super::menu::{Band, RefugeId};
use super::{CreateModel, Entry, HeirCard, Level, Row, RowId, SlotTable, preset_entry};

/// Shape schema 6 adds the ordinal to each seed identity. Earlier drafts are refused.
pub(super) const SCHEMA: u64 = 6;

/// Every member a schema 6 draft can hold, at any depth. A new member goes in here with its writer:
/// a release that does not know a member refuses the draft, since its next save would drop it.
const MEMBERS: [&str; 80] = [
    "account",
    "backup_binding",
    "backups",
    "band",
    "catalog",
    "catalog_terms",
    "classic",
    "closing",
    "creator_photo",
    "dates_answered",
    "decay",
    "declined",
    "entry",
    "executor",
    "exported_to",
    "folder",
    "handback",
    "height",
    "heir_card",
    "heir_date",
    "held",
    "holder",
    "hot",
    "id",
    "key_ids",
    "keys",
    "keys_after",
    "kind",
    "known",
    "label",
    "letter",
    "letters",
    "level",
    "make",
    "mint_at",
    "n",
    "name",
    "nb",
    "nb_mode",
    "nb_on",
    "needs_ticked",
    "network",
    "next_id",
    "next_path",
    "now",
    "numbers",
    "offline_approval",
    "offline_consents",
    "offline_result",
    "offline_superseded",
    "on",
    "parent",
    "passphrase",
    "paths",
    "people",
    "person",
    "photo_offer",
    "plan",
    "plane",
    "plate",
    "plates",
    "preset",
    "refuges",
    "rows",
    "schema",
    "seats",
    "seed",
    "sets",
    "sibling",
    "sitting",
    "slot",
    "step",
    "ticks",
    "time",
    "unit",
    "use",
    "wait",
    "wait_on",
    "words",
    "words_qr",
];

/// Whether this release knows every member of `v`. The approval, its consents and the backups'
/// receipt have a form of their own, which their readers judge; a plate's name is no member.
///
/// One limit: the list holds names, not places. A known name that a later release writes in a new
/// place is not seen.
fn knows_all(v: &Value) -> bool {
    match v {
        Value::Object(o) => o.iter().all(|(k, x)| {
            MEMBERS.contains(&k.as_str())
                && (matches!(
                    k.as_str(),
                    "backups" | "offline_approval" | "offline_consents" | "plates"
                ) || knows_all(x))
        }),
        Value::Array(a) => a.iter().all(knows_all),
        _ => true,
    }
}

// ---- writing ---------------------------------------------------------------

fn letter(c: char) -> Value {
    Value::String(c.to_string())
}

fn opt_letter(c: Option<char>) -> Value {
    c.map_or(Value::Null, letter)
}

fn entry_word(e: Entry) -> &'static str {
    match e {
        Entry::BuildMyOwn => "build_my_own",
    }
}

fn level_word(l: Level) -> &'static str {
    match l {
        Level::Guided => "guided",
        Level::Advanced => "advanced",
    }
}

fn slot_word(s: SlotTable) -> &'static str {
    match s {
        SlotTable::None => "none",
        SlotTable::Classic => "classic",
    }
}

/// A seed's make as the draft words it (W2-15).
pub(super) fn make_word(m: Make) -> &'static str {
    match m {
        Make::Draws => "draws",
        Make::Grown => "grown",
        Make::Existing => "existing",
    }
}

fn make_of_word(w: &str) -> Option<Make> {
    Some(match w {
        "draws" => Make::Draws,
        "grown" => Make::Grown,
        "existing" => Make::Existing,
        _ => return None,
    })
}

fn kind_word(k: SeedKind) -> &'static str {
    match k {
        SeedKind::Creator => "creator",
        SeedKind::Cosigner => "cosigner",
        SeedKind::Heir => "heir",
        SeedKind::Emergency => "emergency",
    }
}

fn path_kind_word(k: PathKind) -> &'static str {
    match k {
        PathKind::PrimaryHeir => "primary_heir",
        PathKind::SecondaryHeir => "secondary_heir",
        PathKind::Multisig => "multisig",
        PathKind::Decaying => "decaying",
        PathKind::Emergency => "emergency",
    }
}

fn unit_word(u: Unit) -> &'static str {
    match u {
        Unit::Blocks => "blocks",
        Unit::Days => "days",
    }
}

fn nb_word(m: NbMode) -> &'static str {
    match m {
        NbMode::Blocks => "blocks",
        NbMode::Date => "date",
    }
}

fn band_word(b: Band) -> &'static str {
    match b {
        Band::Everyday => "everyday",
        Band::Middle => "middle",
        Band::Vault => "vault",
    }
}

fn heir_card_value(h: HeirCard) -> Value {
    match h {
        HeirCard::Sealed => json!("sealed"),
        HeirCard::Open => json!("open"),
        HeirCard::Executor(id) => json!({ "executor": id.map(|r| r.0) }),
    }
}

pub(super) fn seed_value(s: SeedId) -> Value {
    let SeedId { person, kind, n } = s;
    json!({ "person": person.0, "kind": kind_word(kind), "n":n })
}

fn key_text(k: &KeyField) -> &str {
    // `refusal` and `record` are derived on load; `cleared` is a notice.
    let KeyField {
        text,
        refusal: _,
        cleared: _,
        record: _,
    } = k;
    text
}

fn tagged(seed: SeedId, l: Value) -> Value {
    json!({ "seed": seed_value(seed), "letter": l })
}

fn row_value(r: &Row) -> Value {
    let Row {
        id,
        ticks,
        numbers,
        name,
        sets,
        heir_card,
    } = r;
    json!({
        "id": id.0,
        "ticks": ticks,
        "numbers": numbers,
        "name": name,
        "sets": sets
            .iter()
            .map(|s| s.iter().map(|c| letter(*c)).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        "heir_card": heir_card_value(*heir_card),
    })
}

fn person_value(p: &Person) -> Value {
    let Person {
        id,
        name,
        ticks,
        numbers,
        heir_card,
    } = p;
    json!({
        "id": id.0,
        "name": name,
        "ticks": ticks,
        "numbers": numbers,
        "heir_card": heir_card_value(*heir_card),
    })
}

fn people_value(p: &People) -> Value {
    let People { rows, next_id } = p;
    json!({
        "rows": rows.iter().map(person_value).collect::<Vec<_>>(),
        "next_id": next_id,
    })
}

fn path_value(p: &Path) -> Value {
    let Path {
        id,
        kind,
        people,
        keys,
        keys_after,
        unit,
        decay,
        wait_on,
        wait,
        nb_on,
        nb_mode,
        nb,
        catalog_deadline: _,
    } = p;
    json!({
        "id": id.0,
        "kind": path_kind_word(*kind),
        "people": people.iter().map(|r| r.0).collect::<Vec<_>>(),
        "keys": keys,
        "keys_after": keys_after,
        "unit": unit_word(*unit),
        "decay": decay,
        "wait_on": wait_on,
        "wait": wait,
        "nb_on": nb_on,
        "nb_mode": nb_word(*nb_mode),
        "nb": nb,
    })
}

fn refuge_value(r: &Refuge) -> Value {
    let Refuge {
        id,
        band,
        name,
        paths,
        classic,
        catalog,
    } = r;
    let mut v = json!({
        "id": id.0,
        "band": band_word(*band),
        "name": name,
        "paths": paths.iter().map(path_value).collect::<Vec<_>>(),
        "classic": classic,
    });
    if let Some(name) = catalog {
        v["catalog"] = json!(name);
        if let Some(spec) = super::overview::preset_paths(name)
            && paths.iter().zip(spec).any(|(path, (kind, _, keys))| {
                let mut default = Path::new(path.id, kind, path.people.clone(), None);
                default.set_catalog_terms(name, keys);
                path.catalog_field().1 != default.catalog_field().1
            })
        {
            v["catalog_terms"] = json!(
                paths
                    .iter()
                    .map(|p| p.catalog_field().1)
                    .collect::<Vec<_>>()
            );
        }
    }
    v
}

fn plane_value(p: &Plane) -> Value {
    let Plane {
        refuges,
        next_id,
        next_path,
    } = p;
    json!({
        "refuges": refuges.iter().map(refuge_value).collect::<Vec<_>>(),
        "next_id": next_id,
        "next_path": next_path,
    })
}

fn letters_value(l: &Letters) -> Value {
    // W2-15: `lost` (a record seed that lost its letter to a brought seed's) is derived on
    // load: a record seed holding no letter (the loader).
    let Letters { held, lost: _ } = l;
    json!({
        "held": held.iter().map(|(s, c)| tagged(*s, letter(*c))).collect::<Vec<_>>(),
    })
}

impl CreateModel {
    /// The draft record's bytes: the UTF-8 of the D-6 JSON.
    pub fn to_draft(&self) -> Vec<u8> {
        let CreateModel {
            entry,
            people,
            plane,
            now: _,
            letters,
            refusal_tip: _,
            set_end: _,
            hot_cold: _,
            picker: _,
            editor: _,
            plane_notices: _,
            level,
            slot,
            rows,
            next_id,
            seats,
            sibling,
            cleared: _,
            keys_by_hand: _,
            keys,
            key_ids,
            current,
            path: _,
            path_text: _,
            wallet: _,
            generation: _,
            path_generation: _,
            consents: _,
            named: _,
            latest_names_consent: _,
            minted: _,
            // Steps 6 and 7's seams (C9-4, C9-5): not part of the draft.
            plate_source: _,
            run_watching: _,
            finish_holds: _,
            open_file: _,
            mint_cleared: _,
            shown: _,
            refused: _,
            job_text: _,
            open_details: _,
            mints_minted: _,
            cards_minted: _,
            // W2-15: each seed's make is written in `sitting` (`sitting_value`).
            makes: _,
            // W2-15 `known`: written in `sitting_value`.
            brought_known: _,
            passphrases: _,
            words_qr: _,
            letter_moved: _,
            sitting: _,
            approved_owner_heir: _,
            heir_date,
            dates_answered,
            // Written by its refuges' ids: what each was set for is the draft's own Shape.
            needs_ticked: _,
            locked_ticks: _,
        } = self;
        let mut v = json!({
            "schema": SCHEMA,
            "network": refugium_node::node::Network::session().chain(),
            "step": current,
            "entry": entry_word(*entry),
            "level": level_word(*level),
            "slot": slot_word(*slot),
            "rows": rows.iter().map(row_value).collect::<Vec<_>>(),
            "next_id": next_id,
            "seats": seats.iter().map(|c| opt_letter(*c)).collect::<Vec<_>>(),
            "sibling": sibling,
            "people": people_value(people),
            "plane": plane_value(plane),
            "letters": letters_value(letters),
            "sitting": self.sitting_value(),
        });
        match heir_date {
            super::heir_date::DateAnswer::Unasked => {}
            super::heir_date::DateAnswer::Keep => v["heir_date"] = json!("keep"),
            super::heir_date::DateAnswer::Take(h) => v["heir_date"] = json!(h),
        }
        if !dates_answered.is_empty() {
            v["dates_answered"] = json!(dates_answered.iter().map(|p| p.0).collect::<Vec<_>>());
        }
        let needs = self.needs_ticked_ids();
        if !needs.is_empty() {
            v["needs_ticked"] = json!(needs);
        }
        // Schema 5 has no key records of its own (4.7). Interim, until the Mint page goes in RW-2:
        // a key field the sitting's hand-back filled is still kept (public keys only), so a
        // reloaded card can still be minted. Pinned by `sl_draft_schema5_keeps_handback_keys_interim`:
        // delete the test and this block together.
        if keys.iter().any(|k| !key_text(k).is_empty()) {
            v["keys"] = json!(keys.iter().map(key_text).collect::<Vec<_>>());
            v["key_ids"] = json!(
                key_ids
                    .iter()
                    .map(|(s, c)| tagged(*s, opt_letter(*c)))
                    .collect::<Vec<_>>()
            );
        }
        v.to_string().into_bytes()
    }

    /// The schema number a Create draft says it is (4.7); `None` when it is no draft at all.
    pub fn draft_schema(draft: &[u8]) -> Option<u64> {
        let v: Value = serde_json::from_slice(draft).ok()?;
        v.as_object()?.get("schema")?.as_u64()
    }

    /// Whether Create has input (SL-0): a refuge is in the Shape, or the people differ from a
    /// fresh Create's one unnamed Creator.
    pub fn has_input(&self) -> bool {
        let ids = self.people.ids();
        let some = !self.plane.refuges.is_empty()
            || ids.len() != 1
            || ids.iter().any(|i| !self.people.name(*i).is_empty());
        some && !self.is_preselected_start()
    }

    /// Whether this is a new Create exactly as it opens (MOH A2): "Owner and heir" picked and its
    /// people named Owner and Heir, nothing typed since. That is no input of the holder's, so a
    /// close or a New asks nothing about it.
    fn is_preselected_start(&self) -> bool {
        if !self.owner_heir_picked() || self.plane.refuges.len() != 1 {
            return false;
        }
        let mut fresh = CreateModel::new();
        if fresh.start_toggle_preset("owner-heir").is_err() {
            return false;
        }
        fresh.current = self.current;
        // Leaving Start answers the far-date note with "keep": nothing was typed.
        if self.heir_date == super::heir_date::DateAnswer::Keep {
            fresh.heir_date = self.heir_date;
        }
        fresh.to_draft() == self.to_draft()
    }

    /// Load `draft` into this model (D-5); `false` (T14) leaves it unchanged.
    #[must_use]
    pub fn from_draft(&mut self, draft: &[u8]) -> bool {
        match self.parse_draft(draft) {
            Some(next) => {
                *self = next;
                true
            }
            None => false,
        }
    }

    /// The model the draft gives, or `None` for any T14 outcome.
    fn parse_draft(&self, draft: &[u8]) -> Option<CreateModel> {
        let text = std::str::from_utf8(draft).ok()?;
        let v: Value = serde_json::from_str(text).ok()?;
        let top = v.as_object()?;
        let schema = top.get("schema")?.as_u64()?;
        if schema != SCHEMA
            || top.get("network")?.as_str()? != refugium_node::node::Network::session().chain()
            || !knows_all(&v)
        {
            return None;
        }
        let mut m = CreateModel::new();
        m.now = self.now;
        m.mints_minted = self.mints_minted;
        m.cards_minted = self.cards_minted;
        if let Some(x) = top.get("entry") {
            m.entry = match x.as_str()? {
                "build_my_own" => Entry::BuildMyOwn,
                _ => return None,
            };
        }
        if let Some(x) = top.get("level") {
            m.level = match x.as_str()? {
                "guided" => Level::Guided,
                "advanced" => Level::Advanced,
                _ => return None,
            };
        }
        // A Shape draft has no preset entry: the presets are refuges of the plane (SH-1a).
        if top.get("preset").is_some_and(|x| !x.is_null())
            || top.contains_key("sitting_preset")
            || top.contains_key("extra_presets")
        {
            return None;
        }
        if let Some(x) = top.get("slot") {
            m.slot = match x.as_str()? {
                "none" => SlotTable::None,
                "classic" => SlotTable::Classic,
                _ => return None,
            };
        }
        if let Some(x) = top.get("rows") {
            m.rows = x.as_array()?.iter().map(read_row).collect::<Option<_>>()?;
        }
        if let Some(x) = top.get("next_id") {
            m.next_id = u32_of(x)?;
        }
        if let Some(x) = top.get("seats") {
            m.seats = x
                .as_array()?
                .iter()
                .map(read_opt_letter)
                .collect::<Option<_>>()?;
        }
        if let Some(x) = top.get("sibling") {
            m.sibling = x.as_bool()?;
        }
        if let Some(x) = top.get("people") {
            m.people = read_people(x)?;
        }
        if let Some(x) = top.get("plane") {
            m.plane = read_plane(x)?;
        }
        let has_catalog = m.plane.refuges.iter().any(|r| r.catalog.is_some());
        if has_catalog {
            let people = m.people.ids();
            if m.plane
                .refuges
                .iter()
                .filter(|r| r.catalog.is_some())
                .flat_map(|r| &r.paths)
                .flat_map(Path::people)
                .any(|id| !people.contains(id))
            {
                return None;
            }
        }
        if let Some(x) = top.get("letters") {
            m.letters = Letters {
                held: field(x, "held")?
                    .as_array()?
                    .iter()
                    .map(|h| {
                        Some((
                            read_seed(field(h, "seed")?)?,
                            read_letter(field(h, "letter")?)?,
                        ))
                    })
                    .collect::<Option<_>>()?,
                lost: Vec::new(),
            };
        }
        {
            if let Some(x) = top.get("keys") {
                m.keys = x
                    .as_array()?
                    .iter()
                    .enumerate()
                    .map(|(seat, t)| {
                        let mut k = KeyField::default();
                        let _ = k.edit(seat, t.as_str()?);
                        Some(k)
                    })
                    .collect::<Option<_>>()?;
            }
            if let Some(x) = top.get("key_ids") {
                m.key_ids = x
                    .as_array()?
                    .iter()
                    .map(|h| {
                        Some((
                            read_seed(field(h, "seed")?)?,
                            read_opt_letter(field(h, "letter")?)?,
                        ))
                    })
                    .collect::<Option<_>>()?;
            }
        }
        // Each counter is at least one above the highest loaded id.
        let above = |max: Option<u32>| max.map_or(0, |n| n.saturating_add(1));
        m.next_id = m.next_id.max(above(m.rows.iter().map(|r| r.id.0).max()));
        m.people.next_id = m
            .people
            .next_id
            .max(above(m.people.rows.iter().map(|p| p.id.0).max()));
        m.plane.next_id = m
            .plane
            .next_id
            .max(above(m.plane.refuges.iter().map(|r| r.id.0).max()));
        m.plane.next_path = m.plane.next_path.max(above(
            m.plane
                .refuges
                .iter()
                .flat_map(|r| r.paths.iter().map(|p| p.id.0))
                .max(),
        ));
        if let Some(x) = top.get("heir_date") {
            m.heir_date = if x.as_str() == Some("keep") {
                super::heir_date::DateAnswer::Keep
            } else {
                super::heir_date::DateAnswer::Take(
                    u32::try_from(x.as_u64()?)
                        .ok()
                        .filter(|h| (1..500_000_000).contains(h))?,
                )
            };
        }
        if let Some(x) = top.get("dates_answered") {
            m.dates_answered = x
                .as_array()?
                .iter()
                .map(|p| Some(PathId(u32::try_from(p.as_u64()?).ok()?)))
                .collect::<Option<_>>()?;
        }
        // People and plane are read above, so each tick is set for what the draft holds.
        if let Some(x) = top.get("needs_ticked") {
            for id in x.as_array()? {
                m.set_needs_tick(RefugeId(u32_of(id)?), true);
            }
        }
        if let Some(x) = top.get("step") {
            let n = u8::try_from(x.as_u64()?)
                .ok()
                .filter(|n| (1..=6).contains(n))?;
            m.current = n;
        }
        // W2-15: each seed's make is kept in `sitting`.
        let seeds = m.build_seeds();
        let on_preset = m.preset_seeds();
        m.makes.sync(&seeds, |s| on_preset.contains(&s));
        for e in field(top.get("sitting")?, "make")?.as_array()? {
            let s = read_seed(field(e, "seed")?)?;
            let make = make_of_word(field(e, "make")?.as_str()?)?;
            if seeds.contains(&s) {
                m.makes.set(s, make);
                // MOH A4: the passphrase flag; a draft from before it has none.
                if e.get("passphrase").and_then(Value::as_bool) == Some(true)
                    && !m.passphrases.contains(&s)
                {
                    m.passphrases.push(s);
                }
            }
        }
        m.words_qr = top.get("sitting")?.get("words_qr").and_then(Value::as_bool) == Some(true);
        // W2-15 `known`: only a brought seed of this model counts; a missing key means none.
        if let Some(k) = top.get("sitting")?.get("known") {
            for e in k.as_array()? {
                let s = read_seed(e)?;
                if seeds.contains(&s)
                    && m.makes.get(s) == Some(Make::Existing)
                    && !m.brought_known.contains(&s)
                {
                    m.brought_known.push(s);
                }
            }
        }
        m.fall_back();
        m.load_sitting(top.get("sitting")?)?;
        Some(m)
    }
}

// ---- reading ---------------------------------------------------------------

pub(super) fn field<'a>(v: &'a Value, name: &str) -> Option<&'a Value> {
    v.as_object()?.get(name)
}

fn u32_of(v: &Value) -> Option<u32> {
    u32::try_from(v.as_u64()?).ok()
}

fn read_letter(v: &Value) -> Option<char> {
    let mut it = v.as_str()?.chars();
    let c = it.next()?;
    it.next().is_none().then_some(c)
}

fn read_opt_letter(v: &Value) -> Option<Option<char>> {
    if v.is_null() {
        Some(None)
    } else {
        read_letter(v).map(Some)
    }
}

fn read_letters(v: &Value) -> Option<BTreeSet<char>> {
    v.as_array()?.iter().map(read_letter).collect()
}

fn read_heir_card(v: &Value) -> Option<HeirCard> {
    if let Some(w) = v.as_str() {
        return match w {
            "sealed" => Some(HeirCard::Sealed),
            "open" => Some(HeirCard::Open),
            _ => None,
        };
    }
    let o: &Map<String, Value> = v.as_object()?;
    let id = o.get("executor")?;
    if o.len() != 1 {
        return None;
    }
    Some(HeirCard::Executor(if id.is_null() {
        None
    } else {
        Some(RowId(u32_of(id)?))
    }))
}

pub(super) fn read_seed(v: &Value) -> Option<SeedId> {
    let kind = match field(v, "kind")?.as_str()? {
        "creator" => SeedKind::Creator,
        "cosigner" => SeedKind::Cosigner,
        "heir" => SeedKind::Heir,
        "emergency" => SeedKind::Emergency,
        _ => return None,
    };
    let n = u32_of(field(v, "n")?)?;
    if !(1..=16).contains(&n) || (kind == SeedKind::Emergency && n != 1) {
        return None;
    }
    Some(SeedId {
        n,
        person: RowId(u32_of(field(v, "person")?)?),
        kind,
    })
}

fn read_row(v: &Value) -> Option<Row> {
    let sets = field(v, "sets")?.as_array()?;
    if sets.len() != 3 {
        return None;
    }
    let mut out: [BTreeSet<char>; 3] = Default::default();
    for (slot, x) in out.iter_mut().zip(sets) {
        *slot = read_letters(x)?;
    }
    Some(Row {
        id: RowId(u32_of(field(v, "id")?)?),
        ticks: read_four(field(v, "ticks")?, Value::as_bool)?,
        numbers: read_four(field(v, "numbers")?, u32_of)?,
        name: field(v, "name")?.as_str()?.to_owned(),
        sets: out,
        heir_card: read_heir_card(field(v, "heir_card")?)?,
    })
}

fn read_four<T: Copy + Default>(v: &Value, one: impl Fn(&Value) -> Option<T>) -> Option<[T; 4]> {
    let a = v.as_array()?;
    if a.len() != 4 {
        return None;
    }
    let mut out = [T::default(); 4];
    for (slot, x) in out.iter_mut().zip(a) {
        *slot = one(x)?;
    }
    Some(out)
}

fn read_person(v: &Value) -> Option<Person> {
    Some(Person {
        id: RowId(u32_of(field(v, "id")?)?),
        name: field(v, "name")?.as_str()?.to_owned(),
        ticks: read_four(field(v, "ticks")?, Value::as_bool)?,
        numbers: read_four(field(v, "numbers")?, u32_of)?,
        heir_card: read_heir_card(field(v, "heir_card")?)?,
    })
}

fn read_people(v: &Value) -> Option<People> {
    Some(People {
        rows: field(v, "rows")?
            .as_array()?
            .iter()
            .map(read_person)
            .collect::<Option<_>>()?,
        next_id: u32_of(field(v, "next_id")?)?,
    })
}

fn read_path(v: &Value) -> Option<Path> {
    let kind = match field(v, "kind")?.as_str()? {
        "primary_heir" => PathKind::PrimaryHeir,
        "secondary_heir" => PathKind::SecondaryHeir,
        "multisig" => PathKind::Multisig,
        "decaying" => PathKind::Decaying,
        "emergency" => PathKind::Emergency,
        _ => return None,
    };
    let unit = match field(v, "unit")?.as_str()? {
        "blocks" => Unit::Blocks,
        "days" => Unit::Days,
        _ => return None,
    };
    let nb_mode = match field(v, "nb_mode")?.as_str()? {
        "blocks" => NbMode::Blocks,
        "date" => NbMode::Date,
        _ => return None,
    };
    let people = field(v, "people")?
        .as_array()?
        .iter()
        .map(|x| Some(RowId(u32_of(x)?)))
        .collect::<Option<Vec<_>>>()?;
    if people.is_empty() || people.len() > super::menu::checks::MAX_SEEDS {
        return None;
    }
    for (i, person) in people.iter().enumerate() {
        if people[..i].contains(person)
            && (!matches!(kind, PathKind::Multisig | PathKind::Decaying)
                || people[i - 1] != *person)
        {
            return None;
        }
    }
    Some(Path {
        id: PathId(u32_of(field(v, "id")?)?),
        kind,
        people,
        keys: u32_of(field(v, "keys")?)?,
        keys_after: u32_of(field(v, "keys_after")?)?,
        unit,
        decay: field(v, "decay")?.as_str()?.to_owned(),
        wait_on: field(v, "wait_on")?.as_bool()?,
        wait: field(v, "wait")?.as_str()?.to_owned(),
        nb_on: field(v, "nb_on")?.as_bool()?,
        nb_mode,
        nb: field(v, "nb")?.as_str()?.to_owned(),
        catalog_deadline: false,
    })
}

fn read_refuge(v: &Value) -> Option<Refuge> {
    let band = match field(v, "band")?.as_str()? {
        "everyday" => Band::Everyday,
        "middle" => Band::Middle,
        "vault" => Band::Vault,
        _ => return None,
    };
    let catalog = match v.get("catalog") {
        Some(value) => Some(preset_entry(value.as_str()?)?.0),
        None => None,
    };
    let mut paths: Vec<Path> = field(v, "paths")?
        .as_array()?
        .iter()
        .map(read_path)
        .collect::<Option<_>>()?;
    if let Some(name) = catalog {
        let spec = super::overview::preset_paths(name)?;
        if paths.len() != spec.len() {
            return None;
        }
        let mut used = Vec::new();
        let overrides = match v.get("catalog_terms") {
            None => None,
            Some(value) => {
                let terms = value.as_array()?;
                if terms.len() != paths.len() {
                    return None;
                }
                Some(terms)
            }
        };
        for (index, (path, (kind, seats, keys))) in paths.iter_mut().zip(spec).enumerate() {
            if path.people.len() != seats.len()
                || path.people.iter().any(|id| {
                    let duplicate = used.contains(id);
                    used.push(*id);
                    duplicate
                })
            {
                return None;
            }
            let mut expected = Path::new(path.id, kind, path.people.clone(), None);
            expected.set_catalog_terms(name, keys);
            if let Some(terms) = overrides {
                let value = u32_of(&terms[index])?;
                if value != expected.catalog_field().1 {
                    expected.apply_catalog_value(value).ok()?;
                }
            }
            if path_value(path) != path_value(&expected) {
                return None;
            }
            *path = expected;
        }
    }
    Some(Refuge {
        catalog,
        id: RefugeId(u32_of(field(v, "id")?)?),
        band,
        name: field(v, "name")?.as_str()?.to_owned(),
        paths,
        classic: field(v, "classic")?.as_bool()?,
    })
}

fn read_plane(v: &Value) -> Option<Plane> {
    Some(Plane {
        refuges: field(v, "refuges")?
            .as_array()?
            .iter()
            .map(read_refuge)
            .collect::<Option<_>>()?,
        next_id: u32_of(field(v, "next_id")?)?,
        next_path: u32_of(field(v, "next_path")?)?,
    })
}
