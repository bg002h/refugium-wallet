"""Independent test-only BIP39 and hardened BIP32 account oracle. English, empty passphrase."""

import hashlib
import hmac
from pathlib import Path

from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat


def mnemonic(entropy):
    data = Path(__file__).with_name("english.txt").read_bytes()
    if (
        hashlib.sha256(data).hexdigest()
        != "2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda"
    ):
        raise ValueError("unexpected English word list")
    words = data.decode("ascii").splitlines()
    bits = len(entropy) * 8
    if bits not in (128, 160, 192, 224, 256):
        raise ValueError("unsupported BIP39 entropy size")
    cs = bits // 32
    value = (int.from_bytes(entropy, "big") << cs) | (
        hashlib.sha256(entropy).digest()[0] >> (8 - cs)
    )
    return " ".join(
        words[(value >> n) & 2047] for n in reversed(range(0, bits + cs, 11))
    )


def account(entropy):
    phrase = mnemonic(entropy)
    seed = hashlib.pbkdf2_hmac("sha512", phrase.encode("ascii"), b"mnemonic", 2048)
    digest = hmac.digest(b"Bitcoin seed", seed, "sha512")
    order = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141
    key = int.from_bytes(digest[:32], "big")
    chain = digest[32:]

    def compressed():
        return (
            ec.derive_private_key(key, ec.SECP256K1())
            .public_key()
            .public_bytes(Encoding.X962, PublicFormat.CompressedPoint)
        )

    def fingerprint():
        return hashlib.new("ripemd160", hashlib.sha256(compressed()).digest()).digest()[
            :4
        ]

    master = fingerprint()
    for depth, index in enumerate((48, 1, 0, 2), 1):
        parent = fingerprint()
        child = (index | 0x80000000).to_bytes(4, "big")
        digest = hmac.digest(chain, b"\0" + key.to_bytes(32, "big") + child, "sha512")
        tweak = int.from_bytes(digest[:32], "big")
        key = (key + tweak) % order
        if tweak >= order or key == 0:
            raise ValueError("invalid child in test oracle")
        chain = digest[32:]
    raw = (
        bytes.fromhex("043587cf")
        + bytes([depth])
        + parent
        + child
        + chain
        + compressed()
    )
    check = hashlib.sha256(hashlib.sha256(raw).digest()).digest()[:4]
    value = int.from_bytes(raw + check, "big")
    alphabet = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
    digits = []
    while value:
        value, digit = divmod(value, 58)
        digits.append(alphabet[digit])
    return phrase, master.hex(), "".join(reversed(digits))
