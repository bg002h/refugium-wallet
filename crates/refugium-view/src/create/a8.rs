//! MOH A8: the two records an accepted result writes into a Create-made owner-heir wallet's
//! file, the backup status (`0x0011`, spec W-32) and the wallet state (`0x0012`, spec RW-7).

use serde_json::{Value, json};

/// The receipt item states that give a copy (spec W-32 "Source"): `verified` is checked,
/// `skipped-test-network` is backed up. Any other state (`printed-not-read-back`) gives none.
fn status_of(state: &str) -> Option<&'static str> {
    match state {
        "verified" => Some("checked"),
        "skipped-test-network" => Some(refugium_words::create::BACKED_UP),
        _ => None,
    }
}

/// `ROOT 1` -> `root-1`, `SEED B` -> `seed-b`.
fn slug(label: &str) -> String {
    label
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
}

/// `ROOT 1` -> `Root 1`, `SEED B` -> `Seed B`: the first word capitalised, the rest as written.
fn what_of(label: &str) -> String {
    let mut words = label.split_whitespace();
    let first = words.next().unwrap_or_default().to_lowercase();
    let mut cap = first.chars();
    let head: String = cap
        .next()
        .map(|c| c.to_uppercase().chain(cap).collect())
        .unwrap_or_default();
    std::iter::once(head)
        .chain(words.map(str::to_owned))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The `0x0011` record's bytes from the accepted receipt (never from the draft); `inventory` is
/// the result's `core.inventory` text. `None` when the receipt holds no item list.
#[must_use]
pub fn backup_status_record(receipt: &Value, inventory: &str) -> Option<Vec<u8>> {
    let items = receipt["items"].as_array()?;
    let triples: Vec<Value> = serde_json::from_str::<Value>(inventory)
        .ok()
        .and_then(|v| v.get(1).and_then(Value::as_array).cloned())
        .unwrap_or_default();
    // The inventory's kits, in order of first appearance.
    let mut kits: Vec<(String, Vec<String>)> = Vec::new();
    for t in &triples {
        let title = t[0].as_str().unwrap_or_default();
        if !kits.iter().any(|(k, _)| k == title) {
            kits.push((title.to_owned(), Vec::new()));
        }
    }
    let device_of = |letter: &str| {
        receipt["seeds"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|s| s["letter"] == letter)
            .and_then(|s| s["device"].as_str())
            .map(str::to_owned)
    };
    let mut backups: Vec<Value> = Vec::new();
    for item in items {
        if !matches!(item["kind"].as_str(), Some("seed" | "root")) {
            continue;
        }
        let (Some(label), Some(status)) = (
            item["label"].as_str(),
            item["state"].as_str().and_then(status_of),
        ) else {
            continue;
        };
        let id = slug(label);
        let at = backups
            .iter()
            .position(|b| b["id"] == id)
            .unwrap_or_else(|| {
                let letter = label.strip_prefix("SEED ");
                backups.push(json!({
                    "id": id, "what": what_of(label), "seed": letter,
                    "device": letter.and_then(device_of), "copies": [],
                }));
                backups.len() - 1
            });
        let form = if item["copies"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|c| c["form"] == "steel")
        {
            "steel"
        } else {
            "page"
        };
        let copies = backups[at]["copies"].as_array_mut()?;
        let copy_id = format!("{id}/{}", copies.len() + 1);
        copies.push(json!({"id": copy_id, "form": form, "status": status,
            "mark": null, "marked": null}));
        // The copy sits in the kit of its item: the inventory's, or the item's own `kit`.
        let title = item["kit"].as_str().unwrap_or_default();
        let kit = match kits.iter().position(|(k, _)| k == title) {
            Some(k) => k,
            None => {
                kits.push((title.to_owned(), Vec::new()));
                kits.len() - 1
            }
        };
        kits[kit].1.push(copy_id);
    }
    // A creator sheet gives a `sheet` copy of every backup, in no kit.
    if receipt["creator_sheet"]
        .as_str()
        .is_some_and(|s| s != "none")
    {
        for b in &mut backups {
            let id = b["id"].as_str().unwrap_or_default().to_owned();
            if let Some(copies) = b["copies"].as_array_mut() {
                let copy_id = format!("{id}/{}", copies.len() + 1);
                copies.push(
                    json!({"id": copy_id, "form": "sheet", "status": "backed up",
                    "mark": null, "marked": null}),
                );
            }
        }
    }
    let kits: Vec<Value> = kits
        .into_iter()
        .enumerate()
        .map(|(i, (title, holds))| {
            json!({"id": format!("kit-{}", i + 1), "title": title, "holds": holds,
                "public": "not made", "packed": false, "mark": null, "marked": null})
        })
        .collect();
    serde_json::to_vec(&json!({"schema": 1, "backups": backups, "kits": kits})).ok()
}

/// The UTC date of a Unix time, ISO.
fn iso(secs: u64) -> Option<String> {
    chrono::DateTime::from_timestamp(i64::try_from(secs).ok()?, 0)
        .map(|d| d.format("%Y-%m-%d").to_string())
}

/// The `0x0012` record's bytes of a created wallet from the accepted approval; `name` is the
/// wallet's name and `now` this computer's clock (Unix seconds) at A8. The birth is the
/// approval's chain reference: its height and the UTC date of its median time, or this
/// computer's UTC date when the tip was typed; `fixed` is false.
#[must_use]
pub fn wallet_state_record(approval: &Value, name: &str, now: u64) -> Option<Vec<u8>> {
    let height = approval["height"].as_u64()?;
    let date = match approval["tip_source"].as_str()? {
        "node" => iso(approval["median_time"].as_u64()?)?,
        _ => iso(now)?,
    };
    serde_json::to_vec(&json!({
        "schema": 1,
        "birth": {"chain": approval["network"].as_str()?, "height": height, "date": date,
            "name": name, "fixed": false},
        "scan_from": null, "missing": null, "seats": [],
    }))
    .ok()
}
