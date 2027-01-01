//! MOH (design/SPEC_minimal_owner_heir.md): the records of the KITS lane that the model suite
//! reaches (`moh_kits.rs`). Test names are the TRACE names of design/PLAN_minimal_owner_heir.md.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use mr_codec::sitting::{handback, plan};
use refugium_node::node::{Network, Node, Tip};
use refugium_view::create::menu::Band;
use refugium_view::create::menu::path::PathKind;
use refugium_view::create::sitting::{ChainRef, ExportOutcome};
use refugium_view::create::{CreateModel, RealApi};
use refugium_view::restore::scan_record::ConfigEnv;
use refugium_view::saveload::file::{Clock, OpenFile, OsRandom, SaveServices, StdOps};
use refugium_view::saveload::format::{
    self, KIND_BACKUP_STATUS, KIND_CREATE_DRAFT, KIND_WALLET_STATE, KdfParams, Password, Record,
};
use refugium_view::saveload::items;
use serde_json::{Value, json};

const NOW: u64 = 1_790_986_000;
const HANDBACK_FIXTURE: &str = include_str!("fixtures/w2/handback-example.txt");

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        static N: AtomicU64 = AtomicU64::new(0);
        let p = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "moh-kits-{name}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Dir(p)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}

struct TestClock(u64);

impl Clock for TestClock {
    fn now_secs(&self) -> u64 {
        self.0
    }
}

fn services() -> SaveServices {
    SaveServices {
        clock: Arc::new(TestClock(1_000)),
        ops: Arc::new(StdOps),
        kdf: KdfParams::TEST,
        random: Arc::new(OsRandom),
        env: ConfigEnv::default(),
    }
}

fn idle_node() -> Node {
    Node::new(
        Network::signet(),
        PathBuf::from("/nonexistent/signet/.cookie"),
    )
}

fn handback_for(plan_bytes: &[u8], brought: &[(&str, char)], networked: bool) -> String {
    let p = plan::parse(plan_bytes).unwrap();
    let fx = handback::parse(HANDBACK_FIXTURE.as_bytes()).unwrap();
    // Derive additional test seats at their actual paths from a fixed test seed.
    let rec = |seat: u32, path: &str| {
        let mut r = fx
            .keys
            .iter()
            .flat_map(|k| k.records.iter())
            .find(|r| r.seat == seat)
            .cloned()
            .unwrap_or_else(|| {
                let seed = mr_codec::seeds::Seed::from_entropy(
                    mr_codec::seeds::SeedLanguage::English,
                    &[0x45; 32],
                    "",
                )
                .unwrap();
                handback::Record {
                    seat,
                    fingerprint: seed.master_fingerprint().to_string(),
                    path: path.trim_start_matches("m/").to_owned(),
                    xpub: seed
                        .xpub_at(&path.parse().unwrap(), mr_codec::api::Network::Signet)
                        .unwrap()
                        .to_string(),
                }
            });
        r.seat = seat;
        r.path = path.trim_start_matches("m/").to_owned();
        r
    };
    let keys: Vec<handback::Key> = p
        .keys
        .iter()
        .map(|k| {
            let letter = k
                .letter
                .or_else(|| {
                    brought
                        .iter()
                        .find(|(who, _)| *who == k.person)
                        .map(|(_, l)| *l)
                })
                .unwrap();
            let records: Vec<handback::Record> =
                k.seats.iter().map(|s| rec(s.seat, &s.path)).collect();
            handback::Key {
                letter,
                person: k.person.clone(),
                role: k.role.clone(),
                fingerprint: records[0].fingerprint.clone(),
                records,
                verified: true,
            }
        })
        .collect();
    let roots = p
        .roots
        .iter()
        .map(|r| handback::Root {
            number: r.number,
            letters: r.letters.clone(),
            children: r
                .letters
                .iter()
                .map(|l| handback::Child {
                    letter: *l,
                    index: 274_000 + u32::from(*l),
                    fingerprint: keys
                        .iter()
                        .find(|k| k.letter == *l)
                        .unwrap()
                        .fingerprint
                        .clone(),
                })
                .collect(),
            verified: true,
        })
        .collect();
    let h = handback::HandBack {
        network: "signet".to_owned(),
        plan_id: p.plan_id.clone(),
        plan_sha256: sha_hex(plan_bytes),
        made_by_version: "0.1.0".to_owned(),
        made_by_commit: "00000000".to_owned(),
        networked,
        roots,
        keys,
        hot: None,
        practice: false,
    };
    String::from_utf8(handback::write(&h)).unwrap()
}

fn sha_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The owner-heir preset, named, with this computer's clock at `now`.
fn owner_heir(now: u64) -> CreateModel {
    let mut m = CreateModel::new();
    m.set_now(now);
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    let p = m.people();
    m.set_person_name(p[0], "Ann");
    m.set_person_name(p[1], "Ben");
    m.set_sibling_tick(true);
    m
}

/// The v2 result of `approval` and `handback`, as `v2_result` of w2_sitting.rs makes it, with
/// `seeds` as the receipt's `seeds[]`, `extra` after the inventory's items and `creator_sheet`.
fn result(
    approval: &Value,
    handback: &str,
    seeds: Value,
    extra: &[Value],
    creator_sheet: &str,
    state: &str,
) -> Value {
    use sha2::Digest;
    let core = CreateModel::offline_request(approval, Some(handback)).unwrap()["core"].clone();
    let hex = |b: &[u8]| format!("{:x}", sha2::Sha256::digest(b));
    let inventory: Value = serde_json::from_str(core["inventory"].as_str().unwrap()).unwrap();
    let mut items: Vec<Value> = inventory[1]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let value = t[2].as_str().unwrap();
            let kind = ["mr1", "mk1", "md1"]
                .into_iter()
                .find(|p| value.starts_with(p))
                .unwrap_or("seed");
            json!({"index":i,"kit":t[0],"label":t[1],"kind":kind,
                "state":state,"copies":[{"form":"paper"}]})
        })
        .collect();
    let n = items.len();
    for (i, e) in extra.iter().enumerate() {
        let mut e = e.clone();
        e["index"] = json!(n + i);
        items.push(e);
    }
    let network = plan::parse(approval["plan"].as_str().unwrap().as_bytes())
        .unwrap()
        .network;
    let receipt = json!({
        "format":"refugium-sitting-receipt-1",
        "core_sha256":hex(core.to_string().as_bytes()),
        "inventory_sha256":hex(core["inventory"].as_str().unwrap().as_bytes()),
        "network":network,"test_network_skip":false,"wallet_check":"passed",
        "made_by":"mr-sitting 0.0.0 (00000000)","seeds":seeds,"items":items,
        "creator_sheet":creator_sheet,"bags":[],"seedhammer_cleared":false,"recovery":[]});
    json!({"core":core,"format":"refugium-offline-result-2","receipt":receipt})
}

/// An owner-heir model whose result was accepted (A8): the model, the result and the
/// letters of the seeds grown from root 1.
fn accepted(now: u64, tip: Tip, typed: bool) -> (CreateModel, Value, Vec<char>) {
    accept(owner_heir(now), tip, typed)
}

/// `m`'s result, accepted (A8), as `accepted`.
fn accept(mut m: CreateModel, tip: Tip, typed: bool) -> (CreateModel, Value, Vec<char>) {
    let dir = Dir::new("sitting");
    m.choose_sitting_folder(dir.path().to_path_buf());
    assert!(matches!(
        m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let chain = ChainRef {
        tip,
        node: (!typed).then_some(tip),
        typing_confirmed: false,
    };
    let path = m.approve_offline_chain(&chain).unwrap();
    let a: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let plan_bytes = m.exported_plan().unwrap().to_vec();
    let letters = plan::parse(&plan_bytes).unwrap().roots[0].letters.clone();
    let h = handback_for(&plan_bytes, &[], false);
    let seeds = json!([
        {"letter":"root 1","origin":"made","holder":"Ann"},
        {"letter":letters[0].to_string(),"origin":"grown root 1","holder":"Ann","device":"later"},
        {"letter":letters[1].to_string(),"origin":"grown root 1","holder":"Ben","device":"sitting"},
    ]);
    let kit =
        result(&a, &h, json!([]), &[], "none", "verified")["receipt"]["items"][0]["kit"].clone();
    let extra = json!({"kit":kit,"label":format!("SEED {}", letters[0]),"kind":"seed",
        "state":"verified","copies":[{"form":"paper"}]});
    let packet = result(&a, &h, seeds, &[extra], "none", "verified");
    m.confirm_offline_result_check();
    let _ = m.import_offline_result(&packet);
    m.confirm_offline_result_check();
    m.import_offline_result(&packet).unwrap();
    (m, packet, letters)
}

/// A model on another catalog preset (not owner-heir) whose result was accepted (A8).
fn accepted_other_preset(preset: &str) -> CreateModel {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    assert!(m.start_toggle_preset(preset).is_ok());
    accept_every_seed(m).0
}

/// `m`'s result, accepted (A8), every seed of the plan made in the sitting: the model and the
/// result.
fn accept_every_seed(mut m: CreateModel) -> (CreateModel, Value) {
    m.set_sibling_tick(true);
    let dir = Dir::new("other");
    m.choose_sitting_folder(dir.path().to_path_buf());
    assert!(matches!(
        m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = Tip {
        blocks: 324_700,
        mediantime: NOW - 600,
    };
    let chain = ChainRef {
        tip,
        node: Some(tip),
        typing_confirmed: false,
    };
    let path = m.approve_offline_chain(&chain).unwrap();
    let a: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let plan_bytes = m.exported_plan().unwrap().to_vec();
    let p = plan::parse(&plan_bytes).unwrap();
    let h = handback_for(&plan_bytes, &[], false);
    let mut seeds: Vec<Value> = Vec::new();
    for r in &p.roots {
        seeds.push(json!({"letter":format!("root {}", r.number),"origin":"made","holder":"Ann"}));
        for l in &r.letters {
            seeds.push(
                json!({"letter":l.to_string(),"origin":format!("grown root {}", r.number),
                "holder":"Ann","device":"sitting"}),
            );
        }
    }
    let packet = result(&a, &h, json!(seeds), &[], "none", "verified");
    m.confirm_offline_result_check();
    let _ = m.import_offline_result(&packet);
    m.confirm_offline_result_check();
    m.import_offline_result(&packet).unwrap();
    (m, packet)
}

/// R-27 (A8, E17, E18, review s1 I-1, rw#326 s1 I2): only an owner-heir wallet gets the kits
/// records; a 2-of-3-and-heir wallet's A8 writes neither `0x0011` nor
/// `0x0012`, so it has no A10 and no Receive gate.
#[test]
fn moh_a8_other_presets_write_no_kits_records() {
    // 3-of-5 and two heirs is not run here: this file's hand-back helper gives two seats of a
    // five-key plan one master fingerprint, which mr refuses. It shares the 2of3-heir route.
    let m = accepted_other_preset("2of3-heir");
    assert!(m.backup_status_record().is_none(), "0x0011");
    assert!(m.wallet_state_record().is_none(), "0x0012");
}

fn json_of(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap()
}

/// R-27 (E17, E18, review rw#326 s1 I2): a 2-of-3-and-heir wallet has no kits record and no
/// Receive gate: no E18 or E17 line, no `0x0011` in its file.
#[test]
fn moh_e18_other_presets_have_no_receive_gate() {
    let m = accepted_other_preset("2of3-heir");
    assert!(!m.e18_holds(), "no E18");
    assert_eq!(m.kit_page_line(), None, "no E17 or E18 line");
    let (_, records) = items::setup_records(&m).expect("a minted setup");
    assert!(
        records.iter().all(|r| r.kind != KIND_BACKUP_STATUS),
        "no kits record in the file"
    );
}

/// R-36 (spec W-32, A8 and E-MOH-10): the `0x0011` record is written at A8 from the accepted
/// receipt: a `seed` item and the `device` values give its backups, copies, statuses and kits;
/// the file keeps the same record after a reopen.
#[test]
fn moh_a8_writes_backup_status_from_receipt() {
    let tip = Tip {
        blocks: 200_000,
        mediantime: NOW - 600,
    };
    let (m, packet, letters) = accepted(NOW, tip, false);
    let record = json_of(
        m.backup_status_record()
            .expect("A8 wrote the 0x0011 record"),
    );
    assert_eq!(record["schema"], 1);
    let backups = record["backups"].as_array().unwrap();
    let b = backups
        .iter()
        .find(|b| b["id"] == format!("seed-{}", letters[0].to_ascii_lowercase()))
        .expect("seed B's own backup");
    assert_eq!(b["what"], format!("Seed {}", letters[0]));
    assert_eq!(b["seed"], letters[0].to_string());
    assert_eq!(b["device"], "later", "the receipt's device is kept");
    assert_eq!(b["copies"][0]["form"], "page");
    assert_eq!(b["copies"][0]["status"], "checked");
    assert_eq!(b["copies"][0]["mark"], Value::Null);
    let kits = record["kits"].as_array().unwrap();
    let kit = kits
        .iter()
        .find(|k| {
            k["holds"]
                .as_array()
                .unwrap()
                .contains(&b["copies"][0]["id"])
        })
        .expect("a kit holds seed B's copy");
    assert_eq!(kit["public"], "not made");
    assert_eq!(kit["packed"], false);
    assert_eq!(
        kit["title"], packet["receipt"]["items"][0]["kit"],
        "the kit is the inventory's"
    );
    // The file keeps the record and reads back the same bytes.
    let dir = Dir::new("reopen");
    let path = dir.path().join("a8.refugium");
    let svc = services();
    let (_, records) = items::setup_records(&m).expect("a minted setup");
    assert!(records.iter().any(|r| r.kind == KIND_BACKUP_STATUS));
    let mut f = OpenFile::create(&svc, &path, Password::new("pw"), 1, records).unwrap();
    f.close();
    let f = OpenFile::open(&svc, &path, Password::new("pw")).unwrap();
    let held: Vec<&Record> = f.body().items[0]
        .records
        .iter()
        .filter(|r| r.kind == KIND_BACKUP_STATUS)
        .collect();
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].data, m.backup_status_record().unwrap());
    // The statuses follow the receipt's state; a printed item gives no copy.
    let receipt = |state: &str| {
        json!({"seeds":[{"letter":"B","origin":"grown root 1","holder":"Ann","device":"later"}],
            "creator_sheet":"none",
            "items":[
                {"index":0,"kit":"Owner's kit","label":"ROOT 1","kind":"seed","state":state,
                    "copies":[{"form":"paper"}]},
                {"index":1,"kit":"Owner's kit","label":"SEED B","kind":"seed","state":"verified",
                    "copies":[{"form":"paper"}]}]})
    };
    let inventory = json!([0, [["Owner's kit", "ROOT 1", "x"]]]).to_string();
    let status = |state: &str| {
        let bytes = refugium_view::create::a8::backup_status_record(&receipt(state), &inventory)
            .expect("a record");
        let v = json_of(&bytes);
        v["backups"][0]["copies"][0]["status"].clone()
    };
    assert_eq!(status("verified"), "checked");
    assert_eq!(status("skipped-test-network"), "backed up");
    let printed = refugium_view::create::a8::backup_status_record(
        &receipt("printed-not-read-back"),
        &inventory,
    )
    .map(|b| json_of(&b));
    assert!(
        printed.is_none_or(|v| v["backups"]
            .as_array()
            .unwrap()
            .iter()
            .all(|b| b["id"] != "root-1")),
        "a printed-not-read-back item is not a backup"
    );
}

/// P-W3 (spec W-32, RW-7: the two kinds and no format version change): the kinds are
/// `0x0011` and `0x0012`, a save replaces them in place and keeps every other record, and the
/// format version stays 0.
#[test]
fn moh_p_records_roundtrip_0011_0012() {
    assert_eq!(KIND_BACKUP_STATUS, 0x0011);
    assert_eq!(KIND_WALLET_STATE, 0x0012);
    assert_eq!(format::VERSION, 0, "no format version change");
    let rec = |kind, data: &[u8]| Record {
        kind,
        tier: 2,
        data: data.to_vec(),
    };
    let dir = Dir::new("roundtrip");
    let path = dir.path().join("p.refugium");
    let svc = services();
    let first = vec![
        rec(KIND_CREATE_DRAFT, b"draft"),
        rec(KIND_BACKUP_STATUS, br#"{"schema":1,"a":1}"#),
        rec(KIND_WALLET_STATE, br#"{"schema":1,"b":1}"#),
        Record {
            kind: 0x7fff,
            tier: 3,
            data: vec![7; 5],
        },
    ];
    let mut f = OpenFile::create(&svc, &path, Password::new("pw"), 1, first).unwrap();
    let id = f.body().items[0].id;
    f.save(
        id,
        &[
            rec(KIND_CREATE_DRAFT, b"draft2"),
            rec(KIND_BACKUP_STATUS, br#"{"schema":1,"a":2}"#),
            rec(KIND_WALLET_STATE, br#"{"schema":1,"b":2}"#),
        ],
    )
    .unwrap();
    f.close();
    let f = OpenFile::open(&svc, &path, Password::new("pw")).unwrap();
    let kinds: Vec<(u16, Vec<u8>)> = f.body().items[0]
        .records
        .iter()
        .map(|r| (r.kind, r.data.clone()))
        .collect();
    assert_eq!(
        kinds,
        vec![
            (KIND_CREATE_DRAFT, b"draft2".to_vec()),
            (KIND_BACKUP_STATUS, br#"{"schema":1,"a":2}"#.to_vec()),
            (KIND_WALLET_STATE, br#"{"schema":1,"b":2}"#.to_vec()),
            (0x7fff, vec![7; 5]),
        ],
        "each of the two kinds is replaced in place, never doubled; the unknown kind is kept"
    );
}

/// P-W5 (spec RW-7, 5.3 and the code 1 text): A8 writes the `0x0012` record of a created
/// wallet: its birth from the approval's chain reference (the tip's height and the UTC date of
/// its median time; a typed tip gives this computer's UTC date), `fixed` false, no scan, no
/// dates.
#[test]
fn moh_p_a8_writes_wallet_state_record() {
    // A node's tip: the date of its median time, whatever this computer's clock says.
    let node_tip = Tip {
        blocks: 301_234,
        mediantime: 1_790_985_704,
    };
    let (m, _, _) = accepted(NOW + 5 * 86_400, node_tip, false);
    let v = json_of(m.wallet_state_record().expect("A8 wrote the 0x0012 record"));
    assert_eq!(v["schema"], 1);
    assert_eq!(v["birth"]["chain"], "signet");
    assert_eq!(v["birth"]["height"], 301_234);
    assert_eq!(
        v["birth"]["date"], "2026-10-03",
        "the date of the tip's median time"
    );
    assert_eq!(v["birth"]["name"], "Ann and Ben");
    assert_eq!(
        v["birth"]["fixed"], false,
        "a created wallet has no confirmed transaction"
    );
    assert_eq!(v["seats"], json!([]));
    // A typed tip: this computer's UTC date, not the date of the typed time.
    let typed = Tip {
        blocks: 301_234,
        mediantime: 1_700_000_000,
    };
    let (m, _, _) = accepted(NOW + 5 * 86_400, typed, true);
    let v = json_of(m.wallet_state_record().expect("A8 wrote the 0x0012 record"));
    assert_eq!(v["birth"]["height"], 301_234);
    assert_eq!(
        v["birth"]["date"], "2026-10-08",
        "this computer's UTC date at A8"
    );
    // The wallet's file keeps it.
    let (_, records) = items::setup_records(&m).expect("a minted setup");
    let held: Vec<&Record> = records
        .iter()
        .filter(|r| r.kind == KIND_WALLET_STATE)
        .collect();
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].data, m.wallet_state_record().unwrap());
}

/// R-37 (spec A10 "Marks" and "More kits"): a mark and its date, a cleared mark, an added
/// public-only kit and a moved copy are kept in the `0x0011` record the file holds; a mark
/// changes no kit status (E17, E18); a copy is in one kit only.
#[test]
fn moh_a10_marks_and_added_kits_saved() {
    use refugium_view::create::a10::{KitsStatus, Mark};
    let tip = Tip {
        blocks: 200_000,
        mediantime: NOW - 600,
    };
    let (mut m, _, letters) = accepted(NOW + 86_400, tip, false);
    let seed_copy = format!("seed-{}/1", letters[0].to_ascii_lowercase());
    let before = m.kits_status().expect("A8 wrote the record");
    let kit = before
        .rows()
        .into_iter()
        .find(|k| k.copies.iter().any(|c| c.id == seed_copy))
        .expect("a kit holds seed B's copy");
    assert!(m.kit_set_public(&kit.id, "made and checked"));
    let checked = m.kits_status().unwrap().any_checked();
    assert!(checked);
    // A mark on a copy and on a kit, dated with this computer's UTC date.
    assert!(m.copy_mark(&seed_copy, Some(Mark::Destroyed)));
    assert!(m.kit_mark(&kit.id, Some(Mark::Stolen)));
    let rows = m.kits_status().unwrap().rows();
    let row = rows.iter().find(|k| k.id == kit.id).unwrap();
    assert_eq!(row.mark, Some((Mark::Stolen, "2026-10-04".to_owned())));
    let copy = row.copies.iter().find(|c| c.id == seed_copy).unwrap();
    assert_eq!(copy.mark, Some((Mark::Destroyed, "2026-10-04".to_owned())));
    assert_eq!(
        Mark::Destroyed.line("2026-10-04"),
        "Marked securely destroyed on 2026-10-04."
    );
    assert_eq!(
        m.kits_status().unwrap().any_checked(),
        checked,
        "a mark changes no check"
    );
    // Clear a mark: both fields go.
    assert!(m.copy_mark(&seed_copy, None));
    let v: Value = serde_json::from_slice(m.backup_status_record().unwrap()).unwrap();
    let c = v["backups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|b| b["copies"].as_array().unwrap())
        .find(|c| c["id"] == seed_copy.as_str())
        .unwrap();
    assert_eq!((&c["mark"], &c["marked"]), (&Value::Null, &Value::Null));
    // Add a public-only kit, then another holding the copy: the copy leaves its first kit.
    let public = m.add_kit("Third party", &[]).expect("a public-only kit");
    let moved = m
        .add_kit("Safe", std::slice::from_ref(&seed_copy))
        .expect("a kit with a copy");
    let after = m.kits_status().unwrap();
    let holders: Vec<&str> = after
        .rows()
        .iter()
        .filter(|k| k.copies.iter().any(|c| c.id == seed_copy))
        .map(|k| k.id.as_str())
        .map(str::to_owned)
        .collect::<Vec<_>>()
        .iter()
        .map(|_| "x")
        .collect();
    assert_eq!(holders.len(), 1, "a copy is in at most one kit");
    let rows = after.rows();
    assert!(
        rows.iter()
            .find(|k| k.id == moved)
            .unwrap()
            .copies
            .iter()
            .any(|c| c.id == seed_copy)
    );
    assert!(
        rows.iter()
            .find(|k| k.id == public)
            .unwrap()
            .copies
            .is_empty()
    );
    assert_eq!(
        rows.iter().find(|k| k.id == public).unwrap().text,
        "Third party: its wallet restore page only."
    );
    // A title with a "/" still names one file in the folder the dialog shows.
    let mut slash = m.clone();
    let id = slash.add_kit("Bank box 1/2", &[]).expect("a kit");
    let name = slash.k1_file_name(&id).unwrap();
    assert!(!name.contains(['/', '\\']), "{name}");
    assert!(name.starts_with("Bank box 1"), "{name}");
    // The file keeps all of it across a close and a reopen.
    let dir = Dir::new("a10");
    let path = dir.path().join("a10.refugium");
    let svc = services();
    let (_, records) = items::setup_records(&m).expect("a minted setup");
    let mut f = OpenFile::create(&svc, &path, Password::new("pw"), 1, records).unwrap();
    f.close();
    let f = OpenFile::open(&svc, &path, Password::new("pw")).unwrap();
    let held = f.body().items[0]
        .records
        .iter()
        .find(|r| r.kind == KIND_BACKUP_STATUS)
        .expect("the record is in the file");
    assert_eq!(KitsStatus::from_bytes(&held.data), Some(after));
}

fn labels(p: &refugium_view::create::k1::Page) -> Vec<String> {
    p.codes.iter().map(|c| c.heading()).collect()
}

/// R-47: the codes in order, numbered 1 to N, each seat check equal to the Mint's `--seat-check`.
#[test]
fn moh_page_numbers_every_code() {
    let (m, _packet, _l) = accepted(
        1_700_000_000,
        Tip {
            blocks: 301_234,
            mediantime: 1_700_000_000,
        },
        false,
    );
    let kit = m.kits_rows()[0].id.clone();
    let page = m.k1_page(&kit).unwrap();
    assert_eq!(
        labels(&page),
        [
            "Code 1 of 8: Wallet birth",
            "Code 2 of 8: Wallet card, part 1 of 1",
            "Code 3 of 8: Seat check B",
            "Code 4 of 8: Seat check C",
            "Code 5 of 8: Key plate B, part 1 of 2",
            "Code 6 of 8: Key plate B, part 2 of 2",
            "Code 7 of 8: Key plate C, part 1 of 2",
            "Code 8 of 8: Key plate C, part 2 of 2",
        ]
    );
    let src = m.finish_source().unwrap();
    let want = refugium_view::create::finish::seat_checks(&src.stdout, &src.set_id);
    for (label, seat) in [("Seat check B", 0), ("Seat check C", 1)] {
        let code = page.codes.iter().find(|c| c.label == label).unwrap();
        let v = want
            .iter()
            .find(|v| v.contains(&format!(":@{seat}=sc:")))
            .unwrap();
        assert_eq!(&code.text, v, "{label}");
    }
    assert!(
        page.codes[0]
            .text
            .starts_with("wallet birth: signet 301234 ")
    );
    // The HTML lists the same headings in the same order.
    let html = page.html(&|_| None);
    let mut at = 0;
    for h in labels(&page) {
        let i = html[at..]
            .find(&h)
            .unwrap_or_else(|| panic!("{h} in order"));
        at += i + h.len();
    }
}

/// MOH item 8 (SPEC D5): for an approval whose policy has the line `preset owner-heir` the
/// result's kit inventory lists seed rows only, with empty plans; the public items are the GUI's.
#[test]
fn moh_inventory_lists_secret_backups_only() {
    let (_m, packet, _l) = accepted(
        1_700_000_000,
        Tip {
            blocks: 301_234,
            mediantime: 1_700_000_000,
        },
        false,
    );
    let inv: Value = serde_json::from_str(packet["core"]["inventory"].as_str().unwrap()).unwrap();
    let items = inv[1].as_array().unwrap();
    assert!(!items.is_empty(), "the seed rows remain");
    for t in items {
        let v = t[2].as_str().unwrap();
        assert!(
            !["mr1", "mk1", "md1"].iter().any(|p| v.starts_with(p)),
            "no public string in the inventory: {v}"
        );
    }
    assert_eq!(inv[2], json!([]), "empty plans");
}

/// FIX_pq_protect_v0_1 W5: the owner-heir wallet with a nearer heir date keeps the owner-heir
/// route: an inventory of secret backups only, and the kits records.
#[test]
fn pqp_w5_a_nearer_heir_date_stays_owner_heir() {
    let tip = Tip {
        blocks: 301_234,
        mediantime: 1_700_000_000,
    };
    let dating = refugium_view::dashboard::format::Dating::Live(mr_codec::eval::Tip {
        height: 301_234,
        time: 1_700_000_000,
    });
    let mut m = owner_heir(1_700_000_000);
    m.answer_start_date(dating, true);
    let (m, packet, _l) = accept(m, tip, false);
    let policy = m.retained_offline_approval().expect("the approval")["policy"]
        .as_str()
        .expect("its policy")
        .to_string();
    assert!(!policy.contains("preset owner-heir"), "{policy}");
    assert!(policy.contains("after(419040)"), "{policy}");
    let inv: Value = serde_json::from_str(packet["core"]["inventory"].as_str().unwrap()).unwrap();
    let items = inv[1].as_array().unwrap();
    assert!(!items.is_empty());
    for t in items {
        let v = t[2].as_str().unwrap();
        assert!(
            !["mr1", "mk1", "md1"].iter().any(|p| v.starts_with(p)),
            "a public string in the inventory: {v}"
        );
    }
    assert!(m.backup_status_record().is_some(), "0x0011");
    assert!(m.wallet_state_record().is_some(), "0x0012");
}

/// R-9: every string on the page equals the accepted result's.
#[test]
fn moh_k1_public_page_strings_equal_result() {
    let (m, _packet, _l) = accepted(
        1_700_000_000,
        Tip {
            blocks: 301_234,
            mediantime: 1_700_000_000,
        },
        false,
    );
    let kit = m.kits_rows()[0].id.clone();
    let page = m.k1_page(&kit).unwrap();
    let src = m.finish_source().unwrap();
    // SPEC D5: the public items are the GUI's, not the result's; they equal `finish_source` only.
    for c in page
        .codes
        .iter()
        .filter(|c| c.label.starts_with("Wallet card"))
    {
        assert!(src.card.contains(&c.text));
    }
    let held = refugium_view::create::finish::held_inputs(&src).unwrap();
    let plates = held.plates.join(" ");
    for c in page
        .codes
        .iter()
        .filter(|c| c.label.starts_with("Key plate"))
    {
        assert!(
            plates
                .split_whitespace()
                .any(|p| p == c.text || p.split_once('=').is_some_and(|(_, v)| v == c.text)),
            "a plate part is the finish source's: {}",
            c.text
        );
    }
    assert_eq!(page.set_id, src.set_id);
    assert_eq!(page.wallet_name, "Ann and Ben");
    // The page's title is the kit's own title (review rw#326 s2 I1: it was compared with itself).
    assert_eq!(Some(page.kit_title.clone()), m.kit_title(&kit));
    assert!(!page.kit_title.is_empty());
    // The HTML carries each string once, escaped, and no script.
    let html = page.html(&|s| Some(format!("<svg data-for=\"{}\"/>", s.len())));
    for c in &page.codes {
        assert!(html.contains(&c.text), "{}", c.label);
    }
    assert!(html.contains("WALLET RESTORE PAGE. Scan this page to restore the wallet. It holds no secret and cannot spend."));
    assert!(!html.contains("<script"));
}

/// R-26: warning lines only for seats whose switch is on in the accepted approval; mr's item
/// lines and seat-check note lines are not copied.
#[test]
fn moh_k1_page_items_and_passphrase_plates() {
    let (mut m, _packet, _l) = accepted(
        1_700_000_000,
        Tip {
            blocks: 301_234,
            mediantime: 1_700_000_000,
        },
        false,
    );
    let kit = m.kits_rows()[0].id.clone();
    let page = m.k1_page(&kit).unwrap();
    assert_eq!(
        page.warnings,
        Vec::<String>::new(),
        "every switch off: no warning line"
    );
    for n in page.notes.iter() {
        assert!(!n.contains("--seat-check"), "{n}");
        assert!(!n.contains("mk1 plates:") && !n.starts_with("card:"), "{n}");
    }
    let html = page.html(&|_| None);
    assert!(!html.contains("mk1 plates:"));
    // A switch on in the accepted approval: that seat's line, and only that seat's.
    m.set_retained_passphrase_for_test(0);
    let page = m.k1_page(&kit).unwrap();
    assert_eq!(
        page.warnings,
        [
            "Seed B has a passphrase. Anyone holding this page and a backup that regrows seed B can test passphrase guesses offline. Use a long passphrase and never store it with the kit."
        ]
    );
    // Every page carries every seat's key plate.
    assert_eq!(
        page.codes
            .iter()
            .filter(|c| c.label.starts_with("Key plate"))
            .count(),
        4
    );
}

/// P-W9: the Show view's paging, and Show makes the page "made".
#[test]
fn moh_p_show_view_paging() {
    let (mut m, _packet, _l) = accepted(
        1_700_000_000,
        Tip {
            blocks: 301_234,
            mediantime: 1_700_000_000,
        },
        false,
    );
    let kit = m.kits_rows()[0].id.clone();
    let mut v = m.k1_show(&kit).unwrap();
    assert_eq!(v.code().unwrap().n, 1);
    let mut seen = 1;
    while v.has_next() {
        assert!(v.advance());
        seen += 1;
        assert_eq!(v.code().unwrap().n, seen);
    }
    assert_eq!(seen, 8);
    assert!(!v.advance(), "no Next after the last code");
    let state = m.kits_rows().into_iter().find(|r| r.id == kit).unwrap();
    assert_eq!(
        state.public, "made",
        "Show sets the page made; closing it changes nothing"
    );
    assert!(!m.kit_set_packed(&kit, false) || state.packable);
}

/// The owner and heir wallet as it stands, with "Keep", with a nearer heir date, and with a wait on the owner's path.
fn pqp_variants() -> Vec<(&'static str, CreateModel)> {
    ["asis", "keep", "date", "wait"]
        .into_iter()
        .map(|v| {
            let mut m = owner_heir(NOW);
            let r = m.refuges()[0];
            let ps = m.paths(r);
            match v {
                "keep" => m.answer_start_date(
                    refugium_view::dashboard::format::Dating::Live(mr_codec::eval::Tip {
                        height: 324_700,
                        time: 1_790_985_400,
                    }),
                    false,
                ),
                "date" => {
                    m.open_editor(ps[1]);
                    m.set_catalog_field(ps[1], "471600").unwrap();
                    m.close_editor();
                }
                "wait" => {
                    m.open_editor(ps[0]);
                    m.set_catalog_field(ps[0], "144").unwrap();
                    m.close_editor();
                }
                _ => {}
            }
            (v, m)
        })
        .collect()
}

/// The far-date answers never enter the approval; an edited heir date is marked in it.
#[test]
fn pqp_w7_the_approval_and_the_answers() {
    for (v, mut m) in pqp_variants() {
        if v == "wait" {
            m.set_locked_tick(m.refuges()[0], true);
        }
        let dir = Dir::new("pqp-w7");
        m.choose_sitting_folder(dir.path().to_path_buf());
        assert!(matches!(
            m.export_plan(&idle_node(), &RealApi),
            ExportOutcome::Written(_)
        ));
        let tip = Tip {
            blocks: 324_700,
            mediantime: NOW - 600,
        };
        let path = m
            .approve_offline_chain(&ChainRef {
                tip,
                node: Some(tip),
                typing_confirmed: false,
            })
            .unwrap();
        let a: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        for key in ["heir_date", "dates_answered"] {
            assert!(a["configuration"].get(key).is_none(), "{v} {key}");
        }
        assert_eq!(a.get("owner_heir").is_some(), v == "date", "{v}");
    }
}

/// A wait on the owner's own path is not the owner and heir sitting.
#[test]
fn pqp_w8_an_owner_wait_leaves_the_owner_heir_route() {
    for (v, m) in pqp_variants() {
        assert_eq!(m.moh_route(), v != "wait", "{v}");
    }
}

/// FIX_pq_protect_v0_1: a second refuge is another wallet, so the policy is not owner-heir with
/// either heir date: no mark, no kits record, and every public item stays in the inventory.
#[test]
fn pqp_w9_a_second_refuge_leaves_the_owner_heir_route() {
    for date in [None, Some("870000")] {
        let mut m = owner_heir(NOW);
        if let Some(d) = date {
            let ps = m.paths(m.refuges()[0]);
            m.open_editor(ps[1]);
            m.set_catalog_field(ps[1], d).unwrap();
            m.close_editor();
        }
        // The second refuge: the owner's key alone, any time.
        let second = m.add_refuge(Band::Everyday).unwrap();
        m.open_picker(second);
        m.picker_tick(m.people()[0], true);
        m.picker_choose(PathKind::Multisig);
        m.picker_add().expect("the path is added");
        let (m, packet) = accept_every_seed(m);
        assert!(!m.moh_route(), "{date:?}");
        assert!(
            m.backup_status_record().is_none(),
            "{date:?}: no kits record"
        );
        let a = m.retained_offline_approval().expect("the approval");
        let mark = if date.is_none() {
            Some(&json!(false))
        } else {
            None
        };
        assert_eq!(a.get("owner_heir"), mark, "{date:?}: {}", a["policy"]);
        let inv: Value =
            serde_json::from_str(packet["core"]["inventory"].as_str().unwrap()).unwrap();
        assert!(
            inv[1]
                .as_array()
                .unwrap()
                .iter()
                .any(|t| t[2].as_str().unwrap().starts_with("mr1")),
            "{date:?}: the public items are in the inventory: {}",
            inv[1]
        );
    }
}

/// The finalizer program refuses an approval that carries the `owner_heir` mark when the
/// mr-sitting that asks does not say it knows the mark, before any seed is made. An approval
/// without the mark runs with either.
#[test]
fn pqp_w10_an_older_mr_sitting_is_refused_before_any_seed() {
    use std::io::Write as _;
    for (v, mut m) in pqp_variants() {
        if v == "wait" {
            m.set_locked_tick(m.refuges()[0], true);
        }
        let dir = Dir::new("pqp-w10");
        m.choose_sitting_folder(dir.path().to_path_buf());
        assert!(matches!(
            m.export_plan(&idle_node(), &RealApi),
            ExportOutcome::Written(_)
        ));
        let tip = Tip {
            blocks: 324_700,
            mediantime: NOW - 600,
        };
        let path = m
            .approve_offline_chain(&ChainRef {
                tip,
                node: Some(tip),
                typing_confirmed: false,
            })
            .unwrap();
        let a: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        for knows in [false, true] {
            let mut request = json!({"approval": a, "handback": null});
            if knows {
                request["owner_heir"] = json!(true);
            }
            let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_mr-finalize-sitting"))
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            child
                .stdin
                .take()
                .unwrap()
                .write_all(request.to_string().as_bytes())
                .unwrap();
            let out = child.wait_with_output().unwrap();
            if v == "date" && !knows {
                assert_eq!(out.status.code(), Some(2), "{v}");
                assert!(
                    String::from_utf8_lossy(&out.stderr).contains("No seed was made."),
                    "{v}"
                );
                assert!(out.stdout.is_empty(), "{v}");
            } else {
                assert_eq!(out.stdout, b"\"ready\"", "{v} {knows}");
            }
        }
    }
}

/// An approval from before the mark, `preset owner-heir` beside a second refuge, keeps the
/// secret-only inventory it was approved with.
#[test]
fn pqp_w11_an_unmarked_second_refuge_approval_keeps_its_route() {
    let mut m = owner_heir(NOW);
    let second = m.add_refuge(Band::Everyday).unwrap();
    m.open_picker(second);
    m.picker_tick(m.people()[0], true);
    m.picker_choose(PathKind::Multisig);
    m.picker_add().expect("the path is added");
    let (m, packet) = accept_every_seed(m);
    let mut a = m.retained_offline_approval().expect("the approval").clone();
    a.as_object_mut().unwrap().remove("owner_heir");
    assert_eq!(
        CreateModel::offline_request(&a, None).unwrap(),
        json!("ready")
    );
    let h = packet["core"]["handback"].as_str().unwrap();
    let core = CreateModel::offline_request(&a, Some(h)).unwrap();
    let inv: Value = serde_json::from_str(core["core"]["inventory"].as_str().unwrap()).unwrap();
    for t in inv[1].as_array().unwrap() {
        let v = t[2].as_str().unwrap();
        assert!(
            !["mr1", "md1", "mk1"].iter().any(|p| v.starts_with(p)),
            "{v}"
        );
    }
}

/// Leaving Start answers the far-date note with "keep"; a close or a New still asks nothing.
#[test]
fn pqp_w12_leaving_start_is_no_input() {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    m.start_toggle_preset("owner-heir").unwrap();
    assert!(!m.has_input());
    m.open_step(2);
    m.answer_start_date(
        refugium_view::dashboard::format::Dating::Live(mr_codec::eval::Tip {
            height: 324_700,
            time: 1_790_985_400,
        }),
        false,
    );
    assert!(!m.has_input());
}

/// An approval written before the `owner_heir` mark is still prepared (FIX section 8).
#[test]
fn pqp_w21_an_unmarked_approval_is_still_prepared() {
    let (_, mut m) = pqp_variants()
        .into_iter()
        .find(|(v, _)| *v == "date")
        .unwrap();
    let dir = Dir::new("pqp-w21");
    m.choose_sitting_folder(dir.path().to_path_buf());
    assert!(matches!(
        m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = Tip {
        blocks: 324_700,
        mediantime: NOW - 600,
    };
    let path = m
        .approve_offline_chain(&ChainRef {
            tip,
            node: Some(tip),
            typing_confirmed: false,
        })
        .unwrap();
    let mut a: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert!(a.as_object_mut().unwrap().remove("owner_heir").is_some());
    CreateModel::offline_request(&a, None).expect("prepared");
}

/// An import keeps the desktop's own far-date answers (FIX W1).
#[test]
fn pqp_w22_an_import_keeps_the_answers() {
    let tip = Tip {
        blocks: 301_234,
        mediantime: 1_700_000_000,
    };
    let dating = refugium_view::dashboard::format::Dating::Live(mr_codec::eval::Tip {
        height: 301_234,
        time: 1_700_000_000,
    });
    let mut m = owner_heir(1_700_000_000);
    m.answer_start_date(dating, false);
    assert_eq!(
        serde_json::from_slice::<Value>(&m.to_draft()).unwrap()["heir_date"],
        "keep"
    );
    let (m, _, _) = accept(m, tip, false);
    assert_eq!(
        serde_json::from_slice::<Value>(&m.to_draft()).unwrap()["heir_date"],
        "keep"
    );
}

/// A path's far-date answer never enters the approval, and an import keeps it.
#[test]
fn pqp_w23_path_answers_stay_on_the_desktop() {
    use refugium_view::create::menu::path::Field;
    let mut m = owner_heir(NOW);
    let second = m.add_refuge(Band::Everyday).unwrap();
    // The owner any time, and the heir far away, so the note shows and Warning E does not.
    for (who, kind) in [(0, PathKind::Multisig), (1, PathKind::SecondaryHeir)] {
        m.open_picker(second);
        m.picker_tick(m.people()[who], true);
        m.picker_choose(kind);
        m.picker_add().expect("the path is added");
    }
    let p = m.paths(second)[1];
    m.set_field(p, Field::NotBefore, "300000");
    m.close_editor();
    assert!(m.path_date_note(p).is_some());
    m.answer_path_date(p, false);
    let answered =
        serde_json::from_slice::<Value>(&m.to_draft()).unwrap()["dates_answered"].clone();
    assert!(answered.is_array(), "{answered}");
    let (m, _) = accept_every_seed(m);
    let a = m.retained_offline_approval().expect("the approval");
    assert!(a["configuration"].get("dates_answered").is_none());
    assert_eq!(
        serde_json::from_slice::<Value>(&m.to_draft()).unwrap()["dates_answered"],
        answered
    );
}

/// With a written approval Start asks nothing: "Use" would change the approved wallet.
#[test]
fn pqp_w13_no_note_after_the_approval() {
    let dating = refugium_view::dashboard::format::Dating::Live(mr_codec::eval::Tip {
        height: 324_700,
        time: 1_790_985_704,
    });
    let mut m = owner_heir(NOW);
    assert!(m.start_date_note(dating).is_some());
    let dir = Dir::new("pqp-w13");
    m.choose_sitting_folder(dir.path().to_path_buf());
    assert!(matches!(
        m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = Tip {
        blocks: 324_700,
        mediantime: NOW - 600,
    };
    m.approve_offline_chain(&ChainRef {
        tip,
        node: Some(tip),
        typing_confirmed: false,
    })
    .unwrap();
    assert!(m.retained_offline_approval().is_some());
    assert_eq!(m.start_date_note(dating), None);
}

/// Without the mark an edited date is not owner-heir for the finalizer either: mr-sitting runs
/// the generic route, so the inventory keeps the public items.
#[test]
fn pqp_w17_an_unmarked_template_is_not_owner_heir_on_the_desktop() {
    let (_, mut m) = pqp_variants()
        .into_iter()
        .find(|(v, _)| *v == "date")
        .unwrap();
    let dir = Dir::new("pqp-w17");
    m.choose_sitting_folder(dir.path().to_path_buf());
    assert!(matches!(
        m.export_plan(&idle_node(), &RealApi),
        ExportOutcome::Written(_)
    ));
    let tip = Tip {
        blocks: 324_700,
        mediantime: NOW - 600,
    };
    let path = m
        .approve_offline_chain(&ChainRef {
            tip,
            node: Some(tip),
            typing_confirmed: false,
        })
        .unwrap();
    let mut a: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    a.as_object_mut().unwrap().remove("owner_heir");
    let h = handback_for(m.exported_plan().unwrap(), &[], false);
    let packet = result(&a, &h, json!([]), &[], "none", "verified");
    let inv: Value = serde_json::from_str(packet["core"]["inventory"].as_str().unwrap()).unwrap();
    assert!(
        inv[1]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t[2].as_str().unwrap().starts_with("mr1")),
        "{}",
        inv[1]
    );
}

/// `m` (minted) saved as a new file `path`; the session keeps the file open.
fn saved_setup(
    svc: &SaveServices,
    path: &Path,
    m: &CreateModel,
) -> refugium_view::saveload::model::SaveSession {
    use refugium_view::saveload::model::{SaveDialog, SaveSession};
    let mut session = SaveSession::new();
    let mut d = SaveDialog::new(svc);
    d.set_path(path.to_str().unwrap());
    d.set_password("pw");
    d.set_again("pw");
    let job = d.press_save_create(svc, m).expect("the checks pass");
    assert!(d.finish(job.run(), &mut session), "{:?}", d.message());
    session
}

/// Open `path` (one finished setup) into fresh models: the Continue question shows.
fn opened_setup(
    svc: &SaveServices,
    path: &Path,
) -> (
    refugium_view::saveload::model::SaveSession,
    CreateModel,
    refugium_view::restore::RestoreModel,
) {
    use refugium_view::restore::RestoreModel;
    use refugium_view::saveload::model::{OpenDialog, SaveSession};
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let mut d = OpenDialog::new(svc);
    d.set_path(path.to_str().unwrap());
    d.set_password("pw");
    let job = d.press_open(svc).expect("the checks pass");
    assert!(
        d.finish_with(job.run(), &mut create, &mut restore, &mut session),
        "{:?}",
        d.message()
    );
    (session, create, restore)
}

/// [`opened_setup`], then "Continue": Create shows the card again.
fn continued(
    svc: &SaveServices,
    path: &Path,
) -> (
    refugium_view::saveload::model::SaveSession,
    CreateModel,
    refugium_view::restore::RestoreModel,
) {
    let (mut session, mut create, restore) = opened_setup(svc, path);
    let job = session.press_continue().expect("Continue starts");
    let done = std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(s, || job.run(&RealApi))
            .unwrap()
            .join()
            .unwrap()
    });
    session.finish_continue(done, &mut create);
    assert!(create.minted().is_some(), "Continue shows the card");
    (session, create, restore)
}

/// The data of the records of `kinds` in the one item of the closed file at `path`.
fn kept(svc: &SaveServices, path: &Path, kinds: &[u16]) -> Vec<Vec<u8>> {
    let mut f = OpenFile::open(svc, path, Password::new("pw")).unwrap();
    assert_eq!(f.body().items.len(), 1);
    let out = f.body().items[0]
        .records
        .iter()
        .filter(|r| kinds.contains(&r.kind))
        .map(|r| r.data.clone())
        .collect();
    f.close();
    out
}

/// Another card typed over an opened wallet's: the screen says how to go back, and the file does
/// have that wallet still, with its birth.
#[test]
fn another_card_over_an_opened_wallet_says_how_to_go_back() {
    let tip = Tip {
        blocks: 200_000,
        mediantime: NOW - 600,
    };
    let (m, _, _) = accepted(NOW, tip, false);
    let svc = services();
    let dir = Dir::new("another-card");
    let path = dir.path().join("w.dat");
    saved_setup(&svc, &path, &m).close();
    let whole = [format::KIND_CARD_TEXT, format::KIND_WALLET_STATE];
    let before = kept(&svc, &path, &whole);
    assert_eq!(before.len(), 2);

    let (mut session, create, mut restore) = opened_setup(&svc, &path);
    assert!(session.open_in_restore(&mut restore));
    let name = restore
        .wallet_state()
        .and_then(|w| w.birth.as_ref())
        .expect("the file holds the wallet's birth")
        .name
        .clone();
    assert_eq!(session.another_card_line(&restore), None);
    let card = restore.card_field().text().to_owned();
    // A slip of the hand: one character more; then the card as it was, and all of it is back.
    restore.edit_card(&format!("{card}q"));
    let line = format!("Another card: open the file again to go back to {name}.");
    assert_eq!(session.another_card_line(&restore), Some(line));
    if let Some(job) = session.begin_save_with(&create, &restore) {
        session.finish_save(job.run());
    }
    restore.edit_card(&card);
    assert_eq!(session.another_card_line(&restore), None);
    assert!(restore.wallet_state().is_some());
    if let Some(job) = session.begin_save_with(&create, &restore) {
        session.finish_save(job.run());
    }
    session.close();
    assert_eq!(kept(&svc, &path, &whole), before, "the file has it still");
    let (mut session, _, mut restore) = opened_setup(&svc, &path);
    assert!(session.open_in_restore(&mut restore));
    assert_eq!(session.another_card_line(&restore), None);
    assert!(restore.wallet_state().is_some());
}

/// The plates and seat checks typed in Restore stay in the file when a kit is marked in Create.
#[test]
fn a_kit_mark_keeps_the_plates_and_seat_checks() {
    use refugium_view::create::a10::Mark;
    let tip = Tip {
        blocks: 200_000,
        mediantime: NOW - 600,
    };
    let (m, _, _) = accepted(NOW, tip, false);
    let svc = services();
    let dir = Dir::new("mark-keeps-plates");
    let path = dir.path().join("w.dat");
    saved_setup(&svc, &path, &m).close();

    // Open in Restore: a plate and a seat check are typed and saved into the item.
    let (mut session, create, mut restore) = opened_setup(&svc, &path);
    assert!(session.open_in_restore(&mut restore));
    if restore.plates().is_empty() {
        restore.add_plate();
    }
    if restore.seat_checks().is_empty() {
        restore.add_seat_check();
    }
    restore.edit_plate(0, "@0=mk1 a plate the holder typed");
    restore.edit_seat_check(0, "@0=sc:c0f3-5a95-fdc4-ec4b-442a-5ae6-1848-91e8");
    let job = session
        .begin_save_with(&create, &restore)
        .expect("the plate is due");
    session.finish_save(job.run());
    assert!(!session.save_failed());
    session.close();
    let typed = kept(&svc, &path, &[format::KIND_PLATE, format::KIND_SEAT_CHECK]);
    assert_eq!(typed.len(), 2, "both are in the file");

    // Later: Continue, then a kit is marked stolen.
    let (mut session, mut create, restore) = continued(&svc, &path);
    let kit = create.kits_rows()[0].id.clone();
    assert!(create.kit_mark(&kit, Some(Mark::Stolen)));
    let job = session
        .begin_save_with(&create, &restore)
        .expect("the mark is due");
    session.finish_save(job.run());
    assert!(!session.save_failed());
    session.close();
    let after = kept(&svc, &path, &[format::KIND_PLATE, format::KIND_SEAT_CHECK]);
    assert_eq!(
        after.len(),
        typed.len(),
        "the mark's save took the plate and the seat check out of the file"
    );
    assert_eq!(after, typed);
}

/// An answer in the Open walk is saved with the wallet, and Continue resumes the walk there.
#[test]
fn a_walk_answer_is_saved_with_the_wallet() {
    use refugium_view::restore::RestoreModel;
    let tip = Tip {
        blocks: 200_000,
        mediantime: NOW - 600,
    };
    let (mut m, _, _) = accepted(NOW, tip, false);
    let svc = services();
    let dir = Dir::new("walk-saved");
    let path = dir.path().join("w.dat");
    let mut session = saved_setup(&svc, &path, &m);
    let none = RestoreModel::new();
    assert!(!session.is_due_with(&m, &none), "nothing is due");
    let first = m.walk().expect("the result starts the walk").screen();
    m.walk_mut().unwrap().skip();
    assert_ne!(
        m.walk().unwrap().screen(),
        first,
        "the answer moved the walk"
    );
    assert_eq!(
        session.new_file_needed(&m, &none),
        None,
        "a walk answer is told to be a new Refugium"
    );
    let job = session
        .begin_save_with(&m, &none)
        .expect("the answer is due");
    session.finish_save(job.run());
    assert!(!session.save_failed());
    session.close();
    let (input, record) = m.walk_bytes().unwrap();
    assert_eq!(
        kept(
            &svc,
            &path,
            &[format::KIND_WALK_INPUT, format::KIND_WALK_RECORD]
        ),
        [input, record]
    );
    let (mut session, again, _) = continued(&svc, &path);
    assert_eq!(again.walk().unwrap().screen(), m.walk().unwrap().screen());
    session.close();
}

/// A kit marked stolen after a walk answer is saved into the same file.
#[test]
fn a_kit_mark_after_a_walk_answer_is_saved() {
    use refugium_view::create::a10::Mark;
    use refugium_view::restore::RestoreModel;
    let tip = Tip {
        blocks: 200_000,
        mediantime: NOW - 600,
    };
    let (mut m, _, _) = accepted(NOW, tip, false);
    let svc = services();
    let dir = Dir::new("mark-after-walk");
    let path = dir.path().join("w.dat");
    let mut session = saved_setup(&svc, &path, &m);
    m.walk_mut().unwrap().skip();
    let kit = m.kits_rows()[0].id.clone();
    assert!(m.kit_mark(&kit, Some(Mark::Stolen)));
    if let Some(job) = session.begin_save_with(&m, &RestoreModel::new()) {
        session.finish_save(job.run());
    }
    session.close();
    assert_eq!(
        kept(&svc, &path, &[KIND_BACKUP_STATUS]),
        [m.backup_status_record().unwrap().to_vec()],
        "the mark is not in the file"
    );
}

/// A node connecting while the walk shows is no new Refugium either.
#[test]
fn a_connected_node_is_no_new_refugium() {
    use refugium_view::restore::RestoreModel;
    let tip = Tip {
        blocks: 200_000,
        mediantime: NOW - 600,
    };
    let (mut m, _, _) = accepted(NOW, tip, false);
    let svc = services();
    let dir = Dir::new("walk-connected");
    let path = dir.path().join("w.dat");
    let mut session = saved_setup(&svc, &path, &m);
    let was = m.walk().unwrap().input().connected;
    m.walk_mut().unwrap().set_connected(!was);
    assert_eq!(session.new_file_needed(&m, &RestoreModel::new()), None);
    session.close();
}

/// Every answer of the Open walk, every kit mark, plate and seat check stays through save, close
/// and open again, in any order: a small model of what the person did against the file.
#[test]
fn deep_read_random_order_of_answers_marks_and_plates_stays() {
    use refugium_view::create::a10::Mark;
    use refugium_view::restore::RestoreModel;
    let tip = Tip {
        blocks: 200_000,
        mediantime: NOW - 600,
    };
    let svc = services();
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut pick = move |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % n
    };
    let in_file = |path: &Path, plates: &[String], checks: &[String], what: &str| {
        for (kind, typed) in [
            (format::KIND_PLATE, plates),
            (format::KIND_SEAT_CHECK, checks),
        ] {
            let held = kept(&svc, path, &[kind]);
            assert_eq!(held.len(), typed.len(), "{what}: kind {kind}");
            for t in typed {
                assert!(held.iter().any(|h| h == t.as_bytes()), "{what}: {t}");
            }
        }
    };
    let (mut answers, mut marks, mut typed_in, mut opens) = (0, 0, 0, 0);
    for round in 0..8 {
        let (mut create, _, _) = accepted(NOW, tip, false);
        let dir = Dir::new(&format!("random-order-{round}"));
        let path = dir.path().join("w.dat");
        let mut session = saved_setup(&svc, &path, &create);
        let mut restore = RestoreModel::new();
        // What the person typed on Restore, by row.
        let (mut plates, mut checks) = (Vec::<String>::new(), Vec::<String>::new());
        for step in 0..14 {
            let what = format!("round {round}, step {step}");
            match pick(5) {
                0 | 1 => {
                    let walk = create.walk_mut().expect("the walk");
                    if pick(2) == 0 {
                        walk.skip();
                    } else {
                        walk.done();
                    }
                    answers += 1;
                }
                2 => {
                    let rows = create.kits_rows();
                    let row = usize::try_from(pick(rows.len() as u64)).unwrap();
                    let mark = [None, Some(Mark::Stolen), Some(Mark::Destroyed)]
                        [usize::try_from(pick(3)).unwrap()];
                    create.kit_mark(&rows[row].id.clone(), mark);
                    marks += 1;
                }
                // A plate or a seat check typed on Restore, from the file.
                3 => {
                    if let Some(job) = session.begin_save_with(&create, &restore) {
                        session.finish_save(job.run());
                    }
                    session.close();
                    let (mut s, c, mut r) = opened_setup(&svc, &path);
                    assert!(s.open_in_restore(&mut r), "{what}");
                    if pick(2) == 0 {
                        let i = plates.len();
                        while r.plates().len() <= i {
                            r.add_plate();
                        }
                        plates.push(format!("@{i}=mk1 plate typed at {step}"));
                        r.edit_plate(i, &plates[i]);
                    } else {
                        let i = checks.len();
                        while r.seat_checks().len() <= i {
                            r.add_seat_check();
                        }
                        checks.push(format!(
                            "@{i}=sc:c0f3-5a95-fdc4-ec4b-442a-5ae6-1848-{step:04x}"
                        ));
                        r.edit_seat_check(i, &checks[i]);
                    }
                    let job = s.begin_save_with(&c, &r).expect("it is due");
                    s.finish_save(job.run());
                    assert!(!s.save_failed(), "{what}");
                    s.close();
                    in_file(&path, &plates, &checks, &what);
                    (session, create, restore) = continued(&svc, &path);
                    typed_in += 1;
                }
                _ => {
                    if let Some(job) = session.begin_save_with(&create, &restore) {
                        session.finish_save(job.run());
                        assert!(!session.save_failed(), "{what}");
                    }
                    let walk = create.walk_bytes();
                    let screen = create.walk().map(|w| w.screen());
                    let kits = create.backup_status_record().map(|r| r.to_vec());
                    session.close();
                    in_file(&path, &plates, &checks, &what);
                    (session, create, restore) = continued(&svc, &path);
                    assert_eq!(create.walk_bytes(), walk, "{what}");
                    assert_eq!(create.walk().map(|w| w.screen()), screen, "{what}");
                    assert_eq!(
                        create.backup_status_record().map(|r| r.to_vec()),
                        kits,
                        "{what}"
                    );
                    opens += 1;
                }
            }
        }
        session.close();
    }
    assert!(
        answers > 20 && marks > 10 && typed_in > 10 && opens > 10,
        "{answers} {marks} {typed_in} {opens}"
    );
}
