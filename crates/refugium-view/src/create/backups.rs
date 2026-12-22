//! Per-copy backup inventory exchanged with the offline sitting.
use super::{CreateModel, phone::Closing};
use sha2::{Digest, Sha256};
use std::{io, path::Path};

type Item = (String, String, String);
/// backups.json: the inventory's hash, the medium, each item's (paper, steel) check, whether
/// the SeedHammer was cleared, and each item's holder's word (a record seed's copy the holder
/// confirmed instead of reading it in the sitting; never a check).
pub(super) type Receipt = (String, String, Vec<(bool, bool)>, bool, Vec<bool>);

/// A Receipt from backups.json or a draft: five elements, or the four an older mr-sitting
/// (or a sitting with no holder's word) writes, read with no holder's word.
pub(super) fn parse_receipt(v: serde_json::Value) -> Option<Receipt> {
    if let Ok(r) = serde_json::from_value::<Receipt>(v.clone()) {
        return Some(r);
    }
    serde_json::from_value::<(String, String, Vec<(bool, bool)>, bool)>(v)
        .ok()
        .map(|(hash, mode, checks, clear)| {
            let n = checks.len();
            (hash, mode, checks, clear, vec![false; n])
        })
}

impl CreateModel {
    /// MOH item 8 (SPEC D5): the approval's policy is owner-heir (`policy_has_owner_heir`), so the kit
    /// inventory lists seed rows only (the public items are the GUI's).
    fn secret_backups_only(&self) -> bool {
        self.approved_owner_heir
            || self
                .sitting
                .exported
                .as_ref()
                .and_then(|e| e.approval.as_ref())
                .is_some_and(super::sitting::offline::policy_has_owner_heir)
    }

    pub(super) fn backup_inventory(&self) -> Option<Vec<Item>> {
        let groups = self.engrave_list()?.ok()?;
        let mut items = Vec::new();
        for r in self.seed_rows() {
            let kit = groups
                .iter()
                .find(|g| g.kit == r.owner)
                .map_or(refugium_words::create::SEPARATE_BACKUP, |g| {
                    g.title.as_str()
                });
            items.push((kit.to_owned(), r.title, r.name));
        }
        if self.secret_backups_only() {
            return (!items.is_empty()).then_some(items);
        }
        for g in groups {
            for row in g.rows.into_iter().filter(|r| !r.label) {
                if row.strings.is_empty() {
                    return None;
                }
                let count = row.strings.len();
                for (i, s) in row.strings.into_iter().enumerate() {
                    items.push((
                        g.title.clone(),
                        refugium_words::create::part_of_2(&row.title, i + 1, count),
                        s,
                    ));
                }
            }
        }
        (!items.is_empty()).then_some(items)
    }

    pub(super) fn inventory_bytes(&self) -> Option<Vec<u8>> {
        let binding = self.sitting.hot.backup_binding.as_ref()?;
        let n = if self.secret_backups_only() {
            0
        } else {
            self.payloads().len()
        };
        let plans = (1..=n)
            .map(|i| self.payload_plan(i)?.ok())
            .collect::<Option<Vec<_>>>()?;
        serde_json::to_vec(&(binding, self.backup_inventory()?, plans)).ok()
    }

    pub(super) fn write_inventory(&self, closing: &Path) -> io::Result<()> {
        let bytes = self.inventory_bytes().ok_or_else(|| {
            io::Error::other(refugium_words::create::COULD_NOT_BUILD_THE_KIT_INVENTORY)
        })?;
        let mut tmp = tempfile::NamedTempFile::new_in(closing.parent().unwrap_or(Path::new(".")))?;
        use io::Write;
        tmp.write_all(&bytes)?;
        tmp.as_file().sync_all()?;
        let holder_bytes = self.holder_inventory_bytes()?;
        let mut holder_file =
            tempfile::NamedTempFile::new_in(closing.parent().unwrap_or(Path::new(".")))?;
        holder_file.write_all(&holder_bytes)?;
        holder_file.as_file().sync_all()?;
        holder_file.persist(closing.with_extension("holder-kits.json"))?;
        tmp.persist(closing.with_extension("kits.json"))?;
        Ok(())
    }

    pub(super) fn holder_inventory_bytes(&self) -> io::Result<Vec<u8>> {
        // A helper making a holder sheet needs the public records assigned to the
        // specific role, including its mint-issued seat checks. Names can coincide.
        let binding = self
            .sitting
            .hot
            .backup_binding
            .as_ref()
            .ok_or_else(|| io::Error::other(refugium_words::create::MISSING_MINT_BINDING))?;
        let cards = self
            .kit_step(false)
            .ok_or_else(|| io::Error::other(refugium_words::create::MISSING_MINTED_KITS))?
            .cards;
        let seeds = self.seed_rows();
        let mut kits = Vec::new();
        for (i, card) in cards.iter().enumerate() {
            let role = match card.role.as_str() {
                "co-signer" => "cosigner",
                "helper" => "executor",
                r => r,
            };
            let public = self.public_kit(i).ok_or_else(|| {
                io::Error::other(refugium_words::create::MISSING_HOLDERS_PUBLIC_KIT)
            })?;
            let values: Vec<_> = public
                .records
                .into_iter()
                .map(|r| match r.seat {
                    Some(seat) => format!("@{seat}={}", r.value),
                    None => r.value,
                })
                .collect();
            let assigned: Vec<_> = seeds
                .iter()
                .filter(|r| r.owner == Some(i))
                .map(|r| &r.name)
                .collect();
            kits.push((&card.token, role, values, assigned));
        }
        Ok(serde_json::to_vec(&(binding, kits))?)
    }

    /// Import progress only for this passed wallet check and its exact kit inventory.
    pub fn read_backup_progress(&mut self) -> bool {
        if self.sitting.hot.closing != Some(Closing::Pass) {
            return false;
        }
        let Some((_, path)) = self.sit_command().and_then(|c| c.closing) else {
            return false;
        };
        let path = path.with_extension("backups.json");
        let Ok(bytes) = super::sitting::read_regular_bounded(&path, 131_072) else {
            return false;
        };
        let Some(report) = serde_json::from_slice(&bytes).ok().and_then(parse_receipt) else {
            return false;
        };
        if self.sitting.hot.backups.as_ref() == Some(&report) {
            return false;
        }
        if !self.valid_backup_report(&report) {
            return false;
        }
        self.sitting.hot.backups = Some(report);
        true
    }

    fn valid_backup_report(&self, report: &Receipt) -> bool {
        let Some(m) = self.minted.as_ref() else {
            return false;
        };
        if m.inventory_id.get().is_none() {
            let Some(bytes) = self.inventory_bytes() else {
                return false;
            };
            let Some(items) = self.backup_inventory() else {
                return false;
            };
            let _ = m
                .inventory_id
                .set((format!("{:x}", Sha256::digest(bytes)), items.len()));
        }
        matches!(report.1.as_str(), "paper" | "steel" | "both")
            && m.inventory_id
                .get()
                .is_some_and(|(id, len)| id == &report.0 && *len == report.2.len())
            && report.4.len() == report.2.len()
            && Self::holder_word_rows_ok(&report.4)
    }

    /// The holder's word stood only on a record seed's own row; no seed is made elsewhere now
    /// (SH-4), so a report that carries one is refused.
    fn holder_word_rows_ok(attested: &[bool]) -> bool {
        !attested.iter().any(|a| *a)
    }

    fn current_backup_report(&self) -> Option<&Receipt> {
        self.sitting.hot.backups.as_ref().filter(|r| {
            self.sitting.hot.closing == Some(Closing::Pass) && self.valid_backup_report(r)
        })
    }

    pub(super) fn verified_seed_copy(&self, plate: super::sitting::Plate) -> bool {
        // Checks only: a holder's word never counts as a verified copy.
        let Some((_, mode, checks, _, _)) = self.current_backup_report() else {
            return false;
        };
        let Some(items) = self.backup_inventory() else {
            return false;
        };
        let mut found = false;
        for ((_, _, slot), (paper, steel)) in items.iter().zip(checks) {
            let same = match plate {
                super::sitting::Plate::Root => slot == "root 1",
                super::sitting::Plate::Key(l) => slot == &format!("seed {l}"),
                super::sitting::Plate::Hot => slot.starts_with("hot "),
            };
            if same {
                if (mode != "steel" && !paper) || (mode != "paper" && !steel) {
                    return false;
                }
                found = true;
            }
        }
        found
    }

    /// The sitting has started checking physical copies for this wallet.
    pub fn has_copy_checks(&self) -> bool {
        self.current_backup_report().is_some()
    }

    /// Whether the sitting selected paper without steel for this exact inventory.
    pub(super) fn paper_backups(&self) -> bool {
        self.current_backup_report().is_some_and(|r| r.1 == "paper")
    }

    /// Every requested copy passed its check and the device was cleared (checks only).
    pub fn backups_complete(&self) -> bool {
        self.current_backup_report()
            .is_some_and(|(_, mode, checks, clear, _)| {
                *clear
                    && checks.iter().all(|(paper, steel)| {
                        (mode == "steel" || *paper) && (mode == "paper" || *steel)
                    })
            })
    }

    /// Every requested copy passed its check, or is a record seed's copy its holder
    /// confirmed, and the device was cleared: step 6 (Backup status) is done.
    pub fn copies_settled(&self) -> bool {
        self.current_backup_report()
            .is_some_and(|(_, mode, checks, clear, attested)| {
                *clear
                    && checks.iter().zip(attested).all(|((paper, steel), a)| {
                        *a || ((mode == "steel" || *paper) && (mode == "paper" || *steel))
                    })
            })
    }

    /// Display the outstanding and completed copies in each holder's kit.
    pub fn backup_progress(&self) -> Vec<String> {
        let Some((_, mode, checks, clear, attested)) = self.current_backup_report() else {
            return Vec::new();
        };
        let mut lines = vec![refugium_words::create::selected_backups(mode)];
        for (((kit, label, _), (paper, steel)), word) in self
            .backup_inventory()
            .unwrap_or_default()
            .into_iter()
            .zip(checks)
            .zip(attested)
        {
            let status = |medium: &str, done: bool| {
                if mode != medium && mode != "both" {
                    refugium_words::create::NOT_REQUESTED
                } else if done {
                    "verified"
                } else if *word {
                    refugium_words::create::CONFIRMED_BY_ITS_HOLDER_NOT_CHECKED
                } else {
                    "pending"
                }
            };
            lines.push(refugium_words::create::paper_steel(
                status("paper", *paper),
                status("steel", *steel),
                &kit,
                &label,
            ));
        }
        if !clear {
            lines.push(refugium_words::create::SEEDHAMMER_PAYLOAD_STILL_NEEDS_ATTENTION.into());
        }
        lines
    }
}
