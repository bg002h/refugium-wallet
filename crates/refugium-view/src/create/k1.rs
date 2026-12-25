//! MOH K1 (spec 4): the wallet restore page, as the GUI shows it and prints it. The page is made
//! from the accepted result (the Mint's card, plates and seat checks, kept with the wallet) and
//! the accepted approval, never from the draft.

use serde_json::Value;

use super::CreateModel;
use super::finish::{held_inputs, seat_checks};

/// The page's headline (RW-4a).
pub const HEADLINE: &str = refugium_words::create::WALLET_RESTORE_PAGE_SCAN_THIS_PAGE;
/// K1's instruction under Show.
pub const SHOW_INSTRUCTION: &str = refugium_words::create::PHOTOGRAPH_THIS_PAGE_IT_HOLDS_NO;
/// K1's general warning line, for a wallet whose seeds' passphrase state is not known.
pub const GENERAL_WARNING: &str = refugium_words::create::GENERAL_WARNING;

/// K1's instruction under Print, `kit` the kit's title.
#[must_use]
pub fn print_instruction(kit: &str) -> String {
    refugium_words::create::choose_where_to_save_s_wallet(kit)
}

/// The warning line for a seat whose passphrase switch is on (STOP-4).
#[must_use]
pub fn seat_warning(letter: char) -> String {
    refugium_words::create::seed_has_a_passphrase_anyone_holding(letter)
}

/// One QR code of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageCode {
    /// Its number, from 1.
    pub n: usize,
    /// How many codes the page has.
    pub total: usize,
    /// `Wallet birth`, `Wallet card, part 1 of 1`, `Seat check B`, `Key plate B, part 1 of 2`.
    pub label: String,
    /// The string the QR code carries.
    pub text: String,
}

impl PageCode {
    /// `Code <n> of <N>: <label>`.
    #[must_use]
    pub fn heading(&self) -> String {
        refugium_words::create::code_of(self.n, self.total, &self.label)
    }
}

/// The wallet restore page of one kit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The kit's title.
    pub kit_title: String,
    /// The wallet's name.
    pub wallet_name: String,
    /// The set id.
    pub set_id: String,
    /// Every code, in order.
    pub codes: Vec<PageCode>,
    /// One warning line per seat whose passphrase switch is on (or the general line).
    pub warnings: Vec<String>,
    /// The kit notes mr printed for the page's kit.
    pub notes: Vec<String>,
}

fn escape(t: &str) -> String {
    t.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

impl Page {
    /// The page as one HTML file; `qr` makes the SVG of one string (`None` leaves the string
    /// alone). The file holds no script and no link.
    #[must_use]
    pub fn html(&self, qr: &dyn Fn(&str) -> Option<String>) -> String {
        let mut h = String::new();
        h.push_str("<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\"><title>");
        h.push_str(&escape(&refugium_words::create::wallet_restore_page_2(
            &self.kit_title,
        )));
        h.push_str("</title></head><body>\n");
        h.push_str(&format!("<h1>{}</h1>\n", escape(HEADLINE)));
        h.push_str(&format!(
            "<p>{}</p>\n<p>Wallet: {}</p>\n<p>Set id: {}</p>\n",
            escape(&self.kit_title),
            escape(&self.wallet_name),
            escape(&self.set_id)
        ));
        for c in &self.codes {
            h.push_str("<div class=\"code\">\n");
            h.push_str(&format!("<h2>{}</h2>\n", escape(&c.heading())));
            if let Some(svg) = qr(&c.text) {
                h.push_str(&svg);
                h.push('\n');
            }
            h.push_str(&format!("<pre>{}</pre>\n</div>\n", escape(&c.text)));
        }
        for w in self.warnings.iter().chain(&self.notes) {
            h.push_str(&format!("<p>{}</p>\n", escape(w)));
        }
        h.push_str("</body></html>\n");
        h
    }
}

/// The notes of mr's kit block for `token` that the page copies: the passphrase and sealed-bag
/// notes, unchanged. mr's item lines (`mk1 plates:`, `card:`, plate lines) and its seat-check
/// note lines are not copied.
fn kit_notes(stdout: &[String], token: &str) -> Vec<String> {
    use mr_codec::kits::{
        PASSPHRASE_TEST_NOTE, SEALED_PASSPHRASE_NOTE, SEALED_PRIVACY_NOTE,
        SEAT_CHECK_PASSPHRASE_NOTE, SEAT_KEY_PASSPHRASE_NOTE, STORAGE_APART,
    };
    // not words: mr's kit heading, matched below.
    let head = format!("kit {token} (");
    let mut out: Vec<String> = Vec::new();
    let mut inside = false;
    for line in stdout {
        if line.starts_with("kit ") {
            inside = line.starts_with(&head);
            continue;
        }
        if !inside || !line.starts_with("    ") {
            continue;
        }
        let t = line.trim();
        let copied = !t.contains("--seat-check")
            && [
                PASSPHRASE_TEST_NOTE,
                SEALED_PASSPHRASE_NOTE,
                SEAT_CHECK_PASSPHRASE_NOTE,
                SEAT_KEY_PASSPHRASE_NOTE,
                SEALED_PRIVACY_NOTE,
                STORAGE_APART,
            ]
            .iter()
            .any(|n| t.starts_with(n))
            || t.contains("'s bag: seal it");
        if copied && !out.iter().any(|o| o == t) {
            out.push(t.to_owned());
        }
    }
    out
}

/// The full-window Show view: one code per screen (spec K1, W-26).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShowView {
    page: Page,
    at: usize,
}

impl ShowView {
    /// The view at the page's first code.
    #[must_use]
    pub fn new(page: Page) -> ShowView {
        ShowView { page, at: 0 }
    }

    /// The code on screen.
    #[must_use]
    pub fn code(&self) -> Option<&PageCode> {
        self.page.codes.get(self.at)
    }

    /// The page behind the view.
    #[must_use]
    pub fn page(&self) -> &Page {
        &self.page
    }

    /// Whether another code follows (the screen then shows "Next").
    #[must_use]
    pub fn has_next(&self) -> bool {
        self.at + 1 < self.page.codes.len()
    }

    /// "Next": the next code; whether there was one.
    pub fn advance(&mut self) -> bool {
        if self.has_next() {
            self.at += 1;
            true
        } else {
            false
        }
    }
}

impl CreateModel {
    /// Test seam: turn seat `seat`'s passphrase switch on in the retained approval.
    #[doc(hidden)]
    pub fn set_retained_passphrase_for_test(&mut self, seat: usize) {
        let Some(a) = self
            .sitting
            .exported
            .as_mut()
            .and_then(|e| e.approval.as_mut())
        else {
            return;
        };
        if let Some(e) = a["configuration"]["sitting"]["make"].get_mut(seat) {
            e["passphrase"] = serde_json::json!(true);
        }
    }

    /// The letters of the seeds the approval has grown (make `grown`).
    #[doc(hidden)]
    pub fn grown_letters(&self) -> Vec<char> {
        let Some(make) = self
            .retained_offline_approval()
            .and_then(|a| a["configuration"]["sitting"]["make"].as_array().cloned())
        else {
            return Vec::new();
        };
        self.build_seeds()
            .into_iter()
            .filter(|s| {
                make.iter()
                    .any(|e| e["make"] == "grown" && e["seed"] == super::draft::seed_value(*s))
            })
            .filter_map(|s| self.seed_letter(s))
            .collect()
    }

    /// The letters whose passphrase switch is on (none when no approval is held).
    #[doc(hidden)]
    pub fn passphrase_letters_for_k3(&self) -> Vec<char> {
        self.passphrase_letters().unwrap_or_default()
    }

    /// The wallet-state record (`0x0012`) as JSON.
    fn wallet_state_value(&self) -> Option<Value> {
        serde_json::from_slice(self.sitting.wallet_state.as_deref()?).ok()
    }

    /// Code 1's string (spec K1 "Labels, numbers and code 1").
    fn birth_code(&self) -> Option<(String, String)> {
        let v = self.wallet_state_value()?;
        let b = &v["birth"];
        let chain = b["chain"].as_str()?;
        // Older records can contain the original, untrimmed participant names.
        // Keep the page title and scanned Code 1 identical on a single line.
        let single_line = b["name"].as_str()?.replace(char::is_control, " ");
        let name = single_line.trim();
        if name.is_empty() {
            return None;
        }
        let text = match (b["height"].as_u64(), b["date"].as_str()) {
            (Some(h), Some(d)) => format!("wallet birth: {chain} {h} {d} {name}"),
            _ => format!("wallet birth: {chain} unknown yet {name}"),
        };
        Some((text, name.to_owned()))
    }

    /// The letters of the seats whose passphrase switch is on in the accepted approval; `None`
    /// when no approval is held (the state is then unknown).
    pub(super) fn passphrase_letters(&self) -> Option<Vec<char>> {
        let a = self.retained_offline_approval()?;
        let make = a["configuration"]["sitting"]["make"].as_array()?;
        let mut out: Vec<char> = Vec::new();
        for s in self.build_seeds() {
            let on = make
                .iter()
                .any(|e| e["passphrase"] == true && e["seed"] == super::draft::seed_value(s));
            if on && let Some(l) = self.seed_letter(s) {
                out.push(l);
            }
        }
        out.sort_unstable();
        Some(out)
    }

    /// The wallet restore page of kit `kit` (A10's id), made from the accepted result; `Err` is
    /// the reason it cannot be made now.
    pub fn k1_page(&self, kit: &str) -> Result<Page, String> {
        const NONE: &str = refugium_words::create::THE_WALLET_RESTORE_PAGE_CANNOT_BE;
        let title = self.kit_title(kit).ok_or(NONE)?;
        let src = self.finish_source().ok_or(NONE)?;
        let held = held_inputs(&src)?;
        let (birth, wallet_name) = self.birth_code().ok_or(NONE)?;
        let letter = |seat: u32| {
            usize::try_from(seat)
                .ok()
                .and_then(|s| self.seat_letter(s))
                .map_or_else(|| format!("@{seat}"), |c| c.to_string())
        };
        // (label, string) in the page's order, code 1 first.
        let mut items: Vec<(String, String)> =
            vec![(refugium_words::create::WALLET_BIRTH.to_owned(), birth)];
        let k = held.card.len();
        for (i, s) in held.card.iter().enumerate() {
            items.push((
                refugium_words::create::wallet_card_part_of(i + 1, k),
                s.clone(),
            ));
        }
        let mut checks: Vec<(u32, String)> = seat_checks(&src.stdout, &src.set_id)
            .into_iter()
            .filter_map(|v| {
                mr_codec::seatcheck::parse(&v)
                    .ok()
                    .map(|a| (a.seat, v.clone()))
            })
            .collect();
        checks.sort_by_key(|c| c.0);
        for (seat, v) in checks {
            items.push((refugium_words::create::seat_check_2(letter(seat)), v));
        }
        let mut plates: Vec<(u32, Vec<String>)> = held
            .plates
            .iter()
            .filter_map(|p| {
                let rest = p.strip_prefix('@')?;
                let (n, parts) = rest.split_once('=')?;
                Some((
                    n.parse().ok()?,
                    parts.split_whitespace().map(str::to_owned).collect(),
                ))
            })
            .collect();
        plates.sort_by_key(|p| p.0);
        for (seat, parts) in plates {
            let n = parts.len();
            for (i, part) in parts.into_iter().enumerate() {
                items.push((
                    refugium_words::create::key_plate_part_of(letter(seat), i + 1, n),
                    part,
                ));
            }
        }
        let total = items.len();
        let codes = items
            .into_iter()
            .enumerate()
            .map(|(i, (label, text))| PageCode {
                n: i + 1,
                total,
                label,
                text,
            })
            .collect();
        let warnings = match self.passphrase_letters() {
            Some(ls) => ls.into_iter().map(seat_warning).collect(),
            None => vec![GENERAL_WARNING.to_owned()],
        };
        let notes = self
            .kit_titles()
            .into_iter()
            // not words: matched with the kit's stored title.
            .find(|(_, t)| format!("{t}'s kit") == title)
            .map(|(token, _)| kit_notes(&src.stdout, &token))
            .unwrap_or_default();
        Ok(Page {
            kit_title: title,
            wallet_name,
            set_id: src.set_id,
            codes,
            warnings,
            notes,
        })
    }

    /// The save dialog's file name for kit `kit`'s page: `<kit title> wallet restore page.html`.
    #[must_use]
    pub fn k1_file_name(&self, kit: &str) -> Option<String> {
        Some(refugium_words::create::wallet_restore_page_html(
            &self.kit_title(kit)?,
        ))
    }

    /// "Show wallet restore page": the view of kit `kit`'s page. Opening it sets the page "made,
    /// not read back"; closing it (Esc) changes nothing.
    pub fn k1_show(&mut self, kit: &str) -> Result<ShowView, String> {
        let page = self.k1_page(kit)?;
        self.k1_made(kit);
        self.sitting.k1_screen = true;
        Ok(ShowView::new(page))
    }

    /// "Print wallet restore page": write kit `kit`'s page as HTML to `path` (`qr` makes each
    /// code's SVG); a file there is asked about first. A written page is "made".
    pub fn save_k1_page(
        &mut self,
        kit: &str,
        path: &std::path::Path,
        replace: bool,
        qr: &dyn Fn(&str) -> Option<String>,
    ) -> super::SaveResult {
        let page = match self.k1_page(kit) {
            Ok(p) => p,
            Err(t) => return super::SaveResult::Failed(t),
        };
        if !replace && path.exists() {
            return super::SaveResult::AskReplace;
        }
        match crate::saveload::file::write_private(path, page.html(qr).as_bytes()) {
            Ok(()) => {
                self.k1_made(kit);
                super::SaveResult::Saved
            }
            Err(e) => super::SaveResult::Failed(super::save_failed(
                &path.display().to_string(),
                &e.to_string(),
            )),
        }
    }

    /// K1's Show or Print was done: the kit's page is "made, not read back" (a made and checked
    /// page stays so).
    pub fn k1_made(&mut self, kit: &str) -> bool {
        let state = self
            .kits_rows()
            .into_iter()
            .find(|r| r.id == kit)
            .map(|r| r.public);
        match state.as_deref() {
            Some(super::a10::PUBLIC_NOT_MADE) => self.kit_set_public(kit, super::a10::PUBLIC_MADE),
            _ => false,
        }
    }
}

#[test]
fn birth_line_preserves_internal_spaces_but_never_emits_extra_lines() -> Result<(), String> {
    use crate::restore::birth::BirthCode;
    let mut model = CreateModel::new();
    for (height, date) in [(Some(301234), Some("2026-01-01")), (None, None)] {
        for (name, expected) in [
            ("  Owner  and Heir  ", "Owner  and Heir"),
            ("\tOwner and Heir\r\n", "Owner and Heir"),
            ("Owner\nand Heir", "Owner and Heir"),
        ] {
            model.sitting.wallet_state = Some(
                serde_json::to_vec(&serde_json::json!({
                    "birth": {"chain": "signet", "height":height, "date":date, "name":name}
                }))
                .map_err(|e| e.to_string())?,
            );
            let (text, title) = model.birth_code().ok_or("missing birth line")?;
            assert_eq!(title, expected);
            let parsed = BirthCode::parse(&text, "signet").map_err(|_| "unreadable birth line")?;
            assert_eq!(parsed.name, expected);
            assert_eq!(parsed.write(), text);
        }
    }
    Ok(())
}
