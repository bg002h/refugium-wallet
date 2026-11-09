//! Fuzz target `save_body` (save/load v0, plan A5a, SL-18 item 5): the body
//! parser over records, lengths and unknown kinds. The input is zero-padded
//! (or cut) to the body size so short seeds reach the record parser; the raw
//! input of any other size must give exactly the size refusal. One outcome per
//! input (D-8): the parse is `Ok` or one `BodyError`, never a panic, the same
//! twice, and an `Ok` body encodes and parses back to itself.
//!
//! Seed corpus: `fuzz/corpus/save_body/`, the P1a row
//! `slp1_body_parser_never_panics`'s inputs with their trailing zeros dropped.
//! Run: `cargo +nightly fuzz run save_body` from the repository root.
#![no_main]

use libfuzzer_sys::fuzz_target;
use refugium_view::saveload::format::{BODY_PLAINTEXT_LEN, Body, BodyError};

fuzz_target!(|data: &[u8]| {
    if data.len() != BODY_PLAINTEXT_LEN {
        assert_eq!(Body::parse(data).err(), Some(BodyError::WrongSize));
    }
    let mut buf = data.to_vec();
    buf.resize(BODY_PLAINTEXT_LEN, 0);
    let first = format!("{:?}", Body::parse(&buf));
    let second = format!("{:?}", Body::parse(&buf));
    assert_eq!(first, second);
    if let Ok(body) = Body::parse(&buf) {
        let encoded = body.encode().expect("a parsed body encodes");
        let again = Body::parse(&encoded).expect("an encoded body parses");
        assert_eq!(format!("{body:?}"), format!("{again:?}"));
    }
});
