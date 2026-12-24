//! A file that holds a private key is refused at open and is never written, whatever item or
//! record the key is in. Open and the writer ask here.
//!
//! Only a whole key with a right checksum counts (a WIF key or an extended private key). A field
//! also refuses a key that is cut short or mistyped (`field_guard`); a file does not.

use serde_json::Value;

use super::format::Body;
use crate::field_guard::holds_checked_private_key;

/// Whether any record of `body` holds a private key.
pub(super) fn body_holds_private_key(body: &Body) -> bool {
    body.items.iter().flat_map(|i| &i.records).any(|r| {
        match serde_json::from_slice::<Value>(&r.data) {
            Ok(v @ (Value::Object(_) | Value::Array(_))) => in_json(&v),
            _ => holds_checked_private_key(&String::from_utf8_lossy(&r.data)),
        }
    })
}

fn in_json(v: &Value) -> bool {
    match v {
        Value::String(s) => holds_checked_private_key(s),
        Value::Array(a) => a.iter().any(in_json),
        Value::Object(o) => o
            .iter()
            .any(|(k, v)| holds_checked_private_key(k) || in_json(v)),
        _ => false,
    }
}
