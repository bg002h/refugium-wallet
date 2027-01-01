//! 4.7: what the save file keeps.

use super::super::record::{MOST_COINS, read as read_record, write};
use super::*;

static GO: AtomicBool = AtomicBool::new(false);

fn item(n: u8) -> ItemKey {
    (format!("/x/{n}.refugium").into(), [n; 16])
}

/// Opened from item `n`, whose record is `held`.
fn open(w: &LocalWallet, texts: &[String], n: u8, held: Option<&[u8]>) {
    let texts = watch(texts);
    w.load(&GO, Some(item(n)), NAME, &texts, "one", held)
        .unwrap();
}

fn some_coins(tip: u64) -> (Vec<String>, Node, LocalWallet) {
    let c = chains(0..2);
    let events = vec![
        receive(Some(30), 1, 5_000, &c[0], 0),
        spend(Some(40), 9, 1, &c[0], 0),
        receive(Some(50), 2, 6_000, &c[1], 3),
    ];
    let node = Node::new(tip, events);
    let w = ready(&c, 10, &node);
    (c, node, w)
}

fn edited(bytes: &[u8], edit: &dyn Fn(&mut Value)) -> Vec<u8> {
    let mut v: Value = serde_json::from_slice(bytes).unwrap();
    edit(&mut v);
    v.to_string().into_bytes()
}

#[test]
fn nt_record_round_trip() {
    let (c, _, w) = some_coins(400);
    let state = w.state().unwrap();
    let bytes = w.due(None).unwrap();
    let kept = read_record(&bytes, NAME).unwrap();
    assert_eq!(kept, state.kept());
    assert_eq!(write(&kept, NAME), bytes);
    let id = |n: u64| txid(n).to_string();
    let hash = |h: u64| format!("{h:064x}");
    let time = |h: u64| 1_790_985_704 - 600 * (400 - h);
    let whole = json!({
        "v": 1, "wallet": NAME, "chain": "signet", "inputs": "one",
        "chains": [chain_id(&c[0]), chain_id(&c[1])], "high": [0, 3], "from": 10,
        "complete": true, "owed": true, "again": false, "behind": null,
        "top": [400, hash(400)], "base": [209, hash(209)],
        "coins": [
            [id(1), 0, 5_000, 0, 0, 30, time(30), null, [id(9), 40]],
            [id(2), 0, 6_000, 1, 3, 50, time(50), false, null],
        ],
    });
    let got: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(got, whole);
    // With chains that are behind, and with nothing read yet.
    let mut some = kept.clone();
    some.behind = Some(Behind {
        next: 20,
        chains: vec![1],
    });
    assert_eq!(read_record(&write(&some, NAME), NAME), Some(some));
    let mut none = kept.clone();
    (none.top, none.base, none.complete) = (None, None, false);
    none.coins.clear();
    assert_eq!(read_record(&write(&none, NAME), NAME), Some(none));
    // Each reason to drop it.
    assert!(read_record(&bytes, "watch-00000000").is_none());
    assert!(read_record(b"x", NAME).is_none());
    type Change<'a> = &'a dyn Fn(&mut Value);
    let drops: [(&str, Change<'_>); 26] = [
        ("version", &|v| v["v"] = json!(2)),
        ("a field more", &|v| v["x"] = json!(2)),
        ("a field less", &|v| {
            v.as_object_mut().unwrap().remove("again");
        }),
        ("chain", &|v| v["chain"] = json!("main")),
        ("equal chains", &|v| v["chains"][1] = v["chains"][0].clone()),
        ("high, length", &|v| v["high"] = json!([0])),
        ("high, 1000", &|v| v["high"][1] = json!(1_000)),
        ("high, null", &|v| v["high"][1] = Value::Null),
        ("from 0", &|v| v["from"] = json!(0)),
        ("the same coin twice", &|v| {
            v["coins"][1][0] = v["coins"][0][0].clone();
        }),
        ("coin, no id", &|v| v["coins"][0][0] = json!("x")),
        ("coin, amount", &|v| {
            v["coins"][0][2] = json!(2_100_000_000_000_001u64);
        }),
        ("coin, chain", &|v| v["coins"][1][3] = json!(2)),
        ("coin, index", &|v| v["coins"][1][4] = json!(4)),
        ("coin, below from", &|v| v["coins"][0][5] = json!(9)),
        ("coin, above top", &|v| v["coins"][1][5] = json!(401)),
        ("spent, no id", &|v| v["coins"][0][8][0] = json!("x")),
        ("spent too early", &|v| v["coins"][0][8][1] = json!(29)),
        ("spent too late", &|v| v["coins"][0][8][1] = json!(401)),
        ("top below from", &|v| {
            v["top"][0] = json!(9);
            v["base"] = Value::Null;
            v["coins"] = json!([]);
        }),
        ("base at top", &|v| v["base"][0] = json!(400)),
        ("behind, next low", &|v| v["behind"] = json!([9, [1]])),
        ("behind, next high", &|v| v["behind"] = json!([401, [1]])),
        ("behind, chain", &|v| v["behind"] = json!([20, [2]])),
        ("behind, none", &|v| v["behind"] = json!([20, []])),
        ("no top", &|v| v["top"] = Value::Null),
    ];
    for (why, edit) in drops {
        assert!(read_record(&edited(&bytes, edit), NAME).is_none(), "{why}");
        // It is then as if there were none.
        assert_eq!(w.due(Some(&edited(&bytes, edit))), Some(bytes.clone()));
    }
}

#[test]
fn nt_record_due() {
    let (c, node, w) = some_coins(400);
    let held = w.due(None).unwrap();
    assert_eq!(w.due(Some(&held)), None);
    // Nothing read, nothing to write.
    assert_eq!(loaded(&c, 1).due(None), None);
    let moved = |w: &LocalWallet, tip| {
        node.change(|n| n.tip = tip);
        read(w, &node).unwrap();
        w.due(Some(&held)).is_some()
    };
    assert!(!moved(&w, 543));
    assert!(moved(&w, 544));
    // Any other change is due at once.
    let changes: [fn(&mut State); 9] = [
        |s| s.inputs = "two".into(),
        |s| s.chains.truncate(1),
        |s| s.chains[0].high = Some(1),
        |s| s.from = 11,
        |s| s.owed = false,
        |s| s.again = true,
        |s| s.complete = false,
        |s| {
            s.behind = Some(Behind {
                next: 20,
                chains: vec![1],
            });
        },
        |s| {
            s.coins.pop_last();
        },
    ];
    for change in changes {
        let (_, _, w) = some_coins(400);
        w.update(NAME, change);
        assert!(w.due(Some(&held)).is_some());
    }
}

/// Up to 2,000 payments are kept. With more, an older record stays, unless a payment is missing
/// there: then the next opening must read all again.
#[test]
fn nt_record_too_many() {
    let (c, _, w) = some_coins(400);
    let old = w.due(None).unwrap();
    let fill = |count: usize, height: u64| {
        w.update(NAME, |s| {
            s.chains[0].high = Some(0);
            s.coins.retain(|_, c| c.height < 60);
            let one = s.coins.values().last().unwrap().clone();
            for n in s.coins.len()..count {
                let coin = Coin {
                    chain: 0,
                    index: 0,
                    height,
                    spent: None,
                    ..one.clone()
                };
                s.coins.insert((txid(1_000 + n as u64), 0), coin);
            }
        });
        w.state().unwrap().coins.len()
    };
    assert_eq!(fill(MOST_COINS, 400), 2_000);
    assert!(!w.too_many());
    assert!(read_record(&w.due(Some(&old)).unwrap(), NAME).is_some());
    w.update(NAME, |s| s.top.as_mut().unwrap().height = 401);
    assert_eq!(fill(MOST_COINS + 1, 401), 2_001);
    assert!(w.too_many());
    assert_eq!(w.due(None), None);
    assert_eq!(w.due(Some(&old)), None);
    // One of them is in a block that the old record says it has read.
    assert_eq!(fill(MOST_COINS + 1, 400), 2_001);
    let start = w.due(Some(&old)).unwrap();
    let kept = read_record(&start, NAME).unwrap();
    assert!(kept.coins.is_empty() && kept.top.is_none() && !kept.complete && kept.again);
    assert_eq!((kept.from, &kept.high[..]), (10, &[None, None][..]));
    assert_eq!(w.due(Some(&start)), None);
    // Opened again, it is read from the start with every script.
    let w = LocalWallet::default();
    open(&w, &c, 1, Some(&start));
    let s = w.state().unwrap();
    assert!(!s.complete && s.again && s.from == 10 && s.needed(0) == FULL);
}

/// The record of the opened file wins over what another file left in memory.
#[test]
fn nt_opened_file_wins() {
    let (c, node, a) = some_coins(400);
    let held = a.due(None).unwrap();
    let late = |item_of_b: Option<u8>| {
        let b = loaded(&c, 45);
        read(&b, &node).unwrap();
        b.update(NAME, |s| s.item = item_of_b.map(item));
        assert_eq!(coins(&b), BTreeSet::from([(2, 50, false)]));
        b
    };
    let both = BTreeSet::from([(1, 30, true), (2, 50, false)]);
    for b in [Some(2), None] {
        let w = late(b);
        open(&w, &c, 1, Some(&held));
        let s = w.state().unwrap();
        assert_eq!(
            (s.from, s.item.clone(), s.checked),
            (10, Some(item(1)), false)
        );
        assert_eq!(coins(&w), both);
        assert_eq!(w.due(Some(&held)), None);
        // It goes on from there with the scripts that are needed.
        let before = node.asked().len();
        read(&w, &node).unwrap();
        assert_eq!(node.asked()[before..], [(None, 101 + 104, true)]);
    }
    // Another file without a record: a new reading. Unsaved work goes on in its new file.
    let w = late(Some(2));
    open(&w, &c, 1, None);
    assert!(w.state().unwrap().top.is_none());
    let w = late(None);
    open(&w, &c, 1, None);
    assert_eq!(top(&w), Some(400));
    // The same file again, closed and opened in this run: what is in memory goes on.
    open(&w, &c, 1, Some(&held));
    assert_eq!(w.state().unwrap().from, 45);
    // Unsaved work that was cleared leaves nothing.
    let w = late(None);
    w.clear_unsaved();
    open(&w, &c, 1, None);
    assert_eq!(w.state().unwrap().from, 1);
    // A saved file's state is not unsaved work.
    let w = late(Some(1));
    w.clear_unsaved();
    assert_eq!(top(&w), Some(400));
}

/// What the rows on failed batches, new chains and far indexes say of the record.
#[test]
fn nt_record_after_each_batch() {
    let c = chains(0..2);
    let events = vec![
        receive(Some(10), 1, 5_000, &c[0], 5),
        receive(Some(5_300), 2, 6_000, &c[0], 300),
    ];
    let node = Node::new(5_330, events);
    let w = ready(&c[..1], 1, &node);
    // A failed batch: the record is that of the batch before.
    node.change(|n| n.tip = 5_331);
    let held = w.due(None).unwrap();
    node.sc
        .fail(Method::GetDescriptorActivity, Failure::NoReply);
    read(&w, &node).unwrap_err();
    assert_eq!(w.due(None), Some(held.clone()));
    // The far coin is only in the mempool when the file is closed. It is found after an opening.
    node.change(|n| {
        n.events[1] = receive(None, 2, 6_000, &c[0], 300);
        *n = n.clone().fork(5_300, 0xab);
    });
    read(&w, &node).unwrap();
    let held = w.due(Some(&held)).unwrap();
    let w = LocalWallet::default();
    open(&w, &c[..1], 1, Some(&held));
    node.change(|n| n.events[1] = receive(Some(5_332), 2, 6_000, &c[0], 300));
    node.change(|n| n.tip = 5_332);
    read(&w, &node).unwrap();
    assert_eq!(
        coins(&w),
        BTreeSet::from([(1, 10, false), (2, 5_332, false)])
    );
    // A longer list: the record has it, and what the new chain still needs.
    let held = w.due(None).unwrap();
    let w = LocalWallet::default();
    open(&w, &c, 1, Some(&held));
    let next = 5_333 - 4_320;
    let behind = Behind {
        next,
        chains: vec![1],
    };
    assert_eq!(w.state().unwrap().behind, Some(behind.clone()));
    let bytes = w.due(Some(&held)).unwrap();
    let kept = read_record(&bytes, NAME).unwrap();
    assert_eq!((kept.chains.len(), kept.behind), (2, Some(behind)));
}
