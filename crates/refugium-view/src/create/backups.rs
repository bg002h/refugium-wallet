//! Per-copy backup inventory exchanged with the offline sitting.
use super::{CreateModel, phone::Closing};
use sha2::{Digest, Sha256};
use std::{io, path::Path};

type Item = (String, String, String);
pub(super) type Receipt = (String, String, Vec<(bool, bool)>, bool);

impl CreateModel {
    pub(super) fn backup_inventory(&self) -> Option<Vec<Item>> {
        let groups = self.engrave_list()?.ok()?;
        let mut items = Vec::new();
        for r in self.seed_rows() {
            let kit = groups
                .iter()
                .find(|g| g.kit == r.owner)
                .map_or("Separate backup", |g| g.title.as_str());
            items.push((kit.to_owned(), r.title, r.name));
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
                        format!("{} · part {} of {count}", row.title, i + 1),
                        s,
                    ));
                }
            }
        }
        (!items.is_empty()).then_some(items)
    }

    pub(super) fn inventory_bytes(&self) -> Option<Vec<u8>> {
        let binding = self.sitting.hot.backup_binding.as_ref()?;
        let plans = (1..=self.payloads().len())
            .map(|i| self.payload_plan(i)?.ok())
            .collect::<Option<Vec<_>>>()?;
        serde_json::to_vec(&(binding, self.backup_inventory()?, plans)).ok()
    }

    pub(super) fn write_inventory(&self, closing: &Path) -> io::Result<()> {
        let bytes = self
            .inventory_bytes()
            .ok_or_else(|| io::Error::other("Could not build the kit inventory"))?;
        let mut tmp = tempfile::NamedTempFile::new_in(closing.parent().unwrap_or(Path::new(".")))?;
        use io::Write;
        tmp.write_all(&bytes)?;
        tmp.as_file().sync_all()?;
        tmp.persist(closing.with_extension("kits.json"))?;
        Ok(())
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
        if !std::fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= 131_072) {
            return false;
        }
        let Ok(bytes) = std::fs::read(path) else {
            return false;
        };
        let Ok(report) = serde_json::from_slice::<Receipt>(&bytes) else {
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
    }

    fn current_backup_report(&self) -> Option<&Receipt> {
        self.sitting.hot.backups.as_ref().filter(|r| {
            self.sitting.hot.closing == Some(Closing::Pass) && self.valid_backup_report(r)
        })
    }

    pub(super) fn verified_seed_copy(&self, plate: super::sitting::Plate) -> bool {
        let Some((_, mode, checks, _)) = self.current_backup_report() else {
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

    /// Every requested copy passed its check and the device was cleared.
    pub fn backups_complete(&self) -> bool {
        self.current_backup_report()
            .is_some_and(|(_, mode, checks, clear)| {
                *clear
                    && checks.iter().all(|(paper, steel)| {
                        (mode == "steel" || *paper) && (mode == "paper" || *steel)
                    })
            })
    }

    /// Display the outstanding and completed copies in each holder's kit.
    pub fn backup_progress(&self) -> Vec<String> {
        let Some((_, mode, checks, clear)) = self.current_backup_report() else {
            return Vec::new();
        };
        let mut lines = vec![format!("Selected backups · {mode}")];
        for ((kit, label, _), (paper, steel)) in self
            .backup_inventory()
            .unwrap_or_default()
            .into_iter()
            .zip(checks)
        {
            let status = |medium: &str, done: bool| {
                if mode != medium && mode != "both" {
                    "not requested"
                } else if done {
                    "verified"
                } else {
                    "pending"
                }
            };
            lines.push(format!(
                "{kit} · {label} — Paper {} · Steel {}",
                status("paper", *paper),
                status("steel", *steel)
            ));
        }
        if !clear {
            lines.push("SeedHammer payload still needs attention.".into());
        }
        lines
    }
}
