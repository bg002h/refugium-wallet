//! MOH K2 (check the page), K3 (pack the kit) and E17/E18's lines (design/SPEC_minimal_owner_heir.md).
//! The page's strings come from [`CreateModel::k1_page`]; a scan ticks the item whose string it equals.

use super::CreateModel;
use super::a10::{PUBLIC_CHECKED, PUBLIC_MADE, PUBLIC_NOT_MADE, PUBLIC_NOT_READ_BACK};

/// E18's line on A9 and beside "Receive" while no kit page is made and checked.
pub const E18_LINE: &str =
    "No kit page is made and checked yet: until one is, this wallet lives only on this computer.";

/// Rewalk 1 (W-RCV-1): the line beside "Receive" while E18 holds it off, and the button's tip.
pub const E18_RECEIVE_LINE: &str =
    "Receive turns on when one kit's wallet restore page is made and checked. Open Kits.";

/// Rewalk 1 fold (review walkfix1 s1 I2): the same line beside "Receive" on a wallet opened from
/// its saved file, where this window's Create does not hold the card and "Kits" would start a
/// new Create. It names the way to a Kits page instead.
pub const E18_SAVED_RECEIVE_LINE: &str = "Receive turns on when one kit's wallet restore page is made and checked. To make one: Open saved work, press Continue, then Kits.";

/// Whether the line beside "Receive" is the one that names the "Kits" button (only a wallet this
/// window's Create holds gets the button).
#[must_use]
pub fn line_offers_kits(line: &str) -> bool {
    line == E18_RECEIVE_LINE
}

/// K2's reminder while E18 holds (W-27).
pub const K2_RECEIVE_OFF: &str =
    "Receive stays off until one kit's wallet restore page is made and checked.";

/// E17's line: once a page is checked, until every box is ticked.
pub const E17_LINE: &str = "Kits not made yet. Make each kit's wallet restore page from Kits.";

/// A page not made yet cannot be checked (logged choice).
pub const K2_NOT_MADE: &str = "Show or print the wallet restore page first, then check it.";

/// K2's instruction.
#[must_use]
pub fn k2_instruction(kit: &str) -> String {
    format!("Scan each QR code from your photo or print of {kit}'s page, not from this screen.")
}

/// K2's line for a string that is on no item.
#[must_use]
pub fn k2_no_match(kit: &str) -> String {
    format!("That string is not on {kit}'s page. Scan the next QR, or print the page again.")
}

/// One item of the checklist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct K2Item {
    /// The item's label (`Key plate B, part 1 of 2`).
    pub label: String,
    /// The string a scan must equal.
    pub text: String,
    /// Ticked.
    pub ticked: bool,
}

/// The check under way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct K2State {
    kit: String,
    items: Vec<K2Item>,
    unknown: String,
}

/// What a scan did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K2Scan {
    /// An item ticked (or was already ticked).
    Ticked,
    /// The last item ticked: the page is made and checked.
    Checked,
    /// The string is on no item; the line says so.
    NoMatch,
    /// The page is on the screen, or no check is open: nothing was read.
    Refused,
}

/// What the check shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct K2View {
    /// The kit's title.
    pub kit_title: String,
    /// The instruction.
    pub instruction: String,
    /// The checklist.
    pub items: Vec<K2Item>,
    /// The field takes scans (false while the page is on the screen).
    pub enabled: bool,
    /// The status line (`<kit>: wallet restore page made and checked.`), empty before one is set.
    pub status: String,
    /// "Receive stays off ..." while E18 holds, else empty.
    pub reminder: String,
    /// The no-match line, empty when the last scan matched.
    pub unknown: String,
}

impl CreateModel {
    /// Whether the wallet's kits say E18 holds: a kits record and no page made and checked.
    #[must_use]
    pub fn e18_holds(&self) -> bool {
        self.kits_status().is_some_and(|k| !k.any_checked())
    }

    /// A9's and the wallet page's kit line: E18's, else E17's, else none.
    #[must_use]
    pub fn kit_page_line(&self) -> Option<&'static str> {
        let k = self.kits_status()?;
        if !k.any_checked() {
            Some(E18_LINE)
        } else if !k.all_packed() {
            Some(E17_LINE)
        } else {
            None
        }
    }

    /// What holds "Receive" off for `card` (flag true: E18) or only shows E17's line (flag
    /// false): the line, when this window holds the card.
    #[must_use]
    pub fn receive_gate_for(&self, card: &[String]) -> Option<(bool, String)> {
        if !self.holds_card(card) {
            return None;
        }
        let line = self.kit_page_line()?;
        if self.e18_holds() {
            return Some((true, E18_RECEIVE_LINE.to_owned()));
        }
        Some((false, line.to_owned()))
    }

    /// "Check the page" on kit `kit`: open its checklist from the page's strings.
    pub fn k2_open(&mut self, kit: &str) -> Result<(), String> {
        let made = self
            .kits_rows()
            .into_iter()
            .find(|r| r.id == kit)
            .is_some_and(|r| r.public != PUBLIC_NOT_MADE);
        if !made {
            return Err(K2_NOT_MADE.to_owned());
        }
        let page = self.k1_page(kit)?;
        let items = page
            .codes
            .iter()
            .map(|c| K2Item {
                label: c.label.clone(),
                text: c.text.clone(),
                ticked: false,
            })
            .collect();
        self.sitting.k2 = Some(K2State {
            kit: kit.to_owned(),
            items,
            unknown: String::new(),
        });
        Ok(())
    }

    /// Close the check (its ticks are dropped; the kit's status stays).
    pub fn k2_close(&mut self) {
        self.sitting.k2 = None;
    }

    /// The Show view closed: the page is no longer on the screen.
    pub fn k1_closed(&mut self) {
        self.sitting.k1_screen = false;
    }

    /// Whether the Show view is on the screen.
    #[must_use]
    pub fn k1_on_screen(&self) -> bool {
        self.sitting.k1_screen
    }

    /// What the check shows now; `None` with no check open.
    #[must_use]
    pub fn k2_view(&self) -> Option<K2View> {
        let k = self.sitting.k2.as_ref()?;
        let title = self.kit_title(&k.kit)?;
        let public = self
            .kits_rows()
            .into_iter()
            .find(|r| r.id == k.kit)
            .map(|r| r.public)
            .unwrap_or_default();
        let status = match public.as_str() {
            PUBLIC_CHECKED => format!("{title}: wallet restore page made and checked."),
            PUBLIC_NOT_READ_BACK => format!("{title}: wallet restore page made, not read back."),
            _ => String::new(),
        };
        Some(K2View {
            instruction: k2_instruction(&title),
            kit_title: title,
            items: k.items.clone(),
            enabled: !self.sitting.k1_screen,
            status,
            reminder: if self.e18_holds() {
                K2_RECEIVE_OFF.to_owned()
            } else {
                String::new()
            },
            unknown: k.unknown.clone(),
        })
    }

    /// A scan (or typed string) in K2's field: ticks the item it equals.
    pub fn k2_scan(&mut self, text: &str) -> K2Scan {
        if self.sitting.k1_screen {
            return K2Scan::Refused;
        }
        let Some(k) = self.sitting.k2.as_mut() else {
            return K2Scan::Refused;
        };
        let want = text.trim();
        let Some(i) = k.items.iter().position(|i| i.text == want) else {
            let kit = k.kit.clone();
            let title = self.kit_title(&kit).unwrap_or_default();
            if let Some(k) = self.sitting.k2.as_mut() {
                k.unknown = k2_no_match(&title);
            }
            return K2Scan::NoMatch;
        };
        k.unknown.clear();
        k.items[i].ticked = true;
        if k.items.iter().all(|i| i.ticked) {
            let kit = k.kit.clone();
            self.kit_set_public(&kit, PUBLIC_CHECKED);
            return K2Scan::Checked;
        }
        K2Scan::Ticked
    }

    /// "Skip the check": the page stays "made, not read back" (a checked page stays checked).
    pub fn k2_skip(&mut self) {
        let Some(kit) = self.sitting.k2.as_ref().map(|k| k.kit.clone()) else {
            return;
        };
        let state = self
            .kits_rows()
            .into_iter()
            .find(|r| r.id == kit)
            .map(|r| r.public);
        if matches!(state.as_deref(), Some(PUBLIC_MADE | PUBLIC_NOT_READ_BACK)) {
            self.kit_set_public(&kit, PUBLIC_NOT_READ_BACK);
        }
    }

    /// K3's lines for kit `kit` (instructions, then one passphrase line per seat that holds
    /// both the key plate and a backup that regrows it).
    #[must_use]
    pub fn k3_lines(&self, kit: &str) -> Vec<String> {
        let Some(status) = self.kits_status() else {
            return Vec::new();
        };
        let Some(row) = self.kits_rows().into_iter().find(|r| r.id == kit) else {
            return Vec::new();
        };
        let backups = status.kit_backups(kit);
        let names: Vec<String> = backups
            .iter()
            .map(|(id, _)| format!("{}'s backup", backup_what(&status, id)))
            .collect();
        let title = self.kit_title(kit).unwrap_or_default();
        let mut out: Vec<String> = Vec::new();
        if row.sealed {
            out.push(match names.as_slice() {
                [] => "Seal this page in the tamper-evident bag.".to_owned(),
                _ => format!(
                    "Seal this page in the tamper-evident bag, and {} in its own envelope.",
                    join_and(&names)
                ),
            });
        } else if row.added {
            out.push(if names.is_empty() {
                "Keep this page where its holder can find it.".to_owned()
            } else {
                format!(
                    "Put the backups listed on its row and this page in {title}, and keep it safe."
                )
            });
        } else {
            let mut parts = names.clone();
            parts.push("this page".to_owned());
            out.push(format!(
                "Put {} in {title}, and keep it safe.",
                join_and(&parts)
            ));
        }
        // A seat with a passphrase, whose plate is on this page, with a backup here that regrows it.
        let grown = self.grown_letters();
        for l in self.passphrase_letters_for_k3() {
            let regrows = if grown.contains(&l) {
                backups.iter().any(|(id, _)| id == "root-1")
            } else {
                backups
                    .iter()
                    .any(|(_, seed)| seed.as_deref() == Some(l.to_string().as_str()))
            };
            if regrows {
                out.push(format!(
                    "Seed {l} has a passphrase, and this kit holds its key plate and a backup of it. Use a long passphrase; never store it here."
                ));
            }
        }
        out
    }

    /// Whether the kit's Packed box can be ticked now (the page is made).
    #[must_use]
    pub fn k3_enabled(&self, kit: &str) -> bool {
        self.kits_rows().iter().any(|r| r.id == kit && r.packable)
    }
}

/// `root-1` -> `root 1`, `seed-b` -> `seed B`: the backup's name as K3 words it.
fn backup_what(status: &super::a10::KitsStatus, id: &str) -> String {
    status
        .backup_what(id)
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_lowercase().chain(c).collect())
                .unwrap_or_default()
        })
        .unwrap_or_else(|| id.to_owned())
}

/// `a`, `a and b`, `a, b and c`.
fn join_and(v: &[String]) -> String {
    match v {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}
