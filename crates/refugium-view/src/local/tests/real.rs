//! The row of SPEC_no_trace 6.3 that needs what is private here: on a real Bitcoin Core, on regtest,
//! `LocalCore` beside a watch wallet of Core's own that the test makes. `#[ignore]`d: run by
//! `scripts/regtest.sh <core-bin-dir>`.
use std::process::{Child, Command, Stdio};

use miniscript::bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use refugium_node::http::HttpCore;
use refugium_node::node::{Network as Net, NodeValues};

use super::super::core::LocalCore;
use super::*;

const FOREIGN: &str = "bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080";

pub(super) struct Real {
    bin: String,
    dir: String,
    port: u16,
    child: Child,
}
impl Drop for Real {
    fn drop(&mut self) {
        let _ = self.try_cli("", &["stop"]);
        let _ = self.child.wait();
    }
}
impl Real {
    /// `None` without `RW_BITCOIN_BIN`, which `RW_REQUIRE_BITCOIND=1` does not allow.
    pub(super) fn start() -> Option<Self> {
        let Ok(bin) = std::env::var("RW_BITCOIN_BIN") else {
            assert!(std::env::var("RW_REQUIRE_BITCOIND").as_deref() != Ok("1"));
            return None;
        };
        let name = format!("nt-real-{}", std::process::id());
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/tmp")
            .join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let dir = dir.canonicalize().unwrap().display().to_string();
        let free = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = free.local_addr().unwrap().port();
        drop(free);
        let child = Command::new(format!("{bin}/bitcoind"))
            .args([
                "-regtest",
                "-server",
                "-listen=0",
                "-networkactive=0",
                "-fallbackfee=0.0001",
            ])
            .arg(format!("-datadir={dir}"))
            .arg(format!("-rpcport={port}"))
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let r = Self {
            bin,
            dir,
            port,
            child,
        };
        r.cli("", &["-rpcwait", "-rpcwaittimeout=60", "getblockcount"]);
        Some(r)
    }
    pub(super) fn try_cli(&self, w: &str, args: &[&str]) -> Result<String, String> {
        let mut c = Command::new(format!("{}/bitcoin-cli", self.bin));
        c.args([
            "-regtest",
            &format!("-datadir={}", self.dir),
            &format!("-rpcport={}", self.port),
        ]);
        if !w.is_empty() {
            c.arg(format!("-rpcwallet={w}"));
        }
        let o = c.args(args).output().unwrap();
        if o.status.success() {
            Ok(String::from_utf8(o.stdout).unwrap().trim().to_owned())
        } else {
            Err(String::from_utf8_lossy(&o.stderr).into_owned())
        }
    }
    pub(super) fn cli(&self, w: &str, args: &[&str]) -> String {
        self.try_cli(w, args)
            .unwrap_or_else(|e| panic!("{w} {args:?}: {e}"))
    }
    pub(super) fn json(&self, w: &str, args: &[&str]) -> Value {
        serde_json::from_str(&self.cli(w, args)).unwrap()
    }
    pub(super) fn core(&self) -> Box<dyn Core + Send> {
        let mut c = HttpCore::new(&NodeValues {
            port: self.port,
            cookie_file: format!("{}/regtest/.cookie", self.dir).into(),
            connect_cookie: None,
        });
        c.read_cookie().unwrap();
        Box::new(c)
    }
    pub(super) fn mine(&self, n: u32, to: &str) {
        self.cli("", &["generatetoaddress", &n.to_string(), to]);
    }
    pub(super) fn import(&self, w: &str, texts: &[String], private: bool) {
        let p = if private { "false" } else { "true" };
        self.cli("", &["createwallet", w, p, "true"]);
        let all: Vec<Value> = texts
            .iter()
            .map(|t| {
                let sum = self.json("", &["getdescriptorinfo", t])["checksum"].clone();
                json!({"desc": format!("{t}#{}", sum.as_str().unwrap()), "timestamp": 0, "range": [0, 999]})
            })
            .collect();
        let r = self.json(w, &["importdescriptors", &json!(all).to_string()]);
        assert!(
            r.as_array().unwrap().iter().all(|x| x["success"] == true),
            "{r}"
        );
    }
}

/// (public, private) text of key `n`, branch `b`.
pub(super) fn pair(n: u32, b: u32) -> (String, String) {
    let secp = Secp256k1::new();
    let m = Xpriv::new_master(miniscript::bitcoin::NetworkKind::Test, &[7; 32]).unwrap();
    let path: DerivationPath = format!("m/84h/{n}h").parse().unwrap();
    let k = m.derive_priv(&secp, &path).unwrap();
    let o = format!("[{}/84h/{n}h]", m.fingerprint(&secp));
    (
        format!("{o}{}/{b}/*", Xpub::from_priv(&secp, &k)),
        format!("{o}{k}/{b}/*"),
    )
}

fn forms(k: &dyn Fn(u32) -> String) -> Vec<String> {
    let t3 = format!("thresh(2,pk({}),s:pk({}),s:pk({}))", k(0), k(1), k(2));
    let t5 = format!(
        "thresh(3,pk({}),s:pk({}),s:pk({}),s:pk({}),s:pk({}))",
        k(0),
        k(1),
        k(2),
        k(3),
        k(4)
    );
    let h = "01".repeat(32);
    vec![
        format!("wsh(or_d(pk({}),and_v(v:pkh({}),older(10))))", k(0), k(1)),
        format!("wsh(or_d({t3},and_v(v:pkh({}),after(100))))", k(3)),
        format!(
            "wsh(or_d({t5},or_i(and_v(v:pkh({}),older(10)),and_v(v:pkh({}),after(100)))))",
            k(5),
            k(6)
        ),
        format!(
            "wsh(or_i(and_v(v:multi(2,{},{}),after(100)),multi(2,{},{},{})))",
            k(0),
            k(1),
            k(2),
            k(3),
            k(4)
        ),
        format!(
            "wsh(andor(multi(2,{},{}),sha256({h}),and_v(v:pkh({}),older(1))))",
            k(0),
            k(1),
            k(2)
        ),
        format!("wsh(thresh(2,pk({}),s:pk({}),sln:older(10)))", k(0), k(1)),
    ]
}

pub(super) fn address(text: &str, i: u32) -> String {
    let d: Descriptor<DescriptorPublicKey> = text.parse().unwrap();
    d.derive_at_index(i)
        .unwrap()
        .address(miniscript::bitcoin::Network::Regtest)
        .unwrap()
        .to_string()
}

pub(super) fn catch(r: &Real, w: &LocalWallet) {
    let mut c = r.core();
    let mut ask = |m: Method, p: Vec<Value>| c.call(None, m, p);
    assert_eq!(same_addresses(&mut ask, w), Ok(true));
    catch_up(&mut ask, w, true, &AtomicBool::new(false), &mut |_| {}).unwrap();
}

/// The replies compared as the spec says.
fn compare(r: &Real, w: &LocalWallet, real: &str, texts: &[String], count: bool, when: &str) {
    // Core's wallet learns of a payment a moment after the node does.
    r.cli("", &["syncwithvalidationinterfacequeue"]);
    let mut c = LocalCore::new(r.core(), w.clone());
    let mut ours = |m: Method, p: Vec<Value>| -> Value {
        serde_json::from_str(
            c.call(Some(NAME), m, p)
                .unwrap_or_else(|e| panic!("{when} {m:?} {e:?}"))
                .get(),
        )
        .unwrap()
    };
    for least in ["0", "1"] {
        let pick = |v: Value| -> BTreeSet<String> {
            v.as_array()
                .unwrap()
                .iter()
                .map(|o| {
                    // Each side writes the descriptor its own way: its script is the same.
                    let d: Descriptor<miniscript::DefiniteDescriptorKey> =
                        o["desc"].as_str().unwrap().parse().unwrap();
                    format!(
                        "{} {} {} {} {} {}",
                        o["txid"],
                        o["vout"],
                        o["amount"],
                        o["confirmations"],
                        o["scriptPubKey"],
                        d.script_pubkey().to_hex_string()
                    )
                })
                .collect()
        };
        let a = pick(ours(
            Method::ListUnspent,
            vec![json!(least.parse::<u64>().unwrap())],
        ));
        let b = pick(r.json(real, &["listunspent", least]));
        // not words: Test fixture or assertion, never displayed in the wallet.
        assert_eq!(a, b, "{when}: listunspent {least}");
    }
    let f = |v: &Value, k: &str| (v["mine"][k].as_f64().unwrap() * 1e8).round() as u64;
    let (a, b) = (
        ours(Method::GetBalances, vec![]),
        r.json(real, &["getbalances"]),
    );
    assert_eq!(
        f(&a, "trusted") + f(&a, "untrusted_pending"),
        f(&b, "trusted") + f(&b, "untrusted_pending"),
        "{when}"
    );
    assert_eq!(f(&a, "immature"), f(&b, "immature"), "{when}");
    let (a, b) = (
        ours(Method::ListSinceBlock, vec![]),
        r.json(real, &["listsinceblock"]),
    );
    let low = |v: &Value| {
        v["transactions"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|t| t["blockheight"].as_u64())
            .min()
    };
    let sending =
        |v: &Value| {
            v["transactions"].as_array().unwrap().iter().any(|t| {
                t["category"] == "send" && t["confirmations"] == 0 && t["abandoned"] != true
            })
        };
    assert_eq!((low(&a), sending(&a)), (low(&b), sending(&b)), "{when}");
    let ids: BTreeSet<String> = a["transactions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["category"] == "receive")
        .map(|t| t["txid"].as_str().unwrap().to_owned())
        .collect();
    for id in &ids {
        let (a, b) = (
            ours(Method::GetTransaction, vec![json!(id)]),
            r.json(real, &["gettransaction", id]),
        );
        assert_eq!(a["blocktime"], b["blocktime"], "{when} {id}");
        assert_eq!(
            a.get("fee").is_some(),
            b.get("fee").is_some(),
            "{when} {id}"
        );
    }
    for text in texts {
        for i in 0..4 {
            let to = address(text, i);
            let a = ours(Method::GetReceivedByAddress, vec![json!(to), json!(0)]);
            let b = r
                .try_cli(real, &["getreceivedbyaddress", &to, "0"])
                .unwrap_or("0".into());
            assert_eq!(
                a.as_f64() == Some(0.0),
                b.parse::<f64>() == Ok(0.0),
                // not words: Test fixture or assertion, never displayed in the wallet.
                "{when} {i} {to} ours {a} core {b}"
            );
        }
    }
    for (to, mine) in [(address(&texts[0], 0), true), (FOREIGN.to_owned(), false)] {
        let a = ours(Method::GetAddressInfo, vec![json!(to)]);
        let b = r.json(real, &["getaddressinfo", &to]);
        assert_eq!((&a["ismine"], &b["ismine"]), (&json!(mine), &json!(mine)));
    }
    if count {
        let a = ours(Method::GetWalletInfo, vec![])["txcount"].clone();
        assert_eq!(a, r.json(real, &["getwalletinfo"])["txcount"], "{when}");
    }
}

/// For each of the six `wsh` forms: every answer of 4.4 as Core's own watch wallet gives it, from a
/// deposit in the mempool to a reorg; every payment of 4.5 as `walletcreatefundedpsbt` makes it; and
/// one payment signed by the form's keys, accepted and mined.
#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_nt_parity() {
    let Some(r) = Real::start() else {
        return;
    };
    assert!(Net::regtest().bind_session());
    let version = r.json("", &["getnetworkinfo"])["version"].as_u64().unwrap();
    r.cli("", &["createwallet", "miner"]);
    let miner = r.cli("miner", &["getnewaddress"]);
    r.mine(110, &miner);
    if version >= 310_100 {
        random_sends(&r, &miner, version);
    }
    for n in 0..6 {
        let (kp, ks) = (
            |b| move |i| pair(10 * n + i, b).0,
            |b| move |i| pair(10 * n + i, b).1,
        );
        let at = n as usize;
        let texts = [forms(&kp(0))[at].clone(), forms(&kp(1))[at].clone()];
        let secret = [forms(&ks(0))[at].clone(), forms(&ks(1))[at].clone()];
        let (real, signer) = (format!("real{n}"), format!("signer{n}"));
        r.import(&real, &texts, false);
        let summed = texts.clone().map(|t| {
            let d: Descriptor<DescriptorPublicKey> = t.parse().unwrap();
            d.to_string()
        });
        let w = loaded(&summed, 1);
        catch(&r, &w);
        let see =
            |when: &str, count| compare(&r, &w, &real, &texts, count, &format!("form {n}, {when}"));
        let pay = |i: u32, amount: &str| {
            r.cli("miner", &["sendtoaddress", &address(&texts[0], i), amount])
        };
        pay(0, "0.01");
        see("deposit in the mempool", true);
        r.mine(1, &miner);
        see("confirmed", true);
        pay(0, "0.02");
        pay(1, "0.0300001");
        r.mine(1, &miner);
        see("second to the same address", true);

        // The transaction against Core's own.
        let coins: Vec<Value> = r.json(&real, &["listunspent"]).as_array().unwrap().clone();
        assert_eq!(coins.len(), 3);
        let sats = |o: &Value| (o["amount"].as_f64().unwrap() * 1e8).round() as u64;
        let mut signed = None;
        for count in [1, 3] {
            let used = &coins[..count];
            let sum: u64 = used.iter().map(sats).sum();
            let inputs: Vec<Value> = used
                .iter()
                .map(|o| {
                    let mut i = json!({"txid": o["txid"], "vout": o["vout"]});
                    if n == 4 {
                        // This form is signed on its `older(1)` way: the other needs a preimage.
                        i["sequence"] = json!(1);
                    }
                    i
                })
                .collect();
            let change = address(&texts[1], 0);
            for (to, amount, change) in [
                (FOREIGN.to_owned(), 500_000, Some(&change)),
                (FOREIGN.to_owned(), sum, None),
                (address(&texts[0], 40), sum, None),
                (address(&texts[1], 5), sum, None),
            ] {
                let mut options =
                    json!({"add_inputs": false, "fee_rate": "100.000", "replaceable": true});
                match change {
                    Some(c) => options["changeAddress"] = json!(c),
                    None => options["subtractFeeFromOutputs"] = json!([0]),
                }
                let p = json!({"inputs": inputs, "outputs": [{&to: crate::send::amounts::amount_string(amount)}],
                    "locktime": 0, "options": options, "bip32derivs": true});
                let mut c = LocalCore::new(r.core(), w.clone());
                let ours = c
                    .call_named(
                        Some(NAME),
                        Method::WalletCreateFundedPsbt,
                        p.as_object().unwrap().clone(),
                    )
                    .unwrap();
                let ours: Value = serde_json::from_str(ours.get()).unwrap();
                let mut args = vec!["-named".to_owned(), "walletcreatefundedpsbt".to_owned()];
                for (k, v) in p.as_object().unwrap() {
                    args.push(format!("{k}={v}"));
                }
                if version >= 320_000 {
                    args.push("psbt_version=0".into());
                }
                let args: Vec<&str> = args.iter().map(String::as_str).collect();
                let core = r.json(&real, &args);
                assert_eq!(
                    ours["fee"], core["fee"],
                    "form {n}, {count} inputs, to {to}"
                );
                let read = |v: &Value| {
                    let d = r.json("", &["decodepsbt", v["psbt"].as_str().unwrap()]);
                    let outs = d["tx"]["vout"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .zip(d["outputs"].as_array().unwrap())
                        .map(|(o, x)| format!("{} {} {x}", o["value"], o["scriptPubKey"]["hex"]))
                        .collect::<BTreeSet<_>>();
                    (
                        d["tx"]["vin"].clone(),
                        d["tx"]["version"].clone(),
                        d["tx"]["locktime"].clone(),
                        outs,
                        d["inputs"].clone(),
                    )
                };
                assert_eq!(
                    read(&ours),
                    read(&core),
                    "form {n}, {count} inputs, to {to}"
                );
                if count == 1 && change.is_some() {
                    signed = Some(ours["psbt"].as_str().unwrap().to_owned());
                }
            }
        }
        // Signed by Core with the private keys, sent, and watched.
        r.import(&signer, &secret, true);
        let p = r.json(&signer, &["walletprocesspsbt", &signed.unwrap()]);
        let f = r.json("", &["finalizepsbt", p["psbt"].as_str().unwrap()]);
        assert_eq!(f["complete"], true, "form {n}: {f}");
        r.cli("", &["sendrawtransaction", f["hex"].as_str().unwrap()]);
        see("payment with change in the mempool", true);
        r.mine(1, &miner);
        see("payment confirmed", true);
        r.mine(1, &address(&texts[0], 5));
        see("coinbase, depth 1", true);
        r.mine(99, &miner);
        see("coinbase, depth 100", true);
        r.mine(1, &miner);
        see("coinbase, depth 101", true);
        pay(2, "0.005");
        r.mine(1, &miner);
        see("before the reorg", true);
        let height: u64 = r.cli("", &["getblockcount"]).parse().unwrap();
        let hash = r.cli("", &["getblockhash", &height.to_string()]);
        r.cli("", &["invalidateblock", &hash]);
        let other = r.cli("miner", &["getnewaddress"]);
        r.mine(2, &other);
        see("after the reorg", false);
        // From the start again: the same.
        let again = loaded(&summed, 1);
        catch(&r, &again);
        let (a, b) = (again.state().unwrap(), w.state().unwrap());
        let open = |s: &State| {
            s.coins
                .iter()
                .map(|(k, c)| (*k, c.sats, c.height, c.time, c.spent))
                .collect::<Vec<_>>()
        };
        assert_eq!(open(&a), open(&b));
        for i in 0..3 {
            assert_eq!(
                a.chains.get(i).map(|c| c.high),
                b.chains.get(i).map(|c| c.high)
            );
        }
    }
}

/// Compare the local builder with the node's wallet using exactly the same named
/// inputs. Only the test owns a watch wallet. Compare the full transaction after
/// sorting the outputs (including duplicate outputs), preserving input order.
fn random_sends(r: &Real, miner: &str, version: u64) {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let mut seed = 0x2026_1231u64;
    let mut draw = |max: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % max
    };
    let decode = |v: &Value| {
        let p = Psbt::deserialize(&STANDARD.decode(v["psbt"].as_str().unwrap()).unwrap()).unwrap();
        assert_eq!(p.version, 0);
        let mut tx = p.unsigned_tx;
        tx.output.sort();
        tx
    };
    for tap in [false, true] {
        let name = if tap { "comparetr" } else { "comparewsh" };
        let texts = [0, 1].map(|b| {
            let a = pair(991, b).0;
            let h = pair(992, b).0;
            if tap {
                format!("tr({a},and_v(v:pk({h}),older(10)))")
            } else {
                format!("wsh(or_d(pk({a}),and_v(v:pkh({h}),older(10))))")
            }
        });
        r.import(name, &texts, false);
        let change = address(&texts[1], 0);
        let summed = texts.clone().map(|text| {
            text.parse::<Descriptor<DescriptorPublicKey>>()
                .unwrap()
                .to_string()
        });
        let wallet = loaded(&summed, 1);
        for i in 0..4 {
            r.cli(
                "miner",
                &["sendtoaddress", &address(&texts[0], i), "0.01000000"],
            );
        }
        r.mine(11, miner);
        catch(r, &wallet);
        r.cli("", &["syncwithvalidationinterfacequeue"]);
        let coins = r.json(name, &["listunspent"]);
        assert_eq!(coins.as_array().unwrap().len(), 4);
        let mut local = LocalCore::new(r.core(), wallet);
        let mut built = 0;
        for case in 0..120 {
            let count = 1 + draw(4) as usize;
            let sum = count as u64 * 1_000_000;
            let seq = if case % 2 == 0 { 10u32 } else { 0xffff_fffd };
            let inputs: Vec<_> = (0..count)
                .map(|i| {
                    let mut input =
                        json!({"txid":coins[i]["txid"],"vout":coins[i]["vout"],"sequence":seq});
                    // A supplied Taproot weight must override the key-path estimate.
                    if tap {
                        input["weight"] = json!(332);
                    }
                    input
                })
                .collect();
            let mut options = json!({"add_inputs":false,"replaceable":true,"fee_rate":format!("{}.{:03}",1+draw(60),draw(1000))});
            let amount = match case % 5 {
                0 => {
                    options["subtractFeeFromOutputs"] = json!([0]);
                    sum
                }
                n => {
                    options["changeAddress"] = json!(change);
                    if n == 1 {
                        sum + 1
                    } else {
                        1000 + draw(sum - 100_000)
                    }
                }
            };
            let params = json!({"inputs":inputs,"outputs":[{(FOREIGN):crate::send::amounts::amount_string(amount)}],
                "locktime":if case%3==0 {100} else {0},"options":options,"bip32derivs":true});
            let args = params.as_object().unwrap();
            let ours = local.call_named(Some(NAME), Method::WalletCreateFundedPsbt, args.clone());
            let mut cli = vec!["-named".to_owned(), "walletcreatefundedpsbt".to_owned()];
            cli.extend(args.iter().map(|(k, v)| format!("{k}={v}")));
            if version >= 320_000 {
                cli.push("psbt_version=0".into());
            }
            let theirs = r.try_cli(name, &cli.iter().map(String::as_str).collect::<Vec<_>>());
            let at = format!("{version} {name} case {case}");
            if case % 5 == 1 {
                assert!(
                    matches!(ours,Err(Failure::Rpc{code:-4,ref message}) if message=="Insufficient funds"),
                    "{at} {ours:?}"
                );
                let reason = theirs.unwrap_err();
                assert!(
                    reason.to_lowercase().contains("insufficient funds")
                        || reason.contains("not enough to cover")
                        || reason.contains(
                            "preselected coins total amount does not cover the transaction target"
                        ),
                    "{at} {reason}"
                );
            } else {
                let a: Value = serde_json::from_str(ours.unwrap().get()).unwrap();
                let b: Value = serde_json::from_str(&theirs.unwrap()).unwrap();
                assert_eq!(a["fee"], b["fee"], "{at}");
                assert_eq!(decode(&a), decode(&b), "{at}");
                built += 1;
            }
        }
        assert_eq!(built, 96);
        eprintln!(
            // not words: Test fixture or assertion, never displayed in the wallet.
            "{version} {name}: {built} equal payments, {} equal insufficient-funds refusals",
            120 - built
        );
    }
}
