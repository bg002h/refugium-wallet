//! 4.2 and 4.3: the chains and the reading.

use super::*;

static GO: AtomicBool = AtomicBool::new(false);

#[test]
fn nt_read_batches() {
    let node = Node::new(259, vec![receive(Some(120), 1, 5_000, &chain_text(1), 999)]);
    node.sc.keep_scripts();
    let w = loaded(&chains(0..2), 10);
    let (end, steps) = read_with(&w, &node, true, &GO);
    assert_eq!(end, Ok(()));
    let mut blocks = Vec::new();
    for e in node.sc.events() {
        if let Event::Call { method, params, .. } = e
            && method == Method::GetDescriptorActivity
        {
            let scripts = params[1].as_array().unwrap().clone();
            let raw = |s: &Value| {
                let s = s.as_str().unwrap();
                s.starts_with("raw(0020") && s.ends_with(')') && s.len() == 73
            };
            assert!(scripts.iter().all(raw));
            blocks.push((params[0].as_array().unwrap().len(), scripts.len()));
        }
    }
    // After the reading the mempool needs all 1,000 of chain 1, whose last one is used.
    assert_eq!(blocks, [(100, 2000), (100, 2000), (50, 2000), (0, 2000)]);
    let block = |height| ReadStep::Block { height, tip: 259 };
    assert_eq!(steps, [block(109), block(209), block(259)]);
    let s = w.state().unwrap();
    assert_eq!(top(&w), Some(259));
    assert!(s.complete && s.owed && !s.again);
    assert_eq!(s.base.unwrap().height, 109);
    assert_eq!(coins(&w), BTreeSet::from([(1, 120, false)]));
    let coin = s.coins.values().next().unwrap();
    assert_eq!((coin.chain, coin.index, coin.sats), (1, 999, 5_000));
    assert_eq!(coin.time, 1_790_985_704 - 600 * (259 - 120));
    assert_eq!(coin.coinbase, Some(false));
    assert_eq!(w.first_height(), Some(120));
}

/// More than 5,000 scripts to derive is said first.
#[test]
fn nt_deriving_is_reported() {
    let node = Node::new(20, vec![]);
    let (_, steps) = read_with(&loaded(&chains(0..6), 10), &node, true, &GO);
    let block = ReadStep::Block {
        height: 20,
        tip: 20,
    };
    assert_eq!(steps, [ReadStep::Deriving, block]);
    let (_, steps) = read_with(&loaded(&chains(0..5), 10), &node, true, &GO);
    assert_eq!(steps, [block]);
}

#[test]
fn nt_read_ahead() {
    let c = chains(0..2);
    let fresh = |w: &LocalWallet| {
        // As after an opening: only the scripts that are needed are in memory.
        let mut s = w.state().unwrap();
        for chain in &mut s.chains {
            chain.scripts = Arc::default();
        }
        s.renumber();
        w.put(s);
    };
    for forget in [true, false] {
        let node = Node::new(100, vec![receive(Some(50), 1, 5_000, &c[0], 7)]);
        let w = ready(&c, 1, &node);
        if forget {
            fresh(&w);
        }
        node.change(|n| n.tip = 101);
        let before = node.asked().len();
        read(&w, &node).unwrap();
        let block = |h| Some((h, h));
        assert_eq!(
            node.asked()[before..],
            [(block(101), 208, false), (None, 208, true)]
        );
        // Index 60 in the next block: indexes 108 to 160 are asked for the same block. One at 120
        // is found by that.
        node.change(|n| {
            n.tip = 102;
            n.events.push(receive(Some(102), 2, 6_000, &c[0], 60));
            n.events.push(receive(Some(102), 3, 7_000, &c[0], 120));
        });
        let before = node.asked().len();
        read(&w, &node).unwrap();
        assert_eq!(
            node.asked()[before..],
            [
                (block(102), 208, false),
                (block(102), 53, false),
                (block(102), 60, false),
                (None, 321, true)
            ]
        );
        let all = BTreeSet::from([(1, 50, false), (2, 102, false), (3, 102, false)]);
        assert_eq!(coins(&w), all);
    }
}

#[test]
fn nt_mempool_extends() {
    let c = chains(0..1);
    let node = Node::new(100, vec![]);
    let w = ready(&c, 1, &node);
    node.change(|n| n.events.push(receive(None, 1, 5_000, &c[0], 90)));
    let before = node.asked().len();
    read(&w, &node).unwrap();
    assert_eq!(
        node.asked()[before..],
        [(None, 100, true), (None, 191, true)]
    );
    let s = w.state().unwrap();
    assert_eq!(s.mempool.receives.len(), 1);
    assert_eq!(s.chains[0].high, Some(90));
}

#[test]
fn nt_reorg_base() {
    let c = chains(0..1);
    let events = vec![
        receive(Some(10), 1, 5_000, &c[0], 0),
        receive(Some(320), 2, 6_000, &c[0], 1),
        spend(Some(321), 9, 1, &c[0], 0),
    ];
    let node = Node::new(330, events);
    let w = ready(&c, 1, &node);
    assert_eq!(w.state().unwrap().base.unwrap().height, 200);
    node.change(|n| {
        *n = n.clone().fork(300, 0xab);
        n.tip = 331;
        n.events.truncate(1);
    });
    let before = node.asked().len();
    read(&w, &node).unwrap();
    assert_eq!(node.asked()[before].0, Some((201, 300)));
    assert_eq!(coins(&w), BTreeSet::from([(1, 10, false)]));
    let s = w.state().unwrap();
    assert_eq!((s.top.unwrap().height, s.again), (331, false));
    assert_eq!(s.base.unwrap().height, 200);
}

#[test]
fn nt_reorg_far_index() {
    let c = chains(0..1);
    let events = vec![
        receive(Some(10), 1, 5_000, &c[0], 5),
        receive(Some(300), 2, 6_000, &c[0], 300),
    ];
    let node = Node::new(330, events);
    let w = ready(&c, 1, &node);
    node.change(|n| *n = n.clone().fork(330, 0xab));
    read(&w, &node).unwrap();
    let both = BTreeSet::from([(1, 10, false), (2, 300, false)]);
    assert_eq!(coins(&w), both);
    // In the mempool only, then confirmed.
    node.change(|n| {
        n.events.truncate(1);
        n.events.push(receive(None, 2, 6_000, &c[0], 300));
        *n = n.clone().fork(300, 0xcd);
    });
    read(&w, &node).unwrap();
    assert_eq!(coins(&w), BTreeSet::from([(1, 10, false)]));
    node.change(|n| {
        n.events[1] = receive(Some(331), 2, 6_000, &c[0], 300);
        n.tip = 331;
    });
    read(&w, &node).unwrap();
    assert_eq!(coins(&w), BTreeSet::from([(1, 10, false), (2, 331, false)]));
}

#[test]
fn nt_reorg_start() {
    let c = chains(0..1);
    let node = Node::new(330, vec![receive(Some(50), 1, 5_000, &c[0], 5)]);
    let w = ready(&c, 20, &node);
    node.change(|n| {
        n.events = vec![receive(Some(60), 2, 6_000, &c[0], 700)];
        *n = n.clone().fork(30, 0xab);
    });
    // Outside a Restore run nothing changes.
    assert_eq!(read_with(&w, &node, false, &GO).0, Err(ReadStop::Restart));
    assert_eq!(coins(&w), BTreeSet::from([(1, 50, false)]));
    let before = node.asked().len();
    read(&w, &node).unwrap();
    assert_eq!(node.asked()[before], (Some((20, 119)), 1_000, false));
    assert_eq!(coins(&w), BTreeSet::from([(2, 60, false)]));
    let s = w.state().unwrap();
    assert!(s.again && s.complete && s.owed);
}

#[test]
fn nt_reorg_between_batches() {
    let c = chains(0..1);
    let node = Node::new(1_000, vec![]);
    let new = ready(&c, 900, &node);
    let old = ready(&c, 900, &node);
    // Between the two batches, before block 1101 is asked, the chain forks at 1099: the first
    // hash asked is `top`'s, then the 100 of the first batch.
    let fork = |events: Vec<FakeEvent>| {
        move |count: usize, m: Method, n: &Node| {
            if m == Method::GetBlockHash && count == 102 {
                let events = events.clone();
                n.change(|n| {
                    *n = n.clone().fork(1_099, 0xab);
                    n.events = events;
                });
            }
        }
    };
    node.change(|n| n.tip = 1_101);
    node.before(fork(vec![receive(Some(1_100), 1, 5_000, &c[0], 0)]));
    read(&new, &node).unwrap();
    assert!(node.chain().fork.is_some());
    assert_eq!(coins(&new), BTreeSet::from([(1, 1_100, false)]));
    node.change(|n| {
        n.fork = None;
        n.events = vec![receive(Some(1_100), 1, 5_000, &c[0], 0)];
    });
    node.before(fork(vec![]));
    read(&old, &node).unwrap();
    assert!(node.chain().fork.is_some());
    assert_eq!(coins(&old), BTreeSet::new());
    assert_eq!(top(&old), Some(1_101));
}

#[test]
fn nt_reorg_behind() {
    let c = chains(0..2);
    let old_only = receive(Some(250), 1, 5_000, &c[1], 0);
    let node = Node::new(400, vec![old_only.clone()]);
    let w = ready(&c[..1], 1, &node);
    load(&w, &c, "two").unwrap();
    assert_eq!(w.state().unwrap().behind.unwrap().next, 1);
    // Step 4's third batch is read on another branch, and the first chain is back after it.
    let back = old_only.clone();
    let forked = receive(Some(250), 2, 6_000, &c[1], 1);
    node.before(move |count, m, n| {
        if m == Method::GetDescriptorActivity && count == 3 {
            let events = vec![forked.clone()];
            n.change(|n| {
                *n = n.clone().fork(240, 0xab);
                n.events = events;
            });
        }
        if m == Method::GetBlockchainInfo && n.chain().fork.is_some() {
            n.change(|n| {
                n.fork = None;
                n.events = vec![back.clone()];
            });
        }
    });
    read(&w, &node).unwrap();
    assert_eq!(coins(&w), BTreeSet::from([(1, 250, false)]));
    // Every call of step 4 names the last block too.
    assert!(node.asked().iter().any(|a| a.0 == Some((201, 400))));
}

#[test]
fn nt_item_changes_while_reading() {
    let c = chains(0..1);
    let node = Node::new(300, vec![]);
    let w = loaded(&c, 1);
    let key: ItemKey = ("/x/b.refugium".into(), [2; 16]);
    let (item, me) = (key.clone(), w.clone());
    node.before(move |count, m, _| {
        if m == Method::GetDescriptorActivity && count == 2 {
            me.update(NAME, |s| s.item = Some(item.clone()));
        }
    });
    read(&w, &node).unwrap();
    assert_eq!(w.state().unwrap().item, Some(key));
    assert_eq!(top(&w), Some(300));
    // The state is dropped between two batches: nothing comes back.
    let w = loaded(&c, 1);
    let me = w.clone();
    node.before(move |count, m, _| {
        if m == Method::GetDescriptorActivity && count == 2 {
            me.clear_unsaved();
        }
    });
    assert_eq!(read(&w, &node), Err(ReadStop::Cancelled));
    assert!(w.state().is_none());
}

/// 5b fails at the first try, 5d and 5e fail, and the second of two script parts.
#[test]
fn nt_batch_is_whole() {
    let c = chains(0..1);
    let lost = || Failure::NoReply;
    let events = vec![
        receive(Some(50), 1, 5_000, &c[0], 7),
        receive(Some(101), 2, 6_000, &c[0], 60),
        spend(Some(101), 9, 1, &c[0], 7),
    ];
    for (method, nth) in [
        (Method::GetDescriptorActivity, 1),
        (Method::GetDescriptorActivity, 2),
        (Method::GetBlockHeader, 2),
    ] {
        let node = Node::new(100, events.clone());
        let w = ready(&c, 1, &node);
        node.change(|n| n.tip = 101);
        node.before(move |count, m, n| {
            if m == method && count == nth {
                n.sc.fail(method, lost());
            }
        });
        assert_eq!(read(&w, &node), Err(ReadStop::Ask(method, lost())));
        assert_eq!(
            (coins(&w), top(&w)),
            (BTreeSet::from([(1, 50, false)]), Some(100))
        );
        assert_eq!(w.state().unwrap().chains[0].high, Some(7));
        read(&w, &node).unwrap();
        assert_eq!(coins(&w), BTreeSet::from([(1, 50, true), (2, 101, false)]));
    }
    // The chain forks between the batch's two questions: neither transaction is in the new block.
    let node = Node::new(100, events.clone());
    let w = ready(&c, 1, &node);
    node.change(|n| n.tip = 101);
    node.before(|count, m, n| {
        if m == Method::GetDescriptorActivity && count == 2 {
            n.change(|n| {
                *n = n.clone().fork(101, 0xab);
                n.events.truncate(1);
            });
        }
    });
    read(&w, &node).unwrap();
    assert_eq!(coins(&w), BTreeSet::from([(1, 50, false)]));
    assert_eq!(w.state().unwrap().chains[0].high, Some(7));
}

/// 450 chains with 1,000 made-up scripts each go in three calls.
#[test]
fn nt_many_scripts() {
    let made_up = |chain: usize, i: usize| {
        ScriptBuf::from_bytes(vec![
            chain as u8,
            (chain >> 8) as u8,
            i as u8,
            (i >> 8) as u8,
        ])
    };
    let w = loaded(&chains(0..450), 1);
    let mut s = w.state().unwrap();
    for (n, c) in s.chains.iter_mut().enumerate() {
        c.scripts = Arc::new((0..1_000).map(|i| made_up(n, i)).collect());
    }
    s.renumber();
    w.put(s);
    // One coin in each part, received and spent in the same batch.
    let mut events = Vec::new();
    for (n, chain) in [(1, 0), (2, 250), (3, 449)] {
        let script = format!("{:x}", made_up(chain, 999));
        let (id, by) = (txid(n).to_string(), txid(n + 10).to_string());
        events.push(FakeEvent::Spend {
            height: Some(30),
            txid: by,
            prevout: (id.clone(), 0),
            script: script.clone(),
        });
        events.push(FakeEvent::Receive {
            height: Some(20),
            txid: id,
            vout: 0,
            amount: "0.00005000".into(),
            script,
            coinbase: false,
        });
    }
    let node = Node::new(40, events);
    read(&w, &node).unwrap();
    let blocks = |scripts| (Some((1, 40)), scripts, false);
    assert_eq!(
        node.asked()[..3],
        [blocks(200_000), blocks(200_000), blocks(50_000)]
    );
    let all = BTreeSet::from([(1, 20, true), (2, 20, true), (3, 20, true)]);
    assert_eq!(coins(&w), all);
}

/// A corrected key: the new chain is read from the start, the other one's coins stay.
#[test]
fn nt_corrected_key() {
    let (right, wrong) = (chains(0..2), vec![chain_text(0), chain_text(9)]);
    let events = vec![
        receive(Some(30), 1, 5_000, &right[0], 0),
        receive(Some(40), 2, 6_000, &right[1], 400),
    ];
    let node = Node::new(5_000, events);
    let w = loaded(&wrong, 10);
    read(&w, &node).unwrap();
    assert_eq!(coins(&w), BTreeSet::from([(1, 30, false)]));
    let both = BTreeSet::from([(1, 30, false), (2, 40, false)]);
    for (texts, inputs) in [(&right, "two"), (&wrong, "one"), (&right, "two")] {
        load(&w, texts, inputs).unwrap();
        let s = w.state().unwrap();
        assert!(!s.ready() && !s.checked);
        let behind = Behind {
            next: 10,
            chains: vec![1],
        };
        assert_eq!(s.behind, Some(behind));
        let before = node.asked().len();
        read(&w, &node).unwrap();
        // The new chain's 1,000 scripts only.
        assert_eq!(node.asked()[before], (Some((10, 5_000)), 1_000, false));
        assert!(w.state().unwrap().owed);
    }
    assert_eq!(coins(&w), both);
    // A card of one refuge: every chain was wrong.
    let w = loaded(&[chain_text(9)], 10);
    read(&w, &node).unwrap();
    w.update(NAME, |s| s.owed = false);
    load(&w, &right[1..], "two").unwrap();
    let s = w.state().unwrap();
    assert!(s.again && !s.complete && !s.owed && s.top.is_none() && s.behind.is_none());
    assert_eq!(s.from, 10);
    read(&w, &node).unwrap();
    assert_eq!(coins(&w), BTreeSet::from([(2, 40, false)]));
    // The same before anything was read: the start may still be chosen.
    let w = loaded(&[chain_text(9)], 10);
    load(&w, &right[1..], "two").unwrap();
    assert!(!w.state().unwrap().again);
}

#[test]
fn nt_new_epoch_keeps_coins() {
    let c = chains(0..3);
    let events = vec![
        receive(Some(100), 1, 5_000, &c[0], 0),
        receive(Some(5_900), 2, 6_000, &c[2], 0),
        // Before the 30 days: only "Read the chain again" would find it.
        receive(Some(1_000), 3, 7_000, &c[2], 1),
    ];
    let node = Node::new(6_000, events);
    let w = ready(&c[..1], 1, &node);
    w.update(NAME, |s| s.owed = false);
    load(&w, &c, "one").unwrap();
    let s = w.state().unwrap();
    assert!(s.complete && !s.ready());
    let behind = |next| {
        Some(Behind {
            next,
            chains: vec![1, 2],
        })
    };
    assert_eq!(s.behind, behind(6_001 - 4_320));
    assert_eq!(coins(&w), BTreeSet::from([(1, 100, false)]));
    // Stopped after the first batch, then on from there.
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);
    node.before(move |count, m, _| {
        if m == Method::GetDescriptorActivity && count == 1 {
            flag.store(true, Ordering::SeqCst);
        }
    });
    let before = node.asked().len();
    assert_eq!(
        read_with(&w, &node, true, &stop).0,
        Err(ReadStop::Cancelled)
    );
    assert_eq!(w.state().unwrap().behind, behind(1_781));
    node.change(|n| n.tip = 6_010);
    let (end, steps) = read_with(&w, &node, true, &GO);
    assert_eq!(end, Ok(()));
    let asked = &node.asked()[before..];
    assert_eq!(asked[0], (Some((1_681, 6_000)), 2_000, false));
    assert_eq!(asked[1], (Some((1_781, 6_000)), 2_000, false));
    // Then the new blocks for all: 101 scripts of chain 0, 101 of chain 2, 100 of chain 1.
    assert_eq!(asked[asked.len() - 2], (Some((6_001, 6_010)), 302, false));
    let block = |height| ReadStep::Block { height, tip: 6_010 };
    assert_eq!(
        (steps[0], steps[steps.len() - 1]),
        (block(1_880), block(6_010))
    );
    assert_eq!(
        coins(&w),
        BTreeSet::from([(1, 100, false), (2, 5_900, false)])
    );
    let s = w.state().unwrap();
    assert!(s.owed && s.behind.is_none() && s.kept().chains.len() == 3);
    // A start later than the 30 days counts instead.
    let w = ready(&c[..1], 5_000, &node);
    load(&w, &c, "one").unwrap();
    assert_eq!(w.state().unwrap().behind, behind(5_000));
}

#[test]
fn nt_chain_order_changes() {
    let c = chains(0..3);
    let events = vec![
        receive(Some(10), 1, 5_000, &c[0], 0),
        receive(Some(20), 2, 6_000, &c[2], 4),
        receive(None, 3, 7_000, &c[1], 0),
    ];
    let node = Node::new(100, events);
    let w = ready(&c, 1, &node);
    let turned = [c[2].clone(), c[0].clone(), c[1].clone()];
    let left = [c[2].clone(), c[1].clone()];
    for (texts, coins_left) in [(&turned[..], 2), (&left[..], 1)] {
        load(&w, texts, "one").unwrap();
        let s = w.state().unwrap();
        assert!(!s.checked && s.complete && s.behind.is_none());
        assert!(s.mempool.receives.is_empty());
        assert_eq!(s.coins.len(), coins_left);
        for coin in s.coins.values() {
            let to = &s.chains[coin.chain];
            assert_eq!(to.high, Some(coin.index));
            assert_eq!(coin.sats, if to.text == c[2] { 6_000 } else { 5_000 });
        }
        for (n, chain) in s.chains.iter().enumerate() {
            assert_eq!(s.by_script[&chain.scripts[3]], (n, 3));
        }
        let before = node.asked().len();
        read(&w, &node).unwrap();
        // No block is asked again.
        assert!(node.asked()[before..].iter().all(|a| a.0.is_none()));
        assert_eq!(w.state().unwrap().mempool.receives.len(), 1);
    }
}

#[test]
fn nt_moves_while_reading() {
    let c = chains(0..1);
    let moving = |times: u64| {
        let node = Node::new(100, vec![receive(Some(50), 1, 5_000, &c[0], 0)]);
        let w = ready(&c, 1, &node);
        // A new block comes before each round's last look.
        node.before(move |count, m, n| {
            if m == Method::GetBlockchainInfo && count % 2 == 0 && count as u64 / 2 <= times {
                n.change(|n| n.tip += 1);
            }
        });
        (read(&w, &node), top(&w), coins(&w))
    };
    let one = BTreeSet::from([(1, 50, false)]);
    assert_eq!(moving(2), (Ok(()), Some(102), one.clone()));
    assert_eq!(moving(5), (Err(ReadStop::Moving), Some(104), one));
}

#[test]
fn nt_not_in_main_chain() {
    let c = chains(0..1);
    let gone = |code, text: &str| core::refused(code, text);
    let not_there = || gone(-8, "Block is not in main chain");
    for (method, nth, failure) in [
        (Method::GetDescriptorActivity, 2, not_there()),
        // The mempool's question.
        (Method::GetDescriptorActivity, 3, not_there()),
        (
            Method::GetBlockHash,
            1,
            gone(-8, "Block height out of range"),
        ),
        (Method::GetBlockHash, 201, gone(-5, "Block not found")),
    ] {
        let node = Node::new(200, vec![receive(Some(150), 1, 5_000, &c[0], 0)]);
        let w = loaded(&c, 1);
        node.before(move |count, m, n| {
            if m == method && count == nth {
                n.sc.fail(method, failure.clone());
            }
        });
        assert_eq!(read(&w, &node), Ok(()), "{method:?} {nth}");
        assert_eq!(coins(&w), BTreeSet::from([(1, 150, false)]));
    }
    // A coin that is no longer unspent when step 6 looks: a new round too.
    let node = Node::new(200, vec![receive(Some(150), 1, 5_000, &c[0], 0)]);
    let w = loaded(&c, 1);
    node.before(|count, m, n| {
        if m == Method::GetTxOut && count == 1 {
            n.sc.reply(Method::GetTxOut, Value::Null);
        }
    });
    assert_eq!(read(&w, &node), Ok(()));
    // Another error ends the reading.
    let node = Node::new(200, vec![]);
    node.sc
        .fail(Method::GetBlockHash, gone(-8, "Invalid parameter"));
    let stop = ReadStop::Ask(Method::GetBlockHash, gone(-8, "Invalid parameter"));
    assert_eq!(read(&loaded(&c, 1), &node), Err(stop));
}

#[test]
fn nt_cancel() {
    let c = chains(0..1);
    let node = Node::new(500, vec![]);
    let w = loaded(&c, 1);
    check(&w, &node).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);
    node.before(move |count, m, _| {
        if m == Method::GetDescriptorActivity && count == 2 {
            flag.store(true, Ordering::SeqCst);
        }
    });
    assert_eq!(
        read_with(&w, &node, true, &stop).0,
        Err(ReadStop::Cancelled)
    );
    assert_eq!(top(&w), Some(200));
    assert!(!w.state().unwrap().ready());
    // Neither `load` nor `reset` changes anything when the run was stopped.
    let other = w.load(&stop, None, NAME, &watch(&chains(3..4)), "two", None);
    assert_eq!(other, Err(ReadStop::Cancelled));
    assert_eq!(w.reset(&stop, 7, true), Err(ReadStop::Cancelled));
    assert_eq!(top(&w), Some(200));
    let before = node.asked().len();
    read(&w, &node).unwrap();
    assert_eq!(node.asked()[before].0, Some((201, 300)));
    assert!(w.state().unwrap().ready());
}

#[test]
fn nt_node_behind() {
    let c = chains(0..1);
    let node = Node::new(90, vec![]);
    let w = loaded(&c, 100);
    assert_eq!(read(&w, &node), Err(ReadStop::Behind));
    assert_eq!(node.sc.calls(), []);
    assert_eq!(top(&w), None);
    node.change(|n| {
        n.tip = 500;
        n.events = vec![receive(Some(200), 1, 5_000, &c[0], 0)];
    });
    read(&w, &node).unwrap();
    // A complete state: below its start, and below its lower mark.
    for tip in [90, 355] {
        node.change(|n| n.tip = tip);
        let before = node.sc.calls().len();
        assert_eq!(read(&w, &node), Err(ReadStop::Behind));
        assert_eq!(node.sc.calls().len(), before);
        let s = w.state().unwrap();
        assert!(s.complete && s.base.is_some());
        assert_eq!(coins(&w), BTreeSet::from([(1, 200, false)]));
    }
    node.change(|n| n.tip = 501);
    assert_eq!(read(&w, &node), Ok(()));
}

#[test]
fn nt_coin_differs() {
    let c = chains(0..1);
    let node = Node::new(200, vec![receive(Some(150), 1, 5_000, &c[0], 0)]);
    let script = format!("{:x}", script(&c[0], 0));
    let out = |value: &str, script: &str| {
        format!(
            "{{\"value\":{value},\"scriptPubKey\":{{\"hex\":\"{script}\"}},\"coinbase\":false}}"
        )
    };
    for text in [out("0.00004999", &script), out("0.00005000", "00")] {
        let w = loaded(&c, 1);
        check(&w, &node).unwrap();
        node.before(move |count, m, n| {
            if m == Method::GetTxOut && count == 1 {
                n.sc.reply_text(Method::GetTxOut, &text);
            }
        });
        assert_eq!(read(&w, &node), Err(ReadStop::CoinDiffers));
        assert!(!w.state().unwrap().ready());
    }
    // An answer about a block that was not asked for.
    let w = ready(&c, 1, &node);
    node.change(|n| n.tip = 201);
    let spend = json!({"activity": [{
        "type": "spend", "blockhash": "00", "height": 177, "spend_vin": 0,
        "spend_txid": txid(9).to_string(), "prevout_vout": 0,
        "prevout_txid": txid(1).to_string(), "prevout_spk": {"hex": script},
    }]});
    node.before(move |count, m, n| {
        if m == Method::GetDescriptorActivity && count == 1 {
            n.sc.reply(m, spend.clone());
        }
    });
    let stop = ReadStop::Unreadable(Method::GetDescriptorActivity);
    assert_eq!(read(&w, &node), Err(stop));
    assert_eq!(coins(&w), BTreeSet::from([(1, 150, false)]));
}

#[test]
fn nt_amounts_exact() {
    let c = chains(0..1);
    let mut events = vec![
        receive(Some(10), 1, 0, &c[0], 0),
        receive(Some(11), 2, 0, &c[0], 1),
    ];
    for (e, text) in events.iter_mut().zip(["0.00000001", "20999999.97690000"]) {
        let FakeEvent::Receive { amount, .. } = e else {
            unreachable!()
        };
        text.clone_into(amount);
    }
    let node = Node::new(20, events);
    let w = ready(&c, 1, &node);
    let sats: Vec<u64> = (w.state().unwrap().coins.values())
        .map(|c| c.sats)
        .collect();
    assert_eq!(sats, [1, 2_099_999_997_690_000]);
}

/// What was read cannot be used before Core has worked out the same first addresses.
#[test]
fn nt_same_addresses() {
    let c = chains(0..2);
    let node = Node::new(20, vec![]);
    let w = loaded(&c, 1);
    let other = address_of(&c[1], 1).unwrap();
    node.sc
        .reply(Method::DeriveAddresses, json!([address_of(&c[0], 0)]));
    node.sc.reply(Method::DeriveAddresses, json!([other]));
    assert_eq!(check(&w, &node), Ok(false));
    assert!(!w.state().unwrap().checked);
    assert_eq!(check(&w, &node), Ok(true));
    let asked = node.sc.calls().len();
    // Once in a run is enough.
    assert_eq!(check(&w, &node), Ok(true));
    assert_eq!(node.sc.calls().len(), asked);
    // A text that is no address, and no answer.
    let w = loaded(&c, 1);
    node.sc.reply(Method::DeriveAddresses, json!(7));
    let stop = ReadStop::Unreadable(Method::DeriveAddresses);
    assert_eq!(check(&w, &node), Err(stop));
}

/// A descriptor that cannot be read, or has no index, changes nothing.
#[test]
fn nt_load_refuses() {
    let w = loaded(&chains(0..1), 5);
    for text in [
        "wsh(k0e0)#aaaaaaaa".to_owned(),
        chain_text(0).replace("/*", "/0"),
    ] {
        let stop = Err(ReadStop::Unreadable(Method::DeriveAddresses));
        assert_eq!(load(&w, &[text], "two"), stop);
        assert_eq!(w.state().unwrap().from, 5);
    }
}

/// The inputs' name changes with each list, and with where a value stands.
#[test]
fn nt_inputs_id() {
    let v = |s: &[&str]| s.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let check = |set: Option<&str>| SeatCheckArg {
        set_id: set.map(str::to_owned),
        seat: 1,
        check: "sc:1".into(),
        former: false,
    };
    let all = [
        inputs_id(&v(&["a", "b"]), &v(&["c"]), &[]),
        inputs_id(&v(&["a"]), &v(&["b", "c"]), &[]),
        inputs_id(&v(&["a", "b"]), &v(&["c"]), &[check(None)]),
        inputs_id(&v(&["a", "b"]), &v(&["c"]), &[check(Some("52f7710e"))]),
    ];
    assert_eq!(BTreeSet::from(all.clone()).len(), 4);
    // `export 1`, then the three lists.
    assert_eq!(all[0], hash8("export 1\na\nb\n\nc\n\n"));
    assert_eq!(all[3], hash8("export 1\na\nb\n\nc\n\n52f7710e@1=sc:1"));
}

/// Guard: no log line can name the Refugium.
#[test]
fn nt_no_id_in_debug() {
    let w = loaded(&chains(0..1), 5);
    assert_eq!(format!("{w:?}"), "LocalWallet(..)");
}

/// Each change of what the record holds counts once; a reading without news does not.
#[test]
fn nt_revision() {
    let c = chains(0..1);
    let node = Node::new(400, vec![]);
    let w = ready(&c, 1, &node);
    let before = w.revision();
    read(&w, &node).unwrap();
    load(&w, &c, "one").unwrap();
    assert_eq!(w.revision(), before);
    node.change(|n| n.tip = 401);
    read(&w, &node).unwrap();
    assert!(w.revision() > before);
    let before = w.revision();
    load(&w, &c, "two").unwrap();
    assert!(w.revision() > before);
}
