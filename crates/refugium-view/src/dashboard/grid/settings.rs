//! The grid's settings of one Refugium (design/SPEC_grid.md GR-9.8, GR-21 item 6; SPEC_no_trace 4.7
//! and 4.8): the order, Your order and the dismissed notices. They live in memory for one run of
//! the app, and in the save file's record 0x0016, UTF-8 JSON `{"v":1,"wallet":"watch-…",
//! "order":..,"yours":[..],"dismissed":[..]}`. A dismissed entry is SHA-256(set id + "\n" + txid +
//! ":" + vout). Nothing of it goes into the config folder.

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::order::Order;
use crate::restore::run::wallet_name;

/// What is kept of one Refugium.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Record {
    /// The active order.
    pub order: Order,
    /// Your order, as refuge numbers k.
    pub yours: Vec<usize>,
    /// The dismissed banner entries (hex hashes), GR-12.3.
    pub dismissed: Vec<String>,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A dismissed entry: SHA-256(set id + "\n" + txid hex + ":" + vout decimal), lowercase hex.
pub fn dismissed_entry(set_id: &str, txid: &str, vout: u32) -> String {
    hex(&Sha256::digest(
        format!("{set_id}\n{txid}:{vout}").as_bytes(),
    ))
}

/// The settings of the Refugium shown, in memory.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Store {
    set_id: Option<String>,
    record: Record,
    changes: u64,
}

fn strings(v: &Value) -> Option<Vec<String>> {
    (v.as_array()?.iter())
        .map(|s| s.as_str().map(str::to_owned))
        .collect()
}

/// The record 0x0016 of `wallet`; `None` when it is another wallet's or has another shape.
fn read(bytes: &[u8], wallet: &str) -> Option<Record> {
    let v: Value = serde_json::from_slice(bytes).ok()?;
    let o = v.as_object()?;
    if o.len() != 5 || o.get("v")?.as_u64()? != 1 || o.get("wallet")?.as_str()? != wallet {
        return None;
    }
    let yours = (o.get("yours")?.as_array()?.iter())
        .map(|n| n.as_u64().and_then(|n| usize::try_from(n).ok()))
        .collect::<Option<Vec<_>>>()?;
    Some(Record {
        order: Order::parse(o.get("order")?.as_str()?)?,
        yours,
        dismissed: strings(o.get("dismissed")?)?,
    })
}

impl Store {
    /// The settings of the Refugium with `set_id`: the save file's record when `held` is one of
    /// this Refugium, else the default (Creation order, nothing else).
    pub fn open(set_id: &str, held: Option<&[u8]>) -> Store {
        Store {
            set_id: Some(set_id.to_owned()),
            record: held
                .and_then(|b| read(b, &wallet_name(set_id)))
                .unwrap_or_default(),
            changes: 0,
        }
    }

    /// The Refugium these settings are of; `None` before one was shown.
    pub fn set_id(&self) -> Option<&str> {
        self.set_id.as_deref()
    }

    /// The settings.
    pub fn record(&self) -> &Record {
        &self.record
    }

    /// How often the settings changed since they were opened.
    pub fn changes(&self) -> u64 {
        self.changes
    }

    /// Keep `record`; the same one again is no change.
    pub fn set(&mut self, record: Record) {
        if record != self.record {
            self.record = record;
            self.changes += 1;
        }
    }

    /// The save file's record 0x0016 when it has to be written: something changed, and the file
    /// holds other bytes.
    pub fn due(&self, held: Option<&[u8]>) -> Option<Vec<u8>> {
        let set_id = self.set_id.as_deref().filter(|id| !id.is_empty())?;
        if self.changes == 0 {
            return None;
        }
        let r = &self.record;
        let bytes = json!({
            "v": 1,
            "wallet": wallet_name(set_id),
            "order": r.order.key(),
            "yours": r.yours,
            "dismissed": r.dismissed,
        })
        .to_string()
        .into_bytes();
        (held != Some(bytes.as_slice())).then_some(bytes)
    }
}
