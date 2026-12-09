//! Public wallet authorization and deterministic, node-free finalization.
use super::*;
use crate::create::RealApi;
use std::collections::BTreeMap;
use std::io::Write;

const FORMAT: &str = "refugium-offline-sitting-2";
/// The import waits for the holder's comparison of the result check (Brian 2026-12-08: compare, never type).
pub const RESULT_CHECK_ASK: &str = "The wallet from the offline sitting is here and matches this approval. Compare its result check with the one on the offline sitting's last screen.";
const INVALID: &str =
    "The offline sitting approval is incomplete or differs from the wallet configuration.";

/// Spec 4.4's import checks on a result's receipt (RED stub).
pub fn check_sitting_receipt(
    _core: &Value,
    _receipt: &Value,
    _plan_network: &str,
) -> Result<usize, String> {
    unimplemented!("RW-2 B: check_sitting_receipt")
}

pub(super) fn digest(value: &Value) -> String {
    format!("{:x}", Sha256::digest(value.to_string().as_bytes()))
}

/// Whether mr-sitting marked result `id` of approval `approval` as delivered on this computer:
/// `<runtime>/refugium-result-<approval>.sha256` holds the result's SHA-256, in a folder of this
/// user that no other user can write. A result that crossed from another computer has no such
/// mark here, whatever terminal mr-gui launched (architect-handback-c1-1208).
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
            || "an invalid date".to_owned(),
            |d| d.format("%Y-%m-%d %H:%M UTC").to_string(),
        )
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

pub(super) const HELD_EXPORT: &str = "This draft holds an offline approval, and its sitting may already have made backups, so a changed plan is not exported over it. Undo the change to use that approval again, or set the approval aside first.";
const CHANGED_AFTER: &str = "The wallet settings changed after the approval was made. Undo the change to use that approval again, or set the approval aside first; backups already made from it could then not be imported.";
const NOTHING_TO_SET_ASIDE: &str = "There is no pending approval to set aside.";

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
            return Err(format!("A conflicting file exists at {}.", path.display()));
        }
        let mut existing = Vec::new();
        f.take(bytes.len() as u64 + 1)
            .read_to_end(&mut existing)
            .map_err(|e| e.to_string())?;
        if existing != bytes {
            return Err(format!("A conflicting file exists at {}.", path.display()));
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
            "make":sit["make"], "known":sit["known"],
            "hot": {"on":hot["on"], "holder":hot["holder"], "parent":hot["parent"],
                "words":hot["words"], "plate":hot["plate"]}
        });
        d["sitting"] = settings;
        d["step"] = json!(1);
        Ok(d)
    }

    fn check_offline_choices(&self) -> Result<(), String> {
        if !self.any_make(|_| true) {
            return Err("Choose the people, seats and seed sources first.".into());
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
                    return Err("Use a participant name of up to 64 letters, numbers, spaces or ordinary name punctuation.".into());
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
                generation: self.path_generation,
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
            return Err(
                "The exported seats differ at the approved chain reference. Export the plan again."
                    .into(),
            );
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
            "configuration":self.approval_configuration()?,
            "plan":std::str::from_utf8(plan).map_err(|_| INVALID)?
        });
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
    pub fn preview_offline_sitting(&self, tip: Tip) -> Result<Value, String> {
        self.preview_offline_chain(&ChainRef {
            tip,
            node: None,
            typing_confirmed: false,
        })
    }

    /// The approval the desktop would make at this chain reference. A retained approval keeps
    /// its own reference and settings: any other reference, or any edit since, is refused until
    /// the creator sets the approval aside (Brian 2026-12-06).
    pub fn preview_offline_chain(&self, r: &ChainRef) -> Result<Value, String> {
        if i32::try_from(r.tip.blocks).is_err()
            || r.tip.mediantime == 0
            || u32::try_from(r.tip.mediantime).is_err()
        {
            return Err("Enter a valid chain height and median block time in Unix seconds.".into());
        }
        let bytes = self.exported_plan().ok_or(INVALID)?;
        if let Some(existing) = self.retained_offline_approval() {
            let approved = chain_ref_of(existing).ok_or(INVALID)?;
            if approved.tip != r.tip {
                return Err(format!(
                    "This sitting is approved at {}. A different chain reference would change its locks, so the approval is kept as it is. To use another one, set the approval aside first; backups already made from it could then not be imported.",
                    Self::describe_tip(approved.tip)
                ));
            }
            let mut retained = self.clone();
            retained.set_now(existing["clock"].as_u64().ok_or(INVALID)?);
            return match retained.approval_value(&approved, bytes) {
                Ok(v) if v == *existing => Ok(v),
                _ => Err(CHANGED_AFTER.into()),
            };
        }
        self.approval_value(r, bytes)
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
        Some(format!(
            "Is this a typing mistake? You typed {}. This computer's node, which is synced, says {}. Blocks come about every 10 minutes, so these two do not fit together. Correct the values, or say they are right and approve them as typed.",
            Self::describe_tip(typed),
            Self::describe_tip(node)
        ))
    }

    /// A chain reference as the creator reads it: the height and the median time as a date.
    fn describe_tip(t: Tip) -> String {
        format!("block {} at {}", t.blocks, utc(t.mediantime))
    }

    /// The loud text of the chain reference an approval was made at.
    pub fn describe_chain_reference(a: &Value) -> String {
        let Some(r) = chain_ref_of(a) else {
            return "This approval has no readable chain reference.".into();
        };
        let at = Self::describe_tip(r.tip);
        match (a["tip_source"].as_str(), r.node) {
            (Some("node"), _) => format!(
                "Chain reference at approval: {at}, taken from this computer's synced node."
            ),
            (_, None) => format!(
                "Chain reference at approval: {at}, typed by you. No synced node on this computer checked it."
            ),
            (_, Some(n)) if r.typing_confirmed => format!(
                "Chain reference at approval: {at}, typed by you. This computer's node said {}; you confirmed that your values are no typing mistake.",
                Self::describe_tip(n)
            ),
            (_, Some(n)) => format!(
                "Chain reference at approval: {at}, typed by you. This computer's node said {}, and the two fit together.",
                Self::describe_tip(n)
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
        let Ok(consents) = serde_json::from_value(old["consents"].clone()) else {
            return false;
        };
        e.approval = self.sitting.superseded.take();
        self.consents = consents;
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
            "Its absolute locks stay the same.".to_owned()
        } else if was.len() == now.len() {
            was.iter()
                .zip(&now)
                .enumerate()
                .map(|(i, (w, n))| {
                    format!(
                        "lock {}: {} becomes {}.",
                        i + 1,
                        lock_text(*w),
                        lock_text(*n)
                    )
                })
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            format!(
                "Its absolute locks were {} and become {}.",
                was.iter()
                    .map(|w| lock_text(*w))
                    .collect::<Vec<_>>()
                    .join(", "),
                now.iter()
                    .map(|n| lock_text(*n))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        let tip_of = |a: &Value| {
            chain_ref_of(a).map_or_else(
                || "an unreadable reference".to_owned(),
                |r| Self::describe_tip(r.tip),
            )
        };
        Some(format!(
            "This replaces the approval you made earlier. Its chain reference was {}; the new one is {}. {locks} Backups already made from the earlier approval cannot be imported into the new wallet.",
            tip_of(old),
            tip_of(preview)
        ))
    }

    /// Accept only the settings and clock the guide actually displayed.
    pub fn accept_offline_preview(&mut self, preview: &Value) -> Result<PathBuf, String> {
        let mut frozen = self.clone();
        frozen.set_now(preview["clock"].as_u64().ok_or(INVALID)?);
        let r = chain_ref_of(preview).ok_or(INVALID)?;
        if frozen.preview_offline_chain(&r)? != *preview {
            return Err("Wallet settings changed. Review the plan again.".into());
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
            return Err("This sitting has already returned keys.".into());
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
        let approval = self.approval_value(r, &e.bytes)?;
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
        for k in ["make", "known"] {
            sitting[k] = draft["sitting"][k].clone();
        }
        for k in ["on", "holder", "parent", "words", "plate"] {
            sitting["hot"][k] = draft["sitting"]["hot"][k].clone();
        }
        draft["sitting"] = sitting;
        if !m.from_draft(draft.to_string().as_bytes()) {
            return Err(INVALID.into());
        }
        m.consents = serde_json::from_value(a["consents"].clone()).map_err(|_| INVALID)?;
        let bytes = a["plan"].as_str().ok_or(INVALID)?.as_bytes();
        if &m.approval_value(&r, bytes)? != a {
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
        if h.plan_id != p.plan_id
            || h.network != p.network
            || h.plan_sha256 != format!("{:x}", Sha256::digest(&e.bytes))
        {
            return Err("The public keys belong to a different sitting.".into());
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
                    return Err("Phone seed length differs from approval.".into());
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
                        return Err("The phone signing path differs from approval.".into());
                    }
                }
            }
            _ => return Err("The returned phone wallet or its seat differs from approval.".into()),
        }
        m.keep_handback(&p, &h, hb.as_bytes().to_vec());
        m.fill_keys_from_read();
        m.check_offline_choices()?;
        if m.sitting.stale || m.sitting.read.is_none() || !m.all_records() {
            return Err("The returned keys no longer fill the approved seats.".into());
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
                return Err(format!(
                    "Seats @{first} and @{seat} have the same signing public key."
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
        m.take_result(result, inputs.consents, inputs.creator_letters, m.now);
        let view = m.minted().ok_or(INVALID)?;
        if m.sitting.closing.bytes.is_empty() {
            return Err("The offline wallet has no closing record.".into());
        }
        let packet = json!({"format":"refugium-offline-result-1","approval":digest(a),"handback":hb,
            "digest":view.digest,"card":view.strings,"closing":output_text(m.sitting.closing.bytes.clone())?,
            "inventory":output_text(m.inventory_bytes().ok_or("Incomplete engraving inventory.")?)?,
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
                let j = kits.iter().position(|o| &o.name == who).ok_or(INVALID)?;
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

    /// OP-OK or OP-SKIP: the banner after a successful v2 import (RED stub).
    pub fn import_banner(&self) -> Option<String> {
        unimplemented!("RW-2 B: import banner")
    }

    /// OP-SKIP's per-seat line (RED stub).
    pub fn import_seat_line(&self) -> Option<String> {
        unimplemented!("RW-2 B: import seat line")
    }

    /// The OP-0 compare note for the plan's network line (RED stub).
    pub fn compare_note(_network: &str) -> String {
        unimplemented!("RW-2 B: compare note")
    }

    /// The network line of the approval's plan (RED stub).
    pub fn offline_network(&self) -> Option<String> {
        unimplemented!("RW-2 B: offline network")
    }

    /// Reproduce the wallet from the locally retained authorization before accepting a return.
    pub fn import_offline_result(&mut self, packet: &Value) -> Result<(), String> {
        self.import_offline(packet, false)
    }

    /// `at_return_path`: the file is the one at [`Self::offline_return_path`], not one the holder chose.
    pub(super) fn import_offline(
        &mut self,
        packet: &Value,
        at_return_path: bool,
    ) -> Result<(), String> {
        let e = self.sitting.exported.clone().ok_or(INVALID)?;
        let a = e.approval.as_ref().ok_or(INVALID)?;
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
                Err("A different result or wallet is already associated with this approval.".into())
            };
        }
        self.sitting.pending = None;
        // Acknowledgments belong to the returning creator. All policy and key fields
        // still have to match the exact approved draft.
        let mut configuration = self.approval_configuration()?;
        configuration["sibling"] = a["configuration"]["sibling"].clone();
        if self.minted.is_some()
            || self.sitting.read.is_some()
            || configuration != a["configuration"]
            || json!(self.consents) != a["consents"]
        {
            return Err("The local wallet settings changed after approval.".into());
        }
        let (mut next, expected, _) =
            Self::finalize_core(a, packet["handback"].as_str().ok_or(INVALID)?)?;
        if expected != *packet {
            return Err("The returned card, public keys or holder kits differ from the locally reproduced wallet.".into());
        }
        let here =
            at_return_path && delivered_here(self.sitting.runtime_dir.as_deref(), &digest(a), &id);
        if !here && self.sitting.matched.as_deref() != Some(id.as_str()) {
            self.sitting.pending = Some(id);
            return Err(RESULT_CHECK_ASK.into());
        }
        next.sibling = self.sibling;
        next.sitting.folder = self.sitting.folder.clone();
        next.sitting.exported = Some(Exported {
            accepted: Some(id),
            ..e
        });
        next.current = next.after_mint_step();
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
