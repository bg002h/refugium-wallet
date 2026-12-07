//! Public wallet authorization and deterministic, node-free finalization.
use super::*;
use crate::create::RealApi;
use std::collections::BTreeMap;
use std::io::Write;

const FORMAT: &str = "refugium-offline-sitting-1";
const INVALID: &str =
    "The offline sitting approval is incomplete or differs from the wallet configuration.";

pub(super) fn digest(value: &Value) -> String {
    format!("{:x}", Sha256::digest(value.to_string().as_bytes()))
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
    pub(in crate::create) fn invalidate_pending_approval(&mut self) {
        if self
            .sitting
            .exported
            .as_ref()
            .is_some_and(|e| e.approval.is_some() && e.accepted.is_none())
        {
            self.sitting.exported = None;
            self.sitting.comparison = None;
        }
    }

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
        if self.entry != Entry::BuildMyOwn || !self.any_make(Make::is_sitting) {
            return Err("Choose the people, seats and seed sources first.".into());
        }
        if let Some(g) = self.step3_gate_off() {
            return Err(g.reason.unwrap_or_else(|| INVALID.into()));
        }
        for (i, k) in self.keys.iter().enumerate() {
            if !self.seat_is_sitting(i) && k.record().is_none() {
                return Err(format!(
                    "Supply a valid public record for external seat @{i}."
                ));
            }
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

    fn approval_value(&self, tip: Tip, plan: &[u8]) -> Result<Value, String> {
        self.check_offline_choices()?;
        Ok(json!({
            "format":FORMAT, "network":refugium_node::node::Network::session().chain(),
            "height":tip.blocks, "median_time":tip.mediantime,"clock":self.now,
            "names":self.offline_names()?, "policy":self.shapes_text(tip),
            "kits":self.sitting_public_kits(),"consents":self.consents,
            "configuration":self.approval_configuration()?,
            "plan":std::str::from_utf8(plan).map_err(|_| INVALID)?
        }))
    }

    /// Prepare the complete public settings for the creator to review.
    pub fn preview_offline_sitting(&self, tip: Tip) -> Result<Value, String> {
        if i32::try_from(tip.blocks).is_err()
            || tip.mediantime == 0
            || u32::try_from(tip.mediantime).is_err()
        {
            return Err("Enter a valid chain height and median block time in Unix seconds.".into());
        }
        let bytes = self.exported_plan().ok_or(INVALID)?;
        if let Some(existing) = self.retained_offline_approval() {
            let mut retained = self.clone();
            retained.set_now(existing["clock"].as_u64().ok_or(INVALID)?);
            if retained.approval_value(tip, bytes)? == *existing {
                return Ok(existing.clone());
            }
        }
        self.approval_value(tip, bytes)
    }

    // RED stubs: replaced in the GREEN commit.
    /// The approval's chain reference.
    pub fn preview_offline_chain(&self, r: &ChainRef) -> Result<Value, String> {
        self.preview_offline_sitting(r.tip)
    }

    /// The question asked when a typed tip contradicts the node.
    pub fn typing_doubt(_typed: Tip, _node: Tip) -> Option<String> {
        None
    }

    /// The loud text for an approval's chain reference.
    pub fn describe_chain_reference(_a: &Value) -> String {
        String::new()
    }

    /// The explicit action: set the retained approval aside.
    pub fn discard_offline_approval(&mut self) -> Result<(), String> {
        Err("not built".into())
    }

    /// Take the set-aside approval back.
    pub fn keep_earlier_offline_approval(&mut self) -> bool {
        false
    }

    /// Whether an approval is set aside.
    pub fn offline_approval_superseded(&self) -> bool {
        false
    }

    /// The loud notice for a preview that replaces an approval.
    pub fn offline_replacement_notice(&self, _preview: &Value) -> Option<String> {
        None
    }

    /// Accept only the settings and clock the guide actually displayed.
    pub fn accept_offline_preview(&mut self, preview: &Value) -> Result<PathBuf, String> {
        let mut frozen = self.clone();
        frozen.set_now(preview["clock"].as_u64().ok_or(INVALID)?);
        let tip = Tip {
            blocks: preview["height"].as_u64().ok_or(INVALID)?,
            mediantime: preview["median_time"].as_u64().ok_or(INVALID)?,
        };
        if frozen.preview_offline_sitting(tip)? != *preview {
            return Err("Wallet settings changed. Review the plan again.".into());
        }
        let path = frozen.approve_offline_sitting(tip)?;
        self.sitting.exported = frozen.sitting.exported;
        Ok(path)
    }

    /// Retain the exact public inputs and write the content-addressed authorization.
    /// Call after showing the creator the selected tip and wallet settings.
    pub fn approve_offline_sitting(&mut self, tip: Tip) -> Result<PathBuf, String> {
        if self.sitting.read.is_some() || self.minted.is_some() {
            return Err("This sitting has already returned keys.".into());
        }
        let e = self.sitting.exported.clone().ok_or(INVALID)?;
        self.check_offline_plan(&e.bytes, tip)?;
        let approval = self.approval_value(tip, &e.bytes)?;
        let path = e.exported_to.join(filename(&approval));
        let bytes = approval.to_string();
        publish_identical(&path, bytes.as_bytes())?;
        self.sitting.comparison = None;
        self.sitting.exported.as_mut().ok_or(INVALID)?.approval = Some(approval);
        Ok(path)
    }

    fn from_approval(a: &Value) -> Result<(Self, Tip), String> {
        let mut m = Self::new();
        let tip = Tip {
            blocks: a["height"].as_u64().ok_or(INVALID)?,
            mediantime: a["median_time"].as_u64().ok_or(INVALID)?,
        };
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
        if &m.approval_value(tip, bytes)? != a {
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

    fn finalize_approved(a: &Value, hb: &str) -> Result<(Self, Value), String> {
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
        let result = run::mint_at_tip(&inputs, tip, &RealApi)?;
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
        Ok((m, packet))
    }

    /// Validate the approval before seed collection, or finalize from public records only.
    pub fn offline_request(a: &Value, hb: Option<&str>) -> Result<Value, String> {
        match hb {
            None => {
                Self::from_approval(a)?;
                Ok(json!("ready"))
            }
            Some(h) => Ok(Self::finalize_approved(a, h)?.1),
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

    /// Record the fingerprint the creator read from the separate offline screen or print.
    pub fn compare_offline_result(&mut self, code: &str) {
        let code = code.trim();
        self.sitting.comparison = (code.len() == 64 && code.bytes().all(|b| b.is_ascii_hexdigit()))
            .then(|| code.to_ascii_lowercase());
    }

    /// Reproduce the wallet from the locally retained authorization before accepting a return.
    pub fn import_offline_result(&mut self, packet: &Value) -> Result<(), String> {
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
        if self.sitting.comparison.as_deref() != Some(id.as_str()) {
            return Err("Compare the SHA-256 fingerprint from the verified offline screen or creator sheet. Enter it before reading this return.".into());
        }
        if !self.sibling {
            return Err(
                "Confirm the other-cards check before accepting the verified wallet.".into(),
            );
        }
        if self.return_seed_checks().iter().any(|c| !c.ticked) {
            return Err(
                "Confirm the backup and derivation path for each supplied seed before accepting the verified wallet."
                    .into(),
            );
        }
        // Acknowledgments belong to the returning creator. All policy and key fields
        // still have to match the exact approved draft.
        let mut configuration = self.approval_configuration()?;
        for field in ["sibling", "first_words"] {
            configuration[field] = a["configuration"][field].clone();
        }
        if self.minted.is_some()
            || self.sitting.read.is_some()
            || configuration != a["configuration"]
            || json!(self.consents) != a["consents"]
        {
            return Err("The local wallet settings changed after approval.".into());
        }
        let (mut next, expected) =
            Self::finalize_approved(a, packet["handback"].as_str().ok_or(INVALID)?)?;
        if expected != *packet {
            return Err("The returned card, public keys or holder kits differ from the locally reproduced wallet.".into());
        }
        next.sibling = self.sibling;
        next.first_words.clone_from(&self.first_words);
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
