//! OP-REG's two controls (review s1 I-4 / s2 I-1): "save the registration file to its card" and
//! "show it as a QR code". The file is mr's policy for the refuge (k, e) at the import tip, slot 0,
//! in the Coldcard file form: the same bytes the old step 8 saved, with no node call.

use mr_codec::api::{GuardRequest, KeyRequest, MemberRequest, SeatCheckRequest, TipRequest};

use super::CreateModel;
use super::finish;

/// The registration file: its default name and bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistrationFile {
    /// `<NAME>.json`.
    pub file_name: String,
    /// The Coldcard file form.
    pub bytes: Vec<u8>,
}

impl CreateModel {
    /// The registration file's name for refuge `k`: `<set id, 8 digits>-r<k>e<e>s0`.
    fn walk_registration_name(&self, k: usize) -> Option<String> {
        let m = self.minted.as_ref()?;
        let e = self.sitting.walk.as_ref()?.input().refuges.get(k)?.epoch;
        let id: String = m.view.set_id.chars().take(8).collect();
        Some(format!("{id}-r{k}e{e}s0"))
    }

    /// The save dialog's start for refuge `k`: `<name>.json` in `home`.
    #[must_use]
    pub fn walk_registration_dialog_path(
        &self,
        home: &std::path::Path,
        k: usize,
    ) -> Option<std::path::PathBuf> {
        Some(home.join(format!("{}.json", self.walk_registration_name(k)?)))
    }

    /// mr's policy for refuge `k` at its epoch, slot 0 and the import tip. `Err` is mr's refusal
    /// (its lines), or why no file can be made now (empty: nothing to make).
    pub fn walk_registration_file(&self, k: usize) -> Result<RegistrationFile, String> {
        let name = self.walk_registration_name(k).ok_or_else(String::new)?;
        let m = self.minted.as_ref().ok_or_else(String::new)?;
        let e = self
            .sitting
            .walk
            .as_ref()
            .and_then(|w| w.input().refuges.get(k))
            .map(|r| r.epoch)
            .ok_or_else(String::new)?;
        let src = self.finish_source().ok_or_else(String::new)?;
        let held = finish::held_inputs(&src)?;
        let height = u32::try_from(m.view.tip.blocks)
            .map_err(|_| refugium_words::create::THE_TIP_IS_OUT_OF_RANGE_2.to_owned())?;
        let time = u32::try_from(m.view.tip.mediantime)
            .map_err(|_| refugium_words::create::THE_TIP_IS_OUT_OF_RANGE_3.to_owned())?;
        let build = move || {
            let seat_check = held
                .seat_checks
                .iter()
                .filter_map(|s| mr_codec::seatcheck::parse(s).ok())
                .collect::<Vec<_>>();
            let req = MemberRequest {
                card: held.card.clone(),
                epoch: e,
                shape: (k > 0).then_some(k),
                slot: 0,
                keys: KeyRequest {
                    keys: held.plates.clone(),
                    ..KeyRequest::default()
                },
                tip: TipRequest {
                    height,
                    time,
                    accept_tip: false,
                },
                guards: GuardRequest {
                    min_lead: 180,
                    // The tip is the Mint's. A refuge that has moved on since stands in the first
                    // epoch of the node's own tip; seen from the Mint that may be years away.
                    beyond_horizon: e > 0,
                    ..GuardRequest::default()
                },
                seat_checks: SeatCheckRequest { seat_check },
                ..MemberRequest::default()
            };
            let mut io = mr_codec::api::ScriptedIo::new("");
            let o = mr_codec::api::member_policy(req, crate::restore::session_network(), &mut io);
            match &o.result {
                Ok((_, Some(p))) => Ok((p.desc_template.clone(), p.keys_info.clone())),
                _ => {
                    let text = o.stderr();
                    Err(if text.trim().is_empty() {
                        refugium_words::create::MR_REFUSED.to_owned()
                    } else {
                        text.trim_end().to_owned()
                    })
                }
            }
        };
        let (desc_template, keys_info) = std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn(build)
            .map_err(|e| e.to_string())?
            .join()
            .map_err(|_| refugium_words::create::MR_DID_NOT_FINISH.to_owned())??;
        let json = serde_json::json!({
            "name": name,
            "desc_template": desc_template,
            "keys_info": keys_info,
        });
        Ok(RegistrationFile {
            file_name: format!("{name}.json"),
            bytes: serde_json::to_vec_pretty(&json).map_err(|e| e.to_string())?,
        })
    }

    /// "Save" (and, with `replace`, "Replace") in the registration file's dialog: written private,
    /// mr's refusal writes nothing.
    pub fn save_walk_registration(
        &mut self,
        k: usize,
        path: &std::path::Path,
        replace: bool,
    ) -> super::SaveResult {
        let file = match self.walk_registration_file(k) {
            Ok(f) => f,
            Err(text) if text.is_empty() => return super::SaveResult::NothingToSave,
            Err(text) => return super::SaveResult::Failed(text),
        };
        if !replace && path.exists() {
            return super::SaveResult::AskReplace;
        }
        match crate::saveload::file::write_private(path, &file.bytes) {
            Ok(()) => super::SaveResult::Saved,
            Err(e) => super::SaveResult::Failed(super::save_failed(
                &path.display().to_string(),
                &e.to_string(),
            )),
        }
    }
}
