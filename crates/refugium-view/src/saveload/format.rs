//! The v0 file format (SPEC_gui_save_load_v0 SL-2): layout, key derivation,
//! seals, the body and its records. Nothing here touches the file system.

use argon2::{Algorithm, Argon2, AssociatedData, ParamsBuilder, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use unicode_normalization::UnicodeNormalization;
use zeroize::{Zeroize, ZeroizeOnDrop};

use super::file::Random;

/// The whole file: salt, then 4 sections of one size: slot 0 (tier 1) and 3 more.
pub const FILE_SIZE: usize = 4_194_336;
/// The salt's length, at offset 0.
pub const SALT_LEN: usize = 32;
/// Where slot 0 starts.
pub const SLOT0_OFFSET: usize = 32;
/// Slot 0's length.
pub const SLOT0_LEN: usize = 1_048_576;
/// The length of each of sections 1 to 3, slot 0's.
pub const HIDDEN_SLOT_LEN: usize = 1_048_576;
/// How many sections follow slot 0. They are filled from the CSPRNG at creation and never
/// written again.
pub const HIDDEN_SLOTS: usize = 3;
/// Tier 2's section. Reserved: this version never writes it after creation.
pub const TIER2_SLOT: u16 = 1;
/// A wrap block: nonce, ciphertext, tag.
pub const WRAP_LEN: usize = 168;
/// The wrap's plaintext.
pub const WRAP_PLAINTEXT_LEN: usize = 128;
/// An XChaCha20-Poly1305 nonce.
pub const NONCE_LEN: usize = 24;
/// A Poly1305 tag.
pub const TAG_LEN: usize = 16;
/// Slot 0's body plaintext.
pub const BODY_PLAINTEXT_LEN: usize = 1_048_368;
/// The body plaintext of each of sections 1 to 3.
pub const HIDDEN_BODY_PLAINTEXT_LEN: usize = 1_048_368;
/// The most bytes of records a body holds (its plaintext less the u32 length).
pub const RECORDS_MAX: usize = 1_048_364;
/// Where slot 0's body block (nonce, ciphertext, tag) starts in the file.
pub const BODY0_OFFSET: usize = SLOT0_OFFSET + WRAP_LEN;
/// The associated-data prefix of the KDF and of every seal.
pub const AD_NAME: &[u8] = b"refugium-wallet-file";
/// The format version byte.
pub const VERSION: u8 = 0;
/// The part byte of a wrap.
pub const PART_WRAP: u8 = 0;
/// The part byte of a body.
pub const PART_BODY: u8 = 1;
/// The KDF's output: P (32 bytes) then 8 bytes that are not used. The length stays, since
/// Argon2's output depends on it.
pub const KDF_OUT_LEN: usize = 40;
/// Item record kind (SL-2).
pub const KIND_ITEM: u16 = 0x0001;
/// Create draft record kind (SL-2).
pub const KIND_CREATE_DRAFT: u16 = 0x0002;
/// Record kind: the item's name (SL-9, home tier 1, UTF-8).
pub const KIND_NAME: u16 = 0x0003;
/// Record kind: a card text (home tier 2), SL-10.
pub const KIND_CARD_TEXT: u16 = 0x0004;
/// Record kind: a card digest (home tier 2), SL-10.
pub const KIND_CARD_DIGEST: u16 = 0x0005;
/// Record kind: one plate (home tier 1), SL-10.
pub const KIND_PLATE: u16 = 0x0006;
/// Record kind: one seat check (home tier 1), SL-10.
pub const KIND_SEAT_CHECK: u16 = 0x0007;
/// Record kind: the Restore step, one byte (home tier 1), SL-10.
pub const KIND_STEP: u16 = 0x0008;
/// Record kind: a Create-made setup's kit notes, exactly the text "Save as text
/// file…" writes (home tier 2), SL-11.
pub const KIND_KIT_NOTES: u16 = 0x0009;
/// Record kind: a Create-made setup's Mint replay, the tip, the clock and the consents of its
/// Mint, 25 bytes (home tier 2), SL-11.
pub const KIND_MINT_REPLAY: u16 = 0x000A;
/// Record kind: the Mint replay of a card minted under `accept_set_end`, the same 25 bytes
/// with the sixth consent in bit 5. A setup holds one record of one of the two kinds.
pub const KIND_MINT_REPLAY_SET_END: u16 = 0x0014;
/// What was read from the chain (SPEC_no_trace 4.7), written by its own save.
pub const KIND_CHAIN_READ: u16 = 0x0015;
/// The grid's order and dismissed notices (SPEC_no_trace 4.7), written by its own save.
pub const KIND_GRID_SETTINGS: u16 = 0x0016;
/// Record kind: a Create-made setup's step record, what steps 6 to 9 keep (home tier 2, UTF-8
/// JSON), C9-20 item 6. 0x000B is the saved-PSBT note's and 0x000C is held for the Restore
/// roles record.
pub const KIND_STEP_RECORD: u16 = 0x000D;
/// Exact Core chain (absent in legacy Signet records).
pub const KIND_NETWORK: u16 = 0x000E;
/// Record kind: a Create-made setup's Open walk record (home tier 2, UTF-8 JSON), spec 4.8.
pub const KIND_WALK_RECORD: u16 = 0x000F;
/// Record kind: the Open walk's input (seeds, refuges and paths it is built from; home tier 2,
/// UTF-8 JSON), kept beside the walk record so a reopened wallet rebuilds the same walk.
pub const KIND_WALK_INPUT: u16 = 0x0010;
/// Record kind: a Create-made owner-heir wallet's backup and kit status (home tier 2, UTF-8
/// JSON), MOH A10 (spec W-32).
pub const KIND_BACKUP_STATUS: u16 = 0x0011;
/// Record kind: an owner-heir wallet's wallet state, its birth and per-seat dates (home tier 2,
/// UTF-8 JSON), MOH A10 (spec RW-7).
pub const KIND_WALLET_STATE: u16 = 0x0012;
/// The Kits record of a finished setup (spec 5.4): tier 2, UTF-8 JSON.
pub const KIND_KITS: u16 = 0x0013;

/// Whether a record read as `read` and written again as `again` still holds all of it. A form that a
/// later release wrote can hold a member this one does not know: read in part, it would be dropped
/// by the next save. A member only `again` has is one an earlier release did not write.
pub(crate) fn holds_all(again: &serde_json::Value, read: &serde_json::Value) -> bool {
    use serde_json::Value;
    match (again, read) {
        (Value::Object(a), Value::Object(r)) => r
            .iter()
            .all(|(k, v)| a.get(k).is_some_and(|w| holds_all(w, v))),
        (Value::Array(a), Value::Array(r)) => {
            a.len() == r.len() && a.iter().zip(r).all(|(a, r)| holds_all(a, r))
        }
        _ => again == read,
    }
}

/// The item record's bytes: id 16, item kind 1, saved at 8.
pub const ITEM_RECORD_LEN: usize = 25;
/// A record's header: kind u16, home tier u8, length u32.
pub const RECORD_HEADER_LEN: usize = 7;

/// The Argon2id cost parameters, fixed per format version and stored nowhere
/// in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KdfParams {
    /// Memory in KiB.
    pub m_kib: u32,
    /// Passes.
    pub passes: u32,
    /// Lanes.
    pub lanes: u32,
}

impl KdfParams {
    /// The production values (SL-2). The passes are frozen by the phase's
    /// benchmark.
    pub const V0: KdfParams = KdfParams {
        m_kib: 262_144,
        passes: 11,
        lanes: 1,
    };
    /// Cheap values for tests.
    #[cfg(any(test, feature = "test-kdf"))]
    pub const TEST: KdfParams = KdfParams {
        m_kib: 64,
        passes: 1,
        lanes: 1,
    };
}

/// Secret bytes, zeroed when dropped.
pub struct SecretBytes(Vec<u8>);

impl SecretBytes {
    /// Hold `bytes`.
    pub fn new(bytes: Vec<u8>) -> Self {
        SecretBytes(bytes)
    }
    /// The bytes.
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }
    /// The bytes as a 32-byte key, when they are exactly 32.
    pub fn as_key(&self) -> Option<&[u8; 32]> {
        self.0.as_slice().try_into().ok()
    }
}

impl Drop for SecretBytes {
    fn drop(&mut self) {
        self.0.as_mut_slice().zeroize();
        #[cfg(any(test, feature = "test-kdf"))]
        seam::note_drop(self.0.iter().all(|b| *b == 0));
        // The capacity too, then the length.
        self.0.zeroize();
    }
}

/// A typed password, as the NFKD form's UTF-8 bytes (zeroed when dropped).
pub struct Password(SecretBytes);

impl Password {
    /// The password `text` after Unicode NFKD normalization.
    pub fn new(text: &str) -> Password {
        // Sized first, so the NFKD form never grows into a new block and frees a copy.
        let len = text.nfkd().map(char::len_utf8).sum();
        let mut normalized = String::with_capacity(len);
        normalized.extend(text.nfkd());
        Password(SecretBytes::new(normalized.into_bytes()))
    }
    /// The bytes the KDF takes.
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_slice()
    }
}

/// What the KDF gives: P.
pub struct Derived {
    /// P, the wrap key.
    pub p: SecretBytes,
}

/// The KDF failed (a parameter outside Argon2's range).
#[derive(Debug)]
pub struct KdfError(pub String);

/// The Argon2id call (version 0x13) of `password`, `salt`, `secret` and
/// associated data `ad`, filling `out`.
pub fn argon2id(
    password: &[u8],
    salt: &[u8],
    secret: &[u8],
    ad: &[u8],
    params: &KdfParams,
    out: &mut [u8],
) -> Result<(), KdfError> {
    let fail = |e: argon2::Error| KdfError(e.to_string());
    let built = ParamsBuilder::new()
        .m_cost(params.m_kib)
        .t_cost(params.passes)
        .p_cost(params.lanes)
        .data(AssociatedData::new(ad).map_err(fail)?)
        .output_len(out.len())
        .build()
        .map_err(fail)?;
    let argon = Argon2::new_with_secret(secret, Algorithm::Argon2id, Version::V0x13, built)
        .map_err(fail)?;
    // The memory matrix is ours, so it is zeroed: argon2's `zeroize` feature does not clear it.
    let mut blocks = vec![argon2::Block::default(); argon.params().block_count()];
    hash_into_owned(&argon, password, salt, out, &mut blocks).map_err(fail)
}

/// Run `argon` over the caller's matrix `blocks`, then clear it.
fn hash_into_owned(
    argon: &Argon2<'_>,
    password: &[u8],
    salt: &[u8],
    out: &mut [u8],
    blocks: &mut Vec<argon2::Block>,
) -> Result<(), argon2::Error> {
    let done = argon.hash_password_into_with_memory(password, salt, out, &mut *blocks);
    blocks.iter_mut().for_each(Zeroize::zeroize);
    done
}

/// SL-2 "Key derivation": [`argon2id`] with the name and version byte as
/// associated data and 40 bytes of output, split by [`split_kdf_output`].
pub fn derive(
    params: &KdfParams,
    password: &Password,
    salt: &[u8; SALT_LEN],
) -> Result<Derived, KdfError> {
    #[cfg(any(test, feature = "test-kdf"))]
    let skip = seam::note_kdf(params);
    #[cfg(not(any(test, feature = "test-kdf")))]
    let skip = false;
    let mut out = [0u8; KDF_OUT_LEN];
    if !skip {
        let mut ad = AD_NAME.to_vec();
        ad.push(VERSION);
        argon2id(password.as_bytes(), salt, &[], &ad, params, &mut out)?;
    }
    let derived = split_kdf_output(&out);
    out.zeroize();
    Ok(derived)
}

/// P: bytes 0..32. Bytes 32..40 are not used.
pub fn split_kdf_output(out: &[u8; KDF_OUT_LEN]) -> Derived {
    Derived {
        p: SecretBytes::new(out[..32].to_vec()),
    }
}

/// The associated data of every seal (SL-2 "Seals").
pub fn aad(slot: u16, part: u8, salt: &[u8; SALT_LEN]) -> Vec<u8> {
    let mut v = AD_NAME.to_vec();
    v.push(VERSION);
    v.extend_from_slice(&slot.to_le_bytes());
    v.push(part);
    v.extend_from_slice(salt);
    v
}

/// Where slot `slot` (0 to 3) starts in the file; a number above 3 is held at 3.
pub fn slot_offset(slot: u16) -> usize {
    match slot {
        0 => SLOT0_OFFSET,
        n => {
            let hidden = usize::from(n.min(HIDDEN_SLOTS as u16)) - 1;
            SLOT0_OFFSET + SLOT0_LEN + hidden * HIDDEN_SLOT_LEN
        }
    }
}

/// XChaCha20-Poly1305 of `plaintext`: ciphertext then tag.
pub fn seal_with_nonce(
    key: &[u8; 32],
    nonce: &[u8; NONCE_LEN],
    aad: &[u8],
    plaintext: &[u8],
) -> Vec<u8> {
    let cipher = XChaCha20Poly1305::new(Key::from_slice(key));
    // The AEAD errs only for a message over 2^38 bytes; every caller seals a
    // block of at most 1 MiB, so the empty result is unreachable.
    cipher
        .encrypt(
            XNonce::from_slice(nonce),
            Payload {
                msg: plaintext,
                aad,
            },
        )
        .unwrap_or_default()
}

/// The reverse of [`seal_with_nonce`]; `None` when it does not authenticate.
pub fn open_with_nonce(
    key: &[u8; 32],
    nonce: &[u8; NONCE_LEN],
    aad: &[u8],
    ciphertext_and_tag: &[u8],
) -> Option<SecretBytes> {
    let cipher = XChaCha20Poly1305::new(Key::from_slice(key));
    cipher
        .decrypt(
            XNonce::from_slice(nonce),
            Payload {
                msg: ciphertext_and_tag,
                aad,
            },
        )
        .ok()
        .map(SecretBytes::new)
}

/// A block: a fresh nonce from `random`, then [`seal_with_nonce`]'s output.
pub fn seal(key: &[u8; 32], random: &dyn Random, aad: &[u8], plaintext: &[u8]) -> Vec<u8> {
    let mut nonce = [0u8; NONCE_LEN];
    random.fill(&mut nonce);
    let mut block = nonce.to_vec();
    block.extend(seal_with_nonce(key, &nonce, aad, plaintext));
    block
}

/// Open a block made by [`seal`].
pub fn open_block(key: &[u8; 32], aad: &[u8], block: &[u8]) -> Option<SecretBytes> {
    if block.len() < NONCE_LEN + TAG_LEN {
        return None;
    }
    let (nonce, rest) = block.split_at(NONCE_LEN);
    let nonce: &[u8; NONCE_LEN] = nonce.try_into().ok()?;
    open_with_nonce(key, nonce, aad, rest)
}

/// Slot 0's wrap plaintext: K1, 64 zero bytes, two u16 zeros, 28 zero bytes.
pub fn wrap_plaintext(k1: &[u8; 32]) -> SecretBytes {
    let mut v = vec![0u8; WRAP_PLAINTEXT_LEN];
    v[..32].copy_from_slice(k1);
    SecretBytes::new(v)
}

/// One record. Its `Debug` shows the kind, tier and length, never the bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct Record {
    /// The record kind.
    pub kind: u16,
    /// The home tier.
    pub tier: u8,
    /// The bytes.
    pub data: Vec<u8>,
}

/// The exact Core chain for a Restore draft or setup. The original file format
/// was Signet-only. Reject ambiguous markers before loading any saved fields.
pub(crate) fn record_chain(records: &[Record]) -> Option<&str> {
    let mut markers = records.iter().filter(|r| r.kind == KIND_NETWORK);
    let chain = match markers.next() {
        Some(r) => std::str::from_utf8(&r.data).ok()?,
        None => "signet",
    };
    markers.next().is_none().then_some(chain)
}

/// Tag newly saved work while keeping the legacy Signet layout readable by older versions.
pub(crate) fn tag_network(records: &mut Vec<Record>, tier: u8) {
    let network = refugium_node::node::Network::session();
    if network != refugium_node::node::Network::signet() {
        records.push(Record {
            kind: KIND_NETWORK,
            tier,
            data: network.chain().as_bytes().to_vec(),
        });
    }
}

impl core::fmt::Debug for Record {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct(refugium_words::saveload::RECORD_2)
            .field("kind", &self.kind)
            .field("tier", &self.tier)
            .field("data_len", &self.data.len())
            .finish_non_exhaustive()
    }
}

impl Drop for Record {
    fn drop(&mut self) {
        self.data.zeroize();
    }
}

impl ZeroizeOnDrop for Record {}

/// One item: its item record's fields and the records after it, up to the
/// next item record, in file order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// The item id (16 bytes from the CSPRNG at the first save).
    pub id: [u8; 16],
    /// 1 Create draft, 2 Restore draft, 3 finished setup.
    pub kind: u8,
    /// Unix seconds of the last save.
    pub saved_at: u64,
    /// The records after the item record.
    pub records: Vec<Record>,
}

// Its records zeroize themselves on drop.
impl ZeroizeOnDrop for Item {}

/// The records of slot 0's body, as items.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Body {
    /// The items in file order.
    pub items: Vec<Item>,
}

// Its items' records zeroize themselves on drop.
impl ZeroizeOnDrop for Body {}

/// Why a body does not parse or encode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyError {
    /// The plaintext is not [`BODY_PLAINTEXT_LEN`] bytes.
    WrongSize,
    /// The length L is over [`RECORDS_MAX`].
    LengthTooLarge,
    /// A record runs past L (or its header does).
    RecordOverrun,
    /// A record comes before the first item record.
    BeforeFirstItem,
    /// An item record is not [`ITEM_RECORD_LEN`] bytes.
    BadItemRecord,
    /// The records do not fit in [`RECORDS_MAX`] bytes.
    Full,
}

impl Body {
    /// Parse a body plaintext. Never panics.
    pub fn parse(plaintext: &[u8]) -> Result<Body, BodyError> {
        if plaintext.len() != BODY_PLAINTEXT_LEN {
            return Err(BodyError::WrongSize);
        }
        let mut l = [0u8; 4];
        l.copy_from_slice(&plaintext[..4]);
        let l = u32::from_le_bytes(l) as usize;
        if l > RECORDS_MAX {
            return Err(BodyError::LengthTooLarge);
        }
        let records = &plaintext[4..4 + l];
        let mut items: Vec<Item> = Vec::new();
        let mut pos = 0usize;
        while pos < records.len() {
            let rest = &records[pos..];
            if rest.len() < RECORD_HEADER_LEN {
                return Err(BodyError::RecordOverrun);
            }
            let kind = u16::from_le_bytes([rest[0], rest[1]]);
            let tier = rest[2];
            let len = u32::from_le_bytes([rest[3], rest[4], rest[5], rest[6]]) as usize;
            let data = rest[RECORD_HEADER_LEN..]
                .get(..len)
                .ok_or(BodyError::RecordOverrun)?;
            if kind == KIND_ITEM {
                if len != ITEM_RECORD_LEN {
                    return Err(BodyError::BadItemRecord);
                }
                let mut id = [0u8; 16];
                id.copy_from_slice(&data[..16]);
                let mut at = [0u8; 8];
                at.copy_from_slice(&data[17..25]);
                items.push(Item {
                    id,
                    kind: data[16],
                    saved_at: u64::from_le_bytes(at),
                    records: Vec::new(),
                });
            } else {
                let item = items.last_mut().ok_or(BodyError::BeforeFirstItem)?;
                item.records.push(Record {
                    kind,
                    tier,
                    data: data.to_vec(),
                });
            }
            pos += RECORD_HEADER_LEN + len;
        }
        Ok(Body { items })
    }
    /// The body plaintext, zero-filled to [`BODY_PLAINTEXT_LEN`].
    pub fn encode(&self) -> Result<Vec<u8>, BodyError> {
        let mut total = 0usize;
        for item in &self.items {
            total = total.saturating_add(RECORD_HEADER_LEN + ITEM_RECORD_LEN);
            for r in &item.records {
                total = total
                    .saturating_add(RECORD_HEADER_LEN)
                    .saturating_add(r.data.len());
            }
        }
        if total > RECORDS_MAX {
            return Err(BodyError::Full);
        }
        let mut out = Vec::with_capacity(BODY_PLAINTEXT_LEN);
        // The u32 length fits: `total` is at most RECORDS_MAX.
        out.extend_from_slice(&(total as u32).to_le_bytes());
        for item in &self.items {
            out.extend_from_slice(&KIND_ITEM.to_le_bytes());
            out.push(1);
            out.extend_from_slice(&(ITEM_RECORD_LEN as u32).to_le_bytes());
            out.extend_from_slice(&item.id);
            out.push(item.kind);
            out.extend_from_slice(&item.saved_at.to_le_bytes());
            for r in &item.records {
                out.extend_from_slice(&r.kind.to_le_bytes());
                out.push(r.tier);
                out.extend_from_slice(&(r.data.len() as u32).to_le_bytes());
                out.extend_from_slice(&r.data);
            }
        }
        out.resize(BODY_PLAINTEXT_LEN, 0);
        Ok(out)
    }
}

/// A counting seam for tests (thread-local, so tests do not disturb each
/// other).
#[cfg(any(test, feature = "test-kdf"))]
pub mod seam {
    use std::cell::RefCell;

    use super::KdfParams;

    #[derive(Default)]
    struct State {
        kdf_calls: usize,
        kdf_last: Option<KdfParams>,
        wrap_trials: Vec<(u16, bool)>,
        skip: bool,
        zeroized: usize,
        unzeroed: usize,
    }

    thread_local! {
        static STATE: RefCell<State> = RefCell::new(State::default());
    }

    fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
        STATE.with(|s| f(&mut s.borrow_mut()))
    }

    /// Zero every counter and the skip flag.
    pub fn reset() {
        with(|s| *s = State::default());
    }
    /// How many times the KDF was called.
    pub fn kdf_calls() -> usize {
        with(|s| s.kdf_calls)
    }
    /// The parameters of the last KDF call.
    pub fn kdf_last() -> Option<KdfParams> {
        with(|s| s.kdf_last)
    }
    /// How many wrap trials ran.
    pub fn wrap_trials() -> usize {
        with(|s| s.wrap_trials.len())
    }
    /// The slot of each wrap trial, in the order they ran.
    pub fn wrap_trial_slots() -> Vec<u16> {
        with(|s| s.wrap_trials.iter().map(|t| t.0).collect())
    }
    /// Whether each wrap trial opened its wrap, in the order they ran.
    pub fn wrap_trials_opened() -> Vec<bool> {
        with(|s| s.wrap_trials.iter().map(|t| t.1).collect())
    }
    /// While set, the KDF records its call and returns zeros without running.
    pub fn skip_kdf(skip: bool) {
        with(|s| s.skip = skip);
    }
    /// Drops of secret buffers that were all zero after zeroizing.
    pub fn zeroized_drops() -> usize {
        with(|s| s.zeroized)
    }
    /// Drops of secret buffers that were not zero after zeroizing.
    pub fn unzeroed_drops() -> usize {
        with(|s| s.unzeroed)
    }

    /// A KDF call with `params`; whether it is to be skipped.
    pub(super) fn note_kdf(params: &KdfParams) -> bool {
        with(|s| {
            s.kdf_calls += 1;
            s.kdf_last = Some(*params);
            s.skip
        })
    }
    /// A wrap trial of `slot` ran; `opened` when the wrap authenticated.
    pub(crate) fn note_wrap_trial(slot: u16, opened: bool) {
        with(|s| s.wrap_trials.push((slot, opened)));
    }
    /// A secret buffer was dropped; `zero` when it read all zero after zeroizing.
    pub(super) fn note_drop(zero: bool) {
        with(|s| {
            if zero {
                s.zeroized += 1;
            } else {
                s.unzeroed += 1;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::seam;

    // The matrix the KDF fills is ours, so it is all zero again once the call returns.
    #[test]
    fn rw163_s1_m2_argon2_matrix() {
        use argon2::{Algorithm, Argon2, Block, ParamsBuilder, Version};
        let built = ParamsBuilder::new()
            .m_cost(64)
            .t_cost(1)
            .p_cost(1)
            .output_len(32)
            .build()
            .unwrap();
        let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, built);
        let mut blocks = vec![Block::default(); argon.params().block_count()];
        let mut out = [0u8; 32];
        super::hash_into_owned(&argon, b"pw", b"saltsaltsalt", &mut out, &mut blocks).unwrap();
        assert_ne!(out, [0u8; 32]);
        assert!(blocks.iter().all(|b| b.as_ref().iter().all(|w| *w == 0)));
    }

    // The seam counts a drop that read non-zero after zeroizing; no real
    // buffer does that, so the count is driven directly.
    #[test]
    fn slp1_seam_counts_unzeroed_drops() {
        seam::reset();
        assert_eq!(seam::unzeroed_drops(), 0);
        seam::note_drop(false);
        assert_eq!(seam::unzeroed_drops(), 1);
        seam::note_drop(false);
        assert_eq!(seam::unzeroed_drops(), 2);
        seam::note_drop(true);
        assert_eq!(seam::unzeroed_drops(), 2);
        assert_eq!(seam::zeroized_drops(), 1);
    }
}
