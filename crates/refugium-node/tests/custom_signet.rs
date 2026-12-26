//! Deep read rw-send F2: a custom signet has the public signet's genesis block (BIP 325, "Genesis
//! Block and Message Start"), so neither the start-up try nor R2's search may count it by block 0.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use refugium_node::checks;
use refugium_node::cookie::Cookie;
use refugium_node::core::{CallResult, Core, Failure, Method};
use refugium_node::discover::{self, Candidate, Discovery};
use refugium_node::node::{Clock, Network, NodeState, NodeValues};
use serde_json::value::RawValue;
use serde_json::{Map, Value, json};

const NOW: u64 = 1_790_985_704;
/// `bitcoin-cli getblockhash 0` of Core 31.1 with `-signet -signetchallenge=51`, and of the
/// public signet.
const GENESIS: &str = "00000008819873e925422c1ff0f99f7cc9bbb232af63a077a480a3633bee1ef6";
/// The public signet's block 1.
const PUBLIC_1: &str = "00000086d6b2636cb2a392d45edc4ec544a10024d30141c9adf4bfd9de533b53";
const OTHER_1: &str = "00000000000000000000000000000000000000000000000000000000000000aa";

struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> u64 {
        NOW
    }
}

/// A synced signet node that answers `getblockhash` by height.
struct Signet {
    challenge: Option<&'static str>,
    version: u64,
    block_1: &'static str,
}

impl Core for Signet {
    fn read_cookie(&mut self) -> Result<Cookie, Failure> {
        Ok(Cookie::new("__cookie__:aaaa"))
    }
    fn call(&mut self, _: Option<&str>, method: Method, params: Vec<Value>) -> CallResult {
        let v = match method {
            Method::GetNetworkInfo => json!({ "version": self.version }),
            Method::GetBlockchainInfo => {
                let mut v = json!({
                    "chain": "signet", "blocks": 110, "headers": 110, "time": NOW,
                    "mediantime": NOW - 660, "initialblockdownload": false, "pruned": false,
                });
                if let Some(c) = self.challenge {
                    v["signet_challenge"] = json!(c);
                }
                v
            }
            Method::ListWallets => json!([]),
            Method::GetBlockHash if params == [json!(0)] => json!(GENESIS),
            Method::GetBlockHash if params == [json!(1)] => json!(self.block_1),
            _ => return Err(Failure::NoReply),
        };
        Ok(RawValue::from_string(v.to_string()).unwrap())
    }
    fn call_named(&mut self, _: Option<&str>, _: Method, _: Map<String, Value>) -> CallResult {
        Err(Failure::NoReply)
    }
    fn check_cookie(&mut self) -> Result<(), Failure> {
        Ok(())
    }
}

fn values() -> NodeValues {
    NodeValues {
        port: 38332,
        cookie_file: PathBuf::from("/a"),
        connect_cookie: None,
    }
}

fn start_up(mut core: Signet) -> NodeState {
    checks::connect_start_up(&mut core, &values(), Network::signet(), &FixedClock).state
}

const fn custom(version: u64, challenge: Option<&'static str>) -> Signet {
    Signet {
        challenge,
        version,
        block_1: OTHER_1,
    }
}

const fn public() -> Signet {
    Signet {
        challenge: None,
        version: 280_000,
        block_1: PUBLIC_1,
    }
}

#[test]
fn start_up_does_not_connect_to_a_custom_signet() {
    assert_eq!(start_up(public()), NodeState::Synced);
    for (version, challenge) in [(310_100, Some("51")), (280_000, None)] {
        assert_ne!(
            start_up(custom(version, challenge)),
            NodeState::Synced,
            "Core {version}: a custom signet was connected by the start-up try"
        );
    }
}

#[test]
fn the_search_drops_a_custom_signet() {
    let one = [Candidate {
        cookie_file: PathBuf::from("/a"),
        port: 38332,
        data_folder: PathBuf::from("/a"),
    }];
    let net = Network::signet();
    let found = discover::discover(net, &one, &|_| Box::new(public()), &FixedClock);
    assert!(matches!(found, Discovery::One(_)), "{found:?}");
    let make = |_: &NodeValues| -> Box<dyn Core + Send> { Box::new(custom(310_100, Some("51"))) };
    let found = discover::discover(net, &one, &make, &FixedClock);
    assert_eq!(found, Discovery::None, "a custom signet counts");
}
