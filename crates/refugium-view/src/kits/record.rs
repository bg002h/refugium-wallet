//! The kits record, kind `0x0013`: UTF-8 JSON (spec 5.4).

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

// Value objects retain only the last occurrence of a key. Check location
// keys on the wire first, including equivalent JSON escapes.
#[derive(serde::Deserialize)]
struct Locations {
    #[serde(rename = "people")]
    _people: Vec<PersonLocations>,
}

#[derive(serde::Deserialize)]
struct PersonLocations {
    #[serde(rename = "where", deserialize_with = "unique_locations")]
    _locations: (),
}

fn unique_locations<'de, D: serde::Deserializer<'de>>(d: D) -> Result<(), D::Error> {
    struct Keys;
    impl<'de> serde::de::Visitor<'de> for Keys {
        type Value = ();

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            // not words: Serde diagnostic for the seat-location map in a kit record.
            f.write_str("one location per seat")
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
            let mut seen = std::collections::BTreeSet::new();
            while let Some(key) = map.next_key::<String>()? {
                if !seen.insert(key) {
                    // not words: Serde diagnostic for the seat-location map in a kit record.
                    return Err(serde::de::Error::custom("duplicate seat location"));
                }
                map.next_value::<serde::de::IgnoredAny>()?;
            }
            Ok(())
        }
    }
    d.deserialize_map(Keys)
}

/// The most requests a record keeps; the oldest is dropped.
pub const MAX_REQUESTS: usize = 32;

/// A text enum of the record: its values, each with its word.
macro_rules! words {
    ($(#[$doc:meta])* $name:ident { $($(#[$v:meta])* $variant:ident = $word:literal,)+ }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name {
            $($(#[$v])* #[doc = $word] $variant,)+
        }

        impl $name {
            /// The record's word.
            pub fn word(self) -> &'static str {
                match self {
                    $($name::$variant => $word,)+
                }
            }

            fn read(v: &Value) -> Option<$name> {
                match v.as_str()? {
                    $($word => Some($name::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

words!(
    /// A person's part.
    Role { Owner = "owner", CoSigner = "co-signer", Heir = "heir", }
);
words!(
    /// KP-01's answer.
    Keep { Kits = "kits", Later = "later", }
);
words!(
    /// KP-10's answer for one seed.
    Where { InBox = "box", Person = "person", }
);
words!(
    /// What a kit's cards are.
    Form { Steel = "steel", Paper = "paper", }
);
words!(
    /// How a kit was packed.
    Pack { Bag = "bag", Pouch = "pouch", }
);
words!(
    /// The word a kit was given with.
    GivenWord { Title = "title", Seal = "seal", Holder = "holder", }
);
words!(
    /// Why a kit is gone.
    GoneHow { Lost = "lost", Destroyed = "destroyed", }
);

/// One check file already read, or one seed of a kit started again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Used {
    /// The seat of the check file's `seed` line.
    pub seat: u8,
    /// The day.
    pub day: String,
}

/// One saved kit request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    /// Its number, 32 hex digits.
    pub id: String,
    /// SHA-256 of its bytes.
    pub sha256: String,
    /// The day it was saved.
    pub saved: String,
    /// The seats it is used up for.
    pub used: Vec<Used>,
}

/// One seed with a checked second copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeedEntry {
    /// The seed's letter.
    pub letter: String,
    /// Its seat.
    pub seat: u8,
    /// `steel`, `paper` or `have`.
    pub copy: String,
    /// `plate` or `root`.
    pub from: String,
    /// Whether a passphrase was typed.
    pub passphrase: bool,
    /// `erased`, `left` or `unused`.
    pub seedhammer: String,
    /// The check code.
    pub code: String,
    /// The day the check file was read.
    pub read: String,
    /// The request's number.
    pub request: String,
}

/// `packed`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packed {
    /// The day.
    pub day: String,
    /// A bag or a pouch.
    pub how: Pack,
    /// The bag's number.
    pub bag: String,
}

/// `given`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Given {
    /// The day.
    pub day: String,
    /// The word it was given with.
    pub word: GivenWord,
}

/// `gone`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gone {
    /// The day.
    pub day: String,
    /// Lost or destroyed.
    pub how: GoneHow,
}

/// One yearly look, or somebody else's hands (KP-77). `ok` false: the seed may be copied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seal {
    /// The day.
    pub day: String,
    /// Whether it was closed.
    pub ok: bool,
}

/// One person of the record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonState {
    /// The name.
    pub name: String,
    /// The part.
    pub role: Role,
    /// Every seat of the person, rising.
    pub seats: Vec<u8>,
    /// KP-10's answers, by seat.
    pub wheres: BTreeMap<u8, Where>,
    /// KP-11's answer.
    pub oldbag: Option<bool>,
    /// The seeds with a checked second copy.
    pub seeds: Vec<SeedEntry>,
    /// Steel or paper.
    pub form: Form,
    /// The list's hash.
    pub list: String,
    /// One tick per code, in kit order.
    pub ticks: Vec<bool>,
    /// The day the page was made.
    pub page: Option<String>,
    /// The day the holder typed `arranged`.
    pub arranged: Option<String>,
    /// Packed.
    pub packed: Option<Packed>,
    /// Given.
    pub given: Option<Given>,
    /// Gone.
    pub gone: Option<Gone>,
    /// The yearly looks.
    pub seals: Vec<Seal>,
}

impl PersonState {
    /// The kit was lost or stolen.
    pub fn lost(&self) -> bool {
        self.gone.as_ref().is_some_and(|g| g.how == GoneHow::Lost)
    }

    /// A seal was found open, or somebody else had the kit: a seed may be copied.
    pub fn opened(&self) -> bool {
        self.seals.iter().any(|s| !s.ok)
    }

    /// A person about whom nothing is known yet, over a list of `codes` codes.
    pub fn new(name: String, role: Role, seats: Vec<u8>, list: String, codes: usize) -> Self {
        PersonState {
            name,
            role,
            seats,
            wheres: BTreeMap::new(),
            oldbag: None,
            seeds: Vec::new(),
            form: Form::Steel,
            list,
            ticks: vec![false; codes],
            page: None,
            arranged: None,
            packed: None,
            given: None,
            gone: None,
            seals: Vec::new(),
        }
    }
}

/// The whole record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitsRecord {
    /// The setup's set id.
    pub set: String,
    /// The setup's card digest.
    pub card: String,
    /// The saved requests, oldest first.
    pub requests: Vec<Request>,
    /// KP-01's answer.
    pub keep: Option<Keep>,
    /// The day the holder said the coins are in new wallets.
    pub moved: Option<String>,
    /// The people.
    pub people: Vec<PersonState>,
}

impl KitsRecord {
    /// An empty record for a card.
    pub fn new(set: &str, card: &str) -> KitsRecord {
        KitsRecord {
            set: set.to_owned(),
            card: card.to_owned(),
            requests: Vec::new(),
            keep: None,
            moved: None,
            people: Vec::new(),
        }
    }

    /// Read the bytes; `None` for another `v`, an unknown member or a wrong type (KP-07: the
    /// bytes are then kept as they are).
    pub fn read(bytes: &[u8]) -> Option<KitsRecord> {
        serde_json::from_slice::<Locations>(bytes).ok()?;
        let v: Value = serde_json::from_slice(bytes).ok()?;
        let m = object(
            &v,
            &["v", "set", "card", "requests", "keep", "moved", "people"],
        )?;
        if m.get("v")?.as_u64()? != 1 {
            return None;
        }
        let requests = list(m.get("requests")?, request)?;
        if requests.len() > MAX_REQUESTS {
            return None;
        }
        Some(KitsRecord {
            set: text(m.get("set")?)?,
            card: text(m.get("card")?)?,
            requests,
            keep: optional(m.get("keep")?, Keep::read)?,
            moved: optional(m.get("moved")?, day)?,
            people: list(m.get("people")?, person)?,
        })
    }

    /// The record's bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        let requests: Vec<Value> = self
            .requests
            .iter()
            .map(|r| {
                let used: Vec<Value> = r
                    .used
                    .iter()
                    .map(|u| json!({"seat": u.seat, "day": u.day}))
                    .collect();
                json!({"id": r.id, "sha256": r.sha256, "saved": r.saved, "used": used})
            })
            .collect();
        let people: Vec<Value> = self.people.iter().map(person_value).collect();
        json!({
            "v": 1,
            "set": self.set,
            "card": self.card,
            "requests": requests,
            "keep": self.keep.map(Keep::word),
            "moved": self.moved,
            "people": people,
        })
        .to_string()
        .into_bytes()
    }
}

fn person_value(p: &PersonState) -> Value {
    let wheres: Map<String, Value> = p
        .wheres
        .iter()
        .map(|(s, w)| (s.to_string(), Value::from(w.word())))
        .collect();
    let seeds: Vec<Value> = p
        .seeds
        .iter()
        .map(|s| {
            json!({"letter": s.letter, "seat": s.seat, "copy": s.copy, "from": s.from,
                "passphrase": s.passphrase, "seedhammer": s.seedhammer, "code": s.code,
                "read": s.read, "request": s.request})
        })
        .collect();
    let ticks: String = p.ticks.iter().map(|t| if *t { '1' } else { '0' }).collect();
    let seals: Vec<Value> = p
        .seals
        .iter()
        .map(|s| json!({"day": s.day, "ok": s.ok}))
        .collect();
    json!({
        "name": p.name,
        "role": p.role.word(),
        "seats": p.seats,
        "where": wheres,
        "oldbag": p.oldbag,
        "seeds": seeds,
        "form": p.form.word(),
        "list": p.list,
        "ticks": ticks,
        "page": p.page.as_ref().map(|d| json!({"made": d})),
        "arranged": p.arranged,
        "packed": p.packed.as_ref().map(|x| json!({"day": x.day, "how": x.how.word(), "bag": x.bag})),
        "given": p.given.as_ref().map(|x| json!({"day": x.day, "word": x.word.word()})),
        "gone": p.gone.as_ref().map(|x| json!({"day": x.day, "how": x.how.word()})),
        "seals": seals,
    })
}

/// An object holding exactly `members`.
fn object<'a>(v: &'a Value, members: &[&str]) -> Option<&'a Map<String, Value>> {
    let m = v.as_object()?;
    (m.len() == members.len() && members.iter().all(|k| m.contains_key(*k))).then_some(m)
}

fn list<T>(v: &Value, f: impl Fn(&Value) -> Option<T>) -> Option<Vec<T>> {
    v.as_array()?.iter().map(f).collect()
}

/// `null`, or a value `f` reads.
#[allow(clippy::option_option)]
fn optional<T>(v: &Value, f: impl Fn(&Value) -> Option<T>) -> Option<Option<T>> {
    if v.is_null() {
        Some(None)
    } else {
        f(v).map(Some)
    }
}

fn text(v: &Value) -> Option<String> {
    v.as_str().map(str::to_owned)
}

/// A day, `YYYY-MM-DD`.
fn day(v: &Value) -> Option<String> {
    let s = v.as_str()?;
    let ok = s.len() == 10
        && s.bytes().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        });
    ok.then(|| s.to_owned())
}

fn seat(v: &Value) -> Option<u8> {
    u8::try_from(v.as_u64()?).ok()
}

fn one_of(v: &Value, words: &[&str]) -> Option<String> {
    text(v).filter(|s| words.contains(&s.as_str()))
}

fn request(v: &Value) -> Option<Request> {
    let m = object(v, &["id", "sha256", "saved", "used"])?;
    Some(Request {
        id: text(m.get("id")?)?,
        sha256: text(m.get("sha256")?)?,
        saved: day(m.get("saved")?)?,
        used: list(m.get("used")?, |v| {
            let m = object(v, &["seat", "day"])?;
            Some(Used {
                seat: seat(m.get("seat")?)?,
                day: day(m.get("day")?)?,
            })
        })?,
    })
}

fn seed_entry(v: &Value) -> Option<SeedEntry> {
    let m = object(
        v,
        &[
            "letter",
            "seat",
            "copy",
            "from",
            "passphrase",
            "seedhammer",
            "code",
            "read",
            "request",
        ],
    )?;
    Some(SeedEntry {
        letter: text(m.get("letter")?)?,
        seat: seat(m.get("seat")?)?,
        copy: one_of(m.get("copy")?, &["steel", "paper", "have"])?,
        from: one_of(m.get("from")?, &["plate", "root"])?,
        passphrase: m.get("passphrase")?.as_bool()?,
        seedhammer: one_of(m.get("seedhammer")?, &["erased", "left", "unused"])?,
        code: text(m.get("code")?)?,
        read: day(m.get("read")?)?,
        request: text(m.get("request")?)?,
    })
}

fn person(v: &Value) -> Option<PersonState> {
    let m = object(
        v,
        &[
            "name", "role", "seats", "where", "oldbag", "seeds", "form", "list", "ticks", "page",
            "arranged", "packed", "given", "gone", "seals",
        ],
    )?;
    let seats = list(m.get("seats")?, seat)?;
    if !seats.is_sorted_by(|a, b| a < b) {
        return None;
    }
    let mut wheres = BTreeMap::new();
    for (k, w) in m.get("where")?.as_object()? {
        // A seat in decimal, without a leading zero.
        let s: u8 = k.parse().ok()?;
        let place = Where::read(w)?;
        if s.to_string() != *k {
            return None;
        }
        // Earlier versions of this program left the answer of a seat the person no longer has.
        // It says nothing now, so it is left out: refusing it would lock the page for good.
        if seats.contains(&s) {
            wheres.insert(s, place);
        }
    }
    Some(PersonState {
        name: text(m.get("name")?)?,
        role: Role::read(m.get("role")?)?,
        seats,
        wheres,
        oldbag: optional(m.get("oldbag")?, Value::as_bool)?,
        seeds: list(m.get("seeds")?, seed_entry)?,
        form: Form::read(m.get("form")?)?,
        list: text(m.get("list")?)?,
        ticks: m
            .get("ticks")?
            .as_str()?
            .chars()
            .map(|c| match c {
                '0' => Some(false),
                '1' => Some(true),
                _ => None,
            })
            .collect::<Option<Vec<bool>>>()?,
        page: optional(m.get("page")?, |v| day(object(v, &["made"])?.get("made")?))?,
        arranged: optional(m.get("arranged")?, day)?,
        packed: optional(m.get("packed")?, |v| {
            let m = object(v, &["day", "how", "bag"])?;
            Some(Packed {
                day: day(m.get("day")?)?,
                how: Pack::read(m.get("how")?)?,
                bag: text(m.get("bag")?)?,
            })
        })?,
        given: optional(m.get("given")?, |v| {
            let m = object(v, &["day", "word"])?;
            Some(Given {
                day: day(m.get("day")?)?,
                word: GivenWord::read(m.get("word")?)?,
            })
        })?,
        gone: optional(m.get("gone")?, |v| {
            let m = object(v, &["day", "how"])?;
            Some(Gone {
                day: day(m.get("day")?)?,
                how: GoneHow::read(m.get("how")?)?,
            })
        })?,
        seals: list(m.get("seals")?, |v| {
            let m = object(v, &["day", "ok"])?;
            Some(Seal {
                day: day(m.get("day")?)?,
                ok: m.get("ok")?.as_bool()?,
            })
        })?,
    })
}
