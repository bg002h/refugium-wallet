//! Private keys made in the tests of RS-04 and RS-05 from a public byte
//! pattern (the seed of BIP-32's test vector 1), so that none is pasted into a
//! file. Their text stays out of assertion messages.

use sha2::{Digest, Sha256};

const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

/// `data` and its checksum in base58.
fn base58check(data: &[u8]) -> String {
    let mut bytes = data.to_vec();
    bytes.extend_from_slice(&Sha256::digest(Sha256::digest(data))[..4]);
    let mut digits: Vec<u8> = Vec::new();
    for &b in &bytes {
        let mut carry = u32::from(b);
        for d in &mut digits {
            carry += u32::from(*d) << 8;
            *d = (carry % 58) as u8;
            carry /= 58;
        }
        while carry > 0 {
            digits.push((carry % 58) as u8);
            carry /= 58;
        }
    }
    let zeros = bytes.iter().take_while(|b| **b == 0).count();
    std::iter::repeat_n(b'1', zeros)
        .chain(digits.iter().rev().map(|d| ALPHABET[usize::from(*d)]))
        .map(char::from)
        .collect()
}

/// The 32 key bytes: 00 to 0f, twice.
fn secret() -> [u8; 32] {
    std::array::from_fn(|i| (i % 16) as u8)
}

/// A testnet extended private key (`tprv`).
pub fn tprv() -> String {
    let mut data = vec![0x04, 0x35, 0x83, 0x94];
    // Depth, parent fingerprint, child number; then the chain code.
    data.extend([0; 9]);
    data.extend([1; 32]);
    data.push(0);
    data.extend(secret());
    base58check(&data)
}

/// The same key as a compressed testnet WIF.
pub fn wif() -> String {
    let mut data = vec![0xef];
    data.extend(secret());
    data.push(1);
    base58check(&data)
}
