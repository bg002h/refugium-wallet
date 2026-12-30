//! Nothing secret in any file of the page (plan PR1).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
}

use std::fs;

use refugium_node::node::Tip;
use refugium_view::kits::NodeView;
use refugium_view::kits::files::{MAX_BYTES, MAX_CODES, write};
use refugium_view::kits::page::{Page, Press, make_page};
use refugium_view::kits::request::{WriteError, holds_seed};
use refugium_view::saveload::format::Record;
use support::kits::*;

#[test]
fn kits_nothing_secret() {
    let dir = scratch("kits_nothing_secret");
    let mut m = family_model();
    let request = save_request(&mut m, &dir);
    check_seed(&mut m, &request, 'F', 2);
    let mut texts = vec![
        fs::read_to_string(&request).unwrap(),
        String::from_utf8(m.record().to_bytes()).unwrap(),
    ];
    for i in 0..m.people().len() {
        texts.extend(
            m.plans(i, MAX_CODES, MAX_BYTES)
                .unwrap()
                .into_iter()
                .map(|p| p.text),
        );
    }
    assert_eq!(texts.len(), 10);
    for t in &texts {
        let low = t.to_lowercase();
        assert!(!low.contains("ms1"), "{t}");
        assert!(!holds_seed(t), "{t}");
        assert!(!low.contains("abandon "), "{t}");
    }

    // A planted seed string is refused before anything is written.
    let planted = format!("ms1{}", "q".repeat(45));
    let mut plans = m.plans(who(&m, "bob"), MAX_CODES, MAX_BYTES).unwrap();
    plans[0].text.push_str(&planted);
    let out = scratch("kits_nothing_secret_out");
    assert!(matches!(write(&out, &plans), Err(WriteError::Secret)));
    assert_eq!(fs::read_dir(&out).unwrap().count(), 0, "nothing written");

    page_leg();
}

#[test]
fn kits_secret_guard_covers_every_file() {
    let planted = format!("ms1{}", "q".repeat(45));
    let m = family_model();
    // The second file holds it: the first is not written either.
    let mut plans = m.plans(who(&m, "bob"), 12, MAX_BYTES).unwrap();
    plans[1].text.push_str(&planted);
    let out = scratch("kits_secret_guard_plans");
    assert!(matches!(write(&out, &plans), Err(WriteError::Secret)));
    assert_eq!(fs::read_dir(&out).unwrap().count(), 0, "nothing written");
    // The request's writer.
    let out = scratch("kits_secret_guard_request");
    let got = refugium_view::kits::request::write(&out, "7158f72c1db9fe83", &planted);
    assert!(matches!(got, Err(WriteError::Secret)), "{got:?}");
    assert_eq!(fs::read_dir(&out).unwrap().count(), 0, "nothing written");
}

/// The builder's inputs for the page leg: the family with `mr`'s own kit notes of it.
fn page_records(notes: &str) -> Vec<Record> {
    let mut r = setup();
    r.push(record(KIT_NOTES, notes));
    r
}

fn synced() -> NodeView {
    NodeView {
        state: "Synced".to_owned(),
        tip: Some(Tip {
            blocks: 331_300,
            mediantime: 1_797_805_524,
        }),
        coins: None,
    }
}

fn pages(records: &[Record]) -> Vec<Page> {
    let model = model_of(records);
    let node = synced();
    let press = Press {
        node: &node,
        address: None,
        release: false,
    };
    (0..model.people().len())
        .map(|i| {
            make_page(records, &model, i, &press, &|_| Some(String::new()))
                .unwrap_or_else(|e| panic!("{e:?}"))
        })
        .collect()
}

/// T-33, the page leg.
fn page_leg() {
    let notes = include_str!("goldens/kits/family_create.txt");
    let all = pages(&page_records(notes));
    assert_eq!(all.len(), 8);
    // No run of three words of any seed of the family (`mr`'s notes name the first and last
    // word of each letter's block, which is no run).
    let runs: Vec<String> = "OEFCJLBH"
        .bytes()
        .flat_map(|letter| {
            // The corpus takes the letter's number: A is 0.
            let seed = mr_codec::corpus_m10a::test_words(letter - b'A', "m13a");
            let words: Vec<&str> = seed.split_whitespace().collect();
            assert_eq!(words.len(), 24);
            assert!(letter != b'O' || seed.starts_with("toddler away firm "));
            words.windows(3).map(|w| w.join(" ")).collect::<Vec<_>>()
        })
        .collect();
    for p in &all {
        for t in p.squares.iter().chain([&p.html]) {
            assert!(!holds_seed(t), "{t}");
            let low = t.to_lowercase();
            for run in &runs {
                assert!(!low.contains(run), "{run}: {t}");
            }
        }
    }

    // A planted seed string in mr's notes is refused before anything is written.
    let planted = format!("ms1{}", "q".repeat(45));
    let head = "kit Bob (co-signer):\n";
    assert!(notes.contains(head));
    let bad = notes.replace(head, &format!("{head}  {planted}\n"));
    let records = page_records(&bad);
    let model = model_of(&records);
    let node = synced();
    let press = Press {
        node: &node,
        address: None,
        release: false,
    };
    let drawn = |_: &str| Some(String::new());
    let page = make_page(&records, &model, who(&model, "Bob"), &press, &drawn).unwrap();
    assert!(page.html.contains(&planted));
    let mut clean = pages(&page_records(notes));
    let mut sample = clean.pop().unwrap();
    let out = scratch("kits_secret_public_page");
    sample.save_to(&out.join("public.html")).unwrap();
    for (i, value) in [
        "bacon flag gas slice summer they bacon flag gas slice summer they",
        "xprv123456789012345678901234",
        &format!("ms1 {}", "qqqq ".repeat(12)),
    ]
    .iter()
    .enumerate()
    {
        let path = out.join(format!("held-{i}.html"));
        let original = sample.html.clone();
        sample.html.push_str(&format!("<p>{value}</p>"));
        assert!(
            matches!(sample.save_to(&path), Err(WriteError::Secret)),
            "body {i}"
        );
        sample.html = original;
        sample.squares.push(value.to_string());
        assert!(
            matches!(sample.save_to(&path), Err(WriteError::Secret)),
            "square {i}"
        );
        sample.squares.pop();
        assert!(!path.exists());
    }
    let out = scratch("kits_secret_page");
    assert!(matches!(page.save(&out), Err(WriteError::Secret)));
    assert_eq!(fs::read_dir(&out).unwrap().count(), 0, "nothing written");
}

/// The page's own sentences beside a name that is a list word are no seed words: every page of
/// a family with a Grace or a Will is saved. A name that holds six list words is not printed.
#[test]
fn page_saves_with_list_word_names() {
    let notes = include_str!("goldens/kits/family_create.txt");
    let out = scratch("kits_secret_names");
    for old in ["Alice", "Bob", "Cara", "Dan", "Eve", "Fay", "Gus", "Hal"] {
        for new in ["Grace", "Will"] {
            let all = pages(&page_records(&notes.replace(old, new)));
            assert_eq!(all.len(), 8);
            for p in all {
                assert!(p.html.contains(new) || p.names.iter().all(|n| n != new));
                p.save_to(&out.join("p.html"))
                    .unwrap_or_else(|e| panic!("{old} as {new}, {}: {e:?}", p.file));
            }
        }
    }
    let words = "bacon flag gas slice summer they";
    for p in pages(&page_records(&notes.replace("Bob", words))) {
        let path = out.join("held.html");
        assert!(matches!(p.save_to(&path), Err(WriteError::Secret)));
        assert!(!path.exists());
    }
}

/// Every name in `mr`'s notes is held to the rule of a field: the creator's who holds no seed, and
/// an executor's without a letter, who is nobody on the Kits page.
#[test]
fn page_holds_every_name_of_the_notes_to_the_field_rule() {
    let words = "bacon flag gas slice summer they";
    let notes = include_str!("goldens/kits/family_create.txt");
    let out = scratch("kits_secret_note_names");
    for role in ["creator", "executor"] {
        for (name, saved) in [("Grace Will", true), (words, false)] {
            let more = format!("{notes}\nkit {name} ({role}):\n  card: none\n");
            let records = page_records(&more);
            let model = model_of(&records);
            assert!(model.people().iter().all(|p| p.name != name));
            for p in pages(&records) {
                let path = out.join("p.html");
                let got = p.save_to(&path);
                assert_eq!(got.is_ok(), saved, "{role} {name}: {got:?}");
                assert_eq!(path.exists(), saved);
                let _ = fs::remove_file(&path);
            }
        }
    }
}

/// The page's own text: twelve words count in every layout the field rule knows.
#[test]
fn page_text_knows_the_layouts_of_the_field_rule() {
    let words = ["bacon", "flag", "gas", "slice", "summer", "they"].repeat(2);
    let numbered = |sep: &str| {
        let line = |(i, w): (usize, &&str)| format!("{}{sep}{w}", i + 1);
        words.iter().enumerate().map(line).collect::<Vec<_>>()
    };
    let mut page = pages(&page_records(include_str!(
        "goldens/kits/family_create.txt"
    )))
    .pop()
    .unwrap();
    let html = page.html.clone();
    let path = scratch("kits_secret_layouts").join("p.html");
    let mut layouts: Vec<Vec<String>> = [".", "_", "/", "-", "+", " / ", "|", "\u{2013}", "\\"]
        .iter()
        .map(|sep| vec![words[..11].join(sep), words.join(sep)])
        .collect();
    for sep in [" - ", " \u{2013} ", ") ", ". - ", "."] {
        let n = numbered(sep);
        layouts.push(vec![n[..11].join(" "), n.join(" ")]);
    }
    layouts.push(vec![
        format!("/{}", words[..11].join("/1/")),
        format!("/{}", words.join("/1/")),
    ]);
    layouts.push(vec![
        format!("\"{}\"", words[..11].join("\" \"")),
        format!("\"{}\"", words.join("\" \"")),
    ]);
    for pair in layouts {
        for (text, saved) in pair.iter().zip([true, false]) {
            let text = text.replace('"', "&quot;");
            page.html = format!("{html}<p>{text}</p>");
            assert_eq!(page.save_to(&path).is_ok(), saved, "page: {text}");
            page.html.clone_from(&html);
            page.squares.push(text.replace("&quot;", "\""));
            assert_eq!(page.save_to(&path).is_ok(), saved, "square: {text}");
            page.squares.pop();
        }
    }
}
