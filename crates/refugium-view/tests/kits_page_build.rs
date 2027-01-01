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
use refugium_view::kits::{DOWNLOAD_ADDRESS, KitsModel, NodeView, RELEASE_KEY};
use refugium_view::saveload::format::Record;
use refugium_words::kits_page::TO_GET_TYPED;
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
    // Every person's page tells how to get the program, so none is made.
    assert_eq!(refused.len(), model.people().len());
    assert_eq!(refused.len(), 8, "{refused:?}");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
}

/// The key on the page is the one that signs the releases.
#[test]
fn kits_release_key_is_the_signing_key() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packaging/refugium-release.pub");
    let file = match std::fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => panic!("{}: {e}", path.display()),
    };
    let key = file.as_deref().map(|text| {
        let line = text
            .lines()
            .nth(1)
            .expect("missing second line of the release key");
        assert!(
            line.starts_with("RW") && line.len() == 56,
            "expected a minisign public key"
        );
        line
    });
    assert_eq!(key, RELEASE_KEY);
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
        let address = if RELEASE_KEY.is_some() {
            format!("Get it only from {ADDRESS}, under Releases, and ask")
        } else {
            format!("Get Refugium Wallet only from {ADDRESS}, and ask")
        };
        assert!(said.contains(&address), "{name}: {said}");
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
            assert!(!page.html.contains("<address>"), "{name}");
            assert!(!page.html.contains("&lt;address&gt;"), "{name}");
            assert!(!page.html.contains("&lt;key&gt;"), "{name}");
            let Some(key) = RELEASE_KEY else {
                assert!(
                    page.cover
                        .iter()
                        .any(|line| line.starts_with("TO LOOK.") && line.contains(ADDRESS))
                );
                for absent in [
                    "TO GET REFUGIUM WALLET",
                    "SHA256SUMS",
                    "minisign",
                    "Get and check",
                    "&lt;get&gt;",
                ] {
                    assert!(!page.html.contains(absent), "{name}: {absent}");
                }
                continue;
            };
            assert!(
                page.cover
                    .iter()
                    .any(|line| line.starts_with("TO GET REFUGIUM WALLET.")
                        && line.contains(ADDRESS))
            );
            // The steps, once, before anything that needs the program; the key whole on one line.
            let said = page.cover.join("\n");
            let get = said.find("TO GET REFUGIUM WALLET. ").expect("the steps");
            assert!(get < said.find("TO LOOK. ").expect("TO LOOK"), "{name}");
            let typed = TO_GET_TYPED.map(|t| (t, ""));
            for (whole, face) in typed
                .into_iter()
                .chain([(key, ";font-family:monospace,monospace")])
            {
                // The Linux fallback and Windows each give the same address.
                let copies = if whole == "https://jedisct1.github.io/minisign/" {
                    2
                } else {
                    1
                };
                assert_eq!(said.matches(whole).count(), copies, "{name}: {whole}");
                let kept = format!("<span style=\"white-space:nowrap{face}\">{whole}</span>");
                assert_eq!(page.html.matches(&kept).count(), copies, "{name}: {whole}");
            }
        }
    }
}

fn skp_records() -> Vec<Record> {
    mint::minted(&mint::create(
        "wsh(sortedmulti(2,@0,@1))".to_owned(),
        vec!['B', 'C'],
        &["Brian=creator:B,C"],
    ))
}

fn skp_print(records: &[Record], m: &KitsModel) -> Page {
    assert_eq!(names(m), ["Brian"]);
    assert_eq!(
        m.people()[0]
            .seeds
            .iter()
            .map(|s| s.letter)
            .collect::<String>(),
        "BC"
    );
    let kit = kit_of(records, m, 0).unwrap();
    let page = page_of(records, m, 0, &kit, &press(&synced(331_300)), &square).unwrap();
    let rows: Vec<_> = page.table.iter().take(2).map(|r| r[1].as_str()).collect();
    assert_eq!(rows, ["SEED B: DEVICE", "SEED C: DEVICE"]);
    assert!(page.html.contains(
        "</table>\n<p>This kit holds SEED B and SEED C. Whoever finds it whole finds both.</p>"
    ));
    let first = "Keep seed plates B and C in different places, so that nobody who finds one finds them all.";
    let has_notes = records.iter().any(|r| r.kind == KIT_NOTES);
    assert_eq!(page.html.contains(first), has_notes);
    assert_eq!(
        page.html
            .contains("The following notes describe the original backups."),
        has_notes
    );
    page
}

#[test]
fn skp_kits_from_notes() {
    let records = skp_records();
    let m = model_of(&records);
    skp_print(&records, &m);
}

#[test]
fn skp_kits_from_card() {
    use refugium_view::kits::{
        OpenKits,
        people::{Names, NamesNeed},
    };
    let mut records = skp_records();
    // Keep the public seat checks with the card even without the notes.
    let text =
        std::str::from_utf8(&records.iter().find(|r| r.kind == KIT_NOTES).unwrap().data).unwrap();
    let lines = text.lines().map(str::to_owned).collect::<Vec<_>>();
    let id = lines
        .iter()
        .find_map(|line| line.trim().strip_prefix("set id "))
        .unwrap();
    let checks = refugium_view::create::finish::seat_checks(&lines, id);
    assert_eq!(checks.len(), 2);
    records.retain(|r| r.kind != KIT_NOTES && r.kind != SEAT_CHECK);
    records.extend(checks.into_iter().map(|check| record(SEAT_CHECK, check)));
    let mut typed = Names {
        by_seat: [(0, "Brian".into()), (1, "Brian".into())].into(),
        owner: 0,
        one_person: Default::default(),
    };
    let same = match KitsModel::open(&records, seams(), Some(&typed), false) {
        Err(OpenKits::Names {
            need: NamesNeed::Same(same),
            ..
        }) => same,
        Err(e) => panic!("KP-94 missing: {e:?}"),
        Ok(_) => panic!("opened without KP-94"),
    };
    assert_eq!(same.seats, [0, 1]);
    assert!(same.text().contains("Brian to two seeds"));
    typed.one_person.insert(same.form());
    let m = KitsModel::open(&records, seams(), Some(&typed), false).unwrap();
    skp_print(&records, &m);
}

#[test]
fn skp_group_alone_by_date() {
    use mr_codec::api::{self, ExportRequest, KeyRequest, Network, ScriptedIo};
    use refugium_view::{
        dashboard::grid::{GridCoin, GridRead, GridWallet},
        kits::gone,
    };
    let records = mint::minted(&mint::create(
        "wsh(and_v(v:multi(2,@0,@1,@2),older(26280)))".into(),
        vec!['B', 'C', 'D'],
        &["Brian=creator:B", "Anna=cosigner:C,D"],
    ));
    let m = model_of(&records);
    let anna = who(&m, "Anna");
    let seats = m.people()[anna].seats();
    assert_eq!(seats, [1, 2].into());
    let path = &m.wallets()[0].paths[0];
    assert!(path.alone(&seats));
    for s in &seats {
        assert!(!path.alone(&[*s].into()));
    }
    assert!(!path.alone(&m.people()[who(&m, "Brian")].seats()));
    let read = |kind| {
        records
            .iter()
            .filter(|r| r.kind == kind)
            .map(|r| std::str::from_utf8(&r.data).unwrap().to_string())
            .collect::<Vec<_>>()
    };
    let ds = api::export(
        ExportRequest {
            card: read(CARD_TEXT)
                .join(" ")
                .split_whitespace()
                .map(str::to_owned)
                .collect(),
            keys: KeyRequest {
                keys: read(PLATE),
                ..Default::default()
            },
            height: Some(331300),
            time: Some(1797805524),
            ..Default::default()
        },
        Network::Signet,
        &mut ScriptedIo::new(""),
    )
    .result
    .ok()
    .unwrap()
    .1;
    let d = refugium_view::wallet::wallet_descriptor(&ds, 0, 0).unwrap();
    for ages in [[1, 301], [301, 1]] {
        let coins = ages
            .into_iter()
            .map(|confirmations| GridCoin {
                before: None,
                sats: 100_000,
                confirmations,
                txid: String::new(),
                vout: 0,
                time: None,
            })
            .collect();
        let wallet = GridWallet {
            k: 0,
            e: 0,
            s: 0,
            label: d.label.clone(),
            descriptor: d.descriptor.clone(),
            coins,
        };
        let grid = GridRead {
            wallets: vec![wallet],
            set_id: m.record().set.clone(),
            complete: true,
            ..Default::default()
        };
        let held = gone::held_of(&m, &grid).unwrap();
        let text = gone::danger_lines(&records, &m, anna, &synced(331300), Some(&held))
            .unwrap()
            .join(" ");
        // The first spend is in the block at the oldest coin's height + 26,280.
        assert!(text.contains("before block 357,280"), "{text}");
        assert!(!text.contains("357,580"));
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
