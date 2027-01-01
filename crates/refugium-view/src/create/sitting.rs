//! W2 phase A (design/SPEC_w2_mr_gui_sitting.md §W2-5 to §W2-7): the plan file
//! (I1), Export and the sitting section of step 4's page.

pub mod offline;

use std::path::{Path, PathBuf};

use mr_codec::sitting::{handback, plan};
use refugium_node::identity::Identity;
use refugium_node::node::{Node, NodeState, Tip};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::keys::KeyField;
use super::menu::seeds::{Make, SeedId, SeedKind};
use super::run::{self, Called, CreateApi, PathCall, PathDone};
use super::{
    ClearedNotice, CreateModel, Entry, PATH_LINE_PREFIX, W2_HB_01, W2_HB_02, W2_HB_03, W2_HB_04,
    W2_HB_05, W2_HB_06, W2_HB_W1, W2_L_01, W2_L_02, W2_L_03, W2_S_07, W2_SI_01, W2_SI_02, W2_SI_03,
    W2_SI_04, W2_SI_05, W2_SI_08, W2_V_01, W2_V_02, W2_V_03, W2_V_04, W2_V_04_HINT, W2_V_05,
    W2_V_06, W2_V_07, W2_X_01, W2_X_02, W2_X_03, W2_X_04, W2_X_05, menu, seats,
};
use crate::mr_panel::Shown;
use crate::wizard::texts::fill;

/// Reference tip for an offline sitting's path request. The codec shares key encoding
/// between the two testnets, but its built-in Testnet anchor is testnet3's genesis.
fn sitting_anchor() -> Option<Tip> {
    // No public anchor exists for private regression chains. The drill
    // starts from Core's regtest genesis and checks the chain on Connect.
    #[cfg(all(feature = "test-regtest", debug_assertions))]
    if refugium_node::node::Network::session() == refugium_node::node::Network::regtest() {
        return Some(Tip {
            blocks: 0,
            mediantime: mr_codec::tip::genesis_time(crate::restore::session_network())
                .try_into()
                .ok()?,
        });
    }
    if refugium_node::node::Network::session() == refugium_node::node::Network::testnet4() {
        return Some(Tip {
            blocks: 0,
            mediantime: 1_714_777_860,
        });
    }
    mr_codec::tip::anchor(crate::restore::session_network()).map(|anchor| Tip {
        blocks: u64::try_from(anchor.height).unwrap_or(0),
        mediantime: u64::try_from(anchor.time).unwrap_or(0),
    })
}

/// W2-HB-W1 for this window's network.
pub fn networked_text(network: refugium_node::node::Network) -> String {
    use refugium_node::node::Kind;
    match network.kind() {
        Kind::Main => refugium_words::create::W2_HB_W1_MAIN.to_owned(),
        Kind::Signet | Kind::Testnet4 | Kind::Regtest => {
            W2_HB_W1.replace("signet", network.text_name())
        }
    }
}

/// Whether a hand-back must be refused as a practice run's: on Bitcoin's main network only.
pub fn practice_refused(practice: bool, network: refugium_node::node::Network) -> bool {
    practice && network.kind() == refugium_node::node::Kind::Main
}

/// The folder button's label (§W2-6).
pub const CHOOSE_FOLDER: &str = refugium_words::create::CHOOSE_THE_SITTING_FOLDER;
/// The Export button's label (§W2-6).
pub const EXPORT_BUTTON: &str = "Export the plan and start the sitting";

/// The platform the model runs on (§W2-6: mr-sitting is Linux only).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    /// Linux: mr-gui may start a terminal.
    Linux,
    /// Any other: the command is shown for the stick or a Linux computer.
    Other,
}

impl Platform {
    /// The platform this build runs on.
    pub fn current() -> Platform {
        if cfg!(target_os = "linux") {
            Platform::Linux
        } else {
            Platform::Other
        }
    }
}

/// A button of "The sitting" (§W2-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SittingButton {
    /// Its label.
    pub label: &'static str,
    /// Whether it is the primary button.
    pub primary: bool,
}

/// What "The sitting" shows (§W2-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SittingSection {
    /// W2-SI-01.
    pub body: &'static str,
    /// The buttons, in order.
    pub buttons: Vec<SittingButton>,
    /// W2-X-05 while the node is not Synced and no card is minted.
    pub warning: Option<String>,
    /// The lines of the last refused Export, if any (W2-X-01 to W2-X-03).
    pub refusal: Vec<String>,
    /// W2-HB-06 once a change made the hand-back stale (§W2-9).
    pub stale: Option<&'static str>,
}

/// What pressing Export did (§W2-5, §W2-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportOutcome {
    /// Refused: the lines shown, nothing written.
    Refused(Vec<String>),
    /// Refusals 1 and 2 passed and no folder is chosen: the screen opens the folder picker.
    PickFolder,
    /// The plan file written at this path; the sitting starts.
    Written(PathBuf),
    /// Nothing written: the plan is the exported one; the sitting starts again (the plan path).
    Unchanged(PathBuf),
}

/// The `mr-sitting sit` arguments of the exported plan (§W2-6): absolute paths in the
/// exported folder, named by the plan-id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SitCommand {
    /// The plan path.
    pub plan: PathBuf,
    /// The hand-back path.
    pub hand_back: PathBuf,
    /// The closing-in and closing-out paths: every plan has them (§W2-6).
    pub closing: Option<(PathBuf, PathBuf)>,
}

impl SitCommand {
    /// The arguments after `mr-sitting`: `sit --plan <p> --hand-back <h>` (and the closing
    /// pair, for every plan), absolute paths.
    pub fn args(&self) -> Vec<String> {
        let mut v = vec![
            "sit".to_owned(),
            "--plan".to_owned(),
            self.plan.display().to_string(),
            "--hand-back".to_owned(),
            self.hand_back.display().to_string(),
        ];
        if let Some((i, o)) = &self.closing {
            v.extend([
                "--closing-in".to_owned(),
                i.display().to_string(),
                "--closing-out".to_owned(),
                o.display().to_string(),
            ]);
        }
        v
    }

    /// The command with each path in single quotes, a `'` inside written `'\''` (W2-SI-04).
    pub fn quoted_text(&self) -> String {
        let q = |a: &str| format!("'{}'", a.replace('\'', "'\\''"));
        let mut parts = vec!["mr-sitting".to_owned()];
        let a = self.args();
        for x in &a {
            parts.push(if x.starts_with("--") || x == "sit" {
                x.clone()
            } else {
                q(x)
            });
        }
        parts.join(" ")
    }

    /// The command with each path as `./<file name>`, to run in the exported folder (W2-SI-05).
    pub fn relative_text(&self) -> String {
        let name = |p: &Path| {
            format!(
                "./{}",
                p.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            )
        };
        let mut s = format!(
            "mr-sitting sit --plan {} --hand-back {}",
            name(&self.plan),
            name(&self.hand_back)
        );
        if let Some((i, o)) = &self.closing {
            s.push_str(&format!(
                " --closing-in {} --closing-out {}",
                name(i),
                name(o)
            ));
        }
        s
    }
}

/// Which of the two programs mr-gui found on its search path (§W2-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found {
    /// `x-terminal-emulator`.
    pub terminal: bool,
    /// `mr-sitting`.
    pub mr_sitting: bool,
}

/// What the sitting section shows after Export: the lead texts, then the command with its
/// "Copy the command" button (§W2-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartText {
    /// W2-SI-xx, in order.
    pub lines: Vec<String>,
    /// The command shown and copied.
    pub command: Option<String>,
}

/// What pressing "Read the hand-back" did (§W2-7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadOutcome {
    /// Refused: the text shown, nothing kept.
    Refused(String),
    /// Read and kept.
    Read,
}

/// The chain reference an offline approval is made at: the tip the creator is shown and, when
/// this computer's own node is synced, that node's tip beside it (Brian 2026-12-06).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChainRef {
    /// The height and median time past the approval will use.
    pub tip: Tip,
    /// The synced node's own tip, when there is one.
    pub node: Option<Tip>,
    /// The creator was asked whether the typed values are a typing mistake, and said they are not.
    pub typing_confirmed: bool,
}

/// The exported plan (§W2-6).
#[derive(Clone, Debug)]
pub(super) struct Exported {
    pub(super) approval: Option<Value>,
    accepted: Option<String>,
    pub(super) bytes: Vec<u8>,
    pub(super) plan_id: String,
    pub(super) exported_to: PathBuf,
}

/// A hand-back read and kept (§W2-7).
#[derive(Clone, Debug)]
pub(super) struct ReadBack {
    pub(super) bytes: Vec<u8>,
    pub(super) notice: Vec<String>,
    /// The brought seeds' read letters.
    pub(super) letters: Vec<(SeedId, char)>,
}

/// What of a hand-back differs from the plan, in §W2-7 item 4's order (W2-HB-04's `<what differs>`).
fn answers(plan: &plan::Plan, hb: &handback::HandBack) -> Option<String> {
    match (plan.roots.first(), hb.roots.first()) {
        (Some(_), None) => return Some(refugium_words::create::IT_HAS_NO_ROOT_1.to_owned()),
        (None, Some(_)) => return Some(refugium_words::create::IT_HAS_A_ROOT_1_AND.to_owned()),
        (Some(p), Some(h)) if p.letters != h.letters => {
            return Some(refugium_words::create::ROOT_1S_LETTERS_DIFFER.to_owned());
        }
        _ => {}
    }
    if plan.keys.len() != hb.keys.len() {
        return Some(refugium_words::create::its_number_of_keys_is_and(
            hb.keys.len(),
            plan.keys.len(),
        ));
    }
    let name = |pk: &plan::Key, hk: &handback::Key| pk.letter.unwrap_or(hk.letter);
    for (i, (pk, hk)) in plan.keys.iter().zip(&hb.keys).enumerate() {
        let l = name(pk, hk);
        if pk.person != hk.person {
            return Some(refugium_words::create::key_s_person_differs(l));
        }
        if pk.role != hk.role {
            return Some(refugium_words::create::key_s_role_differs(l));
        }
        match pk.letter {
            Some(pl) if pl != hk.letter => {
                return Some(refugium_words::create::key_s_letter_differs(l));
            }
            None if hb
                .keys
                .iter()
                .enumerate()
                .any(|(n, o)| n != i && o.letter == hk.letter) =>
            {
                return Some(refugium_words::create::two_keys_have_letter(l));
            }
            _ => {}
        }
    }
    let path = |p: &str| format!("m/{}", p.trim_start_matches("m/"));
    for (pk, hk) in plan.keys.iter().zip(&hb.keys) {
        let want: Vec<(u32, String)> = pk.seats.iter().map(|s| (s.seat, path(&s.path))).collect();
        let got: Vec<(u32, String)> = hk.records.iter().map(|r| (r.seat, path(&r.path))).collect();
        if want != got {
            return Some(refugium_words::create::key_s_seats_or_their_paths(name(
                pk, hk,
            )));
        }
    }
    if plan.roots.len() != hb.roots.len() {
        return Some(refugium_words::create::ITS_NUMBER_OF_ROOTS_DIFFERS_FROM.to_owned());
    }
    for (expected, returned) in plan.roots.iter().zip(&hb.roots) {
        let letters: Vec<_> = plan
            .keys
            .iter()
            .filter(|key| key.make == plan::Make::GrownRoot(expected.number))
            .filter_map(|key| key.letter)
            .collect();
        // No `letters.is_empty()` clause: a plan root with no grown key does not parse (mr-codec
        // plan.rs:399 and :760-791 at the codec pin; SPEC_w2 §W2-3), so `letters` is never empty.
        if expected.number != returned.number
            || expected.letters != returned.letters
            || returned.children.len() != letters.len()
            || !letters.iter().all(|letter| {
                returned
                    .children
                    .iter()
                    .filter(|c| c.letter == *letter)
                    .count()
                    == 1
                    && returned.children.iter().any(|c| {
                        c.letter == *letter
                            && hb.keys.iter().any(|k| {
                                k.letter == *letter
                                    && k.fingerprint == c.fingerprint
                                    && !k.records.is_empty()
                                    && k.records.iter().all(|r| r.fingerprint == c.fingerprint)
                            })
                    })
            })
        {
            return Some(refugium_words::create::root_s_child_records_differ_from(
                expected.number,
            ));
        }
    }
    if hb.hot.is_some() && plan.hot.is_none() {
        return Some(refugium_words::create::IT_HAS_A_PHONE_WALLET_AND.to_owned());
    }
    // s1 I-2: the `hot` block's parent is the plan's (its length may differ, ST-HOT-02).
    if let (Some(ph), Some(hh)) = (&plan.hot, &hb.hot) {
        let parent = match &ph.parent {
            plan::HotParent::Letter { letter, .. } => hh.letter == *letter,
            plan::HotParent::Brought { person, role } => {
                plan.keys.iter().zip(&hb.keys).any(|(pk, hk)| {
                    pk.letter.is_none()
                        && pk.person == *person
                        && pk.role == *role
                        && hk.letter == hh.letter
                })
            }
        };
        if !parent {
            return Some(refugium_words::create::THE_PHONE_WALLETS_PARENT_DIFFERS.to_owned());
        }
    }
    // A second label, fingerprint or derivation path cannot turn one signer into two.
    let records = hb
        .keys
        .iter()
        .flat_map(|k| &k.records)
        .map(|r| (r.seat, r.xpub.as_str()));
    let phone = hb.hot.as_ref().and_then(|h| {
        let seat = h.seat?;
        let (_, key) = h.keys.last()?.split_once(']')?;
        Some((seat, key))
    });
    let mut seen = std::collections::BTreeMap::new();
    for (seat, text) in records.chain(phone) {
        let Ok(key) = text.parse() else {
            return Some(format!("seat @{seat} has an invalid extended public key"));
        };
        if let Some(first) = seen.insert(mr_codec::render::seat_key(&key).1, seat) {
            return Some(format!(
                "seats @{first} and @{seat} have the same signing public key"
            ));
        }
    }
    None
}

/// A plate the sitting may have left unchecked (§W2-10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Plate {
    /// Root 1's plate (it covers the root and its grown keys).
    Root,
    /// A key's plate, by its letter.
    Key(char),
    /// The phone wallet seed's plate (§W2-10, phase B).
    Hot,
}

/// One warning of W2-V-01.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlateWarning {
    /// The plate.
    pub plate: Plate,
    /// W2-V-01, filled.
    pub text: String,
}

/// What typing a verify code or a holder's word gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlateReply {
    /// The plate's state changed.
    pub accepted: bool,
    /// W2-V-02 or W2-V-03 (code); W2-V-05 or W2-V-06 (word).
    pub text: String,
}

/// W2-V-04: the sentence the holder's word must equal, with its hint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HolderPrompt {
    /// `Type exactly: <holder> checked plate <TITLE> at their kit and it matched`.
    pub text: String,
    /// The hint under it.
    pub hint: &'static str,
}

/// The `mr-sitting verify` arguments of a plate (§W2-10): absolute paths in the exported
/// folder, as the `sit` command's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifyCommand {
    /// The plan path.
    pub plan: PathBuf,
    /// The hand-back path.
    pub hand_back: PathBuf,
    /// The plate checked.
    pub plate: Plate,
}

/// The model's sitting state.
#[derive(Clone, Debug, Default)]
pub(super) struct State {
    /// The result whose check the holder confirmed against the offline sitting's last screen.
    pub(super) matched: Option<String>,
    /// The result that passed every automatic check and waits only for that comparison.
    pub(super) pending: Option<String>,
    /// OP-OK or OP-SKIP, set by a successful v2 import (spec 3.3.1) until the next import or
    /// a new plan.
    pub(super) import_banner: Option<String>,
    /// The accepted receipt skipped the backups (test network): OP-SKIP's seat line.
    pub(super) import_skipped: bool,
    /// The Open walk (spec 3.3.2 to 3.3.7), built by a successful v2 import and kept with its record.
    pub(super) walk: Option<super::walk::Walk>,
    /// The imported `core`'s `holders` text, as the result held it (Print kit notes saves these
    /// bytes, never a re-made text); `None` until a v2 import is accepted.
    pub(super) holders: Option<String>,
    /// MOH A8: the `0x0011` record's bytes, written from the accepted receipt.
    pub(super) backup_status: Option<Vec<u8>>,
    /// MOH A8: the `0x0012` record's bytes, written from the accepted approval.
    pub(super) wallet_state: Option<Vec<u8>>,
    /// MOH A10: the Kits page is shown.
    pub(super) kits_open: bool,
    /// MOH A10: the id of the kit or copy whose Mark menu is open.
    pub(super) kits_menu: Option<String>,
    /// MOH A10: "Add a kit" is open with its title and the copies picked to move into it.
    pub(super) kits_add: Option<(String, Vec<String>)>,
    /// MOH K2: the page check under way.
    pub(super) k2: Option<super::k2::K2State>,
    /// MOH K1: the Show view is on the screen (the K2 field is then disabled).
    pub(super) k1_screen: bool,
    /// This session's private runtime folder (`$XDG_RUNTIME_DIR`), where mr-sitting marks the
    /// result it delivered on this computer.
    pub(super) runtime_dir: Option<PathBuf>,
    pub(super) platform: Option<Platform>,
    pub(super) folder: Option<PathBuf>,
    pub(super) exported: Option<Exported>,
    /// The backup binding of the card whose creator recovery photo was verified.
    pub(super) creator_photo: Option<String>,
    /// The answer to "verify another backup too?": "yes" or "no", once given.
    pub(super) photo_offer: Option<&'static str>,
    /// An approval set aside by the creator's explicit action, kept until a new one is accepted.
    pub(super) superseded: Option<Value>,
    pub(super) anchor: Option<Called>,
    pub(super) read: Option<ReadBack>,
    /// One pending transition while the imported records wait for the path check.
    pub(super) advance_after_read: bool,
    pub(super) refusal: Vec<String>,
    /// W2-HB-06 shows: a change made the hand-back stale (§W2-9).
    pub(super) stale: bool,
    /// The generation whose anchor call gave no result (a refused working file).
    pub(super) anchor_refused: Option<Identity>,
    /// The plates' states, for the hand-back they were given for (§W2-10).
    pub(super) plates: Plates,
    /// The first Mint's `height`, `time` and shapes `now` (§W2-11).
    pub(super) mint_at: Option<(u64, u64, u64)>,
    /// Root 1's label plate was added (§W2-11).
    pub(super) label: bool,
    /// W2-L-02 after a label run that changed the card (not kept in the draft).
    pub(super) label_refusal: Option<String>,
    /// The strings of the last card Minted in this window, kept when an edit clears it from
    /// the screen; Receive's W2-V-07 still matches it (W2-10, text (4')). Only a Mint that
    /// gives another card replaces it; reading a hand-back does not end it.
    pub(super) kept_card: Vec<String>,
    /// The phone wallet answers (§W2-15 `hot`, phase B).
    pub(super) hot: super::phone::Hot,
    /// The closing file's state for the card shown (§W2-12; not kept in the draft).
    pub(super) closing: super::phone::ClosingState,
}

/// The plates' states and the hand-back bytes they belong to.
#[derive(Clone, Debug, Default)]
pub(super) struct Plates {
    pub(super) for_bytes: Vec<u8>,
    pub(super) states: std::collections::BTreeMap<String, &'static str>,
}

/// The hand-back's standing against the plan mr-gui would export now (§W2-9).
enum Verdict {
    /// No path result yet: not current, W2-HB-06 not shown.
    Window,
    Current,
    Stale,
}

impl VerifyCommand {
    /// The selector arguments: `--root 1` or `--key <L>`.
    fn selector(&self) -> Vec<String> {
        match self.plate {
            Plate::Root => vec!["--root".to_owned(), "1".to_owned()],
            Plate::Key(l) => vec!["--key".to_owned(), l.to_string()],
            Plate::Hot => vec!["--hot".to_owned()],
        }
    }

    /// The arguments after `mr-sitting`: `verify --plan <p> --hand-back <h> <selector>`,
    /// absolute paths; never `--closing-in` or `--closing-out` (W1 §3.1).
    pub fn args(&self) -> Vec<String> {
        let mut v = vec![
            "verify".to_owned(),
            "--plan".to_owned(),
            self.plan.display().to_string(),
            "--hand-back".to_owned(),
            self.hand_back.display().to_string(),
        ];
        v.extend(self.selector());
        v
    }

    /// The command with each path in single quotes, a `'` inside written `'\''` (W2-SI-04, W2-SI-07).
    pub fn quoted_text(&self) -> String {
        let q = |p: &Path| format!("'{}'", p.display().to_string().replace('\'', "'\\''"));
        format!(
            "mr-sitting verify --plan {} --hand-back {} {}",
            q(&self.plan),
            q(&self.hand_back),
            self.selector().join(" ")
        )
    }

    /// The command with each path as `./<file name>`, to run in the exported folder (W2-SI-05, W2-SI-08).
    pub fn relative_text(&self) -> String {
        let name = |p: &Path| {
            format!(
                "./{}",
                p.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            )
        };
        format!(
            "mr-sitting verify --plan {} --hand-back {} {}",
            name(&self.plan),
            name(&self.hand_back),
            self.selector().join(" ")
        )
    }
}

/// A block of the hand-back that holds a plate (§W2-10).
struct PlateInfo {
    plate: Plate,
    /// The verify code's `block-id`: `root 1`, `key <L>`.
    block: String,
    /// The plate's engraved title.
    title: String,
    /// `<the keys it covers>`.
    covers: String,
    /// The row title of the person whose kit holds the plate.
    holder: String,
    /// The verify code's `fp-field`.
    fp: String,
}

/// Case, runs of spaces and the ends folded (W1 §3.4's match rule).
fn fold(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

impl CreateModel {
    /// The plates whose blocks say `verified no`, root first: a root's plate covers the root
    /// and its grown keys, so those keys have no warning of their own (§W2-10).
    fn plate_infos(&self) -> Vec<PlateInfo> {
        let Some(read) = &self.sitting.read else {
            return Vec::new();
        };
        let Ok(hb) = handback::parse(&read.bytes) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let root_no = hb.roots.first().filter(|r| !r.verified);
        if let Some(r) = root_no {
            let mut covers = vec!["root 1".to_owned()];
            covers.extend(r.letters.iter().map(|l| format!("key {l}")));
            let holder = self
                .people
                .ids()
                .into_iter()
                .find(|p| self.people.has(*p, super::Role::Creator))
                .map(|p| self.people.title(p))
                .unwrap_or_default();
            out.push(PlateInfo {
                plate: Plate::Root,
                block: "root 1".to_owned(),
                title: refugium_words::create::ROOT_1_OFFLINE_COMPUTER_ONLY.to_owned(),
                covers: covers.join(", "),
                holder,
                fp: r
                    .children
                    .iter()
                    .map(|c| c.fingerprint.as_str())
                    .collect::<Vec<_>>()
                    .join(","),
            });
        }
        for hk in &hb.keys {
            // The key's holder: the sitting seed with its `person` and `role` (§W2-5).
            let holder = self
                .build_seeds()
                .into_iter()
                .find(|s| {
                    self.makes.get(*s).is_some()
                        && self
                            .plan_person(*s)
                            .is_some_and(|(p, r)| p == hk.person && r == hk.role)
                })
                .map(|s| self.people.title(s.person))
                .unwrap_or_default();
            let covered = root_no.is_some_and(|r| r.letters.contains(&hk.letter));
            if hk.verified || covered {
                continue;
            }
            out.push(PlateInfo {
                plate: Plate::Key(hk.letter),
                block: format!("key {}", hk.letter),
                title: format!("SEED {}", hk.letter),
                covers: format!("key {}", hk.letter),
                holder,
                fp: hk.fingerprint.clone(),
            });
        }
        // The phone wallet seed's plate (§W2-10): block `hot`, the first `hot-key`'s fingerprint.
        if let Some(h) = hb.hot.as_ref().filter(|h| h.verified == Some(false)) {
            let token = self
                .sitting
                .exported
                .as_ref()
                .and_then(|e| plan::parse(&e.bytes).ok())
                .and_then(|p| p.hot)
                .map(|x| x.holder);
            let holder = self
                .build_seeds()
                .into_iter()
                .find(|s| self.plan_person(*s).map(|(p, _)| p) == token)
                .map(|s| self.people.title(s.person))
                .unwrap_or_default();
            out.push(PlateInfo {
                plate: Plate::Hot,
                block: "hot".to_owned(),
                title: refugium_words::create::hot_seed(&h.word1),
                covers: refugium_words::create::THE_PHONE_WALLET_SEED.to_owned(),
                holder,
                fp: h
                    .keys
                    .first()
                    .and_then(|k| k.strip_prefix('['))
                    .and_then(|k| k.split('/').next())
                    .unwrap_or_default()
                    .to_owned(),
            });
        }
        out
    }

    /// The phone wallet seed's own letter `<C>` (T-KE-06, W2-10's `HOT SEED <C>`) when step 6
    /// lists its plate: the draft's current hand-back has a `hot` block and the draft's `hot`
    /// `plate` is true (E6-3 item 1).
    pub(super) fn phone_plate_letter(&self) -> Option<String> {
        if !self.sitting.hot.plate {
            return None;
        }
        let read = self.sitting.read.as_ref()?;
        let hb = handback::parse(&read.bytes).ok()?;
        hb.hot.map(|h| h.word1.clone())
    }

    /// The draft's `sitting` object (§W2-15), with its `hot` object (phase B).
    pub(super) fn sitting_value(&self) -> Value {
        use super::draft::{make_word, seed_value};
        let path = |p: &Path| Value::String(p.display().to_string());
        let text = |b: &[u8]| Value::String(String::from_utf8_lossy(b).into_owned());
        let make: Vec<Value> = self
            .build_seeds()
            .into_iter()
            .filter_map(|s| {
                let m = self.makes.get(s)?;
                Some(json!({ "seed": seed_value(s), "make": make_word(m), "passphrase": self.moh_route() && self.passphrases.contains(&s) }))
            })
            .collect();
        // W2-15 `known`: the brought seeds whose letter is the holder's answer, in `make`'s order.
        let known: Vec<Value> = self
            .build_seeds()
            .into_iter()
            .filter(|s| self.brought_known.contains(s))
            .map(seed_value)
            .collect();
        let plates: serde_json::Map<String, Value> = self
            .sitting
            .plates
            .states
            .iter()
            .map(|(k, v)| (k.clone(), Value::String((*v).to_owned())))
            .collect();
        json!({
            "offline_approval": self.sitting.exported.as_ref().and_then(|e| e.approval.as_ref()).or(self.sitting.superseded.as_ref()),
            "offline_superseded": self.sitting.superseded.is_some(),
            "creator_photo": self.sitting.creator_photo,
            "photo_offer": self.sitting.photo_offer,
            "offline_consents": self.sitting.exported.as_ref().and_then(|e|e.approval.as_ref()).map(|_| self.consents),
            "offline_result": self.sitting.exported.as_ref().and_then(|e| e.accepted.as_ref()),
            "make": make,
            "known": known,
            "words_qr": self.moh_route() && self.words_qr,
            "folder": self.sitting.folder.as_deref().map_or(Value::Null, path),
            "exported_to": self.sitting.exported.as_ref().map_or(Value::Null, |e| path(&e.exported_to)),
            "plan": self.sitting.exported.as_ref().map_or(Value::Null, |e| text(&e.bytes)),
            "handback": self.sitting.read.as_ref().map_or(Value::Null, |r| text(&r.bytes)),
            "plates": plates,
            "mint_at": self.sitting.mint_at.map_or(Value::Null, |(height, time, now)| {
                json!({ "height": height, "time": time, "now": now })
            }),
            "label": self.sitting.label,
            "hot": self.hot_value(),
        })
    }

    /// Restore the draft's `sitting` object (§W2-15) but its `make`, which the loader
    /// reads; `None` for any T14 outcome. The hand-back's key fields come back with the
    /// first path result (§W2-9's window).
    pub(super) fn load_sitting(&mut self, v: &Value) -> Option<()> {
        let o = v.as_object()?;
        let text = |k: &str| -> Option<Option<String>> {
            let x = o.get(k)?;
            if x.is_null() {
                Some(None)
            } else {
                Some(Some(x.as_str()?.to_owned()))
            }
        };
        self.sitting.folder = text("folder")?.map(PathBuf::from);
        match (text("exported_to")?, text("plan")?) {
            (Some(to), Some(plan)) => {
                let bytes = plan.into_bytes();
                let plan_id = plan::parse(&bytes).ok()?.plan_id;
                let set_aside = o.get("offline_superseded").and_then(Value::as_bool) == Some(true);
                if let Some(a) = o
                    .get("offline_approval")
                    .filter(|a| !a.is_null())
                    .filter(|_| !set_aside)
                {
                    if a["plan"].as_str().map(str::as_bytes) != Some(bytes.as_slice()) {
                        return None;
                    }
                    self.consents = serde_json::from_value(
                        o.get("offline_consents").unwrap_or(&a["consents"]).clone(),
                    )
                    .ok()?;
                }
                self.sitting.exported = Some(Exported {
                    approval: o
                        .get("offline_approval")
                        .filter(|v| !v.is_null() && !set_aside)
                        .cloned(),
                    accepted: o
                        .get("offline_result")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    bytes,
                    plan_id,
                    exported_to: PathBuf::from(to),
                });
                self.sitting.superseded = o
                    .get("offline_approval")
                    .filter(|v| set_aside && v.is_object())
                    .cloned();
            }
            (None, None) => {}
            _ => return None,
        }
        if let Some(hb) = text("handback")? {
            let e = self.sitting.exported.as_ref()?;
            let p = plan::parse(&e.bytes).ok()?;
            let bytes = hb.into_bytes();
            let h = handback::parse(&bytes).ok()?;
            if h.plan_id != p.plan_id
                || h.network != p.network
                || h.plan_sha256 != format!("{:x}", Sha256::digest(&e.bytes))
                || answers(&p, &h).is_some()
            {
                return None;
            }
            let mut notice = vec![W2_HB_05.to_owned()];
            if h.networked {
                notice.push(networked_text(refugium_node::node::Network::session()));
            }
            let letters = p
                .keys
                .iter()
                .zip(&h.keys)
                .filter(|(pk, _)| pk.letter.is_none())
                .filter_map(|(pk, hk)| Some((self.brought_seed_of(pk)?, hk.letter)))
                .collect();
            self.sitting.plates.for_bytes.clone_from(&bytes);
            self.sitting.read = Some(ReadBack {
                bytes,
                notice,
                letters,
            });
        }
        self.sitting.plates.states.clear();
        for (k, w) in o.get("plates")?.as_object()? {
            let state = match w.as_str()? {
                "code" => "code",
                "word" => "word",
                // A drafted "sheet" is an earlier build's creator photo: never a plate's state.
                "sheet" => continue,
                _ => return None,
            };
            self.sitting.plates.states.insert(k.clone(), state);
        }
        self.sitting.mint_at = match o.get("mint_at")? {
            Value::Null => None,
            m => Some((
                m.get("height")?.as_u64()?,
                m.get("time")?.as_u64()?,
                m.get("now")?.as_u64()?,
            )),
        };
        self.sitting.creator_photo = o
            .get("creator_photo")
            .and_then(Value::as_str)
            .map(str::to_owned);
        self.sitting.photo_offer = match o.get("photo_offer").and_then(Value::as_str) {
            Some("yes") => Some("yes"),
            Some("no") => Some("no"),
            _ => None,
        };
        self.sitting.label = o.get("label")?.as_bool()?;
        self.load_hot(o.get("hot"))?;
        self.refresh_handback();
        Some(())
    }

    /// The creator's recovery photo was verified for the card minted now: proof that one backup
    /// exists, kept apart from the plates, which it never marks (Brian 2026-12-06).
    pub fn creator_photo_verified(&self) -> bool {
        self.minted.is_some()
            && self.sitting.creator_photo.is_some()
            && self.sitting.creator_photo == self.sitting.hot.backup_binding
    }

    /// The one question after a verified photo: whether to verify another backup too. `None`
    /// before a photo is verified and once it was answered, a no included.
    pub fn more_backup_check_offer(&self) -> Option<String> {
        (self.creator_photo_verified() && self.sitting.photo_offer.is_none())
            .then(|| refugium_words::create::YOUR_CREATOR_RECOVERY_PHOTO_IS_VERIFIED.to_owned())
    }

    /// Whether the creator said yes to the question; a no is remembered and not asked again.
    pub fn more_backup_check_answer(&self) -> Option<bool> {
        self.sitting.photo_offer.map(|a| a == "yes")
    }

    /// The answer to that question.
    pub fn answer_more_backup_check(&mut self, yes: bool) {
        if self.creator_photo_verified() {
            self.sitting.photo_offer = Some(if yes { "yes" } else { "no" });
        }
    }

    /// The photo and its question belong to one card: drop both when the card goes.
    pub(super) fn drop_creator_photo(&mut self) {
        self.sitting.creator_photo = None;
        self.sitting.photo_offer = None;
    }

    /// The warnings of W2-V-01: one per plate whose block says `verified no` and whose
    /// state is not set, in step 4, step 5 and step 6.
    pub fn plate_warnings(&self) -> Vec<PlateWarning> {
        self.plate_infos()
            .into_iter()
            .filter(|i| {
                self.active_plate_state(&i.block).is_none() && !self.verified_seed_copy(i.plate)
            })
            .map(|i| PlateWarning {
                plate: i.plate,
                text: fill(
                    W2_V_01,
                    &[("<TITLE>", &i.title), ("<the keys it covers>", &i.covers)],
                ),
            })
            .collect()
    }

    /// Public evidence for the draft: a verify code, a holder’s word, or a verified creator photo.
    pub fn plate_states(&self) -> std::collections::BTreeMap<String, &'static str> {
        self.sitting
            .plates
            .states
            .keys()
            .filter_map(|k| self.active_plate_state(k).map(|state| (k.clone(), state)))
            .collect()
    }

    fn active_plate_state(&self, block: &str) -> Option<&'static str> {
        self.sitting.plates.states.get(block).copied()
    }

    /// Apply the helper's public receipt only to the same plan and completed mint.
    /// A creator photo can establish recovery without attesting to a holder or a steel copy.
    pub fn read_creator_check(&mut self) -> bool {
        use std::io::Read;
        let Some((_, output)) = self.sit_command().and_then(|c| c.closing) else {
            return false;
        };
        if self.sitting.hot.closing != Some(super::phone::Closing::Pass) {
            return false;
        }
        let Some(binding) = &self.sitting.hot.backup_binding else {
            return false;
        };
        let mut options = std::fs::OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
        }
        let Ok(file) = options.open(output.with_extension("creator-check.json")) else {
            return false;
        };
        if !file
            .metadata()
            .is_ok_and(|m| m.is_file() && m.len() <= 8192)
        {
            return false;
        }
        let mut bytes = Vec::new();
        if file.take(8193).read_to_end(&mut bytes).is_err() || bytes.len() > 8192 {
            return false;
        }
        let Ok((got, codes)) =
            serde_json::from_slice::<(String, std::collections::BTreeMap<String, String>)>(&bytes)
        else {
            return false;
        };
        let Some(export) = &self.sitting.exported else {
            return false;
        };
        let plan_hash = format!("{:x}", Sha256::digest(&export.bytes));
        let infos = self.plate_infos();
        if *binding != got
            || !infos.iter().all(|i| {
                codes.get(&i.block)
                    == Some(&mr_codec::sitting::verify_code(&plan_hash, &i.block, &i.fp))
            })
        {
            return false;
        }
        // Its own status: the photo marks no plate (Brian 2026-12-06).
        if self.sitting.creator_photo.as_ref() != Some(binding) {
            self.sitting.creator_photo = Some(binding.clone());
            self.sitting.photo_offer = None;
        }
        true
    }

    /// Type a verify code (§W2-10 action 2): spaces removed and ASCII upper-cased, it must
    /// equal `XXXX-XXXX` or `XXXXXXXX` of this plate's code.
    pub fn type_verify_code(&mut self, plate: Plate, typed: &str) -> PlateReply {
        let Some(i) = self.plate_infos().into_iter().find(|i| i.plate == plate) else {
            return PlateReply {
                accepted: false,
                text: String::new(),
            };
        };
        let sha: String = self
            .sitting
            .exported
            .as_ref()
            .map(|e| {
                Sha256::digest(&e.bytes)
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect()
            })
            .unwrap_or_default();
        let code = mr_codec::sitting::verify_code(&sha, &i.block, &i.fp);
        let typed: String = typed
            .chars()
            .filter(|c| *c != ' ')
            .collect::<String>()
            .to_ascii_uppercase();
        if typed == code || typed == code.replace('-', "") {
            self.sitting.plates.states.insert(i.block, "code");
            PlateReply {
                accepted: true,
                text: fill(W2_V_02, &[("<TITLE>", &i.title)]),
            }
        } else {
            PlateReply {
                accepted: false,
                text: fill(W2_V_03, &[("<TITLE>", &i.title)]),
            }
        }
    }

    /// W2-V-04 for a plate: the sentence its holder types, and its hint.
    pub fn holder_prompt(&self, plate: Plate) -> Option<HolderPrompt> {
        let i = self.plate_infos().into_iter().find(|i| i.plate == plate)?;
        Some(HolderPrompt {
            text: fill(W2_V_04, &[("<holder>", &i.holder), ("<TITLE>", &i.title)]),
            hint: W2_V_04_HINT,
        })
    }

    /// Type the holder's sentence (§W2-10 action 3).
    pub fn type_holder_word(&mut self, plate: Plate, typed: &str) -> PlateReply {
        let Some(i) = self.plate_infos().into_iter().find(|i| i.plate == plate) else {
            return PlateReply {
                accepted: false,
                text: String::new(),
            };
        };
        let sentence = fill(W2_V_04, &[("<holder>", &i.holder), ("<TITLE>", &i.title)]);
        let sentence = sentence.strip_prefix("Type exactly: ").unwrap_or(&sentence);
        if fold(typed) == fold(sentence) {
            self.sitting.plates.states.insert(i.block, "word");
            PlateReply {
                accepted: true,
                text: fill(W2_V_05, &[("<TITLE>", &i.title)]),
            }
        } else {
            PlateReply {
                accepted: false,
                text: W2_V_06.to_owned(),
            }
        }
    }

    /// The `verify` command of a plate, in the exported folder.
    pub fn verify_command(&self, plate: Plate) -> Option<VerifyCommand> {
        self.plate_infos().iter().find(|i| i.plate == plate)?;
        let cmd = self.sit_command()?;
        Some(VerifyCommand {
            plan: cmd.plan,
            hand_back: cmd.hand_back,
            plate,
        })
    }

    /// Before a check spawns or shows a command (§W2-10 action 1): each of the plan and
    /// hand-back files that is absent is written with the draft's bytes, create-new; a file
    /// with other bytes, or a failed write, is W2-X-04 and nothing spawns. An empty `Err`:
    /// there is nothing to check.
    pub fn prepare_check(&self, plate: Plate) -> Result<VerifyCommand, String> {
        let cmd = self.verify_command(plate).ok_or_else(String::new)?;
        let (Some(e), Some(r)) = (&self.sitting.exported, &self.sitting.read) else {
            return Err(String::new());
        };
        let folder = e.exported_to.display().to_string();
        let refuse = |os: String| fill(W2_X_04, &[("<folder>", &folder), ("<os error>", &os)]);
        if let Some(a) = &e.approval {
            offline::publish_identical(&cmd.plan, a.to_string().as_bytes()).map_err(&refuse)?;
            offline::publish_identical(&cmd.hand_back, &r.bytes).map_err(refuse)?;
            return Ok(cmd);
        }
        for (path, bytes) in [(&cmd.plan, &e.bytes), (&cmd.hand_back, &r.bytes)] {
            match read_capped(path) {
                Ok(have) if &have == bytes => {}
                Ok(_) => {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    return Err(refuse(refugium_words::create::holds_another_file(&name)));
                }
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                    publish_missing_copy(path, bytes).map_err(&refuse)?;
                }
                Err(err) => return Err(refuse(err.to_string())),
            }
        }
        Ok(cmd)
    }

    /// What the section shows when `verify` is not spawned (§W2-6's forms, `verify`).
    pub fn verify_start_text(&self, plate: Plate, found: Found) -> Option<StartText> {
        let cmd = self.verify_command(plate)?;
        let (lead, command) = match self.platform() {
            Platform::Other => (W2_SI_05, cmd.relative_text()),
            Platform::Linux if !found.mr_sitting => (W2_SI_08, cmd.relative_text()),
            Platform::Linux if !found.terminal => (W2_SI_04, cmd.quoted_text()),
            Platform::Linux => return None,
        };
        Some(StartText {
            lines: vec![lead.to_owned()],
            command: Some(command),
        })
    }

    /// W2-SI-03 with the command: the terminal could not be started for a check.
    pub fn verify_spawn_failed_text(&self, plate: Plate, os_error: &str) -> Option<StartText> {
        Some(StartText {
            lines: vec![fill(W2_SI_03, &[("<os error>", os_error)])],
            command: Some(self.verify_command(plate)?.quoted_text()),
        })
    }

    /// Set the platform (tests; the app uses [`Platform::current`]).
    pub fn set_platform(&mut self, p: Platform) {
        self.sitting.platform = Some(p);
    }

    /// The platform.
    pub fn platform(&self) -> Platform {
        self.sitting.platform.unwrap_or_else(Platform::current)
    }

    /// The folder chosen for the sitting (W2-6).
    pub fn sitting_folder(&self) -> Option<&Path> {
        self.sitting.folder.as_deref()
    }

    /// Choose the sitting folder; it is used by the next export only (W2-6).
    pub fn choose_sitting_folder(&mut self, folder: PathBuf) {
        self.sitting.folder = Some(folder);
    }

    /// The folder the exported plan was written to.
    pub fn exported_to(&self) -> Option<&Path> {
        self.sitting
            .exported
            .as_ref()
            .map(|e| e.exported_to.as_path())
    }

    /// The exported plan's bytes.
    pub fn exported_plan(&self) -> Option<&[u8]> {
        self.sitting.exported.as_ref().map(|e| e.bytes.as_slice())
    }

    /// The exported plan's `sit` arguments.
    pub fn sit_command(&self) -> Option<SitCommand> {
        let e = self.sitting.exported.as_ref()?;
        // No approval, no command: the plan is never a file mr-sitting could be handed.
        let approval = e.approval.as_ref()?;
        let exchange_id = offline::digest(approval);
        Some(SitCommand {
            plan: e.exported_to.join(offline::filename(approval)),
            hand_back: e
                .exported_to
                .join(format!("refugium-handback-{exchange_id}.txt")),
            // §W2-6: every plan adds the closing pair.
            closing: Some((
                e.exported_to
                    .join(format!("refugium-closing-in-{exchange_id}.txt")),
                e.exported_to
                    .join(format!("refugium-closing-out-{exchange_id}.txt")),
            )),
        })
    }

    /// What the section shows when mr-gui does not spawn a terminal (§W2-6): by platform and
    /// by the programs found. `None` on Linux with both found (the caller spawns).
    pub fn sitting_start_text(&self, found: Found) -> Option<StartText> {
        let cmd = self.sit_command()?;
        let (lead, command) = match self.platform() {
            Platform::Other => (W2_SI_05, cmd.relative_text()),
            Platform::Linux if !found.mr_sitting => (W2_SI_08, cmd.relative_text()),
            Platform::Linux if !found.terminal => (W2_SI_04, cmd.quoted_text()),
            Platform::Linux => return None,
        };
        // `<id>` is the approval digest (spec 3.1 SH-5), as in `refugium-approval-<id>.json`.
        // Without an approval there is no command to show: it passes the approval (DS-16).
        let id = offline::digest(self.sitting.exported.as_ref()?.approval.as_ref()?);
        Some(StartText {
            lines: vec![lead.replace("<id>", &id)],
            command: Some(command),
        })
    }

    /// W2-SI-02 with the command: the terminal started.
    pub fn started_text(&self) -> Option<StartText> {
        Some(StartText {
            lines: vec![W2_SI_02.to_owned()],
            command: Some(self.sit_command()?.quoted_text()),
        })
    }

    /// W2-SI-03 with the command of W2-SI-04: the terminal could not be started.
    pub fn spawn_failed_text(&self, os_error: &str) -> Option<StartText> {
        Some(StartText {
            lines: vec![fill(W2_SI_03, &[("<os error>", os_error)])],
            command: Some(self.sit_command()?.quoted_text()),
        })
    }

    /// Read the hand-back (§W2-7): the file at the default path, or `from`, a file the
    /// holder chose. Called by the button, and by mr-gui's watch when the file appears (H-12).
    pub fn read_handback(&mut self, from: Option<&Path>) -> ReadOutcome {
        if let Some(result) = self.offline_return_path() {
            // A check shown belongs to the file just read, never to an earlier one.
            self.sitting.pending = None;
            let read = read_capped(from.unwrap_or(&result))
                .map_err(|e| e.to_string())
                .and_then(|v| {
                    serde_json::from_slice(&v).map_err(|_| offline::NOT_A_RESULT.to_owned())
                })
                .and_then(|v| self.import_offline(&v, from.is_none_or(|p| p == result.as_path())));
            return match read {
                Ok(()) => ReadOutcome::Read,
                Err(e) => ReadOutcome::Refused(e),
            };
        }
        let Some(e) = self.sitting.exported.clone() else {
            return ReadOutcome::Refused(String::new());
        };
        let Some(cmd) = self.sit_command() else {
            return ReadOutcome::Refused(String::new());
        };
        let path = from.map_or(cmd.hand_back, Path::to_path_buf);
        let shown = path.display().to_string();
        let bytes = match read_capped(&path) {
            Ok(b) => b,
            Err(err) => {
                return ReadOutcome::Refused(fill(
                    W2_HB_01,
                    &[("<path>", &shown), ("<os error>", &err.to_string())],
                ));
            }
        };
        let hb = match handback::parse(&bytes) {
            Ok(h) => h,
            Err(err) => {
                return ReadOutcome::Refused(fill(
                    W2_HB_02,
                    &[
                        ("<path>", &shown),
                        ("<n>", &err.line.to_string()),
                        ("<reason>", &err.reason),
                    ],
                ));
            }
        };
        let Ok(plan) = plan::parse(&e.bytes) else {
            return ReadOutcome::Refused(String::new());
        };
        let sha: String = Sha256::digest(&e.bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let differs = if hb.plan_id != e.plan_id {
            Some("plan-id")
        } else if hb.plan_sha256 != sha {
            Some("plan-sha256")
        } else if hb.network != plan.network {
            Some("network")
        } else {
            None
        };
        if let Some(what) = differs {
            return ReadOutcome::Refused(fill(
                W2_HB_03,
                &[
                    ("<path>", &shown),
                    ("<plan-id, plan-sha256 or network>", what),
                ],
            ));
        }
        if let Some(what) = answers(&plan, &hb) {
            return ReadOutcome::Refused(fill(
                W2_HB_04,
                &[("<path>", &shown), ("<what differs>", &what)],
            ));
        }
        // Re-delivery of the accepted file must preserve the wallet and its checks.
        if self.handback_bytes() == Some(bytes.as_slice()) {
            return ReadOutcome::Read;
        }
        self.sitting.advance_after_read =
            self.current_step() == self.seat_step() && self.minted().is_none();
        self.keep_handback(&plan, &hb, bytes);
        ReadOutcome::Read
    }

    /// Keep a hand-back that answers the plan (§W2-7 "On success").
    fn keep_handback(&mut self, plan: &plan::Plan, hb: &handback::HandBack, bytes: Vec<u8>) {
        let mut notice = vec![W2_HB_05.to_owned()];
        if hb.networked {
            notice.push(networked_text(refugium_node::node::Network::session()));
        }
        let mut read = Vec::new();
        let mut moved = Vec::new();
        for (pk, hk) in plan.keys.iter().zip(&hb.keys) {
            if pk.letter.is_some() {
                continue;
            }
            // The plan key's own seed, while it is still brought: a change since the
            // export gives its letter to no other seed (§W2-7).
            let Some(s) = self.brought_seed_of(pk) else {
                continue;
            };
            read.push((s, hk.letter));
            self.letters.force(s, hk.letter);
            // Any other seed holding it
            // (one lettered since the export) takes a new letter by §W2-2's Defaults,
            // as an answer moves it, so no two seeds share a letter.
            for r in self.build_seeds() {
                if r == s || self.letters.get(r) != Some(hk.letter) {
                    continue;
                }
                self.letters.held.retain(|(h, _)| *h != r);
                moved.push((r, hk.letter, s));
            }
        }
        // A hand-back whose bytes differ from the kept one clears every plate's state.
        if self.sitting.plates.for_bytes != bytes {
            self.sitting.plates.states.clear();
            self.sitting.plates.for_bytes.clone_from(&bytes);
        }
        self.sitting.read = Some(ReadBack {
            bytes,
            notice,
            letters: read,
        });
        // A new hand-back asks the phone wallet question afresh (§W2-12).
        self.sitting.hot.declined = false;
        self.sitting.stale = false;
        self.changed(false);
        // W2-S-14 under a drawn or grown seed so moved (the sync above gave its new letter).
        self.letter_moved = moved.into_iter().find_map(|(o, from, b)| {
            matches!(self.makes.get(o), Some(Make::Draws | Make::Grown))
                .then(|| self.letters.get(o).map(|to| (o, from, to, b)))
                .flatten()
        });
    }

    /// The lines under W2-HB-05 after a hand-back is read: W2-HB-05, W2-HB-W1, W2-HB-07.
    pub fn handback_notice(&self) -> Vec<String> {
        self.sitting
            .read
            .as_ref()
            .map(|r| r.notice.clone())
            .unwrap_or_default()
    }

    /// The bytes of the hand-back read.
    pub fn handback_bytes(&self) -> Option<&[u8]> {
        self.sitting.read.as_ref().map(|r| r.bytes.as_slice())
    }

    /// A seed's letter line: W2-S-06, or W2-S-07 with its read letter (§W2-2 item 4, §W2-7).
    pub fn seed_letter_text(&self, s: SeedId) -> Option<String> {
        let read = self
            .sitting
            .read
            .as_ref()
            .and_then(|r| r.letters.iter().find(|(x, _)| *x == s));
        match read {
            Some((_, l)) => Some(fill(W2_S_07, &[("<L>", &l.to_string())])),
            None => self.seed_letter_line(s).map(str::to_owned),
        }
    }

    /// "The sitting" (W2-6); `None` while no seed is a sitting seed.
    pub fn sitting_section(&self, node: &Node) -> Option<SittingSection> {
        if self.entry != Entry::BuildMyOwn || !self.any_make(|_| true) {
            return None;
        }
        let warning = (node.state() != &NodeState::Synced && self.minted.is_none())
            .then(|| fill(W2_X_05, &[("<state>", node.state().name())]));
        Some(SittingSection {
            body: W2_SI_01,
            buttons: vec![
                SittingButton {
                    label: CHOOSE_FOLDER,
                    primary: false,
                },
                SittingButton {
                    label: EXPORT_BUTTON,
                    primary: true,
                },
            ],
            warning,
            refusal: self.sitting.refusal.clone(),
            stale: self.sitting.stale.then_some(W2_HB_06),
        })
    }

    /// The anchor call due (§W2-9 "Current while no path result exists"): a hand-back is
    /// read and neither step 3's result nor the anchor call's is kept. The caller runs it
    /// on a `STACK_BYTES` thread ([`run::run_path_call`]) and gives the result to
    /// [`Self::finish_anchor_call`], and does not ask again while a call runs.
    pub fn anchor_call_due(&self) -> Option<PathCall> {
        if self.sitting.read.is_none()
            || self.path.is_some()
            || self.sitting.anchor.is_some()
            || self.sitting.anchor_refused.as_ref() == Some(&self.path_generation)
            || self.step3_gate_off().is_some()
        {
            return None;
        }
        Some(PathCall {
            inputs: self.inputs(),
            tip: sitting_anchor()?,
            generation: self.path_generation.clone(),
        })
    }

    /// The anchor call's result: kept apart from step 3's, dropped when a change to steps
    /// 1 to 3 came after the call began. The hand-back's verdict is recomputed at once.
    pub fn finish_anchor_call(&mut self, done: PathDone) {
        if done.generation != self.path_generation {
            return;
        }
        if done.result.is_none() {
            self.sitting.anchor_refused = Some(self.path_generation.clone());
        }
        self.sitting.anchor = done.result;
        self.refresh_handback();
    }

    /// The hand-back's verdict (§W2-9): `None` while none is read.
    fn handback_verdict(&self) -> Option<Verdict> {
        let (Some(e), Some(_)) = (&self.sitting.exported, &self.sitting.read) else {
            return None;
        };
        let Some(called) = self.path.as_ref().or(self.sitting.anchor.as_ref()) else {
            return Some(Verdict::Window);
        };
        let line = called
            .panel
            .top()
            .into_iter()
            .find(|l| l.starts_with(PATH_LINE_PREFIX))
            .filter(|_| called.is_path_refusal());
        let same = line
            .and_then(|l| self.build_plan(l, &e.plan_id).ok())
            .is_some_and(|p| plan::write(&p) == e.bytes);
        Some(if same {
            Verdict::Current
        } else {
            Verdict::Stale
        })
    }

    /// The seats of the sitting seeds.
    fn sitting_seats(&self) -> Vec<usize> {
        self.seat_seeds()
            .iter()
            .enumerate()
            .filter(|(_, s)| self.makes.get(**s).is_some())
            .map(|(j, _)| j)
            .collect()
    }

    /// Recompute the hand-back's standing after a change or a path result: the key fields
    /// of the sitting seats are filled while it is current, empty in the window and when
    /// it is stale (then it is dropped and W2-HB-06 shows).
    pub(super) fn refresh_handback(&mut self) {
        let Some(v) = self.handback_verdict() else {
            return;
        };
        let seats = self.sitting_seats();
        for j in &seats {
            if let Some(k) = self.keys.get_mut(*j) {
                *k = KeyField::default();
            }
        }
        self.apply_verdict(v);
        if let Some(ClearedNotice::Seats(set)) = &mut self.cleared {
            set.retain(|s| !seats.contains(s));
            if set.is_empty() {
                self.cleared = None;
            }
        }
    }

    fn apply_verdict(&mut self, v: Verdict) {
        match v {
            Verdict::Window => {}
            Verdict::Stale => {
                self.sitting.advance_after_read = false;
                self.sitting.read = None;
                self.sitting.stale = true;
            }
            Verdict::Current => {
                if let Some(r) = &self.sitting.read {
                    let bytes = r.bytes.clone();
                    self.fill_keys(&bytes);
                }
                if std::mem::take(&mut self.sitting.advance_after_read)
                    && self.current_step() == self.seat_step()
                    && self.all_records()
                    && self
                        .phone_notice()
                        .is_none_or(|notice| notice.action.is_none())
                {
                    self.open_step(self.seat_step() + 1);
                }
            }
        }
    }

    /// A reloaded item's key fields: the saved hand-back's records, with no anchor call
    /// (the item was Minted from exactly these; replay and the label run need them).
    pub(super) fn fill_keys_from_read(&mut self) {
        if let Some(r) = &self.sitting.read {
            let bytes = r.bytes.clone();
            self.fill_keys(&bytes);
        }
    }

    /// Each sitting seat's key field: the hand-back's `record` line, verbatim.
    fn fill_keys(&mut self, bytes: &[u8]) {
        let text = String::from_utf8_lossy(bytes).into_owned();
        for line in text.lines() {
            let Some(rec) = line.strip_prefix("record @") else {
                continue;
            };
            let Some((j, value)) = rec.split_once('=') else {
                continue;
            };
            let Ok(j) = j.parse::<usize>() else {
                continue;
            };
            if let Some(k) = self.keys.get_mut(j) {
                k.text = value.to_owned();
                k.refusal = None;
                k.cleared = false;
                k.record = Some(format!("@{j}={value}"));
            }
        }
    }

    /// §W2-9 `root_record`: the hand-back's bytes when it has a `root` block.
    pub(super) fn root_record_bytes(&self) -> Option<Vec<u8>> {
        let r = self.sitting.read.as_ref()?;
        let hb = handback::parse(&r.bytes).ok()?;
        (!hb.roots.is_empty()).then(|| r.bytes.clone())
    }

    /// §W2-9 `accept_grown_cosigner`: a Co-signer seed is grown.
    pub(super) fn grown_cosigner(&self) -> bool {
        self.build_seeds()
            .into_iter()
            .any(|s| s.kind == SeedKind::Cosigner && self.makes.get(s) == Some(Make::Grown))
    }

    /// Step 3's seat paths for Export (§W2-5 "Seat paths"): step 3's result, else the
    /// anchor call's, made here and kept apart from step 3's.
    fn export_line(&mut self, node: &Node, api: &dyn CreateApi) -> Result<String, Vec<String>> {
        let refused = |mut more: Vec<String>| {
            more.insert(0, W2_X_01.to_owned());
            more
        };
        if let Some(g) = self.step3_gate_off() {
            return Err(refused(g.reason.into_iter().collect()));
        }
        if self.path.is_none() && self.sitting.anchor.is_none() {
            let c = PathCall {
                inputs: self.inputs(),
                tip: sitting_anchor().ok_or_else(|| refused(Vec::new()))?,
                generation: self.path_generation.clone(),
            };
            let done = run::run_path_call(c, api);
            if let Some(t) = done.refusal {
                return Err(refused(vec![t]));
            }
            self.sitting.anchor = done.result;
        }
        let _ = node;
        if let Some(t) = &self.path_text {
            return Err(refused(vec![t.clone()]));
        }
        let called = self
            .path
            .as_ref()
            .or(self.sitting.anchor.as_ref())
            .ok_or_else(|| refused(Vec::new()))?;
        let line = called
            .panel
            .top()
            .into_iter()
            .find(|l| l.starts_with(PATH_LINE_PREFIX));
        match (called.is_path_refusal(), line) {
            (true, Some(l)) => Ok(l.to_owned()),
            _ => {
                let shown = Shown::new(called.shown_code(), called.panel.clone());
                Err(refused(shown.lead().to_vec()))
            }
        }
    }

    /// A seed's I1 `person` and `role` (§W2-5 "Person and role"); `None` with no role token.
    pub(super) fn plan_person(&self, s: SeedId) -> Option<(String, &'static str)> {
        let token = menu::derive::token(&self.people, s.person)?;
        Some(match s.kind {
            SeedKind::Emergency => (format!("{token}-emergency"), "creator"),
            SeedKind::Creator => (token, "creator"),
            SeedKind::Cosigner => (token, "cosigner"),
            SeedKind::Heir => (token, "heir"),
        })
    }

    /// Planned first-card kit copies, in typed seat order before Mint. Each listed
    /// kit receives the MR1 card and MK1 plates for seats its own seeds cannot fill.
    /// An executor-mode heir receives neither. Extra storage outside kits is separate.
    pub fn sitting_public_kits(&self) -> Vec<(String, Vec<usize>)> {
        let seats = self.seat_seeds();
        let seeds = self.build_seeds();
        let mut kits = Vec::new();
        for id in self.people.ids() {
            let mine: Vec<_> = seeds.iter().copied().filter(|s| s.person == id).collect();
            let roles = self.people.roles(id);
            for &role in &roles {
                if role == super::Role::Heir
                    && matches!(self.person_heir_card(id), super::HeirCard::Executor(_))
                {
                    continue;
                }
                let held = menu::derive::listed_seeds(&mine, role);
                let keys = seats
                    .iter()
                    .enumerate()
                    .filter_map(|(j, seed)| (!held.contains(seed)).then_some(j))
                    .collect();
                let mut title = self.person_title(id);
                if roles.len() > 1 {
                    title.push_str(&format!(" ({})", role.label()));
                }
                kits.push((title, keys));
            }
        }
        kits
    }

    /// Refuge names and the distinct public key seats used across their paths.
    pub fn sitting_refuge_seats(&self) -> Vec<(String, Vec<usize>)> {
        let seats = menu::derive::seats(&self.people, &self.plane);
        let mut paths = seats.paths.into_iter();
        self.plane
            .ordered()
            .into_iter()
            .map(|refuge| {
                let mut used: Vec<_> = paths.by_ref().take(refuge.paths.len()).flatten().collect();
                used.sort_unstable();
                used.dedup();
                (self.plane.name(refuge.id), used)
            })
            .collect()
    }

    /// The display name belonging to an exported person's stable token.
    pub fn sitting_holder(&self, token: &str) -> String {
        self.people
            .ids()
            .into_iter()
            .find(|&id| {
                menu::derive::token(&self.people, id).as_deref()
                    == Some(token.trim_end_matches("-emergency"))
            })
            .map_or_else(|| token.to_owned(), |id| self.person_title(id))
    }

    /// Match the full seat list as well as holder and role. An edited wallet
    /// can have the same people but assign their numbered seeds differently.
    fn brought_seed_of(&self, pk: &plan::Key) -> Option<SeedId> {
        let seats = self.seat_seeds();
        let seed = *seats.get(usize::try_from(pk.seats.first()?.seat).ok()?)?;
        let current = seats
            .iter()
            .enumerate()
            .filter_map(|(i, &s)| (s == seed).then_some(i));
        (self.makes.get(seed) == Some(Make::Existing)
            && self
                .plan_person(seed)
                .is_some_and(|(p, r)| p == pk.person && r == pk.role)
            && current.eq(pk.seats.iter().map(|slot| slot.seat as usize)))
        .then_some(seed)
    }

    /// The I1 plan of the sitting seeds, with plan-id `plan_id` (§W2-5); the X-02 text
    /// when a seed has no letter or a person no role.
    fn build_plan(&self, line: &str, plan_id: &str) -> Result<plan::Plan, Vec<String>> {
        let seat_seeds = self.seat_seeds();
        let mut keys = Vec::new();
        let mut mask = Vec::new();
        for s in self.build_seeds() {
            let Some(make) = self.makes.get(s) else {
                continue;
            };
            let missing = |what: &str| {
                vec![fill(
                    W2_X_02,
                    &[
                        ("<seed title>", &self.seed_title(s)),
                        ("<letter or role>", what),
                    ],
                )]
            };
            let letter = self.letters.get(s);
            if letter.is_none() && make != Make::Existing {
                return Err(missing("letter"));
            }
            let Some((person, role)) = self.plan_person(s) else {
                return Err(missing("role"));
            };
            let mut seats_of = Vec::new();
            for (j, sd) in seat_seeds.iter().enumerate() {
                if *sd == s {
                    let path = seats::seat_path(line, j)
                        .ok_or_else(|| vec![W2_X_01.to_owned()])?
                        .replace('\'', "h");
                    seats_of.push(plan::Seat {
                        seat: u32::try_from(j).unwrap_or(0),
                        path,
                    });
                }
            }
            let make = match make {
                Make::Draws => plan::Make::Draws,
                Make::Existing => plan::Make::Existing,
                _ => {
                    mask.extend(letter);
                    plan::Make::GrownRoot(1)
                }
            };
            keys.push(plan::Key {
                letter: if make == plan::Make::Existing {
                    None
                } else {
                    letter
                },
                person,
                role: role.to_owned(),
                make,
                seats: seats_of,
            });
        }
        mask.sort_unstable();
        let mut roots = Vec::new();
        if !mask.is_empty() {
            let creator = self
                .people
                .ids()
                .into_iter()
                .find(|p| self.people.has(*p, super::Role::Creator))
                .and_then(|p| menu::derive::token(&self.people, p));
            let Some(person) = creator else {
                return Err(vec![fill(
                    W2_X_02,
                    &[("<seed title>", "Root 1"), ("<letter or role>", "role")],
                )]);
            };
            roots.push(plan::Root {
                number: 1,
                letters: mask,
                person,
                role: "creator".to_owned(),
            });
        }
        Ok(plan::Plan {
            network: crate::restore::session_network().as_str().to_owned(),
            plan_id: plan_id.to_owned(),
            roots,
            keys,
            // W1T §T19.7's `record-seed` blocks: FOLLOWUPS `w2-b-record-seed-blocks`.
            records: Vec::new(),
            hot: self.plan_hot(),
            key_a_line: None,
        })
    }

    /// The plan's bytes and plan-id for export time `t` (§W2-5 `plan-id`).
    fn plan_at(&self, line: &str, t: u64) -> Result<(Vec<u8>, String), Vec<String>> {
        let mut p = self.build_plan(line, "00000000")?;
        let mut h = Sha256::new();
        h.update(plan::write(&p));
        h.update(t.to_string().as_bytes());
        let d = h.finalize();
        let id = d[..4]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        p.plan_id.clone_from(&id);
        Ok((plan::write(&p), id))
    }

    /// Press Export (§W2-5, §W2-6). Makes the anchor call on this thread, which
    /// the caller gives `STACK_BYTES` of stack, when step 3 has no result.
    pub fn export_plan(&mut self, node: &Node, api: &dyn CreateApi) -> ExportOutcome {
        let out = self.export_inner(node, api);
        self.sitting.refusal = match &out {
            ExportOutcome::Refused(l) => l.clone(),
            _ => Vec::new(),
        };
        out
    }

    fn export_inner(&mut self, node: &Node, api: &dyn CreateApi) -> ExportOutcome {
        if self.entry != Entry::BuildMyOwn || !self.any_make(|_| true) {
            return ExportOutcome::Refused(Vec::new());
        }
        let line = match self.export_line(node, api) {
            Ok(l) => l,
            Err(l) => return ExportOutcome::Refused(l),
        };
        self.refresh_handback();
        if let Err(l) = self.build_plan(&line, "00000000") {
            return ExportOutcome::Refused(l);
        }
        let Some(folder) = self.sitting.folder.clone() else {
            return ExportOutcome::PickFolder;
        };
        // RW-2 (spec 4.1, SH-5): no text plan file is written; the plan lives in the
        // approval (`plan`), and the folder is where the approval goes. A folder the approval
        // could not be written to is refused here, as the plan file's write was (W2-X-03).
        let probe = folder.join(format!(".refugium-write-probe-{}", std::process::id()));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&probe)
        {
            Ok(_) => {
                let _ = std::fs::remove_file(&probe);
            }
            Err(e) => {
                return ExportOutcome::Refused(vec![fill(
                    W2_X_03,
                    &[
                        ("<folder>", &folder.display().to_string()),
                        ("<os error>", &e.to_string()),
                    ],
                )]);
            }
        }
        // The plan as it would be exported now, with the exported plan's plan-id: the
        // same bytes in the same folder write nothing (§W2-6).
        let unchanged = self
            .sitting
            .exported
            .as_ref()
            .filter(|e| e.exported_to == folder)
            .and_then(|e| {
                let mut p = self.build_plan(&line, &e.plan_id).ok()?;
                p.plan_id.clone_from(&e.plan_id);
                (plan::write(&p) == e.bytes).then(|| folder.clone())
            });
        if let Some(p) = unchanged {
            return ExportOutcome::Unchanged(p);
        }
        // A launched approval (not yet imported) is never dropped by an export of a changed plan
        // (Brian 2026-12-06): set it aside first.
        if self
            .sitting
            .exported
            .as_ref()
            .is_some_and(|e| e.approval.is_some() && e.accepted.is_none())
        {
            return ExportOutcome::Refused(vec![offline::HELD_EXPORT.to_owned()]);
        }
        // A card whose Mint sent `hot_*` fields: its exchange reads the hand-back this export
        // makes obsolete (§W2-9), so the card goes as at a change at steps 1 to 4.
        let phone_card = self.minted.is_some() && self.hot_request().is_some();
        let (bytes, id) = match self.plan_at(&line, self.now) {
            Ok(v) => v,
            Err(l) => return ExportOutcome::Refused(l),
        };
        self.forget_result_check();
        self.sitting.import_banner = None;
        self.sitting.import_skipped = false;
        self.sitting.walk = None;
        self.sitting.holders = None;
        self.sitting.backup_status = None;
        self.sitting.wallet_state = None;
        self.sitting.kits_open = false;
        self.sitting.kits_menu = None;
        self.sitting.kits_add = None;
        self.sitting.k2 = None;
        self.sitting.k1_screen = false;
        self.sitting.exported = Some(Exported {
            approval: None,
            accepted: None,
            bytes,
            plan_id: id,
            exported_to: folder.clone(),
        });
        // A hand-back of an earlier plan is obsolete (§W2-9).
        self.sitting.read = None;
        self.sitting.stale = false;
        if phone_card {
            self.clear_card();
            self.fall_back();
        }
        for j in self.sitting_seats() {
            if let Some(k) = self.keys.get_mut(j) {
                *k = KeyField::default();
            }
        }
        ExportOutcome::Written(folder)
    }
}

// ---- A9: Receive's plate warnings and the root label plate (§W2-10, §W2-11) --------

/// The action that opens the label plate offer (§W2-11).
pub const LABEL_OFFER_ACTION: &str = refugium_words::create::LABEL_OFFER_ACTION;
/// T24's confirm action (§W2-11 item 1).
pub const LABEL_ADD_ACTION: &str = refugium_words::create::LABEL_ADD_ACTION;
/// T24's cancel action (§W2-11 item 1).
pub const LABEL_CANCEL_ACTION: &str = refugium_words::create::LABEL_CANCEL_ACTION;

/// The label plate offer on steps 5 and 6: W2-L-01 and its action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelOffer {
    /// W2-L-01.
    pub body: &'static str,
    /// [`LABEL_OFFER_ACTION`].
    pub action: &'static str,
}

/// T24's warning with its two actions (§W2-11 item 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelConfirm {
    /// mr's text (`t24_label_warning(1)`).
    pub warning: String,
    /// [`LABEL_ADD_ACTION`].
    pub add: &'static str,
    /// [`LABEL_CANCEL_ACTION`].
    pub cancel: &'static str,
}

/// What "Add the label plate" gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LabelOutcome {
    /// No offer was open (no card, no root block, or the label already added).
    NotOffered,
    /// The second run's kits replaced the first's (W2-L-03).
    Added,
    /// The run was refused or changed the card: its text (W2-L-02 or the refusal).
    Refused(String),
}

impl CreateModel {
    /// The label plate offer (§W2-11): a card is Minted, the hand-back has a `root`
    /// block, the first Mint's tip and clock are kept and the label is not added.
    pub fn label_offer(&self) -> Option<LabelOffer> {
        (self.entry == Entry::BuildMyOwn
            && self.minted.is_some()
            && !self.sitting.label
            && self.sitting.mint_at.is_some()
            && self.root_record_bytes().is_some())
        .then_some(LabelOffer {
            body: W2_L_01,
            action: LABEL_OFFER_ACTION,
        })
    }

    /// T24's warning with "Add the label plate" and "Cancel" (§W2-11 item 1).
    pub fn label_confirm(&self) -> Option<LabelConfirm> {
        self.label_offer().map(|_| LabelConfirm {
            warning: mr_codec::error::t24_label_warning(1),
            add: LABEL_ADD_ACTION,
            cancel: LABEL_CANCEL_ACTION,
        })
    }

    /// The Mint's inputs with the first Mint's clock, and its tip (§W2-11 item 2).
    pub(super) fn label_inputs(&self) -> Option<(run::Inputs, Tip)> {
        let (blocks, mediantime, now) = self.sitting.mint_at?;
        let mut inputs = self.inputs();
        if let Some(s) = inputs.shapes.as_mut() {
            s.now = now;
        }
        Some((inputs, Tip { blocks, mediantime }))
    }

    /// "Add the label plate" (§W2-11 items 2 to 4): the request again at the first Mint's
    /// tip and clock with `root_label_set_id`.
    pub fn add_label_plate(&mut self, api: &dyn CreateApi) -> LabelOutcome {
        if self.label_offer().is_none() {
            return LabelOutcome::NotOffered;
        }
        self.sitting.label_refusal = None;
        let Some((inputs, tip)) = self.label_inputs() else {
            return LabelOutcome::NotOffered;
        };
        match run::label_call(&inputs, tip, api) {
            Err(text) => LabelOutcome::Refused(text),
            Ok(called) => self.take_label(called),
        }
    }

    /// W2-11 items 3 and 4 for the second run's result.
    pub(super) fn take_label(&mut self, called: Called) -> LabelOutcome {
        let Some(card) = called.card.as_ref().filter(|_| called.code == 0) else {
            let top: Vec<&str> = called.panel.top();
            return LabelOutcome::Refused(top.join("\n"));
        };
        let Some(first) = self.minted.as_ref().map(|m| &m.view) else {
            return LabelOutcome::NotOffered;
        };
        let differs = if card.set_id != first.set_id {
            Some(refugium_words::create::THE_SET_ID_DIFFERS.to_owned())
        } else {
            let n = first.strings.len().max(card.strings.len());
            (0..n)
                .find(|i| first.strings.get(*i) != card.strings.get(*i))
                .map(|i| refugium_words::create::card_string_differs(i + 1))
        };
        if let Some(what) = differs {
            let text = fill(W2_L_02, &[("<what differs>", &what)]);
            self.sitting.label_refusal = Some(text.clone());
            return LabelOutcome::Refused(text);
        }
        if let Some(m) = self.minted.as_mut() {
            m.stdout = called.stdout;
            // Step 6's list reads the kits again (the label plate joins it).
            m.rows.replace(None);
            m.inventory_id.take();
        }
        self.sitting.label = true;
        LabelOutcome::Added
    }

    /// W2-L-03 while root 1's label plate is added (step 6 shows it).
    pub fn label_added_text(&self) -> Option<&'static str> {
        (self.sitting.label && self.minted.is_some()).then_some(W2_L_03)
    }

    /// W2-L-02 after a run that changed the card; it goes with the next run.
    pub fn label_refusal(&self) -> Option<String> {
        self.sitting.label_refusal.clone()
    }

    /// The warnings Receive shows for this draft's plates still `verified no` (W2-V-07),
    /// one per plate, in step 4's order.
    pub fn receive_plate_warnings(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .plate_infos()
            .into_iter()
            .filter(|i| {
                self.active_plate_state(&i.block).is_none() && !self.verified_seed_copy(i.plate)
            })
            .map(|i| fill(W2_V_07, &[("<TITLE>", &i.title), ("<holder>", &i.holder)]))
            .collect();
        // §W2-10 "Receive": a card made with a phone wallet whose closing check is not passed.
        let with_phone = self
            .sitting
            .exported
            .as_ref()
            .is_some_and(|e| plan::parse(&e.bytes).is_ok_and(|p| p.hot.is_some()))
            && self
                .sitting
                .read
                .as_ref()
                .is_some_and(|r| handback::parse(&r.bytes).is_ok_and(|h| h.hot.is_some()));
        if with_phone {
            match self.sitting.hot.closing {
                None => out.push(super::W2_C_01.to_owned()),
                Some(super::phone::Closing::Fail) => out.push(super::W2_C_06.to_owned()),
                Some(super::phone::Closing::Pass) => {}
            }
        }
        out
    }

    /// W2-V-07 for a Receive read of `card` (its strings) when `card` is the card this window
    /// Minted in this window and has not replaced since (W2-10 "Receive", text (4')):
    /// [`Self::receive_plate_warnings`]; empty for any other card or while none was Minted.
    pub fn receive_warnings_for(&self, card: &[String]) -> Vec<String> {
        let lines = |v: &[String]| -> Vec<String> {
            v.iter()
                .map(|l| l.trim().to_owned())
                .filter(|l| !l.is_empty())
                .collect()
        };
        let kept = lines(&self.sitting.kept_card);
        if !kept.is_empty() && kept == lines(card) {
            self.receive_plate_warnings()
        } else {
            Vec::new()
        }
    }
}

/// The most bytes a hand-back read takes (§W2-7 item 1).
const HANDBACK_MAX_BYTES: u64 = 1_048_576;

/// Read a bounded regular file. On Unix, reject symlinks and open nonblocking so a FIFO cannot stall the GUI.
fn read_capped(path: &Path) -> std::io::Result<Vec<u8>> {
    read_regular_bounded(path, HANDBACK_MAX_BYTES)
}

/// Refuse non-file input without blocking the GUI. Enforce the byte limit on the opened file.
pub fn read_regular_bounded(path: &Path, limit: u64) -> std::io::Result<Vec<u8>> {
    use std::io::Read as _;
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    // A folder opens only with backup semantics on Windows; without it the open fails with
    // "Access is denied" before the regular-file check below can name it.
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS);
    }
    let f = options.open(path)?;
    if !f.metadata()?.is_file() {
        return Err(std::io::Error::other(
            refugium_words::create::NOT_A_REGULAR_FILE,
        ));
    }
    let mut v = Vec::new();
    f.take(limit + 1).read_to_end(&mut v)?;
    if v.len() as u64 > limit {
        return Err(std::io::Error::other(if limit == HANDBACK_MAX_BYTES {
            refugium_words::create::FILE_IS_LARGER_THAN_1_048.to_owned()
        } else {
            refugium_words::create::file_is_larger_than_bytes(limit)
        }));
    }
    Ok(v)
}

// The preceding read saw a missing file. Another writer may have won since
// then, so publish atomically without ever removing the destination.
fn publish_missing_copy(path: &Path, bytes: &[u8]) -> Result<(), String> {
    offline::publish_identical(path, bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::create::Role;
    use crate::create::menu::{Band, path::PathKind};

    #[test]
    fn sitting_copy_does_not_remove_a_concurrent_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("plan");
        // Another writer won between the missing-file check and publication.
        std::fs::write(&path, b"other plan").unwrap();
        assert!(publish_missing_copy(&path, b"this plan").is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"other plan");

        let fresh = folder.path().join("fresh");
        publish_missing_copy(&fresh, b"this plan").unwrap();
        assert_eq!(std::fs::read(&fresh).unwrap(), b"this plan");
    }

    #[test]
    fn pending_handback_advance_is_one_shot() {
        let mut m = CreateModel::new();
        m.current = m.seat_step();
        m.sitting.advance_after_read = true;
        m.apply_verdict(Verdict::Window);
        assert!(m.sitting.advance_after_read);
        m.apply_verdict(Verdict::Stale);
        assert!(!m.sitting.advance_after_read);
        assert!(m.sitting.stale);

        m.sitting.advance_after_read = true;
        assert!(m.open_step(1));
        assert!(!m.sitting.advance_after_read);

        m.current = m.seat_step();
        m.sitting.advance_after_read = true;
        assert!(!m.all_records());
        m.apply_verdict(Verdict::Current);
        assert!(!m.sitting.advance_after_read);
        assert_eq!(m.current_step(), m.seat_step());
    }

    /// W2-X-02: a sitting seed with no letter is refused, naming the seed (row
    /// `w2p_export_refusal_missing`'s unit leg: the model's public calls never leave a
    /// seed with no letter while step 3's gate is on).
    #[test]
    fn export_refusal_missing_letter() {
        let mut m = CreateModel::new();
        let a = m.people()[0];
        m.set_person_name(a, "Alice");
        let b = m.add_person();
        m.set_person_name(b, "Bob");
        m.tick_role(b, Role::Cosigner, true);
        let v = m.add_refuge(Band::Vault).unwrap();
        m.open_picker(v);
        m.picker_tick(a, true);
        m.picker_tick(b, true);
        m.picker_choose(PathKind::Multisig);
        m.picker_add().unwrap();
        let s = m.build_seeds()[1];
        m.letters.held.retain(|(x, _)| *x != s);
        let line = "mr: create needs a key for every seat: typed @0 at m/270028'/1'/0', typed @1 at m/270028'/1'/1'";
        let want = fill(
            W2_X_02,
            &[
                ("<seed title>", &m.seed_title(s)),
                ("<letter or role>", "letter"),
            ],
        );
        assert_eq!(m.build_plan(line, "00000000").unwrap_err(), vec![want]);
    }
}

#[cfg(test)]
mod several_tests {
    use super::*;
    use crate::create::menu::{Band, path::PathKind};
    fn two() -> (CreateModel, menu::RefugeId) {
        let mut m = CreateModel::new();
        let b = m.people()[0];
        m.set_person_name(b, "Brian");
        let r = m.add_refuge(Band::Middle).unwrap();
        m.set_refuge_name(r, "Savings");
        add(&mut m, r, 2);
        (m, r)
    }
    fn add(m: &mut CreateModel, r: menu::RefugeId, n: u32) {
        let b = m.people()[0];
        m.open_picker(r);
        m.picker_tick(b, true);
        m.picker_set_keys(b, n);
        m.picker_choose(PathKind::Multisig);
        m.picker_add().unwrap();
    }
    const PATHS: &str = "create needs a key for every seat: typed @0 at m/270028'/1'/0', typed @1 at m/270028'/1'/1'; `mr` never generates a seed";

    #[test]
    fn skp_brought_after_a_change() {
        let (mut m, r) = two();
        let seeds = m.build_seeds();
        for &s in &seeds {
            m.set_seed_make(s, Make::Existing);
        }
        let plan = m.build_plan(PATHS, "00000000").unwrap();
        for (i, k) in plan.keys.iter().enumerate() {
            assert_eq!(m.brought_seed_of(k), Some(seeds[i]));
        }
        let later = m.add_refuge(Band::Vault).unwrap();
        add(&mut m, later, 2);
        m.remove_path(m.paths(r)[0]);
        add(&mut m, r, 1);
        assert_eq!(m.seat_seeds(), [seeds[0], seeds[1]]);
        for (i, k) in plan.keys.iter().enumerate() {
            assert_eq!(m.brought_seed_of(k), Some(seeds[i]));
        }
        add(&mut m, r, 2);
        let seats = menu::derive::seats(&m.people, &m.plane);
        assert_eq!(seats.seats, [seeds[0], seeds[0], seeds[1]]);
        assert_eq!(seats.paths, [vec![0], vec![1, 2], vec![0, 2]]);
        for k in &plan.keys {
            assert_eq!(m.brought_seed_of(k), None);
        }
    }
    #[test]
    fn skp_phone_notice_names_the_brought_seed() {
        let (mut m, _) = two();
        let s = m.build_seeds()[1];
        m.set_seed_make(s, Make::Existing);
        m.set_phone_wallet(true);
        m.set_phone_parent(s);
        let p = m.build_plan(PATHS, "00000000").unwrap();
        let mut hb = handback::parse(include_bytes!(
            "../../tests/fixtures/w2/handback-example.txt"
        ))
        .unwrap();
        hb.keys.truncate(2);
        hb.roots.clear();
        hb.keys[1].person = "creator".into();
        hb.keys[1].role = "creator".into();
        hb.keys[1].letter = 'M';
        hb.hot = None;
        m.sitting.exported = Some(Exported {
            approval: None,
            accepted: None,
            bytes: plan::write(&p),
            plan_id: p.plan_id,
            exported_to: PathBuf::new(),
        });
        m.sitting.read = Some(ReadBack {
            bytes: handback::write(&hb),
            notice: vec![],
            letters: vec![(s, 'M')],
        });
        assert_eq!(
            m.phone_notice().unwrap().text,
            crate::create::texts::w2_h_07('M')
        );
    }
}
