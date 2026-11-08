//! The v0 file format (SPEC_gui_save_load_v0 SL-2): layout, key derivation,
//! seals, the body and its records. Nothing here touches the file system.

use super::file::Random;

/// The whole file: salt, slot 0, 48 hidden slots.
pub const FILE_SIZE: usize = 4_194_336;
/// The salt's length, at offset 0.
pub const SALT_LEN: usize = 32;
/// Where slot 0 starts.
pub const SLOT0_OFFSET: usize = 32;
/// Slot 0's length.
pub const SLOT0_LEN: usize = 1_048_576;
/// A hidden slot's length.
pub const HIDDEN_SLOT_LEN: usize = 65_536;
/// How many hidden slots follow slot 0.
pub const HIDDEN_SLOTS: usize = 48;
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
/// A hidden slot's body plaintext.
pub const HIDDEN_BODY_PLAINTEXT_LEN: usize = 65_328;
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
/// The KDF's output: P (32 bytes) then 8 bytes for the slot index.
pub const KDF_OUT_LEN: usize = 40;
/// Item record kind (SL-2).
pub const KIND_ITEM: u16 = 0x0001;
/// Create draft record kind (SL-2).
pub const KIND_CREATE_DRAFT: u16 = 0x0002;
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
        passes: 3,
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
}

impl Drop for SecretBytes {
    fn drop(&mut self) {}
}

/// A typed password, as the NFKD form's UTF-8 bytes (zeroed when dropped).
pub struct Password(SecretBytes);

impl Password {
    /// The password `text` after Unicode NFKD normalization.
    pub fn new(_text: &str) -> Password {
        unimplemented!()
    }
    /// The bytes the KDF takes.
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_slice()
    }
}

/// What the KDF gives: P and the derived slot index (1 to 48).
pub struct Derived {
    /// P, the wrap key.
    pub p: SecretBytes,
    /// The derived slot index.
    pub slot: u16,
}

/// The KDF failed (a parameter outside Argon2's range).
#[derive(Debug)]
pub struct KdfError(pub String);

/// The Argon2id call (version 0x13) of `password`, `salt`, `secret` and
/// associated data `ad`, filling `out`.
pub fn argon2id(
    _password: &[u8],
    _salt: &[u8],
    _secret: &[u8],
    _ad: &[u8],
    _params: &KdfParams,
    _out: &mut [u8],
) -> Result<(), KdfError> {
    unimplemented!()
}

/// SL-2 "Key derivation": [`argon2id`] with the name and version byte as
/// associated data and 40 bytes of output, split by [`split_kdf_output`].
pub fn derive(
    _params: &KdfParams,
    _password: &Password,
    _salt: &[u8; SALT_LEN],
) -> Result<Derived, KdfError> {
    unimplemented!()
}

/// P (bytes 0..32) and the slot index, 1 + (bytes 32..40 as a little-endian
/// u64) mod 48.
pub fn split_kdf_output(_out: &[u8; KDF_OUT_LEN]) -> Derived {
    unimplemented!()
}

/// The associated data of every seal (SL-2 "Seals").
pub fn aad(_slot: u16, _part: u8, _salt: &[u8; SALT_LEN]) -> Vec<u8> {
    unimplemented!()
}

/// Where slot `slot` (0 to 48) starts in the file.
pub fn slot_offset(_slot: u16) -> usize {
    unimplemented!()
}

/// XChaCha20-Poly1305 of `plaintext`: ciphertext then tag.
pub fn seal_with_nonce(
    _key: &[u8; 32],
    _nonce: &[u8; NONCE_LEN],
    _aad: &[u8],
    _plaintext: &[u8],
) -> Vec<u8> {
    unimplemented!()
}

/// The reverse of [`seal_with_nonce`]; `None` when it does not authenticate.
pub fn open_with_nonce(
    _key: &[u8; 32],
    _nonce: &[u8; NONCE_LEN],
    _aad: &[u8],
    _ciphertext_and_tag: &[u8],
) -> Option<SecretBytes> {
    unimplemented!()
}

/// A block: a fresh nonce from `random`, then [`seal_with_nonce`]'s output.
pub fn seal(_key: &[u8; 32], _random: &dyn Random, _aad: &[u8], _plaintext: &[u8]) -> Vec<u8> {
    unimplemented!()
}

/// Open a block made by [`seal`].
pub fn open_block(_key: &[u8; 32], _aad: &[u8], _block: &[u8]) -> Option<SecretBytes> {
    unimplemented!()
}

/// Slot 0's wrap plaintext: K1, 64 zero bytes, two u16 zeros, 28 zero bytes.
pub fn wrap_plaintext(_k1: &[u8; 32]) -> SecretBytes {
    unimplemented!()
}

/// One record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// The record kind.
    pub kind: u16,
    /// The home tier.
    pub tier: u8,
    /// The bytes.
    pub data: Vec<u8>,
}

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

/// The records of slot 0's body, as items.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Body {
    /// The items in file order.
    pub items: Vec<Item>,
}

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
    pub fn parse(_plaintext: &[u8]) -> Result<Body, BodyError> {
        unimplemented!()
    }
    /// The body plaintext, zero-filled to [`BODY_PLAINTEXT_LEN`].
    pub fn encode(&self) -> Result<Vec<u8>, BodyError> {
        unimplemented!()
    }
}

/// A counting seam for tests (thread-local, so tests do not disturb each
/// other).
#[cfg(any(test, feature = "test-kdf"))]
pub mod seam {
    use super::KdfParams;

    /// Zero every counter and the skip flag.
    pub fn reset() {
        unimplemented!()
    }
    /// How many times the KDF was called.
    pub fn kdf_calls() -> usize {
        unimplemented!()
    }
    /// The parameters of the last KDF call.
    pub fn kdf_last() -> Option<KdfParams> {
        unimplemented!()
    }
    /// How many wrap trials ran.
    pub fn wrap_trials() -> usize {
        unimplemented!()
    }
    /// While set, the KDF records its call and returns zeros without running.
    pub fn skip_kdf(_skip: bool) {
        unimplemented!()
    }
    /// Drops of secret buffers that were all zero after zeroizing.
    pub fn zeroized_drops() -> usize {
        unimplemented!()
    }
    /// Drops of secret buffers that were not zero after zeroizing.
    pub fn unzeroed_drops() -> usize {
        unimplemented!()
    }
}
