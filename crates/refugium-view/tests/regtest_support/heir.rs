use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine;
use mr_codec::api::Network as MrNetwork;
use refugium_node::node::SystemClock;
use refugium_view::balance::{BalanceModel, ClockTime, RealAddressApi};
use refugium_view::create::SaveResult;
use refugium_view::dashboard::format::{self, Dating};
use refugium_view::restore::Step5State;
use refugium_view::send::{self, SendModel, SendView};
use regtest_support::cards::{self, Delta};
use regtest_support::*;
use serde_json::{Value, json};

const AT: ClockTime = ClockTime {
    hour: 14,
    minute: 5,
};
const DELTA: u32 = 52_560;
const HEIGHT_AHEAD: u32 = 220;

struct Fx {
    r: Arc<Regtest>,
    s: Session,
    b: BalanceModel,
    funder: String,
    h0: u32,
    /// Pay to of the latest [`Fx::send`].
    to: String,
}

fn unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

impl Fx {
    /// `template` with `{H}` replaced by tip+220.
    fn new(name: &str, template: &str, seats: usize, delta: Delta) -> Option<Fx> {
        Self::with_row(name, template, seats, delta, None)
    }
    fn with_row(
        name: &str,
        template: &str,
        seats: usize,
        delta: Delta,
        row: Option<&'static str>,
    ) -> Option<Fx> {
        Self::try_with_row(name, template, seats, delta, row)
            .unwrap_or_else(|reason| panic!("{template}: {reason:?}"))
    }

    fn try_with_row(
        name: &str,
        template: &str,
        seats: usize,
        delta: Delta,
        row: Option<&'static str>,
    ) -> Result<Option<Fx>, cards::DrawRefusal> {
        let Some(r) = Regtest::start(name) else {
            return Ok(None);
        };
        r.cli(&["createwallet", "funder"]);
        let funder = r.cli(&["-rpcwallet=funder", "getnewaddress"]);
        r.cli(&["generatetoaddress", "101", &funder]);
        let tip = r.cli(&["getblockcount"]).parse::<u32>().unwrap();
        let h0 = tip + HEIGHT_AHEAD;
        let t = template.replace("{H}", &h0.to_string());
        let card =
            cards::mint_with_row(&t, seats, tip, u32::try_from(unix()).unwrap(), delta, row)?;
        let mut id = [0u8; 8];
        for (i, b) in id.iter_mut().enumerate() {
            *b = u8::from_str_radix(&card.set_id[2 * i..2 * i + 2], 16).unwrap();
        }
        let keys: Vec<_> = (0..seats)
            .map(|i| {
                let path: bitcoin::bip32::DerivationPath =
                    format!("m/270028'/1'/{i}'").parse().unwrap();
                Some(
                    cards::seed(i)
                        .xpub_at(&path, mr_codec::api::Network::Signet)
                        .unwrap(),
                )
            })
            .collect();
        let sc = mr_codec::render::seat_checks_of(&id, &keys).unwrap();
        let plates: Vec<&str> = card.plates.iter().map(String::as_str).collect();
        let sc: Vec<String> = sc
            .iter()
            .enumerate()
            .map(|(i, v)| format!("@{i}={}{v}", if v.starts_with("sc:") { "" } else { "sc:" }))
            .collect();
        let scs: Vec<&str> = sc.iter().map(String::as_str).collect();
        let s = first_session_of(
            Session::with_model(&r, watch_support::model(&card.card, &plates, &scs)),
            Step5State::Checked,
        );
        Ok(Some(Fx {
            r,
            s,
            b: BalanceModel::new(),
            funder,
            h0,
            to: String::new(),
        }))
    }
    fn tip(&self) -> u64 {
        self.r.cli(&["getblockcount"]).parse().unwrap()
    }
    fn mine_to(&self, h: u64) {
        let tip = self.tip();
        if tip < h {
            self.r.mine(u32::try_from(h - tip).unwrap());
        }
    }
    fn descs(&self) -> Vec<mr_codec::api::WatchDescriptor> {
        self.s.m.kept(&self.s.node).unwrap().descriptors.clone()
    }
    fn addr(&self, i: usize, n: u64) -> String {
        mr_codec::export::addresses(&self.descs()[i].descriptor, [n, n], MrNetwork::Regtest)
            .unwrap()[0]
            .clone()
    }
    fn fund(&mut self, amount: &str) {
        let a = self.addr(0, 0);
        self.r
            .cli(&["-rpcwallet=funder", "sendtoaddress", &a, amount]);
        self.r.cli(&["generatetoaddress", "1", &self.funder]);
    }
    fn read(&mut self) {
        let until = Instant::now() + Duration::from_secs(60);
        loop {
            let call = self.b.begin_read(&self.s.m, &mut self.s.node).unwrap();
            let mut core = self.s.core(call.values());
            let done = refugium_view::balance::run_read(
                call,
                core.as_mut(),
                &SystemClock,
                &RealAddressApi,
            );
            self.b.finish_read(&mut self.s.node, done, AT);
            let v = self.b.balance(&self.s.m, &self.s.node, Duration::ZERO);
            if v.sums.is_some() {
                return;
            }
            assert!(Instant::now() < until, "{v:?}");
            std::thread::sleep(Duration::from_millis(200));
        }
    }
    fn view(&self, send: &SendModel) -> SendView {
        send.view(&self.b, &self.s.m, &self.s.node, Duration::ZERO)
    }
    fn build(&mut self, send: &mut SendModel) {
        let call = send
            .begin_build(&self.b, &self.s.m, &mut self.s.node)
            .unwrap();
        let mut core = self.s.core(call.values());
        let done = std::thread::scope(|t| {
            std::thread::Builder::new()
                .stack_size(mr_codec::par::STACK_BYTES)
                .spawn_scoped(t, || {
                    send::run_build(call, core.as_mut(), &SystemClock, &RealAddressApi)
                })
                .unwrap()
                .join()
                .unwrap()
        });
        send.finish_build(&mut self.s.node, done);
    }
    /// Send from the From member whose label starts `from`, `amount` (None: everything).
    fn send(&mut self, from: &str, amount: Option<&str>) -> (SendModel, SendView) {
        self.send_as(from, 0, amount)
    }
    /// [`Fx::send`] with the answer at `signer` of "Who will sign?" (0: today's payment).
    fn send_as(
        &mut self,
        from: &str,
        signer: usize,
        amount: Option<&str>,
    ) -> (SendModel, SendView) {
        let mut send = SendModel::new();
        let v = self.view(&send);
        let i = v
            .from
            .iter()
            .position(|f| f.label.starts_with(from))
            .unwrap_or_else(|| panic!("{v:#?}"));
        assert!(send.choose_from(&self.b, &self.s.m, &self.s.node, i));
        if signer > 0 {
            assert!(
                send.choose_signer(&self.b, &self.s.m, &self.s.node, signer),
                "{:?}, tip {}",
                self.view(&send).signers,
                self.tip()
            );
        }
        self.to = self.r.cli(&["-rpcwallet=funder", "getnewaddress"]);
        send.edit_pay_to(&self.to);
        match amount {
            Some(a) => {
                send.edit_amount(a);
            }
            None => send.set_everything(true),
        }
        send.edit_fee("2");
        self.build(&mut send);
        let v = self.view(&send);
        (send, v)
    }
    fn save(&mut self, send: &mut SendModel, name: &str) -> String {
        let d = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("th-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("unsigned.psbt");
        assert_eq!(
            send.save(&self.b, &self.s.m, &self.s.node, &p, false),
            SaveResult::Saved
        );
        base64::engine::general_purpose::STANDARD.encode(std::fs::read(p).unwrap())
    }
    /// A signer wallet that holds the private keys of `seats` only: whether it completes `psbt`,
    /// and the transaction when it does.
    fn sign(&self, psbt: &str, seats: &[usize], name: &str) -> Option<String> {
        self.signer(seats, name);
        self.signed_by(name, psbt)
    }
    /// A wallet `name` with the private keys of `seats`, for [`Fx::signed_by`].
    fn signer(&self, seats: &[usize], name: &str) {
        self.signer_for(seats, name, usize::MAX);
    }
    // Single-coin draws only need the first receive descriptor.
    fn signer_for(&self, seats: &[usize], name: &str, limit: usize) {
        self.r.cli(&[
            "-named",
            "createwallet",
            &format!("wallet_name={name}"),
            "blank=true",
        ]);
        let list: Vec<Value> = self
            .descs()
            .iter()
            .take(limit)
            .map(|d| {
                let mut body = d.descriptor.split('#').next().unwrap().to_owned();
                for seat in seats {
                    let (public, private) = cards::descriptor_key(*seat);
                    body = body.replace(&public, &private);
                    assert!(body.contains(&private), "{}", d.descriptor);
                }
                let info: Value = serde_json::from_str(&self.r.cli(&["getdescriptorinfo", &body])).unwrap();
                json!({"desc": format!("{body}#{}", info["checksum"].as_str().unwrap()), "timestamp": "now", "range": [0, 20], "active": false})
            })
            .collect();
        let wallet = format!("-rpcwallet={name}");
        let res: Value = serde_json::from_str(&self.r.cli(&[
            &wallet,
            "importdescriptors",
            &Value::Array(list).to_string(),
        ]))
        .unwrap();
        assert!(
            res.as_array()
                .unwrap()
                .iter()
                .all(|x| x["success"] == json!(true)),
            "{res}"
        );
    }
    /// The transaction, when the wallet `name` completes `psbt`.
    fn signed_by(&self, name: &str, psbt: &str) -> Option<String> {
        let wallet = format!("-rpcwallet={name}");
        let out: Value =
            serde_json::from_str(&self.r.cli(&[&wallet, "walletprocesspsbt", psbt])).unwrap();
        let fin: Value =
            serde_json::from_str(&self.r.cli(&["finalizepsbt", out["psbt"].as_str().unwrap()]))
                .unwrap();
        fin["complete"]
            .as_bool()
            .unwrap()
            .then(|| fin["hex"].as_str().unwrap().to_owned())
    }
    fn decode(&self, psbt: &str) -> Value {
        serde_json::from_str(&self.r.cli(&["decodepsbt", psbt])).unwrap()
    }
}

const SOLO: &str = "wsh(or_d(pk(@0),and_v(v:pkh(@1),after({H}))))";
const FAMILY: &str = "wsh(or_d(thresh(2,pk(@0),s:pk(@1),s:pk(@2)),and_v(v:pkh(@3),after({H}))))";
const ESTATE: &str = "wsh(or_d(thresh(3,pk(@0),s:pk(@1),s:pk(@2),s:pk(@3),s:pk(@4)),or_i(and_v(v:pkh(@5),older(144)),and_v(v:pkh(@6),after({H})))))";
const HEIR_PATH: &str = ", or by the heir's path, whose lock at block ";

fn heir_line(v: &SendView) -> Option<String> {
    let lines = &v.review.as_ref().unwrap().lines;
    lines
        .iter()
        .find(|l| l.starts_with("If you are the heir whose lock at "))
        .cloned()
}

/// The date heir `heir` of `template` past her date: Send's payment is complete with her key alone,
/// and with `others`' keys; a part payment says how long the change is locked to her, everything
/// says nothing; a coin is mined by her signature.
fn date_heir_pays(name: &str, template: &str, seats: usize, heir: usize, others: &[usize]) {
    let Some(mut f) = Fx::new(name, template, seats, Delta::Blocks(DELTA)) else {
        return;
    };
    f.fund("0.00100000");
    // One block before her date: not her payment yet, and no line for her.
    f.mine_to(u64::from(f.h0) - 1);
    f.read();
    let (mut early, v) = f.send("member (0, 0)", Some("0.0004"));
    assert!(
        !v.review.as_ref().unwrap().not_signed.contains(HEIR_PATH),
        "{v:#?}"
    );
    assert_eq!(heir_line(&v), None);
    let psbt = f.save(&mut early, &format!("{name}-early"));
    if template.starts_with("tr(") {
        for input in f.decode(&psbt)["inputs"].as_array().unwrap() {
            assert_eq!(input["taproot_scripts"].as_array().unwrap().len(), 1);
        }
    }
    assert_eq!(f.decode(&psbt)["tx"]["locktime"], json!(0));

    f.mine_to(u64::from(f.h0));
    f.read();
    let (mut part, v) = f.send("member (0, 0)", Some("0.0004"));
    let review = v.review.clone().unwrap();
    assert!(
        review.not_signed.contains(HEIR_PATH),
        "{}",
        review.not_signed
    );
    // The heir's signature is the smallest here or the owner's is: the paid rate is a range.
    assert!(
        review.lines.iter().any(|l| l.contains("(2.000 to ")),
        "{review:#?}"
    );
    let change = review.outputs.iter().find(|o| o.change).unwrap().sats;
    let info: Value = serde_json::from_str(&f.r.cli(&["getblockchaininfo"])).unwrap();
    let block = format::when(
        i64::from(f.h0 + DELTA),
        Dating::Live(format::Tip {
            height: info["blocks"].as_i64().unwrap(),
            time: info["mediantime"].as_i64().unwrap(),
        }),
    );
    assert!(block.contains(", estimated between "), "{block}");
    assert_eq!(
        heir_line(&v),
        Some(format!(
            "If you are the heir whose lock at {} is reached: you cannot spend the change, {}, alone before {block}. To keep it within your reach, do not save this PSBT: put an address of a new wallet that is only yours in Pay to, tick \"Send everything from this wallet\" and build again.",
            format::block(i64::from(f.h0)),
            refugium_view::balance::sbtc(change)
        ))
    );
    let psbt = f.save(&mut part, &format!("{name}-part"));
    if template.starts_with("tr(") {
        for input in f.decode(&psbt)["inputs"].as_array().unwrap() {
            assert_eq!(input["taproot_scripts"].as_array().unwrap().len(), 2);
        }
    }
    assert_eq!(f.decode(&psbt)["tx"]["locktime"], json!(f.h0));
    assert!(
        f.sign(&psbt, &[heir], "part-heir").is_some(),
        "the heir alone"
    );
    assert!(f.sign(&psbt, others, "part-others").is_some(), "the others");

    if seats == 2 {
        // What is left over is too small for a change output: nothing to warn about.
        let (_, v) = f.send("member (0, 0)", Some("0.000997"));
        assert!(v.review.as_ref().unwrap().outputs.iter().all(|o| !o.change));
        assert_eq!(heir_line(&v), None);
    }
    let (mut all, v) = f.send("member (0, 0)", None);
    assert_eq!(heir_line(&v), None);
    let psbt = f.save(&mut all, &format!("{name}-all"));
    if seats == 7 {
        // The heir with a waiting time cannot sign it: the line above names the other heir.
        assert!(f.sign(&psbt, &[5], "all-rest").is_none());
    }
    let hex = f.sign(&psbt, &[heir], "all-heir").unwrap();
    f.r.cli(&["sendrawtransaction", &hex]);
    f.r.cli(&["generatetoaddress", "1", &f.funder]);
}

const ALL: &str = "member (0, 0)";

impl Fx {
    fn mine(&self, n: u32) {
        self.r
            .cli(&["generatetoaddress", &n.to_string(), &self.funder]);
    }
    /// Bitcoin Core's answer to the signed `hex`: `None` when it would take it, else its reason.
    fn refused(&self, hex: &str) -> Option<String> {
        let list = json!([hex]).to_string();
        let v: Value = serde_json::from_str(&self.r.cli(&["testmempoolaccept", &list])).unwrap();
        (v[0]["allowed"] != json!(true)).then(|| v[0]["reject-reason"].as_str().unwrap().to_owned())
    }
}
