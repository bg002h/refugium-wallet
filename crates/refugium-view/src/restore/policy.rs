//! The policy a signing device needs, on every open wallet's page (`rw-restore-shows-device-policy`;
//! the card of `SPEC_heir_send_restore` section 4): `mr`'s own text for that wallet and epoch
//! (`mr member --for-spend --as policy`, its standard output, byte for byte) and the file a Coldcard
//! imports. Each epoch is a wallet of its own to a device, so each wallet's page has its own policy.
//! Nothing here writes a policy: the text, and every value of the file but its name, is `mr`'s.

use std::path::Path;

use mr_codec::app::member::MemberForm;
use refugium_node::node::{Node, Tip};

use super::RestoreModel;
use super::check::{Inputs, prepared, session_network};
use crate::balance::BalanceModel;
use crate::create::SaveResult;
use crate::kits::page::{member, on_stack, refusal};
use crate::mr_panel::WARNING_PREFIX;
use crate::wallet::read_label;
pub use refugium_words::restore::{
    POLICY_COLDCARD, POLICY_HEADING, POLICY_HIDE, POLICY_OTHER_DEVICES, POLICY_PRIVACY,
    POLICY_SAVE, POLICY_SHOW, policy_intro, policy_not_saved, policy_other_variant, policy_saved,
};

/// What a wallet's policy is made from. Two equal calls give the same policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyCall {
    inputs: Inputs,
    /// mr's lines the Check showed in amber.
    amber: Vec<String>,
    tip: Tip,
    set_id: String,
    k: usize,
    e: u64,
    /// The wallet's page does not say that somebody besides its owner can spend now, so `mr`'s
    /// lines about a key that spends alone are shown.
    others_now: bool,
}

/// A wallet's policy as `mr` gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
    /// `mr`'s standard output.
    pub text: String,
    /// The file's name, as Create names its registration file.
    pub file_name: String,
    /// What stands above it in amber, each line once: the Check's lines, then `mr`'s warnings.
    pub amber: Vec<String>,
    /// The Coldcard file, or `mr`'s warning when it gives the policy to look at only.
    pub file: Result<Vec<u8>, String>,
}

/// The policy wanted for wallet (`k`, `e`); `None` while Balance shows no amounts.
#[must_use]
pub fn policy_call(
    restore: &RestoreModel,
    balance: &BalanceModel,
    node: &Node,
    (k, e): (usize, u64),
) -> Option<PolicyCall> {
    let read = balance.grid_read(restore, node)?;
    let (inputs, amber) = restore.kept_inputs(node)?;
    let others_now = read
        .wallets
        .iter()
        .find(|w| (w.k, w.e, w.s) == (k, e, 0))
        .is_none_or(|w| others_hidden(&w.label));
    Some(PolicyCall {
        inputs: inputs.clone(),
        amber: amber.to_vec(),
        tip: Tip {
            blocks: read.epochs.blocks,
            mediantime: read.epochs.mediantime,
        },
        set_id: read.set_id,
        k,
        e,
        others_now,
    })
}

/// Whether somebody else may be able to spend now and the wallet's page does not list who can: it
/// lists every path of a label it can read.
fn others_hidden(label: &str) -> bool {
    read_label(label).is_none()
}

/// The variants of wallet (`k`, `e`) that hold money, which its policy is not for.
#[must_use]
pub fn other_variants(
    restore: &RestoreModel,
    balance: &BalanceModel,
    node: &Node,
    (k, e): (usize, u64),
) -> Vec<usize> {
    let mut out: Vec<usize> = balance
        .grid_read(restore, node)
        .into_iter()
        .flat_map(|r| r.wallets)
        .filter(|w| (w.k, w.e) == (k, e) && w.s > 0 && !w.coins.is_empty())
        .map(|w| w.s)
        .collect();
    out.sort_unstable();
    out
}

/// Make the policy (not on the UI thread). `Err` is `mr`'s line.
pub fn run_policy(call: &PolicyCall) -> Result<Policy, String> {
    on_stack(|| Some(make(call)))
        .unwrap_or_else(|| Err(refugium_words::restore::MR_DID_NOT_FINISH_2.to_owned()))
}

fn make(call: &PolicyCall) -> Result<Policy, String> {
    let network = session_network();
    let inputs = prepared(call.inputs.clone(), network)?;
    let at = (call.k, call.e, 0);
    let o = member(&inputs, network, at, call.tip, MemberForm::Policy, true);
    if let Some(line) = refusal(&o) {
        return Err(line);
    }
    let id: String = call.set_id.chars().take(8).collect();
    let name = format!("{id}-r{}e{}s0", call.k, call.e);
    let text = o.stdout().to_string();
    let mut amber = call.amber.clone();
    for line in o.stderr().lines().filter(|l| l.starts_with(WARNING_PREFIX)) {
        if !of_the_dates(line, call.others_now) && !amber.iter().any(|a| a == line) {
            amber.push(line.to_owned());
        }
    }
    let file = match &o.result {
        Ok((_, Some(p))) => serde_json::to_vec_pretty(&serde_json::json!({
            "name": name,
            "desc_template": p.desc_template,
            "keys_info": p.keys_info,
        }))
        .map_err(|e| e.to_string()),
        _ => Err(look_only(&o.stderr(), &text)),
    };
    Ok(Policy {
        text,
        file_name: format!("{name}.json"),
        amber,
        file,
    })
}

/// Whether the wallet's page already says what mr's warning says: that its date is past or close (the
/// deadline guardrail, which `--for-spend` skips), or from when a key spends alone (not when
/// `others_now`). Only these exact forms are left out: every other warning is shown, also of another
/// guardrail, and also when mr changes a word.
fn of_the_dates(line: &str, others_now: bool) -> bool {
    let line = line.strip_prefix(WARNING_PREFIX).unwrap_or(line);
    line.starts_with("--for-spend skips the deadline guardrail, which would refuse here: ")
        || !others_now
            && line
                .strip_prefix("key @")
                .and_then(|l| l.split_once(" alone spends "))
                .is_some_and(|(i, when)| i.parse::<u8>().is_ok() && is_when(when))
}

/// mr's words for when a key spends alone: `now`, `after <n> days` (or hours), `after less than 1 hour`
/// or `after <n> blocks (<range>)`, and nothing after them but the note on a taproot card's key numbers.
fn is_when(when: &str) -> bool {
    let when = when
        .split_once(" (seat @")
        .map_or(when, |(before, _)| before);
    if when == "now" || when == "after less than 1 hour" {
        return true;
    }
    let Some((n, unit)) = when.strip_prefix("after ").and_then(|w| w.split_once(' ')) else {
        return false;
    };
    let n = n.replace(',', "");
    let known = matches!(unit, "day" | "days" | "hour" | "hours")
        || unit
            .strip_prefix("blocks (")
            .or_else(|| unit.strip_prefix("block ("))
            .and_then(|range| range.strip_suffix(')'))
            .is_some_and(|range| !range.contains(')'));
    known && n.parse::<u64>().is_ok()
}

/// Why `mr` gave a policy to look at only: its warning, else the heading of its text.
fn look_only(stderr: &str, text: &str) -> String {
    stderr
        .lines()
        .filter_map(|l| l.strip_prefix(WARNING_PREFIX))
        .find(|l| l.contains("display only"))
        .or_else(|| text.lines().next())
        .unwrap_or_default()
        .to_owned()
}

impl Policy {
    /// "Save" (and, with `replace`, "Replace") in the file's dialog: written private.
    pub fn save(&self, path: &Path, replace: bool) -> SaveResult {
        let Ok(bytes) = &self.file else {
            return SaveResult::NothingToSave;
        };
        if !replace && path.exists() {
            return SaveResult::AskReplace;
        }
        match crate::saveload::file::write_private(path, bytes) {
            Ok(()) => SaveResult::Saved,
            Err(e) => SaveResult::Failed(policy_not_saved(e)),
        }
    }
}

/// A notice belongs to the particular wallet on screen, never to the set as a whole.
pub fn script_notice(r: &RestoreModel, n: &Node, at: (usize, u64)) -> Option<&'static str> {
    let kept = r.kept(n)?;
    let d = crate::wallet::wallet_descriptor(&kept.descriptors, at.0, at.1)?;
    notice(&d.descriptor)
}

fn notice(descriptor: &str) -> Option<&'static str> {
    use miniscript::{Descriptor, DescriptorPublicKey};
    if !descriptor.starts_with("tr(") {
        return None;
    }
    if let Ok(Descriptor::Tr(tr)) = descriptor.parse::<Descriptor<DescriptorPublicKey>>()
        && tr.tap_tree().is_none()
    {
        return None;
    }
    Some(refugium_words::restore::TAPROOT_DEVICES)
}

/// Warnings above the displayed address, after any notes on receive limits.
pub fn receive_notes(shown: bool, mut plates: Vec<String>, device: Option<&str>) -> Vec<String> {
    if !shown {
        return Vec::new();
    }
    plates.extend(device.map(str::to_owned));
    plates
}

/// Policy notes in display order.
pub fn policy_notes(device: Option<&str>) -> Vec<String> {
    [
        Some(POLICY_COLDCARD),
        device,
        Some(POLICY_OTHER_DEVICES),
        Some(POLICY_PRIVACY),
    ]
    .into_iter()
    .flatten()
    .map(str::to_owned)
    .collect()
}

#[cfg(test)]
#[path = "../../tests/support/family.rs"]
#[allow(dead_code)]
mod family;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// The kits' published family card and its keys: three wallets of different shapes.
    fn call(card: &[&str], checks: &[&str], (k, e): (usize, u64)) -> PolicyCall {
        PolicyCall {
            inputs: Inputs {
                card: card.iter().map(|s| (*s).to_owned()).collect(),
                digest: None,
                keys: (0..8).map(|i| family::LINES[21 + i].to_owned()).collect(),
                seat_checks: checks
                    .iter()
                    .map(|c| mr_codec::seatcheck::parse(c).unwrap())
                    .collect(),
            },
            amber: Vec::new(),
            tip: Tip {
                blocks: 331_300,
                mediantime: 1_797_805_524,
            },
            set_id: "7158f72c1db9fe83".to_owned(),
            k,
            e,
            others_now: false,
        }
    }

    fn of_family(at: (usize, u64)) -> Result<Policy, String> {
        run_policy(&call(&family::LINES[8..12], &family::LINES[13..21], at))
    }

    /// The golden is the standard output of the program `mr` for that card with `--shape 1 --epoch 1
    /// --slot 0 --height 331300 --time 1797805524 --for-spend --as policy`, its eight key plates and
    /// its eight seat checks.
    #[test]
    fn policy_is_mrs_for_the_shape_and_the_epoch() {
        let golden = include_str!("../../tests/goldens/policy_family_k1e1.txt");
        let policy = of_family((1, 1)).unwrap();
        assert_eq!(policy.text, golden);
        assert_eq!(policy.file_name, "7158f72c-r1e1s0.json");
        assert!(policy.file.is_ok());
        // The guardrail of the heir's scan is shown: the wallet's page does not say it.
        assert_eq!(policy.amber.len(), 1, "{:?}", policy.amber);
        assert!(policy.amber[0].starts_with(
            "warning: --for-spend skips the beyond horizon guardrail, which would refuse here: epoch 1 is beyond the heir's default scan"
        ));
        assert_eq!(of_family((1, 0)).unwrap().amber, Vec::<String>::new());
        // Another epoch and another shape are other policies.
        assert_ne!(of_family((1, 0)).unwrap().text, golden);
        assert_ne!(of_family((0, 0)).unwrap().text, golden);
        // What mr refuses is told in mr's words.
        assert_eq!(
            of_family((3, 0)),
            Err("this card has 3 shapes: give `--shape` 0 … 2".to_owned())
        );
    }

    /// Only what the page says itself is left out; another guardrail, and any other form, is shown.
    #[test]
    fn policy_leaves_out_only_the_warnings_of_the_dates() {
        let alone = [
            "warning: key @0 alone spends now",
            "warning: key @11 alone spends after 30 days",
            "warning: key @2 alone spends after 144 blocks (21 to 27 hours)",
            "warning: key @0 alone spends now (seat @0 of the card; the policy's key numbers differ: `mr member --as policy` prints the map of policy keys)",
        ];
        for line in alone {
            assert!(of_the_dates(line, false), "{line}");
            assert!(!of_the_dates(line, true), "{line}");
        }
        let deadline = "warning: --for-spend skips the deadline guardrail, which would refuse here: already past";
        assert!(of_the_dates(deadline, false));
        assert!(of_the_dates(deadline, true));
        for line in [
            "warning: --for-spend skips the clamped guardrail, which would refuse here: slot 1, epoch 0: the @1 path has a lock clamped at its minimum",
            "warning: --for-spend skips the beyond horizon guardrail, which would refuse here: epoch 1 is beyond the heir's default scan",
            "warning: --for-spend skips the deadline and the open guardrail: already past",
            "warning: key @1 alone spends now; its seed is also at seat @2",
            "warning: key @1 alone spends after 144 blocks (21 to 27 hours) and is not tied (seat 1)",
            "warning: key @1 alone spends any time",
            "warning: seat 2 is fingerprint-disputed: the policy is offered for display only",
            "warning: key @1 is not tied",
            "warning: a form no one knows alone spends now",
        ] {
            assert!(!of_the_dates(line, false), "{line}");
        }
    }

    /// A second path open at any time in a wallet with a wait: where its page has no list of who can
    /// spend, the card shows mr's line. Card: 2-of-2 now, or key @2 alone now, or key @3 after 26280 blocks.
    #[test]
    fn policy_says_who_else_spends_now_when_the_page_does_not() {
        let checks = [
            "be5581c0f2229f11:@0=sc:f95c-cb45-65cc-86b7-d945-36b9-2d2f-545b",
            "be5581c0f2229f11:@1=sc:2091-db03-518f-d755-3e20-7cbc-4a6f-158b",
            "be5581c0f2229f11:@2=sc:c5de-47e6-fb5d-dc7f-34d2-4d28-91b9-9413",
            "be5581c0f2229f11:@3=sc:f5be-f06b-c62c-5544-ec21-2080-2856-299a",
        ];
        let card = [
            "mr1pp2pqppc86hkvspqcgqpsfjcrqs39exd9acqqqv65qc3qcazfyut32rq0gcxem0ucmdfg9c7djm4wqduargq5",
        ];
        let mut c = call(&card, &checks, (0, 0));
        c.inputs.keys.truncate(4);
        c.others_now = true;
        assert_eq!(
            run_policy(&c).unwrap().amber,
            ["warning: key @2 alone spends now"]
        );
        let label = |paths: &str| {
            format!(
                "member (0, 0) [card d174ec6c]: chain 0, change chain 1; {paths}; shape 0 (id a2ac5ae1)"
            )
        };
        let wait = "each UTXO's confirmation + 26,280 blocks (164 to 201 days)";
        let hidden = |paths: &str| others_hidden(&label(paths));
        // The page lists who can spend: the card does not say it again.
        assert!(!hidden(&format!("@0, @1 any time; @2 any time; @3 {wait}")));
        // Its list has mr's key names where the plain rule cannot read the label.
        assert!(!hidden(&format!(
            "@0 any time; @1 + 1 of @2, @3 any time; @4 {wait}"
        )));
        // The owner's own key, and a wallet without a wait.
        assert!(!hidden(&format!("@0 any time; @1 {wait}")));
        assert!(!hidden(
            "@0, @1 any time; @2 any time; @3 from height 400,000"
        ));
        assert!(others_hidden("a label no one can read"));
    }

    /// A policy mr gives to look at only makes no file: a device would hold a wallet it cannot sign for.
    #[test]
    fn policy_without_a_fingerprint_makes_no_file() {
        // Where no plate the wallet needs has one, mr refuses.
        let mut none = call(&family::NOFP_CARD, &family::NOFP_CHECKS, (1, 0));
        let key = &mut none.inputs.keys[2];
        *key = key.replacen("0d9dbf98", "00000000", 1);
        let refused = run_policy(&none).unwrap_err();
        assert!(refused.contains("cannot be registered"), "{refused}");
        // Where a plate's differs from the card's, mr shows the policy to look at only. The plate is
        // the family's key @2 (public) from `mk encode --origin-fingerprint 00000001`.
        let mut differs = call(&family::LINES[8..12], &family::LINES[13..21], (1, 0));
        differs.inputs.keys.remove(2);
        differs.inputs.keys.extend(
            [
                "mk1ppw0gtzqpcpvsef8w0hxxurfqqqqqq07q0xtmyyqpzqcpqyqpzpgpqyqpqzrtp70sgknc6lah8de8aepvce8pjmcqshyqsqwrm373sdde7tw",
                "mk1ppw0gtzpnthz7xgmxy0wcwrv4jlw5nzfm86aqqup4zpvpr06jyus7wmful4wtfd7jcky0yzvu6ujshwyq8as7f8rd4eaqm80a9k4cem0up5d",
                "mk1ppw0gtzzk7qqex3dr3m8n6efu",
            ]
            .map(str::to_owned),
        );
        let policy = run_policy(&differs).unwrap();
        assert!(
            policy
                .text
                .starts_with("policy (for display only: never register it on a signer):\n"),
            "{}",
            policy.text
        );
        // Every warning is kept, after the Check's lines, and none twice.
        let lines = [
            "warning: plate 8 carries fingerprint 00000001, which no seat at m/270028'/1'/2' declares: it is seated by origin path only",
            "warning: seat 2: plate 8 carries fingerprint 00000001, but the card declares 0d9dbf98: the card's fingerprint is used",
            "warning: seat 2 is fingerprint-disputed: the policy is offered for display only",
        ];
        assert_eq!(policy.amber, lines);
        let mut checked = differs.clone();
        checked.amber = vec!["verify: passed, but".to_owned(), lines[2].to_owned()];
        assert_eq!(
            run_policy(&checked).unwrap().amber,
            ["verify: passed, but", lines[2], lines[0], lines[1]]
        );
        let why = policy.file.as_ref().unwrap_err();
        assert!(
            why.contains("is fingerprint-disputed: the policy is offered for display only"),
            "{why}"
        );
        assert_eq!(
            policy.save(Path::new("/nonexistent/policy.json"), false),
            SaveResult::NothingToSave
        );
    }
}

#[cfg(test)]
mod device_tests {
    use super::*;
    use refugium_words::restore::TAPROOT_DEVICES;
    const COINS: &str = include_str!("../../tests/support/taproot-coins.txt");
    #[test]
    fn ts_receive_notice() {
        let p1 = notice(COINS.lines().next().unwrap());
        assert_eq!(receive_notes(true, vec![], p1), [TAPROOT_DEVICES]);
        assert_eq!(
            receive_notes(true, vec!["plate".into()], p1),
            ["plate", TAPROOT_DEVICES]
        );
        assert!(receive_notes(false, vec!["plate".into()], p1).is_empty());
        assert_eq!(notice("tr(unreadable"), p1);
        assert_eq!(notice(COINS.lines().last().unwrap()), None);
        assert_eq!(notice("wsh(pk(k))"), None);
    }
    #[test]
    fn ts_policy_notice() {
        assert_eq!(
            policy_notes(notice(COINS.lines().next().unwrap())),
            [
                POLICY_COLDCARD,
                TAPROOT_DEVICES,
                POLICY_OTHER_DEVICES,
                POLICY_PRIVACY
            ]
        );
        assert_eq!(
            policy_notes(notice("wsh(pk(k))")),
            [POLICY_COLDCARD, POLICY_OTHER_DEVICES, POLICY_PRIVACY]
        );
    }
}
