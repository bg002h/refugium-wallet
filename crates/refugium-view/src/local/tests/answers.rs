//! 4.4: what `LocalCore` answers in a Core wallet's place.

use super::super::core::{LocalCore, refused};
use super::*;

/// One job's Core on `node`, with `w`.
fn job(node: &Node, w: &LocalWallet) -> LocalCore {
    LocalCore::new(Box::new(node.clone()), w.clone())
}

fn on_wallet(core: &mut LocalCore, method: Method, params: Vec<Value>) -> Result<String, Failure> {
    core.call(Some(NAME), method, params)
        .map(|raw| raw.get().to_owned())
}

/// Six coins of one chain at the tip 200: open, spent, spent in the mempool, in the mempool, a
/// block's reward at depth 100 and one at depth 101.
fn six_coins() -> (Vec<String>, Node, LocalWallet) {
    let c = chains(0..1);
    let reward = |height, n, index| match receive(Some(height), n, 1_000, &c[0], index) {
        FakeEvent::Receive {
            height,
            txid,
            vout,
            amount,
            script,
            ..
        } => FakeEvent::Receive {
            height,
            txid,
            vout,
            amount,
            script,
            coinbase: true,
        },
        other => other,
    };
    let events = vec![
        receive(Some(150), 1, 5_000, &c[0], 0),
        receive(Some(110), 2, 6_000, &c[0], 1),
        spend(Some(120), 12, 2, &c[0], 1),
        receive(Some(130), 3, 7_000, &c[0], 2),
        spend(None, 13, 3, &c[0], 2),
        receive(None, 4, 8_000, &c[0], 3),
        reward(101, 5, 4),
        reward(100, 6, 5),
    ];
    let node = Node::new(200, events);
    let w = ready(&c, 1, &node);
    (c, node, w)
}

#[test]
fn nt_answers() {
    let (c, node, w) = six_coins();
    let mut core = job(&node, &w);
    let mut ask = |m, p| on_wallet(&mut core, m, p).unwrap();
    assert_eq!(
        ask(Method::GetWalletInfo, vec![]),
        // The receives 1 to 6, and the spends 12 and 13.
        "{\"walletname\":\"watch-52f7710e\",\"txcount\":8,\"scanning\":false}"
    );
    let line = |n: u64, amount: &str, confirmations: u64, index: u32| {
        let d: Descriptor<DescriptorPublicKey> = c[0].parse().unwrap();
        let desc = d.derive_at_index(index).unwrap();
        format!(
            "{{\"txid\":\"{}\",\"vout\":0,\"amount\":{amount},\"confirmations\":{confirmations},\
             \"scriptPubKey\":\"{:x}\",\"desc\":\"{desc}\",\"parent_descs\":[\"{}\"]}}",
            txid(n),
            script(&c[0], index),
            c[0]
        )
    };
    let confirmed = [line(6, "0.00001000", 101, 5), line(1, "0.00005000", 51, 0)].join(",");
    assert_eq!(ask(Method::ListUnspent, vec![]), format!("[{confirmed}]"));
    assert_eq!(
        ask(Method::ListUnspent, vec![json!(1)]),
        format!("[{confirmed}]")
    );
    assert_eq!(
        ask(Method::ListUnspent, vec![json!(0)]),
        format!("[{confirmed},{}]", line(4, "0.00008000", 0, 3))
    );
    assert_eq!(
        ask(Method::GetBalances, vec![]),
        "{\"mine\":{\"trusted\":0.00006000,\"untrusted_pending\":0.00008000,\"immature\":0.00001000}}"
    );
    let time = |height: u64| 1_790_985_704 - 600 * (200 - height);
    let of = |n: u64| vec![json!(txid(n).to_string())];
    assert_eq!(
        ask(Method::GetTransaction, of(1)),
        format!("{{\"blocktime\":{}}}", time(150))
    );
    assert_eq!(ask(Method::GetTransaction, of(4)), "{}");
    let sent = |n: u64, confirmations: u64, height: Option<u64>| {
        let mut v = json!({"category": "send", "txid": txid(n).to_string(),
            "confirmations": confirmations, "abandoned": false});
        if let Some(h) = height {
            v["blockheight"] = json!(h);
        }
        v
    };
    let got = |n: u64, height: Option<u64>| {
        let mut v = json!({"category": "receive", "txid": txid(n).to_string(),
            "confirmations": height.map_or(0, |h| 201 - h)});
        if let Some(h) = height {
            v["blockheight"] = json!(h);
        }
        v
    };
    let all: Value =
        serde_json::from_str(&ask(Method::ListSinceBlock, vec![json!("x"), json!(1)])).unwrap();
    assert_eq!(
        all,
        json!({"transactions": [
            got(1, Some(150)), got(2, Some(110)), got(3, Some(130)), got(5, Some(101)),
            got(6, Some(100)), got(4, None), sent(12, 81, Some(120)), sent(13, 0, None),
        ]})
    );
    let address = |i: u32| vec![json!(address_of(&c[0], i).unwrap()), json!(0)];
    assert_eq!(ask(Method::GetReceivedByAddress, address(1)), "0.00006000");
    assert_eq!(ask(Method::GetReceivedByAddress, address(3)), "0.00008000");
    assert_eq!(ask(Method::GetReceivedByAddress, address(9)), "0.00000000");
    let own = address_of(&c[0], 9).unwrap();
    assert_eq!(
        ask(Method::GetAddressInfo, vec![json!(own)]),
        format!("{{\"address\":\"{own}\",\"ismine\":true}}")
    );
    let other = address_of(&chain_text(5), 0).unwrap();
    assert_eq!(
        ask(Method::GetAddressInfo, vec![json!(other)]),
        format!("{{\"address\":\"{other}\",\"ismine\":false}}")
    );
    let mut fail = |m, p| on_wallet(&mut core, m, p).unwrap_err();
    assert_eq!(
        fail(Method::GetTransaction, of(12)),
        refused(-5, "Invalid or non-wallet transaction id")
    );
    assert_eq!(
        fail(Method::GetReceivedByAddress, vec![json!(other), json!(0)]),
        refused(-4, "Address not found in wallet")
    );
    // Mainnet's address, and no address.
    for text in ["bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4", "x", ""] {
        assert_eq!(
            fail(Method::GetAddressInfo, vec![json!(text)]),
            refused(-5, "Invalid Bitcoin address")
        );
    }
}

/// A payment that also spends one of our coins has a `fee`.
#[test]
fn nt_answers_own_payment() {
    let c = chains(0..1);
    let events = vec![
        receive(Some(10), 1, 5_000, &c[0], 0),
        spend(Some(20), 2, 1, &c[0], 0),
        receive(Some(20), 2, 4_000, &c[0], 1),
        spend(None, 3, 2, &c[0], 1),
        receive(None, 3, 3_000, &c[0], 2),
    ];
    let node = Node::new(30, events);
    let w = ready(&c, 1, &node);
    let mut core = job(&node, &w);
    let mut ask = |n: u64| {
        let id = vec![json!(txid(n).to_string())];
        on_wallet(&mut core, Method::GetTransaction, id).unwrap()
    };
    let time = 1_790_985_704 - 600 * 10;
    assert_eq!(ask(2), format!("{{\"blocktime\":{time},\"fee\":0}}"));
    assert_eq!(ask(3), "{\"fee\":0}");
}

/// A block comes between the job's own look at the tip and its first call on the wallet: the
/// caller works out each coin's block from the tip it knows.
#[test]
fn nt_answers_at_the_jobs_tip() {
    let c = chains(0..1);
    let node = Node::new(200, vec![receive(Some(150), 1, 5_000, &c[0], 0)]);
    let w = ready(&c, 1, &node);
    let mut core = job(&node, &w);
    let first = core.call(None, Method::GetBlockchainInfo, vec![]).unwrap();
    assert!(first.get().contains("\"blocks\":200"));
    node.change(|n| {
        n.tip = 201;
        n.events.push(receive(Some(201), 2, 6_000, &c[0], 1));
    });
    let all = on_wallet(&mut core, Method::ListUnspent, vec![json!(0)]).unwrap();
    let all: Value = serde_json::from_str(&all).unwrap();
    let seen: Vec<_> = (all.as_array().unwrap().iter())
        .map(|o| o["confirmations"].as_u64().unwrap())
        .collect();
    // 200 + 1 - 51 = 150; the coin of the new block has 1.
    assert_eq!(seen, [51, 1]);
}

#[test]
fn nt_answers_need_reading() {
    let node = Node::new(200, vec![]);
    let info = |w: &LocalWallet| on_wallet(&mut job(&node, w), Method::GetWalletInfo, vec![]);
    let closed = Err(refused(-1, "this Refugium was closed"));
    let early = Err(refused(
        -18,
        "Requested wallet does not exist or is not loaded",
    ));
    assert_eq!(info(&LocalWallet::default()), closed);
    let w = loaded(&chains(0..1), 1);
    assert_eq!(info(&w), early);
    assert_eq!(node.sc.calls(), []);
    // Read, but not checked; checked, but with a chain that is behind.
    read(&w, &node).unwrap();
    let before = node.sc.calls().len();
    assert_eq!(info(&w), early);
    w.update(NAME, |s| {
        s.checked = true;
        s.behind = Some(Behind {
            next: 5,
            chains: vec![0],
        });
    });
    assert_eq!(info(&w), early);
    let mut other = job(&node, &w);
    let r = other.call(Some("watch-00000000"), Method::GetWalletInfo, vec![]);
    assert_eq!(r.map(|_| ()), closed.map(|_| ()));
    assert_eq!(node.sc.calls().len(), before);
}

#[test]
fn nt_first_call_reads_once() {
    let (_, node, w) = six_coins();
    let reads = || {
        let all = node.sc.calls();
        (all.iter())
            .filter(|m| **m == Method::GetDescriptorActivity)
            .count()
    };
    let before = reads();
    let mut core = job(&node, &w);
    for _ in 0..3 {
        on_wallet(&mut core, Method::GetBalances, vec![]).unwrap();
    }
    assert_eq!(reads(), before + 1);
    let mut next = job(&node, &w);
    on_wallet(&mut next, Method::GetBalances, vec![]).unwrap();
    assert_eq!(reads(), before + 2);
}

/// What each stop of the reading says, and that the next call tries again.
#[test]
fn nt_answers_stopped_reading() {
    let c = chains(0..1);
    let node = Node::new(330, vec![receive(Some(50), 1, 5_000, &c[0], 5)]);
    let w = ready(&c, 20, &node);
    let mut core = job(&node, &w);
    let say = |core: &mut LocalCore| on_wallet(core, Method::GetBalances, vec![]).unwrap_err();
    node.before(|count, m, n| {
        if m == Method::GetBlockchainInfo && count % 2 == 0 {
            n.change(|n| n.tip += 1);
        }
    });
    let text = "new blocks came in while they were read; try again";
    assert_eq!(say(&mut core), refused(-1, text));
    node.before(|_, _, _| {});
    node.sc.fail(
        Method::GetDescriptorActivity,
        refused(-32700, "Parse error"),
    );
    let text = "getdescriptoractivity: Parse error";
    assert_eq!(say(&mut core), refused(-32700, text));
    node.sc.reply(Method::GetDescriptorActivity, json!(7));
    let text = "getdescriptoractivity gave an answer Refugium Wallet cannot read";
    assert_eq!(say(&mut core), refused(-1, text));
    node.sc
        .fail(Method::GetDescriptorActivity, Failure::NoReply);
    assert_eq!(say(&mut core), Failure::NoReply);
    let tip = node.chain().tip;
    node.change(|n| n.tip = 40);
    let text = "this node has fewer blocks than this Refugium was last read at, or than its \
                start; wait until it has caught up";
    assert_eq!(say(&mut core), refused(-1, text));
    // The chain changed below both marks: nothing is lost here, and Restore says what to do.
    node.change(|n| {
        n.tip = tip;
        *n = n.clone().fork(30, 0xab);
    });
    let text = "the chain changed too far back; open Restore, step 6, and press Read the chain \
                again";
    assert_eq!(say(&mut core), refused(-1, text));
    assert_eq!(coins(&w), BTreeSet::from([(1, 50, false)]));
    node.change(|n| n.fork = None);
    let balances = on_wallet(&mut core, Method::GetBalances, vec![]).unwrap();
    assert!(balances.contains("\"trusted\":0.00005000"));
    // `gettxout` does not know a new coin as the block had it.
    node.change(|n| {
        n.tip += 1;
        n.events.push(receive(Some(n.tip), 2, 6_000, &c[0], 6));
    });
    node.before(|count, m, n| {
        if m == Method::GetTxOut && count == 1 {
            let out = "{\"value\":1,\"scriptPubKey\":{\"hex\":\"\"},\"coinbase\":false}";
            n.sc.reply_text(Method::GetTxOut, out);
        }
    });
    let text = "gettxout does not agree with the block it is in";
    assert_eq!(say(&mut job(&node, &w)), refused(-1, text));
    // The work ends while the blocks are read.
    node.change(|n| n.tip += 1);
    let me = w.clone();
    node.before(move |_, m, _| {
        if m == Method::GetBlockHeader {
            me.clear_unsaved();
        }
    });
    let text = "this Refugium was closed";
    assert_eq!(say(&mut job(&node, &w)), refused(-1, text));
}

/// Whatever is asked on the wallet, the node is asked nothing on a wallet.
#[test]
fn nt_no_wallet_request() {
    let (c, node, w) = six_coins();
    let mut core = job(&node, &w);
    let address = json!(address_of(&c[0], 0).unwrap());
    for (method, params) in [
        (Method::GetWalletInfo, vec![]),
        (Method::ListUnspent, vec![json!(1)]),
        (Method::GetBalances, vec![]),
        (Method::GetTransaction, vec![json!(txid(1).to_string())]),
        (Method::ListSinceBlock, vec![]),
        (
            Method::GetReceivedByAddress,
            vec![address.clone(), json!(0)],
        ),
        (Method::GetAddressInfo, vec![address]),
    ] {
        assert!(on_wallet(&mut core, method, params).is_ok(), "{method:?}");
    }
    let unknown = refused(-32601, "Refugium Wallet does not answer this");
    let r = on_wallet(&mut core, Method::ValidateAddress, vec![]);
    assert_eq!(r, Err(unknown.clone()));
    let r = core.call_named(Some(NAME), Method::DecodePsbt, Map::new());
    assert_eq!(r.map(|_| ()), Err(unknown));
    // A call without a wallet goes to the node as it is.
    node.sc
        .reply(Method::ValidateAddress, json!({"isvalid": true}));
    assert!(
        core.call(None, Method::ValidateAddress, vec![json!("x")])
            .is_ok()
    );
    assert!(no_wallet(&node));
}

pub(super) fn no_wallet(node: &Node) -> bool {
    node.sc.events().iter().all(|e| match e {
        Event::Call { wallet, .. } | Event::NamedCall { wallet, .. } => wallet.is_none(),
        Event::ReadCookie | Event::CookieCheck => true,
    })
}

/// Receive uses the same exported chains as the local reading. A suggested
/// epoch past that export cannot be pressed, even inside the hand-out limit.
#[test]
fn nt_picker_only_hands_out_loaded_chains() {
    use crate::balance::FirstEpoch::Epoch;
    use crate::epoch::EpochValues;
    use crate::wallet::{PickerRowKind as Row, ReceiveEntry, picker::entry, wallet_descriptor};
    let texts = chains(0..4);
    let mut descriptors = watch(&texts);
    for (i, d) in descriptors.iter_mut().enumerate() {
        let e = i % 2;
        let k = i / 2;
        d.label = format!(
            "member ({e}, 0) [card 0af3092e]: chain 0, change chain 1; @0 any time; @1 from height 912,560; shape {k} (id 41a87051)"
        );
    }
    let epochs = EpochValues {
        blocks: 850_000,
        mediantime: 1_800_000_000,
        d: vec![Epoch(1), Epoch(2)],
        o: vec![Epoch(1); 2],
        limit: vec![Some(2); 2],
        ..Default::default()
    };
    let ReceiveEntry::Pick(p) = entry(
        &[(0, "Savings"), (1, "Family")],
        &descriptors,
        &epochs,
        true,
        &[0, 1],
    ) else {
        panic!("picker expected")
    };
    let node = Node::new(200, vec![]);
    let wallet = ready(&texts, 1, &node);
    let mut core = job(&node, &wallet);
    let mut seen = vec![];
    for row in p.rows {
        if row.kind == Row::NoneSuggested {
            assert!(!row.enabled);
        }
        if !row.enabled || !matches!(row.kind, Row::Suggested | Row::Other) {
            continue;
        }
        let d = wallet_descriptor(&descriptors, row.k, row.e).unwrap();
        let addr = address_of(&d.descriptor, 0).unwrap();
        assert_eq!(
            on_wallet(
                &mut core,
                Method::GetReceivedByAddress,
                vec![json!(addr), json!(0)]
            )
            .unwrap(),
            "0.00000000"
        );
        seen.push((row.k, row.e));
    }
    seen.sort_unstable();
    assert_eq!(seen, [(0, 0), (0, 1), (1, 0), (1, 1)]);
    let absent = address_of(&chain_text(4), 0).unwrap();
    assert_eq!(
        on_wallet(
            &mut core,
            Method::GetReceivedByAddress,
            vec![json!(absent), json!(0)]
        )
        .unwrap_err(),
        refused(-4, "Address not found in wallet")
    );
}
