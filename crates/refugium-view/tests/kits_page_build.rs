//! The page builder (spec 8.1) on the published test family, with `mr`'s own kit notes of it
//! (`goldens/kits/family_create.txt`: the public standard output of the spec's `mr create`, signet).
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support {
    #[allow(dead_code)]
    pub mod family;
    pub mod kits;
    #[allow(dead_code)]
    pub mod mint;
}
use refugium_node::node::Tip;
use refugium_view::kits::page::{
    Call, NoPage, Page, Press, address_refusal, check_kit, does_not_open, kit_of, page_of,
};
use refugium_view::kits::{DOWNLOAD_ADDRESS, KitsModel, NodeView};
use refugium_view::saveload::format::Record;
use support::kits::*;
use support::mint;

const CREATE: &str = include_str!("goldens/kits/family_create.txt");

fn real_family() -> Vec<Record> {
    let mut r = setup();
    r.push(record(KIT_NOTES, CREATE));
    r
}

fn synced(blocks: u64) -> NodeView {
    NodeView {
        state: "Synced".to_owned(),
        tip: Some(Tip {
            blocks,
            mediantime: 1_797_805_524 + (blocks - 331_300) * 600,
        }),
        coins: None,
    }
}

fn press(node: &NodeView) -> Press<'_> {
    Press {
        node,
        address: None,
        release: false,
    }
}

fn square(s: &str) -> Option<String> {
    Some(format!("<svg data-q=\"{}\"></svg>", s.len()))
}

fn names(model: &KitsModel) -> Vec<String> {
    model.people().iter().map(|p| p.name.clone()).collect()
}

#[test]
fn kits_page_opens_every_wallet() {
    let records = real_family();
    let model = model_of(&records);
    assert_eq!(names(&model).len(), 8);
    let node = synced(331_300);
    let mut passes_without_own_key = 0;
    for i in 0..8 {
        let name = model.people()[i].name.clone();
        let kit = kit_of(&records, &model, i).expect("a kit");
        let rows = check_kit(&records, &kit, &node);
        assert_eq!(rows.len(), 15, "{name}: 3 wallets, 5 calls");
        for r in &rows {
            assert_eq!(r.refusal, None, "{name}: wallet {} {:?}", r.wallet, r.call);
        }
        page_of(&records, &model, i, &kit, &press(&node), &square)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));

        let mut bare = kit.clone();
        bare.own.clear();
        for r in check_kit(&records, &bare, &node) {
            let has_seat = model.wallets()[r.wallet]
                .paths
                .iter()
                .any(|p| !p.seats.is_disjoint(&model.people()[i].seats()));
            if r.call == Call::MemberForSpend && !has_seat {
                assert_eq!(r.refusal, None, "{name}: wallet {}", r.wallet);
                passes_without_own_key += 1;
            } else {
                assert!(r.refusal.is_some(), "{name}: {} {:?}", r.wallet, r.call);
            }
        }
        let got = page_of(&records, &model, i, &bare, &press(&node), &square);
        assert!(
            matches!(got, Err(NoPage::DoesNotOpen(_))),
            "{name}: {got:?}"
        );
    }
    assert_eq!(passes_without_own_key, 11);

    let late = synced(1_261_000);
    for i in 0..8 {
        let name = model.people()[i].name.clone();
        let kit = kit_of(&records, &model, i).unwrap();
        page_of(&records, &model, i, &kit, &press(&late), &square)
            .unwrap_or_else(|e| panic!("{name} at 1,261,000: {e:?}"));
        assert!(
            address_refusal(&records, &kit, &late, 0, 0).is_some(),
            "{name}"
        );
    }
}

/// KP-50a goes on after `mr`'s line, so the line's own full stop is left out.
#[test]
fn kits_refusal_full_stop() {
    let Some(NoPage::DoesNotOpen(said)) = Some(does_not_open("Bob", "Solo", "no such key.")) else {
        panic!("not KP-50a");
    };
    assert!(
        said.contains("no such key. The page was not made."),
        "{said}"
    );
    assert!(!said.contains(".. The page"), "{said}");
}

#[test]
fn kits_missing_plate_named() {
    let records = real_family();
    let model = model_of(&records);
    let bob = who(&model, "bob");
    let node = synced(331_300);
    let mut kit = kit_of(&records, &model, bob).unwrap();
    let before = kit.keys.len();
    kit.keys.retain(|(seat, _)| *seat != 3);
    assert_eq!(kit.keys.len(), before - 1);
    let got = page_of(&records, &model, bob, &kit, &press(&node), &square);
    let Err(NoPage::DoesNotOpen(said)) = got else {
        panic!("{got:?}");
    };
    assert!(
        said.starts_with("Bob's plates and page do not open Solo with heir: "),
        "{said}"
    );
    assert!(said.contains("seat @3, letter C"), "{said}");
    assert!(said.ends_with(". The page was not made."), "{said}");
    assert!(!said.contains(".. The page"), "{said}");

    let none = NodeView {
        state: "Not connected".to_owned(),
        ..NodeView::default()
    };
    let kit = kit_of(&records, &model, bob).unwrap();
    let got = page_of(&records, &model, bob, &kit, &press(&none), &square);
    assert_eq!(
        got.err(),
        Some(NoPage::Waits(
            "The page waits for a synced node (Node: Not connected). It says from when people can \
             spend, and that depends on where the coins are now."
                .to_owned()
        ))
    );
}

#[test]
fn kits_no_address_no_page() {
    let records = real_family();
    let model = model_of(&records);
    let node = synced(331_300);
    let press = Press {
        node: &node,
        address: None,
        release: true,
    };
    let dir = scratch("kits_no_address_no_page");
    let mut refused = Vec::new();
    for i in 0..model.people().len() {
        let name = model.people()[i].name.clone();
        let kit = kit_of(&records, &model, i).expect("a kit");
        match page_of(&records, &model, i, &kit, &press, &square) {
            Ok(page) => {
                page.save(&dir).expect("saved");
            }
            Err(NoPage::NoAddress(text)) => {
                assert_eq!(
                    text,
                    format!(
                        "{name}'s page needs the address to download this program, and this \
                         version has none. The page cannot be made yet. Everything else on this \
                         kit can go on."
                    )
                );
                refused.push(name);
            }
            Err(e) => panic!("{name}: {e:?}"),
        }
    }
    assert_eq!(refused.len(), model.people().len());
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
}

/// The page of `name` as a release build of this program makes it.
fn released(records: &[Record], name: &str) -> Result<Page, NoPage> {
    let model = model_of(records);
    let i = who(&model, name);
    let node = synced(331_300);
    let press = Press {
        node: &node,
        address: DOWNLOAD_ADDRESS,
        release: true,
    };
    let kit = kit_of(records, &model, i).expect("a kit");
    page_of(records, &model, i, &kit, &press, &square)
}

#[test]
fn kits_program_address_on_heir_pages() {
    const ADDRESS: &str = "https://github.com/bg002h/refugium-wallet";
    assert_eq!(DOWNLOAD_ADDRESS, Some(ADDRESS));

    let family = real_family();
    // Bob signs with others in one wallet and is heir in another.
    let both = mint::minted(include_str!("goldens/kits/v1c.create.txt"));
    // (records, person, the head of the part that tells the person to get the program)
    let heirs = [
        (&family, "fay", "WHEN THE DATE HAS COME"),
        (&family, "hal", "WHEN THE MONEY HAS RESTED"),
        (&both, "bob", "WHEN THE DATE HAS COME"),
    ];
    for (records, name, head) in heirs {
        let page = released(records, name).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let said = page.cover.join("\n");
        assert!(said.contains(head), "{name}: {said}");
        assert!(
            said.contains(&format!("Get Refugium Wallet only from {ADDRESS}, and ask")),
            "{name}: {said}"
        );
        // Printed as text to type, on one line of the paper.
        let typed = format!("<span style=\"white-space:nowrap\">{ADDRESS}</span>");
        assert!(page.html.contains(&typed), "{name}: {}", page.html);
        assert!(!page.html.contains("href"), "{name}");
        let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("heir-pages");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{name}.html")), &page.html).unwrap();
    }

    for records in [&family, &both] {
        let model = model_of(records);
        for name in names(&model) {
            let page = released(records, &name).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            assert!(
                page.cover
                    .iter()
                    .any(|line| line.starts_with("TO LOOK.") && line.contains(ADDRESS))
            );
            assert!(!page.html.contains("<address>"), "{name}");
            assert!(!page.html.contains("&lt;address&gt;"), "{name}");
        }
    }
}

/// KP-54 concerns the actual pages, including the step for the locked path.
/// Exercise the release path with the program address, not only the cover text.
#[test]
fn kits_release_steps_for_new_paths() {
    let v4 = mint::minted(include_str!("goldens/kits/v4.create.txt"));
    let v6 = mint::minted(include_str!("goldens/kits/v6.create.txt"));
    let date = "WHEN THE DATE HAS COME";
    let rest = "WHEN THE MONEY HAS RESTED LONG ENOUGH";
    for (records, name, condition, steps) in [
        (
            &v6,
            "Hal",
            "65,535 blocks (409 to 501 days), but not before block 1,260,000",
            rest,
        ),
        (&v4, "Hal", "about 356 days", rest),
        (&v4, "Eve", "from 19 May 2033", date),
        (&v4, "Gus", "together with Dan from block 1,260,000", date),
        (&v6, "Gus", "Group rest, together with Dan", rest),
    ] {
        let page = released(records, name).unwrap_or_else(|e| panic!("{condition}: {e:?}"));
        let text = page.cover.join("\n");
        assert!(text.contains(condition), "{name}: {condition}");
        assert!(text.contains(steps), "{name}: {steps}");
        if name == "Gus" {
            assert!(text.contains("TO SPEND TOGETHER"));
        }
        assert!(page.html.contains(DOWNLOAD_ADDRESS.unwrap()));
    }
}
