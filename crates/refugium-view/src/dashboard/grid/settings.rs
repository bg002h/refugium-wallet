//! The grid's local settings (design/SPEC_grid.md GR-9.8, GR-21 item 6): one file `grid-settings` in
//! the app-data folder, UTF-8 JSON `{"v":1,"refugia":{"<hex key>":{"order":..,"yours":[..],
//! "dismissed":[..]}}}`. The key is SHA-256("refugium-grid\n" + the set id as mr prints it), a dismissed
//! entry SHA-256(set id + "\n" + txid + ":" + vout), so the file names no coin and no set id in clear. The hashes are unsalted: whoever holds the set id can test a candidate coin against the file, as the node's watch wallet on this computer names every coin in clear anyway.
//! Written as the save file is (`.tmp`, flush, rename); a failure is silent, a convenience.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::order::Order;

/// The file's name in the app-data folder.
pub const FILE: &str = "grid-settings";

/// What the file keeps of one Refugium.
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

/// The record's key: SHA-256("refugium-grid\n" + the set id), lowercase hex.
pub fn key(set_id: &str) -> String {
    hex(&Sha256::digest(
        format!("refugium-grid\n{set_id}").as_bytes(),
    ))
}

/// A dismissed entry: SHA-256(set id + "\n" + txid hex + ":" + vout decimal), lowercase hex.
pub fn dismissed_entry(set_id: &str, txid: &str, vout: u32) -> String {
    hex(&Sha256::digest(
        format!("{set_id}\n{txid}:{vout}").as_bytes(),
    ))
}

/// The settings of every Refugium this computer has opened, and where they are kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Store {
    path: Option<PathBuf>,
    records: BTreeMap<String, Record>,
}

fn parse(text: &str) -> Option<BTreeMap<String, Record>> {
    let v: Value = serde_json::from_str(text).ok()?;
    if v.get("v")?.as_u64()? != 1 {
        return None;
    }
    let mut out = BTreeMap::new();
    for (k, r) in v.get("refugia")?.as_object()? {
        let order = Order::parse(r.get("order")?.as_str()?)?;
        let yours = r
            .get("yours")?
            .as_array()?
            .iter()
            .map(|n| n.as_u64().and_then(|n| usize::try_from(n).ok()))
            .collect::<Option<Vec<_>>>()?;
        let dismissed = r
            .get("dismissed")?
            .as_array()?
            .iter()
            .map(|s| s.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()?;
        out.insert(
            k.clone(),
            Record {
                order,
                yours,
                dismissed,
            },
        );
    }
    Some(out)
}

impl Store {
    /// The settings kept in `dir` (the app-data folder); `None` keeps them for the session only. A file
    /// that is missing, does not parse or has another `v` reads as absent.
    pub fn open(dir: Option<&Path>) -> Store {
        let path = dir.map(|d| d.join(FILE));
        let records = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| parse(&t))
            .unwrap_or_default();
        Store { path, records }
    }

    /// The record of the Refugium with `set_id`; the default (Creation order, nothing else) when absent.
    pub fn record(&self, set_id: &str) -> Record {
        self.records.get(&key(set_id)).cloned().unwrap_or_default()
    }

    /// Keep `record` for `set_id` and write the file; the other Refugia's records stay. The write is
    /// silent when it fails: the choice applies for the session.
    pub fn set(&mut self, set_id: &str, record: Record) {
        // Write only this change over the latest persisted choices. In particular,
        // do not re-publish stale records this session loaded on opening.
        let mut latest = self
            .path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| parse(&t))
            .unwrap_or_else(|| self.records.clone());
        for (k, r) in &latest {
            self.records.entry(k.clone()).or_insert_with(|| r.clone());
        }
        latest.insert(key(set_id), record.clone());
        self.records.insert(key(set_id), record);
        let _ = self.write(&latest);
    }

    fn write(&self, records: &BTreeMap<String, Record>) -> Option<()> {
        let path = self.path.as_ref()?;
        let refugia: serde_json::Map<String, Value> = records
            .iter()
            .map(|(k, r)| {
                (
                    k.clone(),
                    json!({"order": r.order.key(), "yours": r.yours, "dismissed": r.dismissed}),
                )
            })
            .collect();
        let text = serde_json::to_string(&json!({"v": 1, "refugia": refugia})).ok()?;
        std::fs::create_dir_all(path.parent()?).ok()?;
        let tmp = path.with_extension("tmp");
        let mut f = std::fs::File::create(&tmp).ok()?;
        f.write_all(text.as_bytes()).ok()?;
        f.flush().ok()?;
        f.sync_all().ok()?;
        drop(f);
        std::fs::rename(&tmp, path).ok()
    }
}
