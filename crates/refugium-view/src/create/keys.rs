//! Step 3's key fields (UI §8.3 step 3, "A key in another wallet's form";
//! ruling PMD-7h): the seed rule on every edit (§4.6.1), then the
//! whitespace rule, the seat label and the SLIP-132 check, in that order.

use crate::create::texts;
use crate::field_guard;

/// The eight prefixes of a key in another wallet's form (§8.3).
pub(crate) const SLIP132: [&str; 8] = [
    "Vpub", "Upub", "vpub", "upub", "Zpub", "Ypub", "zpub", "ypub",
];

/// One seat's key field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyField {
    pub(in crate::create) text: String,
    pub(in crate::create) refusal: Option<String>,
    pub(in crate::create) cleared: bool,
    pub(in crate::create) record: Option<String>,
}

/// An empty field, for a seat the template does not have.
pub(crate) static EMPTY: KeyField = KeyField {
    text: String::new(),
    refusal: None,
    cleared: false,
    record: None,
};

impl KeyField {
    /// What the field holds.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Why the field's text gives no record (the seed rule, PMD-7h's label
    /// text, or the SLIP-132 text).
    pub fn refusal(&self) -> Option<String> {
        self.refusal.clone()
    }

    /// "Cleared: …", from a change that cleared the field until its next
    /// edit (PMD-7j).
    pub fn cleared_text(&self) -> Option<&'static str> {
        self.cleared.then_some(texts::CLEARED)
    }

    /// The seat's key record, `@<j>=<record>`, when the text gives one.
    pub fn record(&self) -> Option<String> {
        self.record.clone()
    }

    /// The holder edited the field (seat `seat`). Returns whether the seed
    /// rule refused it (the field is then empty).
    pub(crate) fn edit(&mut self, seat: usize, raw: &str) -> bool {
        self.cleared = false;
        if let Err(r) = field_guard::check(raw) {
            self.text.clear();
            self.refusal = Some(r.text().to_owned());
            self.record = None;
            return true;
        }
        self.text = raw.to_owned();
        match normalise(seat, raw) {
            Checked::Empty => {
                self.refusal = None;
                self.record = None;
            }
            Checked::Refused(t) => {
                self.refusal = Some(t);
                self.record = None;
            }
            Checked::Record(r) => {
                self.refusal = None;
                self.record = Some(r);
            }
        }
        false
    }

    /// A change cleared the field: empty, with "Cleared: …" when it held
    /// text.
    /// Returns whether it held text (only then does the Cleared text show).
    pub(crate) fn clear(&mut self) -> bool {
        let held = !self.text.is_empty() || self.record.is_some();
        if held {
            self.cleared = true;
        }
        self.text.clear();
        self.refusal = None;
        self.record = None;
        held
    }
}

enum Checked {
    Empty,
    Refused(String),
    Record(String),
}

/// PMD-7h: the whitespace rule, then a leading `@<j>=` equal to the field's
/// own seat dropped and any other `@<k>=` refused, then the SLIP-132 check.
fn normalise(seat: usize, raw: &str) -> Checked {
    let v = field_guard::value(raw);
    if v.is_empty() {
        return Checked::Empty;
    }
    let body = match leading_label(&v) {
        Some((k, rest)) if k.parse::<usize>().ok() == Some(seat) => rest,
        Some((k, _)) => return Checked::Refused(texts::label_refusal(k)),
        None => v.as_str(),
    };
    let key = match body.strip_prefix('[') {
        Some(after) => after.split_once(']').map_or(after, |(_, k)| k),
        None => body,
    };
    if let Some(p) = SLIP132.iter().find(|p| key.starts_with(*p)) {
        return Checked::Refused(texts::slip132_refusal(
            p,
            match refugium_node::node::Network::session().kind() {
                refugium_node::node::Kind::Main => "xpub",
                refugium_node::node::Kind::Signet
                | refugium_node::node::Kind::Testnet4
                | refugium_node::node::Kind::Regtest => "tpub",
            },
        ));
    }
    Checked::Record(format!("@{seat}={body}"))
}

/// A leading `@<digits>=`: the digits and the text after the `=`.
fn leading_label(v: &str) -> Option<(&str, &str)> {
    let rest = v.strip_prefix('@')?;
    let end = rest.find(|c: char| !c.is_ascii_digit())?;
    if end == 0 || !rest[end..].starts_with('=') {
        return None;
    }
    Some((&rest[..end], &rest[end + 1..]))
}
