//! RS-05: a private key an older version saved is taken out of the decrypted
//! body when the file is opened, whatever item, record or name it is in.

use serde_json::Value;
use zeroize::{Zeroize, Zeroizing};

use super::format::{
    Body, KIND_CARD_DIGEST, KIND_CARD_TEXT, KIND_NAME, KIND_PLATE, KIND_SEAT_CHECK, Record,
};
use crate::field_guard::{check, holds_private_key, holds_whole_private_key};

/// Take every private key out of `body`; whether there was one.
pub(super) fn take_out_private_keys(body: &mut Body) -> bool {
    let mut found = false;
    for item in &mut body.items {
        item.records.retain_mut(|r| {
            let taken = take_out(r);
            found |= taken;
            // Without its name record the item shows the name made for it.
            !(taken && r.kind == KIND_NAME)
        });
    }
    found
}

/// Take a private key out of one record, whatever its kind; whether it had one.
fn take_out(r: &mut Record) -> bool {
    if let Ok(mut v) = serde_json::from_slice::<Value>(&r.data)
        && (v.is_object() || v.is_array())
    {
        let found = take_out_of_json(&mut v);
        if found {
            replace(r, v.to_string().into_bytes());
        }
        wipe(&mut v);
        return found;
    }
    let text = ascii(&r.data);
    if !holds_private_key(&text) {
        return false;
    }
    // A line with a whole key goes and the others stay. A key over several
    // lines, or a part of one, leaves nothing: the rest of it could be anywhere.
    let mut kept: Vec<u8> = Vec::with_capacity(r.data.len());
    for line in r.data.split_inclusive(|b| *b == b'\n') {
        if !holds_whole_private_key(&ascii(line)) {
            kept.extend_from_slice(line);
        }
    }
    // Seed words beside a key in a field that takes neither go with it: left
    // there they would keep the item from opening.
    let one_field = [
        KIND_CARD_TEXT,
        KIND_CARD_DIGEST,
        KIND_PLATE,
        KIND_SEAT_CHECK,
    ]
    .contains(&r.kind);
    let rest = ascii(&kept);
    if holds_private_key(&rest) || (one_field && check(&rest).is_err()) {
        kept.zeroize();
    }
    replace(r, kept);
    true
}

fn replace(r: &mut Record, data: Vec<u8>) {
    r.data.zeroize();
    r.data = data;
}

/// `data` as text, a blank for every byte that is not ASCII.
fn ascii(data: &[u8]) -> Zeroizing<String> {
    let mut text = Zeroizing::new(String::with_capacity(data.len()));
    text.extend(
        data.iter()
            .map(|b| if b.is_ascii() { char::from(*b) } else { ' ' }),
    );
    text
}

/// Empty every string that holds a key, and drop every entry whose name does.
fn take_out_of_json(v: &mut Value) -> bool {
    match v {
        Value::String(s) => {
            let found = holds_private_key(s);
            if found {
                s.zeroize();
            }
            found
        }
        Value::Array(a) => a.iter_mut().fold(false, |f, v| take_out_of_json(v) | f),
        Value::Object(o) => {
            let before = o.len();
            o.retain(|name, _| !holds_private_key(name));
            let dropped = o.len() != before;
            o.values_mut().fold(dropped, |f, v| take_out_of_json(v) | f)
        }
        _ => false,
    }
}

fn wipe(v: &mut Value) {
    match v {
        Value::String(s) => s.zeroize(),
        Value::Array(a) => a.iter_mut().for_each(wipe),
        Value::Object(o) => o.values_mut().for_each(wipe),
        _ => {}
    }
}
