//! Restore's Check (UI §12.1 "Step 5, Check"; §4.2.1 jobs table): a job
//! whose calls are `api::verify`, then, only when verify's code is 0,
//! `getblockchaininfo` (the tip; checks 5 to 7, row R14) and `api::export`
//! at that reply's `blocks` and `mediantime`. It runs on a thread the caller
//! gives `STACK_BYTES` of stack (§4.1.1 "Calling convention"); the model
//! takes the result back on its own thread.

use mr_codec::api::{
    self, ExportRequest, Io, KeyRequest, Network, Outcome, ScriptedIo, SeatCheckRequest,
    VerifyRequest, WatchDescriptor,
};
use mr_codec::seatcheck::SeatCheckArg;
use refugium_node::core::{Core, Method};
use refugium_node::job::{JobEnd, JobRun};
use refugium_node::node::{Clock, NodeValues, Ticket, Tip};

use super::ties::{OfPlates, PlateTies};
use crate::mr_panel::Panel;

/// Default for callers that model a standalone Signet example.
pub const NETWORK: Network = Network::Signet;

/// Codec network for operations without a node job, such as loading a draft.
pub fn session_network() -> Network {
    mr_network(refugium_node::node::Network::session())
}

/// Map the selected Core chain to the codec network used to derive keys and addresses.
pub fn mr_network(n: refugium_node::node::Network) -> Network {
    if n == refugium_node::node::Network::testnet4() {
        return Network::Testnet;
    }
    #[cfg(feature = "test-regtest")]
    if n == refugium_node::node::Network::regtest() {
        return Network::Regtest;
    }
    Network::Signet
}

/// `api::verify` and `api::export`, as Restore calls them: the real calls in
/// the app, a recording or constructing stand-in in tests.
pub trait RestoreApi: Send + Sync {
    /// One `api::verify` call.
    fn verify(&self, req: VerifyRequest, network: Network, io: &mut dyn Io) -> Outcome<()>;
    /// One `api::export` call.
    fn export(
        &self,
        req: ExportRequest,
        network: Network,
        io: &mut dyn Io,
    ) -> Outcome<Vec<WatchDescriptor>>;
}

/// The real `mr_codec::api::verify` and `mr_codec::api::export`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RealApi;

impl RestoreApi for RealApi {
    fn verify(&self, req: VerifyRequest, network: Network, io: &mut dyn Io) -> Outcome<()> {
        api::verify(req, network, io)
    }
    fn export(
        &self,
        req: ExportRequest,
        network: Network,
        io: &mut dyn Io,
    ) -> Outcome<Vec<WatchDescriptor>> {
        api::export(req, network, io)
    }
}

/// The request fields steps 2 to 4 set (§12.1's step table), as plain data
/// a worker thread can take.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Inputs {
    pub(crate) card: Vec<String>,
    pub(crate) digest: Option<String>,
    pub(crate) keys: Vec<String>,
    pub(crate) seat_checks: Vec<SeatCheckArg>,
}

/// The inputs with every key as its seat's `mk1` codes, or mr's refusal.
pub(crate) fn prepared(mut inputs: Inputs, network: Network) -> Result<Inputs, String> {
    match inputs.prepare_plates(network) {
        Ok(_) => Ok(inputs),
        Err(failure) => {
            let o: Outcome<()> = Outcome {
                report: Default::default(),
                result: Err(failure),
            };
            Err(o.stderr().trim_end().to_owned())
        }
    }
}

impl Inputs {
    pub(crate) fn keys(&self) -> KeyRequest {
        KeyRequest {
            keys: self.keys.clone(),
            ..KeyRequest::default()
        }
    }

    /// Resolve the public lines from the kit once on the Check worker. Verify,
    /// the watch export and subsequent address reads must use the same plates.
    /// A plate made here from a key names no wallet: named by the keys at hand,
    /// it would vouch for another wallet's plate beside it. The keys as they were
    /// given, one for each plate, when one was no plate.
    pub(crate) fn prepare_plates(
        &mut self,
        network: Network,
    ) -> Result<Option<Vec<String>>, api::Failure> {
        // A key record, with or without its seat label, and a `seat key:` line.
        if !self.keys.iter().any(|key| {
            key.starts_with(mr_codec::seatkey::PREFIX) || key.contains("=[") || key.starts_with('[')
        }) {
            return Ok(None);
        }
        if self
            .keys
            .iter()
            .any(|key| key.starts_with(mr_codec::seatkey::PREFIX))
        {
            let card = mr_codec::app::common::read_card(&self.card, network)?;
            let fps = mr_codec::app::seat::card_fingerprints(&card);
            for key in &mut self.keys {
                if key.starts_with(mr_codec::seatkey::PREFIX) {
                    *key = mr_codec::seatkey::as_record(key, None, false, Some(&fps))
                        .map_err(api::Failure::invalid)?;
                }
            }
        }
        let made = api::record_plates(
            self.card.clone(),
            self.keys.clone(),
            network,
            api::PlateUse::Read,
        )?;
        Ok(Some(std::mem::replace(&mut self.keys, made)))
    }

    pub(crate) fn seat_checks(&self) -> SeatCheckRequest {
        SeatCheckRequest {
            seat_check: self.seat_checks.clone(),
        }
    }

    /// `api::verify`'s request: `card`, `digest`, `keys` and `seat_checks`;
    /// every other field `VerifyRequest::default()`'s (§12.1).
    pub(crate) fn verify_request(&self) -> VerifyRequest {
        let mut r = VerifyRequest::default();
        r.card = self.card.clone();
        r.digest = self.digest.clone();
        r.keys = self.keys();
        r.seat_checks = self.seat_checks();
        r
    }

    /// `api::export`'s request at `tip`: the same card, keys and seat
    /// checks, `height` and `time` from the tip; every other field
    /// `ExportRequest::default()`'s (§12.1).
    pub(crate) fn export_request(&self, tip: Tip) -> ExportRequest {
        ExportRequest {
            card: self.card.clone(),
            keys: self.keys(),
            seat_checks: self.seat_checks(),
            height: u32::try_from(tip.blocks).ok(),
            time: u32::try_from(tip.mediantime).ok(),
            ..ExportRequest::default()
        }
    }
}

/// What one mr call gave, as the model keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Called {
    pub(crate) code: u8,
    pub(crate) panel: Panel,
    pub(crate) stdout: Vec<String>,
    /// Export's descriptors; empty for verify.
    pub(crate) descriptors: Vec<WatchDescriptor>,
}

fn called<T>(o: &Outcome<T>, io: &ScriptedIo, descriptors: Vec<WatchDescriptor>) -> Called {
    Called {
        code: o.code(),
        panel: Panel::of(o, io),
        stdout: o.stdout().lines().map(str::to_owned).collect(),
        descriptors,
    }
}

impl Called {
    /// The call without mr's lines on what the key plates name: it was given
    /// plates that this wallet made from keys, and those say nothing of a wallet.
    fn without_tie_lines(mut self) -> Called {
        use mr_codec::ties::VERDICT_LEAD;
        self.stdout.retain(|l| !l.starts_with(VERDICT_LEAD));
        self.panel = self.panel.without(VERDICT_LEAD);
        self
    }
}

/// A Check job, started: the lock it holds and the inputs it checks.
#[derive(Debug)]
pub struct CheckCall {
    pub(crate) ticket: Ticket,
    pub(crate) inputs: Inputs,
    pub(crate) generation: u64,
}

impl CheckCall {
    /// The values the job uses ("Which values a job uses"): the GUI makes
    /// its Core from them.
    pub fn values(&self) -> &NodeValues {
        self.ticket.values()
    }

    /// A Check that never ran (its thread could not start): the lock is
    /// given back and nothing else changes.
    pub fn abandon(self, node: &mut refugium_node::node::Node) {
        node.abandon(self.ticket);
    }
}

/// A Check job, ended, for [`crate::restore::RestoreModel::finish_check`].
#[derive(Debug)]
pub struct CheckDone {
    pub(crate) inputs: Inputs,
    pub(crate) ticket: Ticket,
    pub(crate) end: JobEnd,
    pub(crate) verify: Called,
    pub(crate) export: Option<Called>,
    /// The seats the card uses, each with its seed's letter; `None` when verify
    /// did not pass.
    pub(crate) seats: Option<Vec<(u8, char)>>,
    /// What the key plates, as they were given, say of the wallet.
    pub(crate) ties: OfPlates,
    pub(crate) generation: u64,
}

/// The seats some shape of the card uses, rising, each with its seed's letter.
fn used_seats(card: &[String], network: Network) -> Option<Vec<(u8, char)>> {
    let card = mr_codec::app::common::read_card(card, network).ok()?;
    let mut used = std::collections::BTreeSet::new();
    for k in 0..card.shape_count() {
        used.extend(card.shape(k).ok()?.seats());
    }
    used.into_iter()
        .map(|i| {
            let letter = *card.seat_letters.get(usize::from(i))?;
            Some((i, mr_codec::header::letter_char(letter)))
        })
        .collect()
}

/// Run a Check job (on a `STACK_BYTES` thread): `api::verify`; only when
/// its code is 0, `getblockchaininfo`, classified by "Replies after Connect"
/// (rows R14, R10 and the others end it with no `api::export` call), then
/// `api::export` at that reply's `blocks` and `mediantime`. Each mr call gets
/// `ScriptedIo::new("")` (§4.1.1 "The `Io`").
pub fn run_check(
    c: CheckCall,
    core: &mut dyn Core,
    clock: &dyn Clock,
    api: &dyn RestoreApi,
) -> CheckDone {
    let CheckCall {
        ticket,
        mut inputs,
        generation,
    } = c;
    let network = mr_network(ticket.network());
    let mut io = ScriptedIo::new("");
    let mut ties = OfPlates::default();
    let mut made = false;
    let o = match inputs.prepare_plates(network) {
        Ok(read) => {
            made = read.is_some();
            let read = read.as_ref().unwrap_or(&inputs.keys);
            ties = super::ties::of_check(&inputs.card, read, &inputs.keys, network);
            api.verify(inputs.verify_request(), network, &mut io)
        }
        Err(failure) => Outcome {
            report: Default::default(),
            result: Err(failure),
        },
    };
    let shown = |c: Called| if made { c.without_tie_lines() } else { c };
    let verify = shown(called(&o, &io, Vec::new()));
    drop(o);
    let passed = verify.code == 0 && ties.said != PlateTies::Wrong;
    let seats = passed.then(|| used_seats(&inputs.card, network)).flatten();
    let (end, export) = if passed {
        let mut run = JobRun::new(&ticket, core, clock);
        let read = run.call(None, Method::GetBlockchainInfo, vec![]);
        let export = match (read, run.tip()) {
            (Ok(_), Some(tip)) => {
                let mut io = ScriptedIo::new("");
                let o = api.export(inputs.export_request(tip), network, &mut io);
                let descriptors = o
                    .result
                    .as_ref()
                    .map(|(_, d)| d.clone())
                    .unwrap_or_default();
                Some(shown(called(&o, &io, descriptors)))
            }
            _ => None,
        };
        (run.end(), export)
    } else {
        (JobEnd::default(), None)
    };
    CheckDone {
        inputs,
        ticket,
        end,
        verify,
        export,
        seats,
        ties,
        generation,
    }
}
