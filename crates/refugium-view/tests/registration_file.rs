//! The registration file a signing device takes (Restore's device panel): one plain file name,
//! always inside its folder, and never over the file of another wallet.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::saveload::file::{Registration, write_registration};
use std::path::Path;

fn file(name: &str, set: &str, lock: &str, keys: &[&str]) -> Registration {
    let v = serde_json::json!({"name": "w", "desc_template": lock, "keys_info": keys});
    Registration {
        name: name.to_owned(),
        set: set.to_owned(),
        bytes: serde_json::to_vec(&v).unwrap(),
    }
}

fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    v.sort();
    v
}

/// Whatever a wallet is called, its file is one plain name in the folder itself.
#[test]
fn a_wallet_name_is_one_plain_file_name() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("app");
    std::fs::create_dir(&dir).unwrap();
    let abs = home.path().join("abs");
    let long = "\u{e9}".repeat(200);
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
    for (i, (name, want)) in cases.iter().enumerate() {
        let key = format!("key {i}");
        let w = file(name, "ab12cd34", "x", &[&key]);
        let done = write_registration(&dir, &w).unwrap();
        assert_eq!(done.path.parent(), Some(dir.as_path()), "{name:?}");
        let got = done.path.file_name().unwrap().to_str().unwrap();
        // Two of the names above come to one plain name: the later file stands beside.
        assert!(
            got == *want || done.taken.as_deref() == Some(*want),
            "{name:?}: {got}"
        );
        assert_eq!(std::fs::read(&done.path).unwrap(), w.bytes);
    }
    for name in [abs.to_str().unwrap(), &long] {
        let done = write_registration(&dir, &file(name, "ab12cd34", "x", &[name])).unwrap();
        assert_eq!(done.path.parent(), Some(dir.as_path()), "{name:?}");
        assert_eq!(done.taken, None);
    }
    // The set id's digits are held to the same rule.
    write_registration(&dir, &file("Family", "../../x", "x", &["other"])).unwrap();
    assert_eq!(names(home.path()), ["app"]);
    assert_eq!(
        names(&dir).len(),
        cases.len() + 3,
        "each wallet has its own"
    );
}

/// The file of another wallet of the same name stays, and the answer names both. The wallet's own
/// file is replaced: the same keys in any order, with later dates.
#[test]
fn another_wallet_of_the_same_name_keeps_its_file() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path();
    let ann = file("Family", "aaaa1111", "epoch 0", &["k1", "k2"]);
    let bob = file("Family", "bbbb2222", "epoch 0", &["k1", "k3"]);
    let first = write_registration(dir, &ann).unwrap();
    assert_eq!((first.path, first.taken), (dir.join("Family.json"), None));
    let other = write_registration(dir, &bob).unwrap();
    assert_eq!(other.path, dir.join("Family-bbbb2222.json"));
    assert_eq!(other.taken.as_deref(), Some("Family.json"));
    let read = |n: &str| std::fs::read(dir.join(n)).unwrap();
    assert_eq!(read("Family.json"), ann.bytes);

    let later = file("Family", "aaaa1111", "epoch 1", &["k2", "k1"]);
    let again = write_registration(dir, &later).unwrap();
    assert_eq!((again.path, again.taken), (dir.join("Family.json"), None));
    let later_bob = file("Family", "bbbb2222", "epoch 1", &["k3", "k1"]);
    let again = write_registration(dir, &later_bob).unwrap();
    assert_eq!(again.path, dir.join("Family-bbbb2222.json"));
    assert_eq!(read("Family.json"), later.bytes);
    assert_eq!(read("Family-bbbb2222.json"), later_bob.bytes);
    assert_eq!(names(dir), ["Family-bbbb2222.json", "Family.json"]);

    // The other wallet's file moved away: nothing beside it is spoken of.
    std::fs::remove_file(dir.join("Family.json")).unwrap();
    let again = write_registration(dir, &later_bob).unwrap();
    assert_eq!(again.path, dir.join("Family-bbbb2222.json"));
    assert_eq!(again.taken, None);

    // What is no registration file at all is refused, and nothing is written.
    let none = Registration {
        bytes: b"{}".to_vec(),
        ..ann
    };
    assert!(write_registration(dir, &none).is_err());
    assert_eq!(names(dir), ["Family-bbbb2222.json"]);
}

/// A foreign file or a link of that name stays as it is; the file is private, also over one made
/// before with other rights, and no part is left.
#[cfg(unix)]
#[test]
fn registration_is_private_and_replaces_only_its_own() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let home = tempfile::tempdir().unwrap();
    let dir = home.path();
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    let w = |name: &str, lock: &str| file(name, "aaaa1111", lock, &["k"]);
    let path = write_registration(dir, &w("wallet", "first")).unwrap().path;
    assert_eq!(mode(&path), 0o600);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    let later = w("wallet", "later");
    assert_eq!(write_registration(dir, &later).unwrap().path, path);
    assert_eq!(mode(&path), 0o600);
    assert_eq!(std::fs::read(&path).unwrap(), later.bytes);

    // A link, also one to the wallet's own file, and one that leads nowhere.
    for (name, to) in [("link", path.as_path()), ("lost", Path::new("nowhere"))] {
        symlink(to, dir.join(format!("{name}.json"))).unwrap();
        let done = write_registration(dir, &w(name, "x")).unwrap();
        assert_eq!(done.path, dir.join(format!("{name}-aaaa1111.json")));
        assert_eq!(done.taken, Some(format!("{name}.json")));
        assert_eq!(
            std::fs::read_link(dir.join(format!("{name}.json"))).unwrap(),
            to
        );
    }
    assert_eq!(std::fs::read(&path).unwrap(), later.bytes);

    for foreign in [
        &b"mine"[..],
        br#"{"keys_info":["k"]}"#,
        br#"{"desc_template":"x","keys_info":[]}"#,
    ] {
        std::fs::write(dir.join("other.json"), foreign).unwrap();
        let done = write_registration(dir, &w("other", "x")).unwrap();
        assert_eq!(done.path, dir.join("other-aaaa1111.json"));
        assert_eq!(std::fs::read(dir.join("other.json")).unwrap(), foreign);
    }
    std::fs::create_dir(dir.join("folder.json")).unwrap();
    assert!(
        write_registration(dir, &w("folder", "x"))
            .unwrap()
            .taken
            .is_some()
    );
    let left = names(dir);
    assert_eq!(left.len(), 9, "{left:?}");
}
