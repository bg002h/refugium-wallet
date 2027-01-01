//! The registration file a signing device takes (Restore's device panel): the save dialog offers it
//! under one plain file name.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::saveload::file::Registration;

fn name_of(wallet: &str) -> String {
    let w = Registration {
        name: wallet.to_owned(),
        bytes: Vec::new(),
    };
    w.file_name()
}

/// Whatever a wallet is called, its file is one plain name.
#[test]
fn a_wallet_name_is_one_plain_file_name() {
    let cases = [
        ("Family", "Family.json"),
        ("Ann & Bob's home", "Ann & Bob's home.json"),
        ("../out", "-out.json"),
        ("..", "wallet.json"),
        ("", "wallet.json"),
        (" . ", "wallet.json"),
        ("a/../../b", "a-..-..-b.json"),
        ("..\\out", "-out.json"),
        ("C:\\out", "C--out.json"),
        ("C:out", "C-out.json"),
        ("CON", "wallet-CON.json"),
        ("lpt1.x", "wallet-lpt1.x.json"),
        ("Conrad", "Conrad.json"),
        ("Will.", "Will.json"),
        ("a\0b\nc", "a-b-c.json"),
    ];
    for (name, want) in cases {
        assert_eq!(name_of(name), want, "{name:?}");
    }
    // One folder's part only, and short enough for every file system.
    for name in ["/abs/olute", &"\u{e9}".repeat(200)] {
        let got = name_of(name);
        assert!(!got.contains(['/', '\\']) && got.len() <= 125, "{got}");
    }
}
