//! Public wallet authorization and deterministic, node-free finalization.
use super::*;
use crate::create::{Consent, RealApi, set_end_words};
use std::collections::BTreeMap;
use std::io::Write;

const FORMAT: &str = "refugium-offline-sitting-3";
/// The import waits for the holder's comparison of the result check (Brian 2026-12-08: compare, never type).
pub const RESULT_CHECK_ASK: &str = refugium_words::create::RESULT_CHECK_ASK;
const INVALID: &str = "The offline sitting approval is incomplete or differs from the wallet configuration. Check the plan and make sure the wallet and the offline stick use matching releases.";

/// RF-G1: no approval for this result.
const RF_G1: &str = refugium_words::create::RF_G1;
/// RF-G1 with no open file (ruling 2026-12-09).
const RF_G1_NO_FILE: &str = refugium_words::create::RF_G1_NO_FILE;
/// The result format this Refugium Wallet reads (spec 4.3).
const RESULT_FORMAT: &str = "refugium-offline-result-2";
/// The older result format, a bare packet with no receipt (RF-G2).
const RESULT_FORMAT_V1: &str = "refugium-offline-result-1";
/// The prefix every result format of mr-sitting begins with: one not named above is a later
/// mr-sitting's (RF-G4u).
const RESULT_FORMAT_FAMILY: &str = "refugium-offline-result-";
/// A file that is not a sitting result: invalid JSON or a missing or unrelated format tag.
pub(super) const NOT_A_RESULT: &str =
    refugium_words::create::EXPECTED_THE_COMPLETE_OFFLINE_RESULT_JSON;
/// RF-G2: a v1 file, or a v2 file with no receipt or core.
const RF_G2: &str = refugium_words::create::RF_G2;
/// RF-G3: a result for another approval.
const RF_G3: &str = refugium_words::create::RF_G3;
/// RF-G4: the receipt is incomplete or wrong.
const RF_G4: &str = refugium_words::create::RF_G4;
/// RF-G4u: the result of a later mr-sitting (an item `state` not in spec 4.4's list, a later
/// receipt format, or a later result format); it keeps the backups that sitting checked (rw-4
/// RW-13). The last-screen sentence is Brian's of 2026-12-14: after an update that ends the
/// session, the same result may ask for the result check again (RESULT_CHECK_ASK; not when the
/// file was delivered here).
const RF_G4U: &str = refugium_words::create::RF_G4U;
/// RF-G5: backups skipped on main.
const RF_G5: &str = refugium_words::create::RF_G5;
/// RF-G6: another result is already accepted (the kept text, then the PARK-1 sentence).
const RF_G6: &str = refugium_words::create::RF_G6;
/// RF-G7: the re-made core differs (kept text).
const RF_G7: &str = refugium_words::create::RF_G7;
/// RF-G8: the local settings changed (kept text).
const RF_G8: &str = refugium_words::create::RF_G8;
/// OP-OK's closing sentence (spec 3.3.1), after the counts and the passphrase line.
const OP_KIT_NOTES: &str = refugium_words::create::OP_KIT_NOTES;
/// Why "Print kit notes" is disabled (RW-2 E ruling 12-09: the wording is the builder's).
pub const PRINT_KIT_NOTES_REASON: &str = refugium_words::create::PRINT_KIT_NOTES_REASON;
/// OP-SKIP (spec 3.3.1).
const OP_SKIP: &str = refugium_words::create::OP_SKIP;
/// OP-SKIP's line under each seat.
const OP_SKIP_SEAT: &str = refugium_words::create::OP_SKIP_SEAT;
/// The state of an item the sitting did not check (test network skip).
const SKIPPED: &str = "skipped-test-network";
/// The state of a public item printed in the sitting whose read-back the holder skipped (spec 4.4).
const PRINTED: &str = "printed-not-read-back";
/// Spec 4.1 `receipt_states` (D28): every receipt `state` this Refugium Wallet takes at import.
/// mr-sitting offers the printed read-back skip only when the approval names PRINTED here.
const RECEIPT_STATES: [&str; 3] = ["verified", PRINTED, SKIPPED];
/// The receipt format this Refugium Wallet reads. Another format that begins
/// [`RECEIPT_FORMAT_FAMILY`] is a later mr-sitting's (RF-G4u); any other format is RF-G4.
const RECEIPT_FORMAT: &str = "refugium-sitting-receipt-1";
/// The prefix every receipt format of mr-sitting begins with.
const RECEIPT_FORMAT_FAMILY: &str = "refugium-sitting-receipt-";

/// Whether `a` is the approval `made`, or `made` without `receipt_states` (an approval written by a
/// Refugium Wallet from before D28, spec 4.1: still prepared, finalized and imported).
fn same_approval(made: &Value, a: &Value) -> bool {
    let mut older = made.clone();
    if let Some(o) = older.as_object_mut() {
        o.remove("receipt_states");
    }
    // An approval from before the `owner_heir` mark: it keeps the route it was approved with.
    let mut unmarked = made.clone();
    if let Some(o) = unmarked.as_object_mut() {
        o.remove("owner_heir");
    }
    made == a || older == *a || unmarked == *a
}

/// Spec 4.4's import checks on a result's receipt, in the order of 3.3.1: RF-G5 first, then
/// RF-G4, with RF-G4u after the integrity block (rw-4 RW-13). `core` is the result's `core`; `plan_network` is the network line of the approval's
/// plan (`main`, `signet`, `testnet`, `regtest`). Returns the number of `items[]`.
pub fn check_sitting_receipt(
    core: &Value,
    receipt: &Value,
    plan_network: &str,
) -> Result<usize, String> {
    let items = receipt["items"].as_array();
    // RF-G5: a skip on main, whichever network the plan or the receipt names.
    let skipped = receipt["test_network_skip"] == json!(true)
        || items.is_some_and(|v| v.iter().any(|i| i["state"] == SKIPPED));
    if skipped && (plan_network == "main" || receipt["network"] == "main") {
        return Err(RF_G5.into());
    }
    let wrong = || Err::<usize, String>(RF_G4.into());
    let Some(items) = items else {
        return wrong();
    };
    let inventory = core["inventory"].as_str().unwrap_or_default();
    let hash = |b: &[u8]| format!("{:x}", Sha256::digest(b));
    let named = |v: &Value, k: &str| v[k].as_str().is_some();
    let Some(triples) = serde_json::from_str::<Value>(inventory)
        .ok()
        .and_then(|v| v.get(1).and_then(Value::as_array).cloned())
    else {
        return wrong();
    };
    if receipt["core_sha256"] != digest(core)
        || receipt["inventory_sha256"] != hash(inventory.as_bytes())
        || receipt["network"] != plan_network
        || !["main", "signet", "testnet", "regtest"].contains(&plan_network)
        || receipt["wallet_check"] != "passed"
        || !named(receipt, "made_by")
        || items.len() < triples.len()
    {
        return wrong();
    }
    // RF-G4u, only after RF-G5 and the integrity block above (BW 4.4): a later receipt format, or
    // an item state this version does not know, is a newer mr-sitting's result. Its backups were
    // checked, so the holder keeps them and updates. Any other format stays RF-G4.
    let format = receipt["format"].as_str().unwrap_or_default();
    if format != RECEIPT_FORMAT {
        return if format.starts_with(RECEIPT_FORMAT_FAMILY) {
            Err(RF_G4U.into())
        } else {
            wrong()
        };
    }
    if items.iter().any(|i| {
        i["state"]
            .as_str()
            .is_some_and(|state| !RECEIPT_STATES.contains(&state))
    }) {
        return Err(RF_G4U.into());
    }
    // Items 0..n-1: one per inventory item, with its kit and label.
    for (i, (item, t)) in items.iter().zip(&triples).enumerate() {
        // A printed item's read-back may be skipped only for a public string of the inventory
        // (mr1, mk1, md1): the receipt's own `kind` is not trusted for it.
        let public = ["mr1", "mk1", "md1"]
            .iter()
            .any(|p| t[2].as_str().is_some_and(|v| v.starts_with(p)));
        if item["index"] != json!(i)
            || item["kit"] != t[0]
            || item["label"] != t[1]
            || (item["state"] == PRINTED && !public)
        {
            return wrong();
        }
    }
    // Then the items taken at SI-7b: consecutive indexes from n, kind label (at most one per
    // root) or md1 (at most one).
    let roots = receipt["seeds"].as_array().map_or(0, |s| {
        s.iter()
            .filter(|x| x["letter"].as_str().is_some_and(|l| l.starts_with("root ")))
            .count()
    });
    let (mut labels, mut md1s) = (0, 0);
    // MOH A7/B10: a grown seed B loaded later has its own backup, one `seed` item labelled
    // `SEED <letter>` for a seed grown from a root whose `device` is `later`; no other `seed`
    // extra is accepted.
    let mut seed_letters: Vec<&str> = Vec::new();
    for (i, item) in items.iter().enumerate().skip(triples.len()) {
        if item["index"] != json!(i) {
            return wrong();
        }
        match item["kind"].as_str() {
            Some("label") => labels += 1,
            Some("md1") => md1s += 1,
            Some("seed") => {
                let letter = item["label"]
                    .as_str()
                    .and_then(|l| l.strip_prefix("SEED "))
                    .filter(|_| {
                        receipt["seeds"].as_array().is_some_and(|seeds| {
                            seeds.iter().any(|s| {
                                s["letter"].as_str()
                                    == item["label"].as_str().and_then(|l| l.strip_prefix("SEED "))
                                    && s["origin"]
                                        .as_str()
                                        .is_some_and(|o| o.starts_with("grown root "))
                                    && s["device"] == "later"
                            })
                        })
                    });
                match letter {
                    Some(l) if !seed_letters.contains(&l) => seed_letters.push(l),
                    _ => return wrong(),
                }
            }
            _ => return wrong(),
        }
    }
    if labels > roots || md1s > 1 {
        return wrong();
    }
    // The state rule: all verified and every path restorable, or the test-network skip.
    match receipt["test_network_skip"].as_bool() {
        Some(false) => {
            let Some(recovery) = receipt["recovery"].as_array() else {
                return wrong();
            };
            if items.iter().any(|i| {
                i["state"] != "verified"
                    && !(i["state"] == PRINTED
                        && ["mr1", "mk1", "md1", "label"]
                            .contains(&i["kind"].as_str().unwrap_or("")))
            }) || recovery.iter().any(|r| r["restorable"] != json!(true))
            {
                return wrong();
            }
        }
        Some(true) => {
            if plan_network == "main" || items.iter().any(|i| i["state"] != SKIPPED) {
                return wrong();
            }
        }
        None => return wrong(),
    }
    Ok(items.len())
}

pub(super) fn digest(value: &Value) -> String {
    format!("{:x}", Sha256::digest(value.to_string().as_bytes()))
}

/// Whether mr-sitting marked result `id` of approval `approval` as delivered on this computer:
/// `<runtime>/refugium-result-<approval>.sha256` holds the result's SHA-256, in a folder of this
/// user that no other user can write. A result that crossed from another computer has no such
/// mark here, whatever terminal mr-gui launched (architect-handback-c1-1208).
/// macOS follows this Unix check, but the Linux helper writes no local marker there.
#[cfg(unix)]
fn delivered_here(runtime: Option<&Path>, approval: &str, id: &str) -> bool {
    use std::os::unix::fs::MetadataExt;
    // SAFETY: `geteuid` has no preconditions.
    let me = unsafe { libc::geteuid() };
    let Some(dir) = runtime.filter(|d| d.is_absolute()) else {
        return false;
    };
    let mark = dir.join(format!("refugium-result-{approval}.sha256"));
    std::fs::metadata(dir).is_ok_and(|m| m.is_dir() && m.uid() == me && m.mode() & 0o022 == 0)
        && std::fs::symlink_metadata(&mark)
            .is_ok_and(|m| m.is_file() && m.uid() == me && m.len() <= 80)
        && std::fs::read_to_string(&mark).is_ok_and(|s| s.trim_end() == id)
}

/// Not Unix: mr-sitting does not run here, so every result came from another computer.
#[cfg(not(unix))]
fn delivered_here(_: Option<&Path>, _: &str, _: &str) -> bool {
    false
}

pub(super) fn filename(value: &Value) -> String {
    format!("refugium-approval-{}.json", digest(value))
}

fn output_text(bytes: Vec<u8>) -> Result<String, String> {
    String::from_utf8(bytes).map_err(|_| INVALID.into())
}

fn allowed_name(s: &str) -> bool {
    !s.trim().is_empty()
        && s.chars().count() <= 64
        && s.chars()
            .all(|c| c.is_alphanumeric() || " .,'-’_()".contains(c))
}

/// A Unix time as a calendar date and time in UTC, the way the creator reads a chain reference.
fn utc(secs: u64) -> String {
    i64::try_from(secs)
        .ok()
        .and_then(|s| chrono::DateTime::from_timestamp(s, 0))
        .map_or_else(
            || refugium_words::create::AN_INVALID_DATE_2.to_owned(),
            // not words: a chrono format.
            |d| d.format("%Y-%m-%d %H:%M UTC").to_string(),
        )
}

/// Whether an approval runs the owner-heir route (MOH item 8, SPEC D5). mr-sitting holds the same
/// condition. An approval without the `owner_heir` mark keeps the route it was approved with: any
/// line `preset owner-heir`. A marked one has it when the mark is true and the policy has exactly
/// one `preset` or `template` line (a second refuge is another wallet), the owner-and-heir one.
pub(in crate::create) fn policy_has_owner_heir(approval: &Value) -> bool {
    approval["policy"]
        .as_str()
        .is_some_and(|p| match approval.get("owner_heir") {
            None => p.lines().any(|l| l.trim() == "preset owner-heir"),
            Some(mark) => *mark == json!(true) && one_owner_heir_line(p),
        })
}

/// Whether a policy has exactly one `preset` or `template` line, the owner-and-heir one.
fn one_owner_heir_line(policy: &str) -> bool {
    let mut declarations = policy.lines().map(str::trim).filter(|l| {
        matches!(
            l.split_whitespace().next(),
            Some("preset") | Some("template")
        )
    });
    let (Some(l), None) = (declarations.next(), declarations.next()) else {
        return false;
    };
    is_owner_heir_line(l)
}

/// Whether a policy line is the owner-heir preset, by name or with another heir date.
fn is_owner_heir_line(line: &str) -> bool {
    line == "preset owner-heir"
        || line
            .strip_prefix("template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(")
            .and_then(|r| r.strip_suffix("))))"))
            .is_some_and(|n| {
                n.bytes().all(|b| b.is_ascii_digit())
                    && !n.starts_with('0')
                    && n.parse::<u64>()
                        .is_ok_and(|n| (1..500_000_000).contains(&n))
            })
}

/// The absolute locks (`after(N)`) of a policy text, in the order they appear. A `preset NAME`
/// line holds its locks in the named preset's template, so that is read too.
fn absolute_locks(policy: &str) -> Vec<u64> {
    let mut out = Vec::new();
    for line in policy.lines() {
        let line = line.trim();
        let text = if let Some(t) = line.strip_prefix("template ") {
            t
        } else if let Some(name) = line.strip_prefix("preset ") {
            match super::super::preset_entry(name) {
                Some((_, src, _)) => src,
                None => continue,
            }
        } else {
            continue;
        };
        out.extend(
            text.split("after(")
                .skip(1)
                .filter_map(|rest| rest.split_once(')')?.0.parse::<u64>().ok()),
        );
    }
    out
}

/// An absolute lock as the creator reads it: a block height, or a date from 500,000,000 on.
fn lock_text(n: u64) -> String {
    if n < 500_000_000 {
        format!("block {n}")
    } else {
        utc(n)
    }
}

/// The chain reference an approval records, rebuilt from its own fields. `None`: not one the
/// desktop writes.
fn chain_ref_of(a: &Value) -> Option<ChainRef> {
    let tip = Tip {
        blocks: a["height"].as_u64()?,
        mediantime: a["median_time"].as_u64()?,
    };
    let node = match a["tip_source"].as_str()? {
        "node" => Some(tip),
        "typed" => match (a.get("node_height"), a.get("node_median_time")) {
            (None, None) => None,
            (Some(h), Some(t)) => Some(Tip {
                blocks: h.as_u64()?,
                mediantime: t.as_u64()?,
            }),
            _ => return None,
        },
        _ => return None,
    };
    Some(ChainRef {
        tip,
        node,
        typing_confirmed: a.get("typing_confirmed").and_then(Value::as_bool) == Some(true),
    })
}

pub(super) const HELD_EXPORT: &str = refugium_words::create::THIS_DRAFT_HOLDS_AN_OFFLINE_APPROVAL;
pub(in crate::create) const CHANGED_AFTER: &str =
    refugium_words::create::THE_WALLET_SETTINGS_CHANGED_AFTER_THE;
const NOTHING_TO_SET_ASIDE: &str = refugium_words::create::NOTHING_TO_SET_ASIDE;

// A transfer folder may already contain an interrupted copy. Reuse only identical regular files.
pub(super) fn publish_identical(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Read;
    let dir = path.parent().ok_or(INVALID)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    tmp.write_all(bytes)
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    if let Err(e) = tmp.persist_noclobber(path) {
        if e.error.kind() != std::io::ErrorKind::AlreadyExists {
            return Err(e.error.to_string());
        }
        let mut opts = std::fs::OpenOptions::new();
        opts.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
        }
        // As in `read_regular_bounded`: a folder opens on Windows only with backup semantics.
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            opts.custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS);
        }
        let f = opts.open(path).map_err(|e| e.to_string())?;
        let md = f.metadata().map_err(|e| e.to_string())?;
        if !md.is_file() || md.len() != bytes.len() as u64 {
            return Err(refugium_words::create::a_conflicting_file_exists_at(
                path.display(),
            ));
        }
        let mut existing = Vec::new();
        f.take(bytes.len() as u64 + 1)
            .read_to_end(&mut existing)
            .map_err(|e| e.to_string())?;
        if existing != bytes {
            return Err(refugium_words::create::a_conflicting_file_exists_at_2(
                path.display(),
            ));
        }
    }
    #[cfg(unix)]
    std::fs::File::open(dir)
        .and_then(|d| d.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(())
}

impl CreateModel {
    fn approval_configuration(&self) -> Result<Value, String> {
        let mut d: Value = serde_json::from_slice(&self.to_draft()).map_err(|_| INVALID)?;
        let sit = &d["sitting"];
        let hot = &sit["hot"];
        let settings = json!({
            "make":sit["make"], "known":sit["known"], "words_qr":sit["words_qr"],
            "hot": {"on":hot["on"], "holder":hot["holder"], "parent":hot["parent"],
                "words":hot["words"], "plate":hot["plate"]}
        });
        d["sitting"] = settings;
        d["step"] = json!(1);
        // The far-date answers and Warning F's ticks are the desktop's own and set nothing in the
        // wallet.
        if let Some(o) = d.as_object_mut() {
            o.remove("heir_date");
            o.remove("dates_answered");
            o.remove("needs_ticked");
        }
        Ok(d)
    }

    fn check_offline_choices(&self) -> Result<(), String> {
        if !self.any_make(|_| true) {
            return Err(refugium_words::create::CHOOSE_THE_PEOPLE_SEATS_AND_SEED.into());
        }
        if let Some(g) = self.step3_gate_off() {
            return Err(g.reason.unwrap_or_else(|| INVALID.into()));
        }
        Ok(())
    }

    fn offline_names(&self) -> Result<BTreeMap<String, String>, String> {
        let mut names = BTreeMap::new();
        for id in self.people.ids() {
            if let Some(token) = menu::derive::token(&self.people, id) {
                let name = self.person_title(id);
                if !allowed_name(&name) {
                    return Err(refugium_words::create::USE_A_PARTICIPANT_NAME_OF_UP.into());
                }
                names.insert(token, name);
            }
        }
        Ok(names)
    }

    fn check_offline_plan(&mut self, plan_bytes: &[u8], tip: Tip) -> Result<(), String> {
        let p = plan::parse(plan_bytes).map_err(|_| INVALID)?;
        let result = run::run_path_call(
            PathCall {
                inputs: self.inputs(),
                tip,
                generation: self.path_generation.clone(),
            },
            &RealApi,
        );
        let called = result
            .result
            .ok_or_else(|| result.refusal.unwrap_or_else(|| INVALID.into()))?;
        let line = called
            .panel
            .top()
            .into_iter()
            .find(|l| l.starts_with(PATH_LINE_PREFIX))
            .ok_or(INVALID)?;
        let rebuilt = self.build_plan(line, &p.plan_id).map_err(|e| e.join(" "))?;
        if !called.is_path_refusal() || plan::write(&rebuilt) != plan_bytes {
            return Err(refugium_words::create::THE_EXPORTED_SEATS_DIFFER_AT_THE.into());
        }
        self.sitting.anchor = Some(called);
        Ok(())
    }

    fn approval_value(&self, r: &ChainRef, plan: &[u8]) -> Result<Value, String> {
        self.check_offline_choices()?;
        if let Some(n) = r.node
            && r.tip != n
            && !r.typing_confirmed
            && let Some(question) = Self::typing_doubt(r.tip, n)
        {
            return Err(question);
        }
        if let Some(refusal) = self.inputs().catalog_deadline_refusal(r.tip) {
            return Err(refusal);
        }
        let mut v = json!({
            "format":FORMAT, "network":refugium_node::node::Network::session().chain(),
            "height":r.tip.blocks, "median_time":r.tip.mediantime,"clock":self.now,
            "names":self.offline_names()?, "policy":self.shapes_text(r.tip),
            "kits":self.sitting_public_kits(),"consents":self.consents,
            "receipt_states":RECEIPT_STATES,
            "configuration":self.approval_configuration()?,
            "plan":std::str::from_utf8(plan).map_err(|_| INVALID)?
        });
        // The route is marked where an older program would read another one from the policy: true
        // for the owner-heir wallet with another heir date, false for `preset owner-heir` beside
        // another refuge. A finalizer that does not know the mark refuses the approval before any
        // seed is made.
        let route = self.moh_route() && v["policy"].as_str().is_some_and(one_owner_heir_line);
        if route != policy_has_owner_heir(&v) {
            v["owner_heir"] = json!(route);
        }
        // Where the height and time came from (Brian 2026-12-06): the desktop's synced node, or
        // the creator's typing, with the node's own values beside a typed value that differs.
        match r.node {
            Some(n) if n == r.tip => v["tip_source"] = json!("node"),
            node => {
                v["tip_source"] = json!("typed");
                if let Some(n) = node {
                    v["node_height"] = json!(n.blocks);
                    v["node_median_time"] = json!(n.mediantime);
                    if r.typing_confirmed && Self::typing_doubt(r.tip, n).is_some() {
                        v["typing_confirmed"] = json!(true);
                    }
                }
            }
        }
        Ok(v)
    }

    /// The approval the desktop would make at `tip` as it holds the plan now, typed with no node.
    /// Prepare the complete public settings for the creator to review.
    pub fn preview_offline_sitting(&mut self, tip: Tip) -> Result<Value, String> {
        self.preview_offline_chain(&ChainRef {
            tip,
            node: None,
            typing_confirmed: false,
        })
    }

    /// The approval the desktop would make at this chain reference. A retained approval keeps
    /// its own reference and settings: any other reference, or any edit since, is refused until
    /// the creator sets the approval aside (Brian 2026-12-06). A new one is refused while `mr`
    /// asks for a consent of the policy that is not ticked: its box is then offered.
    pub fn preview_offline_chain(&mut self, r: &ChainRef) -> Result<Value, String> {
        if i32::try_from(r.tip.blocks).is_err()
            || r.tip.mediantime == 0
            || u32::try_from(r.tip.mediantime).is_err()
        {
            return Err(refugium_words::create::ENTER_A_VALID_BLOCK_HEIGHT_AND.into());
        }
        let bytes = self.exported_plan().ok_or(INVALID)?.to_vec();
        let bytes = bytes.as_slice();
        if let Some(existing) = self.retained_offline_approval() {
            let approved = chain_ref_of(existing).ok_or(INVALID)?;
            if approved.tip != r.tip {
                return Err(refugium_words::create::this_sitting_is_approved_at_a(
                    Self::describe_tip(approved.tip),
                ));
            }
            let mut retained = self.clone();
            retained.set_now(existing["clock"].as_u64().ok_or(INVALID)?);
            return match retained.approval_value(&approved, bytes) {
                Ok(v) if same_approval(&v, existing) => Ok(existing.clone()),
                _ => Err(CHANGED_AFTER.into()),
            };
        }
        // The choices are checked first; then the consents, which the approval carries.
        self.approval_value(r, bytes)?;
        self.ask_policy_consents(r.tip)?;
        self.approval_value(r, bytes)
    }

    /// Ask `mr` what consent the policy needs at `tip`, before anyone goes offline: the card is
    /// made later, with the approval's consents and no box. A tick covers the words its box
    /// shows, as at Mint. A refusal that names no consent is returned too: the finalizer would
    /// give it only after the sitting.
    fn ask_policy_consents(&mut self, tip: Tip) -> Result<(), String> {
        let shown = run::BoxWords {
            set_end: self.set_end.clone(),
            hot_cold: self.hot_cold.clone(),
        };
        let seats = self.seat_count();
        let inputs = self.inputs();
        let (asked, made) =
            run::as_ticked(&inputs, tip, &shown, &|i| run::policy_call(i, seats, tip))?;
        let set_end = Consent::AcceptSetEnd.index();
        let hot_cold = Consent::HotColdSeed.index();
        if asked.code == 0 {
            // What `mr` no longer asks for: the tick and its box go.
            if !made[set_end] {
                self.consents[set_end] = false;
                self.named[set_end] = false;
                self.set_end = None;
            }
            if !made[hot_cold] {
                self.consents[hot_cold] = false;
                self.named[hot_cold] = false;
                self.hot_cold = None;
            }
            return Ok(());
        }
        let lines: Vec<String> = asked.panel.lines().iter().map(|l| l.text.clone()).collect();
        let names = |c: &Consent| {
            lines
                .iter()
                .any(|l| !l.starts_with("warning: ") && l.contains(c.flag()))
        };
        if !Consent::EVERY.iter().any(names) {
            return Err(lines.join("\n"));
        }
        self.note_refusal(&lines, tip);
        let words = set_end_words(&asked.panel);
        if words.is_some() && words != self.set_end {
            self.consents[set_end] = false;
            self.set_end = words;
        }
        if run::asks_hot_cold(&asked.panel) && self.hot_cold != Some(inputs.hot_cold_words(tip)) {
            self.consents[hot_cold] = false;
            self.hot_cold = None;
        }
        Err(lines.join("\n"))
    }

    /// Whether a consent ticked now is for an approval: the plan is out and no card can be made
    /// before the hand-back.
    pub(crate) fn ticks_for_approval(&self) -> bool {
        self.sitting.exported.is_some() && self.minted.is_none() && self.waits_for_handback()
    }

    /// Whether a typed chain reference may be a typing mistake against the synced node's: the
    /// question to ask the creator, or `None` (Brian 2026-12-06). Asked when the typed height
    /// is below the node's, the typed date is before the node's, or the height and the date
    /// disagree by more than max(144 blocks, 20%) at about one block per 10 minutes.
    pub fn typing_doubt(typed: Tip, node: Tip) -> Option<String> {
        let below = typed.blocks < node.blocks || typed.mediantime < node.mediantime;
        let expected = i128::from(typed.mediantime.saturating_sub(node.mediantime)) / 600;
        let off = (i128::from(typed.blocks) - i128::from(node.blocks) - expected).abs();
        if !below && off <= 144.max(expected / 5) {
            return None;
        }
        Some(refugium_words::create::is_this_a_typing_mistake_you(
            Self::describe_tip(typed),
            Self::describe_tip(node),
        ))
    }

    /// A chain reference as the creator reads it: the height and the median time as a date.
    fn describe_tip(t: Tip) -> String {
        refugium_words::create::block_at(t.blocks, utc(t.mediantime))
    }

    /// The loud text of the chain reference an approval was made at.
    pub fn describe_chain_reference(a: &Value) -> String {
        let Some(r) = chain_ref_of(a) else {
            return refugium_words::create::THIS_APPROVAL_HAS_NO_READABLE_CHAIN.into();
        };
        let at = Self::describe_tip(r.tip);
        match (a["tip_source"].as_str(), r.node) {
            (Some("node"), _) => {
                refugium_words::create::chain_reference_at_approval_taken_from(&at)
            }
            (_, None) => refugium_words::create::chain_reference_at_approval_typed_by(&at),
            (_, Some(n)) if r.typing_confirmed => {
                refugium_words::create::chain_reference_at_approval_typed_by_2(
                    Self::describe_tip(n),
                    &at,
                )
            }
            (_, Some(n)) => refugium_words::create::chain_reference_at_approval_typed_by_3(
                Self::describe_tip(n),
                &at,
            ),
        }
    }

    /// The explicit action: set the pending approval aside so another can be made. Nothing is
    /// lost until a new approval is accepted; `keep_earlier_offline_approval` takes it back.
    pub fn discard_offline_approval(&mut self) -> Result<(), String> {
        let e = self.sitting.exported.as_mut().ok_or(NOTHING_TO_SET_ASIDE)?;
        if e.accepted.is_some() || self.sitting.read.is_some() || self.minted.is_some() {
            return Err(NOTHING_TO_SET_ASIDE.into());
        }
        let approval = e.approval.take().ok_or(NOTHING_TO_SET_ASIDE)?;
        self.sitting.superseded = Some(approval);
        self.forget_result_check();
        Ok(())
    }

    /// Take the set-aside approval back. False when none is set aside, or the plan was exported
    /// again since.
    pub fn keep_earlier_offline_approval(&mut self) -> bool {
        let Some(old) = self.sitting.superseded.as_ref() else {
            return false;
        };
        let Some(e) = self.sitting.exported.as_mut() else {
            return false;
        };
        if e.approval.is_some()
            || old["plan"].as_str().map(str::as_bytes) != Some(e.bytes.as_slice())
        {
            return false;
        }
        let Ok(consents) = serde_json::from_value::<[bool; 6]>(old["consents"].clone()) else {
            return false;
        };
        let at = chain_ref_of(old).map(|r| r.tip);
        e.approval = self.sitting.superseded.take();
        self.consents = consents;
        // The box says what this approval covers, not what a later look refused: its seeds are
        // read again from the plan, which is the approval's.
        self.hot_cold = None;
        let set_end = Consent::AcceptSetEnd.index();
        if let Some(tip) = at.filter(|_| consents[set_end]) {
            let mut without = self.inputs();
            without.consents[set_end] = false;
            self.set_end = run::policy_call(&without, self.seat_count(), tip)
                .ok()
                .and_then(|r| set_end_words(&r.panel));
        }
        true
    }

    /// Whether an approval is set aside.
    pub fn offline_approval_superseded(&self) -> bool {
        self.sitting.superseded.is_some()
    }

    /// The loud notice for a preview that replaces the approval set aside: each absolute lock
    /// old and new, and that backups from the old approval cannot be imported.
    pub fn offline_replacement_notice(&self, preview: &Value) -> Option<String> {
        let old = self.sitting.superseded.as_ref()?;
        if old == preview {
            return None;
        }
        let (was, now) = (
            absolute_locks(old["policy"].as_str().unwrap_or_default()),
            absolute_locks(preview["policy"].as_str().unwrap_or_default()),
        );
        let locks = if was == now {
            refugium_words::create::ITS_ABSOLUTE_LOCKS_STAY_THE_SAME.to_owned()
        } else if was.len() == now.len() {
            was.iter()
                .zip(&now)
                .enumerate()
                .map(|(i, (w, n))| {
                    refugium_words::create::lock_becomes(i + 1, lock_text(*w), lock_text(*n))
                })
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            refugium_words::create::its_absolute_locks_were_and_become(
                was.iter()
                    .map(|w| lock_text(*w))
                    .collect::<Vec<_>>()
                    .join(", "),
                now.iter()
                    .map(|n| lock_text(*n))
                    .collect::<Vec<_>>()
                    .join(", "),
            )
        };
        let tip_of = |a: &Value| {
            chain_ref_of(a).map_or_else(
                || refugium_words::create::AN_UNREADABLE_REFERENCE.to_owned(),
                |r| Self::describe_tip(r.tip),
            )
        };
        Some(refugium_words::create::this_replaces_the_approval_you_made(
            tip_of(old),
            tip_of(preview),
            &locks,
        ))
    }

    /// Accept only the settings and clock the guide actually displayed.
    pub fn accept_offline_preview(&mut self, preview: &Value) -> Result<PathBuf, String> {
        let mut frozen = self.clone();
        frozen.set_now(preview["clock"].as_u64().ok_or(INVALID)?);
        let r = chain_ref_of(preview).ok_or(INVALID)?;
        if frozen.preview_offline_chain(&r)? != *preview {
            return Err(refugium_words::create::WALLET_SETTINGS_CHANGED_REVIEW_THE_PLAN.into());
        }
        let path = frozen.approve_offline_chain(&r)?;
        self.sitting.exported = frozen.sitting.exported;
        self.sitting.superseded = frozen.sitting.superseded;
        self.forget_result_check();
        Ok(path)
    }

    /// Retain the exact public inputs and write the content-addressed authorization, with the
    /// height and time typed and no synced node. Call after showing the creator the selected tip
    /// and wallet settings.
    pub fn approve_offline_sitting(&mut self, tip: Tip) -> Result<PathBuf, String> {
        self.approve_offline_chain(&ChainRef {
            tip,
            node: None,
            typing_confirmed: false,
        })
    }

    /// As `approve_offline_sitting`, at this chain reference.
    pub fn approve_offline_chain(&mut self, r: &ChainRef) -> Result<PathBuf, String> {
        if self.sitting.read.is_some() || self.minted.is_some() {
            return Err(refugium_words::create::THIS_SITTING_HAS_ALREADY_RETURNED_KEYS.into());
        }
        let e = self.sitting.exported.clone().ok_or(INVALID)?;
        if let Some(existing) = &e.approval {
            // Only the retained approval is approved again: it keeps its reference and settings.
            self.preview_offline_chain(r)?;
            let path = e.exported_to.join(filename(existing));
            publish_identical(&path, existing.to_string().as_bytes())?;
            return Ok(path);
        }
        self.check_offline_plan(&e.bytes, r.tip)?;
        let approval = self.preview_offline_chain(r)?;
        let path = e.exported_to.join(filename(&approval));
        let bytes = approval.to_string();
        publish_identical(&path, bytes.as_bytes())?;
        self.forget_result_check();
        self.sitting.exported.as_mut().ok_or(INVALID)?.approval = Some(approval);
        self.sitting.superseded = None;
        Ok(path)
    }

    fn from_approval(a: &Value) -> Result<(Self, Tip), String> {
        let mut m = Self::new();
        let r = chain_ref_of(a).ok_or(INVALID)?;
        let tip = r.tip;
        if tip.blocks > i32::MAX as u64
            || tip.mediantime == 0
            || tip.mediantime > u64::from(u32::MAX)
        {
            return Err(INVALID.into());
        }
        m.set_now(a["clock"].as_u64().ok_or(INVALID)?);
        let mut draft = a["configuration"].clone();
        if !draft.is_object() {
            return Err(INVALID.into());
        }
        // Build mutable exchange state locally. No input paths or verification flags enter the model.
        let mut sitting = m.sitting_value();
        for k in ["make", "known", "words_qr"] {
            sitting[k] = draft["sitting"][k].clone();
        }
        for k in ["on", "holder", "parent", "words", "plate"] {
            sitting["hot"][k] = draft["sitting"]["hot"][k].clone();
        }
        draft["sitting"] = sitting;
        if !m.from_draft(draft.to_string().as_bytes()) {
            return Err(INVALID.into());
        }
        // An approval is written only once Warning F's ticks were set; it does not carry them.
        m.tick_every_need();
        m.tick_every_lock();
        m.approved_owner_heir = policy_has_owner_heir(a);
        m.consents = serde_json::from_value(a["consents"].clone()).map_err(|_| INVALID)?;
        let bytes = a["plan"].as_str().ok_or(INVALID)?.as_bytes();
        if !same_approval(&m.approval_value(&r, bytes)?, a) {
            return Err(INVALID.into());
        }
        m.check_offline_plan(bytes, tip)?;
        let plan_id = plan::parse(bytes).map_err(|_| INVALID)?.plan_id;
        m.sitting.exported = Some(Exported {
            bytes: bytes.to_vec(),
            plan_id,
            exported_to: PathBuf::new(),
            approval: None,
            accepted: None,
        });
        Ok((m, tip))
    }

    /// The v1 packet (`core`, spec 4.3) and the typed kits of the minting call.
    fn finalize_core(
        a: &Value,
        hb: &str,
    ) -> Result<(Self, Value, Vec<mr_codec::api::typed::KitView>), String> {
        let (mut m, tip) = Self::from_approval(a)?;
        let e = m.sitting.exported.clone().ok_or(INVALID)?;
        let p = plan::parse(&e.bytes).map_err(|_| INVALID)?;
        let h = handback::parse(hb.as_bytes()).map_err(|e| e.to_string())?;
        if super::practice_refused(h.practice, refugium_node::node::Network::session()) {
            return Err(refugium_words::create::W2_HB_08.into());
        }
        if h.plan_id != p.plan_id
            || h.network != p.network
            || h.plan_sha256 != format!("{:x}", Sha256::digest(&e.bytes))
        {
            return Err(refugium_words::create::THE_PUBLIC_KEYS_BELONG_TO_A.into());
        }
        if let Some(error) = answers(&p, &h) {
            return Err(error);
        }
        match (&p.hot, &h.hot) {
            (None, None) => {}
            (Some(plan), Some(hot)) if plan.seat.as_ref().map(|s| s.seat) == hot.seat => {
                if let plan::HotParent::Letter { words, .. } = plan.parent
                    && hot.words != words
                {
                    return Err(
                        refugium_words::create::PHONE_SEED_LENGTH_DIFFERS_FROM_APPROVAL.into(),
                    );
                }
                if let Some(seat) = &plan.seat {
                    let path = seat.path.trim_start_matches("m/");
                    if hot
                        .keys
                        .last()
                        .and_then(|s| s.split_once(']'))
                        .and_then(|(s, _)| s.split_once('/'))
                        .is_none_or(|(_, p)| p != path)
                    {
                        return Err(
                            refugium_words::create::THE_PHONE_SIGNING_PATH_DIFFERS_FROM.into()
                        );
                    }
                }
            }
            _ => return Err(refugium_words::create::THE_RETURNED_PHONE_WALLET_OR_ITS.into()),
        }
        m.keep_handback(&p, &h, hb.as_bytes().to_vec());
        m.fill_keys_from_read();
        m.check_offline_choices()?;
        if m.sitting.stale || m.sitting.read.is_none() || !m.all_records() {
            return Err(refugium_words::create::THE_RETURNED_KEYS_NO_LONGER_FILL.into());
        }
        let mut keys = BTreeMap::new();
        for (seat, k) in m.keys.iter().enumerate() {
            let r = k.record().ok_or(INVALID)?;
            let xpub = r
                .split_once(']')
                .ok_or(INVALID)?
                .1
                .parse()
                .map_err(|_| INVALID)?;
            if let Some(first) = keys.insert(mr_codec::render::seat_key(&xpub).1, seat) {
                return Err(refugium_words::create::seats_and_have_the_same_signing(
                    first, seat,
                ));
            }
        }
        let inputs = m.inputs();
        let (result, kits) = run::mint_typed_at_tip(&inputs, tip)?;
        if result.code != 0 || result.card.is_none() {
            return Err(result
                .panel
                .lines()
                .iter()
                .map(|l| l.text.as_str())
                .collect::<Vec<_>>()
                .join("\n"));
        }
        m.take_result(result, inputs.consents, inputs.seed_letters, m.now);
        let view = m.minted().ok_or(INVALID)?;
        if m.sitting.closing.bytes.is_empty() {
            return Err(refugium_words::create::THE_OFFLINE_WALLET_HAS_NO_CLOSING.into());
        }
        let packet = json!({"format":"refugium-offline-result-1","approval":digest(a),"handback":hb,
            "digest":view.digest,"card":view.strings,"closing":output_text(m.sitting.closing.bytes.clone())?,
            "inventory":output_text(m.inventory_bytes().ok_or(refugium_words::create::INCOMPLETE_ENGRAVING_INVENTORY)?)?,
            "holders":output_text(m.holder_inventory_bytes().map_err(|e|e.to_string())?)?});
        Ok((m, packet, kits))
    }

    /// The finalizer's response to an approval `-2` (spec 4.3): `{core, labels, refuges,
    /// executors}`. `label_api` makes the label run (the minting call is always the real codec).
    fn finalize_approved(a: &Value, hb: &str, label_api: &dyn CreateApi) -> Result<Value, String> {
        let (mut m, core, kits) = Self::finalize_core(a, hb)?;
        // The kit titles as the inventory names them (RV create/backups.rs `backup_inventory`).
        let groups = m
            .engrave_list()
            .ok_or(INVALID)?
            .map_err(|_| INVALID.to_owned())?;
        let title_of = |kit: usize| -> Result<String, String> {
            groups
                .iter()
                .find(|g| g.kit == Some(kit))
                .map(|g| g.title.clone())
                .ok_or_else(|| INVALID.to_owned())
        };
        let mut executors = Vec::new();
        for (i, k) in kits.iter().enumerate() {
            if let Some(mr_codec::api::typed::CardModeView::Executor(who)) = &k.card_mode {
                let j = kits
                    .iter()
                    .position(|o| {
                        &o.name == who
                            && matches!(
                                o.role,
                                mr_codec::api::typed::RoleKind::Helper
                                    | mr_codec::api::typed::RoleKind::Executor { letters: false }
                            )
                    })
                    .ok_or(INVALID)?;
                executors.push(json!({"heir":title_of(i)?, "executor":title_of(j)?}));
            }
        }
        let refuges: Vec<Value> = kits
            .first()
            .map(|k| k.refuges.as_slice())
            .unwrap_or_default()
            .iter()
            .map(|r| {
                let paths: Vec<Value> = r
                    .paths
                    .iter()
                    .map(|p| {
                        let seats: Vec<u8> = p.seats.iter().map(|(s, _)| *s).collect();
                        let opens: Vec<Value> = p
                            .opens
                            .iter()
                            .map(|o| match o {
                                mr_codec::api::typed::Opens::Band { block, early, late } => {
                                    json!({"band":{"block":block,"early":early,"late":late}})
                                }
                                mr_codec::api::typed::Opens::TimeLock(t) => json!({"time_lock":t}),
                                mr_codec::api::typed::Opens::AfterEachDeposit(t) => {
                                    json!({"after_each_deposit":t})
                                }
                            })
                            .collect();
                        json!({"seats":seats,"opens":opens})
                    })
                    .collect();
                json!({"shape":r.shape,"name":r.name,"epoch":r.epoch,"paths":paths})
            })
            .collect();
        // The label run, on this model's own copy, after `core` is made (4.3).
        let mut labels = Vec::new();
        if m.label_offer().is_some() {
            match m.add_label_plate(label_api) {
                LabelOutcome::Added => {}
                LabelOutcome::Refused(text) => return Err(text),
                LabelOutcome::NotOffered => return Err(INVALID.into()),
            }
            let roots = crate::create::late::label_roots(&m.minted.as_ref().ok_or(INVALID)?.stdout);
            let groups = m
                .engrave_list()
                .ok_or(INVALID)?
                .map_err(|_| INVALID.to_owned())?;
            let rows: Vec<_> = groups
                .into_iter()
                .flat_map(|g| g.rows)
                .filter(|r| r.label)
                .collect();
            if rows.len() != roots.len() {
                return Err(INVALID.into());
            }
            for (root, row) in roots.into_iter().zip(rows) {
                labels.push(json!({"root":root,"strings":row.strings}));
            }
        }
        Ok(json!({"core":core,"labels":labels,"refuges":refuges,"executors":executors}))
    }

    /// Validate the approval before seed collection, or finalize from public records only.
    pub fn offline_request(a: &Value, hb: Option<&str>) -> Result<Value, String> {
        Self::offline_request_with(a, hb, &RealApi)
    }

    /// [`Self::offline_request`] with `label_api` making the label run (the test seam of 4.3's
    /// card cross-check; the minting call itself is always the real codec).
    pub fn offline_request_with(
        a: &Value,
        hb: Option<&str>,
        label_api: &dyn CreateApi,
    ) -> Result<Value, String> {
        match hb {
            None => {
                Self::from_approval(a)?;
                Ok(json!("ready"))
            }
            Some(h) => Self::finalize_approved(a, h, label_api),
        }
    }

    /// The result watched by the desktop. The legacy I2 is private to the offline workflow until finalization succeeds.
    pub fn offline_return_path(&self) -> Option<PathBuf> {
        let e = self.sitting.exported.as_ref()?;
        Some(e.exported_to.join(format!(
            "refugium-result-{}.json",
            digest(e.approval.as_ref()?)
        )))
    }

    /// The retained authorization, for resuming the same sitting on another day.
    pub fn retained_offline_approval(&self) -> Option<&Value> {
        self.sitting.exported.as_ref()?.approval.as_ref()
    }

    /// The import's RF-G8 test: the settings differ from approval `a`. Compared are the approved
    /// `configuration` and consents; the other-cards tick (the returning creator's answer, which
    /// the import takes from this model) and the three id counters (they allocate ids and set no
    /// wallet setting) are taken from `a`, so adding and removing a person, refuge or path is undone.
    fn settings_differ(&self, a: &Value) -> Result<bool, String> {
        let approved = &a["configuration"];
        let mut c = self.approval_configuration()?;
        c["sibling"] = approved["sibling"].clone();
        c["people"]["next_id"] = approved["people"]["next_id"].clone();
        c["plane"]["next_id"] = approved["plane"]["next_id"].clone();
        c["plane"]["next_path"] = approved["plane"]["next_path"].clone();
        Ok(c != *approved || json!(self.consents) != a["consents"])
    }

    /// W2-28 item 4: an approval is held and not imported, and the settings changed since (the
    /// import would refuse with RF-G8). Step 5 stays closed meanwhile.
    pub fn offline_approval_changed(&self) -> bool {
        let Some(e) = self.sitting.exported.as_ref() else {
            return false;
        };
        let Some(a) = e.approval.as_ref() else {
            return false;
        };
        e.accepted.is_none()
            && self.minted.is_none()
            && self.sitting.read.is_none()
            && self.settings_differ(a).unwrap_or(true)
    }

    /// Walk-create F10 (Brian 2026-12-11, "not born in same sitting"): the node's tip at the
    /// approval when the Minted card came from this approval's sitting and every seed of it was
    /// born there (no `make existing` key, no `record-seed` block, no brought phone wallet).
    /// `None` otherwise, and when the approval holds no node value (a typed reference alone).
    pub fn born_in_sitting(&self) -> Option<Tip> {
        self.minted.as_ref()?;
        self.sitting.read.as_ref()?;
        let a = self.retained_offline_approval()?;
        let p = plan::parse(a["plan"].as_str()?.as_bytes()).ok()?;
        let born = p
            .keys
            .iter()
            .all(|k| matches!(k.make, plan::Make::Draws | plan::Make::GrownRoot(_)))
            && p.records.is_empty()
            && !matches!(
                p.hot.as_ref().map(|h| &h.parent),
                Some(plan::HotParent::Brought { .. })
            );
        if !born {
            return None;
        }
        chain_ref_of(a)?.node
    }

    /// This session's private runtime folder (`$XDG_RUNTIME_DIR`, as mr-gui passes it to the
    /// sitting): mr-sitting marks there the result it delivered on this computer, and the import
    /// takes a marked result at the return path with no comparison (one computer, one source).
    pub fn set_runtime_dir(&mut self, dir: Option<PathBuf>) {
        self.sitting.runtime_dir = dir;
    }

    /// The result check waiting for the holder's comparison, as `xxxx xxxx xxxx xxxx`.
    pub fn offline_result_check(&self) -> Option<String> {
        self.sitting
            .pending
            .as_deref()
            .map(|id| format!("{} {} {} {}", &id[0..4], &id[4..8], &id[8..12], &id[12..16]))
    }

    /// The holder saw the same result check on the offline sitting's last screen.
    pub fn confirm_offline_result_check(&mut self) {
        self.sitting.matched.clone_from(&self.sitting.pending);
    }

    pub(super) fn forget_result_check(&mut self) {
        self.sitting.matched = None;
        self.sitting.pending = None;
    }

    /// OP-OK, or OP-SKIP after a test-network skip: set by a successful v2 import (spec 3.3.1),
    /// kept until the next import or a new plan. It stays on the dashboard header.
    #[must_use]
    pub fn import_banner(&self) -> Option<String> {
        self.sitting.import_banner.clone()
    }

    /// OP-SKIP's line under each seat, after a test-network skip; `None` otherwise (a seat
    /// is never shown "backed up" when its backup was skipped).
    #[must_use]
    pub fn import_seat_line(&self) -> Option<String> {
        self.sitting.import_skipped.then(|| OP_SKIP_SEAT.to_owned())
    }

    /// "Print kit notes" (DS-18): why the button is disabled, `None` when it works. Only an
    /// imported `core` has the holders text it saves.
    #[must_use]
    pub fn print_kit_notes_reason(&self) -> Option<&'static str> {
        self.sitting
            .holders
            .is_none()
            .then_some(PRINT_KIT_NOTES_REASON)
    }

    /// The default file name of the dialog "Print kit notes" opens: the card's set id names it.
    #[must_use]
    pub fn print_kit_notes_name(&self) -> String {
        format!(
            "kit-notes-{}.txt",
            self.minted().map_or("holders", |m| m.set_id.as_str())
        )
    }

    /// A wallet reopened from a saved item keeps no `core`; a caller that holds the imported
    /// result's `holders` text (the import itself, and the GUI rows that stand in for it) gives
    /// it here, verbatim.
    pub fn keep_imported_holders(&mut self, holders: &str) {
        self.sitting.holders = Some(holders.to_owned());
    }

    /// "Save" in the Print kit notes dialog: the imported `core`'s `holders` text, byte for byte,
    /// to `path` through the private-file writer every text save uses. Nothing is written without
    /// an imported `core`.
    pub fn save_holders(
        &mut self,
        path: &std::path::Path,
        replace: bool,
    ) -> crate::create::SaveResult {
        let Some(text) = self.sitting.holders.as_deref() else {
            return crate::create::SaveResult::NothingToSave;
        };
        if !replace && path.exists() {
            return crate::create::SaveResult::AskReplace;
        }
        match crate::saveload::file::write_private(path, text.as_bytes()) {
            Ok(()) => crate::create::SaveResult::Saved,
            Err(e) => crate::create::SaveResult::Failed(crate::create::save_failed(
                &path.display().to_string(),
                &e.to_string(),
            )),
        }
    }

    /// The Open walk of an imported result (spec 3.3.2), `None` before an import.
    #[must_use]
    pub fn walk(&self) -> Option<&crate::create::walk::Walk> {
        self.sitting.walk.as_ref()
    }

    /// The Open walk, to answer its screens.
    pub fn walk_mut(&mut self) -> Option<&mut crate::create::walk::Walk> {
        self.sitting.walk.as_mut()
    }

    /// MOH A8: the `0x0011` record's bytes the accepted receipt gave, when one is written.
    #[must_use]
    pub fn backup_status_record(&self) -> Option<&[u8]> {
        self.sitting.backup_status.as_deref()
    }

    /// MOH A8: the `0x0012` record's bytes the accepted approval gave, when one is written.
    #[must_use]
    pub fn wallet_state_record(&self) -> Option<&[u8]> {
        self.sitting.wallet_state.as_deref()
    }

    /// MOH A8: a reopened wallet takes back the two records its file holds, so a later save
    /// writes them again.
    pub fn resume_a8_records(
        &mut self,
        backup_status: Option<Vec<u8>>,
        wallet_state: Option<Vec<u8>>,
    ) {
        self.sitting.backup_status = backup_status;
        self.sitting.wallet_state = wallet_state;
    }

    /// The walk's input and record bytes, as a saved wallet keeps them.
    #[must_use]
    pub fn walk_bytes(&self) -> Option<(Vec<u8>, Vec<u8>)> {
        let w = self.sitting.walk.as_ref()?;
        Some((w.input().to_bytes(), w.record().to_bytes()))
    }

    /// Whether `card` (its strings) is the card this window holds after the import.
    #[must_use]
    pub fn holds_card(&self, card: &[String]) -> bool {
        let lines = |v: &[String]| -> Vec<String> {
            v.iter()
                .map(|l| l.trim().to_owned())
                .filter(|l| !l.is_empty())
                .collect()
        };
        let want = lines(card);
        !want.is_empty() && self.minted().is_some_and(|m| lines(&m.strings) == want)
    }

    /// What limits Receive of `card` at refuge `refuge` while this window holds the card the
    /// import left (spec 3.3.8): the walk's note, `None` once its limit lifts or when `card`
    /// is another card. The card this window holds with no walk fails closed.
    #[must_use]
    pub fn receive_limit_for(
        &self,
        card: &[String],
        refuge: usize,
        epoch: u64,
    ) -> Option<crate::create::walk::ReceiveNote> {
        if !self.holds_card(card) {
            return None;
        }
        match &self.sitting.walk {
            Some(w) => w.limit_note(refuge, epoch),
            None => Some(crate::create::walk::ReceiveNote::closed()),
        }
    }

    /// Resume the walk from a saved input and record; `false` (and no walk) when either does
    /// not read.
    pub fn resume_walk(&mut self, input: &[u8], record: &[u8]) -> bool {
        use crate::create::walk::{Walk, WalkInput, WalkRecord};
        match (WalkInput::from_bytes(input), WalkRecord::from_bytes(record)) {
            (Some(i), Some(r)) => {
                self.sitting.walk = Some(Walk::resume(i, r));
                true
            }
            _ => false,
        }
    }

    /// The OP-0 note under the result check (spec 3.3.1, E-9) for the plan's network line;
    /// a testnet4 wallet's plan says `testnet`, and testnet4 is never printed as the flag.
    #[must_use]
    pub fn compare_note(network: &str) -> String {
        let network = if network == "testnet4" {
            "testnet"
        } else {
            network
        };
        format!(
            "If they differ, do not press it: copy the result from the offline computer again. If that screen is closed, compare with the result check you wrote down. If you wrote none down and you made a creator recovery sheet, run mr-sitting restore-sheet --network {network} --photo <photo of the printed sheet> on the offline computer: it shows the result check recorded on the sheet. That photo is a copy of every seed on the sheet: delete it afterwards from the phone or camera that took it, from that phone's recently deleted album and cloud photo backup, from the drive and from any computer that copied it. With no sheet, run the sitting again from the same approval, then destroy every plate and paper of the seeds made in the first sitting. A plate or paper made there for a seed you brought is still a backup of that seed: keep it unless you still hold that seed's own backup. Destroy that sitting's recovery sheet if one was made, and delete every photo of it."
        )
    }

    /// The network line of the approval's plan (`main`, `signet`, `testnet` or `regtest`),
    /// once an approval exists.
    #[must_use]
    pub fn offline_network(&self) -> Option<String> {
        let a = self.sitting.exported.as_ref()?.approval.as_ref()?;
        plan::parse(a["plan"].as_str()?.as_bytes())
            .ok()
            .map(|p| p.network)
    }

    /// Reproduce the wallet from the locally retained authorization before accepting a return.
    /// `file` is the whole v2 result file (spec 4.3: `core`, `format`, `receipt`).
    pub fn import_offline_result(&mut self, file: &Value) -> Result<(), String> {
        self.import_offline(file, false)
    }

    /// The import banner, after W-MN-08 when the hand-back of a mainnet wallet says that the
    /// sitting ran on a computer with a network: the read mints and leaves step 5, so the notice
    /// there is not seen. The test networks keep the notice of step 5 alone.
    pub fn networked_banner(
        banner: String,
        handback: &str,
        network: refugium_node::node::Network,
    ) -> String {
        let networked = handback::parse(handback.as_bytes()).is_ok_and(|h| h.networked);
        if networked && network.kind() == refugium_node::node::Kind::Main {
            format!("{} {banner}", super::networked_text(network))
        } else {
            banner
        }
    }

    /// OP-OK or OP-SKIP for an accepted receipt, and whether it is the skip (spec 3.3.1).
    fn banner_of(receipt: &Value) -> (String, bool) {
        if receipt["test_network_skip"] == json!(true) {
            return (OP_SKIP.to_owned(), true);
        }
        let items = receipt["items"].as_array().map_or(&[][..], Vec::as_slice);
        let kits: std::collections::BTreeSet<&str> =
            items.iter().filter_map(|i| i["kit"].as_str()).collect();
        let unread: Vec<String> = items
            .iter()
            .filter(|i| i["state"] == PRINTED)
            .map(|i| {
                format!(
                    "{} · {}",
                    i["kit"].as_str().unwrap_or_default(),
                    i["label"].as_str().unwrap_or_default()
                )
            })
            .collect();
        let mut text = if unread.is_empty() {
            refugium_words::create::every_backup_of_this_wallet_was(items.len(), kits.len())
        } else {
            refugium_words::create::backups_in_kits_were_made_in(
                items.len(),
                kits.len(),
                unread.join("; "),
            )
        };
        let letters: Vec<&str> = receipt["seeds"]
            .as_array()
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .filter(|s| s["passphrase"] == "set")
            .filter_map(|s| s["letter"].as_str())
            .collect();
        if !letters.is_empty() {
            text.push_str(
                &refugium_words::create::seeds_also_need_their_passphrases_which(
                    letters.join(", "),
                ),
            );
        }
        text.push_str(OP_KIT_NOTES);
        (text, false)
    }

    /// What the Open walk is built from (spec 3.3.2 to 3.3.7): the receipt's seeds and backup
    /// titles, the hand-back's fingerprints, and the refuges of the first kit's typed view. A
    /// path's signing sets come from its `who` form (`AnyOf` and `RequiredWith` as groups, any
    /// other form as `Over`, which counts only when every key of the path is counted). The first
    /// address of each refuge is not known offline: it is left empty until the caller sets it.
    fn walk_input(
        receipt: &Value,
        hb: &str,
        kits: &[mr_codec::api::typed::KitView],
        network: &str,
        skip: bool,
    ) -> Option<crate::create::walk::WalkInput> {
        use crate::create::walk::{WalkInput, WalkPath, WalkRefuge, WalkSeed};
        use mr_codec::api::typed::{SeedForm, Who};
        use mr_codec::paths::Quorum;
        use std::collections::BTreeSet;
        let h = handback::parse(hb.as_bytes()).ok()?;
        let items = receipt["items"].as_array()?;
        let label_of = |kind: &str, letter: char| {
            items
                .iter()
                .filter(|i| i["kind"] == kind)
                .filter_map(|i| i["label"].as_str())
                .find(|l| l.ends_with(&format!(" {letter}")))
                .map(str::to_owned)
        };
        let mut seeds = Vec::new();
        for s in receipt["seeds"].as_array()? {
            let mut letters = s["letter"].as_str()?.chars();
            let (Some(letter), None) = (letters.next(), letters.next()) else {
                continue;
            };
            let origin = s["origin"].as_str()?;
            if origin.starts_with("phone") {
                continue;
            }
            let fp = h
                .keys
                .iter()
                .find(|k| k.letter == letter)?
                .fingerprint
                .to_lowercase();
            seeds.push(WalkSeed {
                letter,
                person: s["holder"].as_str()?.to_owned(),
                label: label_of("seed", letter)
                    .unwrap_or_else(|| refugium_words::create::seed_2(letter)),
                fp,
                root: origin
                    .strip_prefix("grown root ")
                    .and_then(|n| n.parse().ok()),
                brought: origin == "brought",
                passphrase: s["passphrase"] == "set",
                device: s["device"].as_str().unwrap_or_default().to_owned(),
            });
        }
        let hot = h.hot.as_ref().map(|x| x.letter);
        let phone_label = hot.and_then(|_| {
            items
                .iter()
                .find(|i| i["kind"] == "hot")
                .and_then(|i| i["label"].as_str())
                .map(str::to_owned)
        });
        let mut refuges = Vec::new();
        for r in kits.first()?.refuges.iter() {
            let width = r.seats.iter().map(|s| usize::from(s.seat) + 1).max()?;
            let mut seat_letters = vec!['?'; width];
            for s in &r.seats {
                seat_letters[usize::from(s.seat)] = match &s.seed {
                    SeedForm::Own(c) | SeedForm::Root { letter: c, .. } => *c,
                    SeedForm::Hot { .. } => hot.unwrap_or('?'),
                };
            }
            let mut paths = Vec::new();
            for p in &r.paths {
                let keys: BTreeSet<u8> = p.seats.iter().map(|(s, _)| *s).collect();
                let quorum = match &p.who {
                    Who::Alone | Who::Together => Quorum::Sets(vec![keys.clone()]),
                    Who::AnyOf => Quorum::Groups {
                        mand: BTreeSet::new(),
                        groups: vec![(p.quorum, keys.clone())],
                    },
                    Who::RequiredWith { required, of } => {
                        let mand: BTreeSet<u8> = required.iter().copied().collect();
                        let rest = keys.difference(&mand).copied().collect();
                        Quorum::Groups {
                            mand,
                            groups: vec![(*of, rest)],
                        }
                    }
                    Who::AtLeast => Quorum::Over,
                };
                paths.push(WalkPath {
                    quorum,
                    keys,
                    locked: !p.opens.is_empty(),
                });
            }
            refuges.push(WalkRefuge {
                name: r.name.clone().unwrap_or_else(|| r.display_id.clone()),
                epoch: r.epoch,
                seat_letters,
                first_address: String::new(),
                paths,
            });
        }
        Some(WalkInput {
            seeds,
            refuges,
            hot,
            phone_label,
            connected: false,
            skip,
            network: network.to_owned(),
            words_qr: false,
            unchecked_warn: false,
        })
    }

    /// RF-G1 with `<file name>` filled: the open saved file's name, or "a .refugium file" with
    /// none open (ruling 2026-12-09).
    fn rf_g1(&self) -> String {
        if self.open_file.is_empty() {
            RF_G1_NO_FILE.to_owned()
        } else {
            RF_G1.replace("<file name>", &self.open_file)
        }
    }

    /// `at_return_path`: the file is the one at [`Self::offline_return_path`], not one the holder chose.
    /// Checks in the order of spec 3.3.1: RF-G1, the result format (RF-G2; a later one RF-G4u),
    /// RF-G3, RF-G6, RF-G8, the re-made `core` (RF-G7), the receipt (RF-G5, then RF-G4, then
    /// RF-G4u), then the compare.
    pub(super) fn import_offline(
        &mut self,
        file: &Value,
        at_return_path: bool,
    ) -> Result<(), String> {
        let e = self.sitting.exported.clone().ok_or_else(|| self.rf_g1())?;
        let a = e.approval.as_ref().ok_or_else(|| self.rf_g1())?;
        // A later result format is a newer mr-sitting's: none of its fields is read, so it gets
        // RF-G4u here, before RF-G3. A file with no result format is no result (never RF-G2's
        // destroy advice).
        let format = file["format"].as_str().unwrap_or_default();
        if format != RESULT_FORMAT {
            return Err(if format == RESULT_FORMAT_V1 {
                RF_G2
            } else if format.starts_with(RESULT_FORMAT_FAMILY) {
                RF_G4U
            } else {
                NOT_A_RESULT
            }
            .into());
        }
        if !file["receipt"].is_object() || !file["core"].is_object() {
            return Err(RF_G2.into());
        }
        let packet = &file["core"];
        if packet["approval"] != json!(digest(a)) {
            return Err(RF_G3.into());
        }
        let id = digest(packet);
        if let Some(prev) = &e.accepted {
            return if prev == &id
                && self.minted().is_some_and(|m| {
                    packet["digest"] == m.digest && packet["card"] == json!(m.strings)
                })
                && packet["closing"]
                    .as_str()
                    .is_some_and(|c| c.as_bytes() == self.sitting.closing.bytes)
                && self.holder_inventory_bytes().ok().as_deref()
                    == packet["holders"].as_str().map(str::as_bytes)
            {
                Ok(())
            } else {
                Err(RF_G6.into())
            };
        }
        self.sitting.pending = None;
        // Acknowledgments belong to the returning creator. All policy and key fields
        // still have to match the exact approved draft.
        if self.minted.is_some() || self.sitting.read.is_some() || self.settings_differ(a)? {
            return Err(RF_G8.into());
        }
        let (mut next, expected, kits) =
            Self::finalize_core(a, packet["handback"].as_str().ok_or(INVALID)?)?;
        if expected != *packet {
            return Err(RF_G7.into());
        }
        let network = plan::parse(a["plan"].as_str().ok_or(INVALID)?.as_bytes())
            .map_err(|_| INVALID)?
            .network;
        check_sitting_receipt(packet, &file["receipt"], &network)?;
        let (banner, skipped) = Self::banner_of(&file["receipt"]);
        let banner = Self::networked_banner(
            banner,
            packet["handback"].as_str().unwrap_or_default(),
            refugium_node::node::Network::session(),
        );
        // Rewalk 1 (W-A8-1): the owner-heir route always shows the result check, also for a result
        // delivered on this computer; the same-machine skip stays for the other presets.
        let here = !self.moh_route()
            && at_return_path
            && delivered_here(self.sitting.runtime_dir.as_deref(), &digest(a), &id);
        if !here && self.sitting.matched.as_deref() != Some(id.as_str()) {
            self.sitting.pending = Some(id);
            return Err(RESULT_CHECK_ASK.into());
        }
        let words_qr = a["configuration"]["sitting"]["words_qr"] == true;
        let owner_heir = self.owner_heir_picked();
        // MOH A8: an owner-heir wallet's records, from this accepted receipt and approval.
        if self.moh_route() {
            let (owner, heir) = self.a5_names();
            let name = format!(
                "{} and {}",
                if owner.is_empty() { "Owner" } else { &owner },
                if heir.is_empty() { "Heir" } else { &heir }
            );
            next.sitting.backup_status = crate::create::a8::backup_status_record(
                &file["receipt"],
                packet["inventory"].as_str().unwrap_or_default(),
            );
            next.sitting.wallet_state = crate::create::a8::wallet_state_record(a, &name, self.now);
            // MOH A8: Next opens A10 first.
            next.sitting.kits_open = next.sitting.backup_status.is_some();
        }
        // The box keeps the words its tick was given for.
        if self.set_end.is_some() && next.consents[Consent::AcceptSetEnd.index()] {
            next.set_end.clone_from(&self.set_end);
            if let Some(card) = next.minted.as_mut() {
                card.set_end.clone_from(&self.set_end);
            }
        }
        if self.hot_cold.is_some() && next.consents[Consent::HotColdSeed.index()] {
            next.hot_cold.clone_from(&self.hot_cold);
            if let Some(card) = next.minted.as_mut() {
                card.hot_cold.clone_from(&self.hot_cold);
            }
        }
        next.sibling = self.sibling;
        next.heir_date = self.heir_date;
        next.dates_answered.clone_from(&self.dates_answered);
        next.needs_ticked.clone_from(&self.needs_ticked);
        next.locked_ticks.clone_from(&self.locked_ticks);
        next.sitting.folder = self.sitting.folder.clone();
        next.sitting.exported = Some(Exported {
            accepted: Some(id),
            ..e
        });
        next.current = next.after_mint_step();
        next.sitting.import_banner = Some(banner);
        next.sitting.import_skipped = skipped;
        next.sitting.holders = packet["holders"].as_str().map(str::to_owned);
        // The Open walk (spec 3.3.2): a receipt or card the walk cannot be read from leaves no
        // walk; the import itself stands.
        next.sitting.walk = Self::walk_input(
            &file["receipt"],
            packet["handback"].as_str().unwrap_or_default(),
            &kits,
            &network,
            skipped,
        )
        .map(|mut input| {
            // MOH W1: the Words QR switch comes from the accepted approval, never the draft.
            input.words_qr = words_qr;
            input.unchecked_warn = owner_heir;
            crate::create::walk::Walk::new(input)
        });
        let (cin, _) = next.sit_command().and_then(|s| s.closing).ok_or(INVALID)?;
        for (key, path) in [
            ("inventory", cin.with_extension("kits.json")),
            ("holders", cin.with_extension("holder-kits.json")),
            ("closing", cin),
        ] {
            publish_identical(&path, packet[key].as_str().ok_or(INVALID)?.as_bytes())?;
        }
        *self = next;
        Ok(())
    }
}

#[test]
fn approval_comparison_includes_consent_even_when_the_plan_is_unchanged() -> Result<(), String> {
    let mut model = CreateModel::new();
    assert!(model.start_toggle_preset("owner-heir").is_ok());
    let approved = json!({
        "configuration": model.approval_configuration()?,
        "consents": model.consents,
    });
    assert_eq!(model.settings_differ(&approved), Ok(false));
    model.consents[0] = true;
    assert_eq!(model.settings_differ(&approved), Ok(true));
    Ok(())
}

#[cfg(unix)]
#[test]
fn delivery_mark_requires_an_absolute_private_directory_and_short_regular_file()
-> std::io::Result<()> {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let mark = root.join("refugium-result-public.sha256");
    let ok = |path: &Path| delivered_here(Some(path), "public", "abc");
    std::fs::set_permissions(root, std::fs::Permissions::from_mode(0o700))?;
    std::fs::write(&mark, "abc\n")?;
    assert!(ok(root));
    let cwd = std::env::current_dir()?;
    let mut relative = std::path::PathBuf::new();
    for _ in cwd.ancestors().skip(1) {
        relative.push("..");
    }
    relative.push(root.strip_prefix("/").map_err(std::io::Error::other)?);
    assert!(relative.join("refugium-result-public.sha256").is_file());
    assert!(!ok(&relative));
    for open_to_others in [0o720, 0o702] {
        std::fs::set_permissions(root, std::fs::Permissions::from_mode(open_to_others))?;
        assert!(!ok(root), "{open_to_others:o}");
    }
    std::fs::set_permissions(root, std::fs::Permissions::from_mode(0o700))?;
    let other = root.join("other");
    std::fs::rename(&mark, &other)?;
    symlink(&other, &mark)?;
    assert!(!ok(root));
    std::fs::remove_file(&mark)?;
    std::fs::write(&mark, format!("abc{}", " ".repeat(78)))?;
    assert!(!ok(root));
    std::fs::write(&mark, format!("abc{}", " ".repeat(77)))?;
    assert!(ok(root));
    Ok(())
}
