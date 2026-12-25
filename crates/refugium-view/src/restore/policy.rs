//! The policy a signing device needs, on every open wallet's page (`rw-restore-shows-device-policy`;
//! the card of `SPEC_heir_send_restore.md` section 4): `mr`'s own text for that wallet and epoch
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
    })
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
        if !of_the_dates(line) && !amber.iter().any(|a| a == line) {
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

/// Whether mr's warning is one a wallet with nothing amber gives too, for its dates alone: a guardrail
/// that `--for-spend` skips, or from when a key spends alone. Every other warning is shown.
fn of_the_dates(line: &str) -> bool {
    let line = line.strip_prefix(WARNING_PREFIX).unwrap_or(line);
    line.starts_with("--for-spend skips the ")
        || line
            .strip_prefix("key @")
            .and_then(|l| l.split_once(" alone spends "))
            .is_some_and(|(i, _)| i.parse::<u8>().is_ok())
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
        assert_eq!(policy.amber, Vec::<String>::new());
        // Another epoch and another shape are other policies.
        assert_ne!(of_family((1, 0)).unwrap().text, golden);
        assert_ne!(of_family((0, 0)).unwrap().text, golden);
        // What mr refuses is told in mr's words.
        assert_eq!(
            of_family((3, 0)),
            Err("this card has 3 shapes: give `--shape` 0 … 2".to_owned())
        );
    }

    /// Only mr's two known warnings about dates are left out.
    #[test]
    fn policy_leaves_out_only_the_warnings_of_the_dates() {
        for line in [
            "warning: key @0 alone spends now",
            "warning: key @11 alone spends after 30 days",
            "warning: --for-spend skips the deadline guardrail, which would refuse here: already past",
        ] {
            assert!(of_the_dates(line), "{line}");
        }
        for line in [
            "warning: seat 2 is fingerprint-disputed: the policy is offered for display only",
            "warning: key @1 is not tied",
            "warning: a form no one knows alone spends now",
        ] {
            assert!(!of_the_dates(line), "{line}");
        }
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
                "mk1qp7l40pqqsqs464zagqqqqqplcpue0vssqygrqyqsqyg9qyqsqyqgdv8e7pz60rtlkuahylhy9nryuxt0qzzusy6ach3j8dax4fmghtp4rt7",
                "mk1qp7l40pprvc3ampcdjkta6jvf8vlt5qrsx5g9sydl2gnjremd8n74ed9h6tzc3usfnntj2zacsqlkreyudkl06hhru5up6x8zxd9gd20l",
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
