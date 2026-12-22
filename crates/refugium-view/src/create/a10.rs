//! MOH A10: the kits page's state, the backup-status record (`0x0011`, spec W-32) as the
//! holder edits it: each kit's wallet restore page check and Packed box, the marks, added kits
//! and moved copies. Every edit changes the record the autosave writes, with no Save press.

use serde_json::{Value, json};

/// `public` of a kit: no wallet restore page made yet.
pub const PUBLIC_NOT_MADE: &str = "not made";
/// `public` of a kit: the page was made (shown or printed) and not read back.
pub const PUBLIC_MADE: &str = "made";
/// `public` of a kit: the page was made and the check was skipped.
pub const PUBLIC_NOT_READ_BACK: &str = "not read back";
/// `public` of a kit: the page was made and its check matched.
pub const PUBLIC_CHECKED: &str = "made and checked";

/// A mark of a copy or a kit (spec "Marks").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// "Securely destroyed".
    Destroyed,
    /// "Stolen or lost".
    Stolen,
}

impl Mark {
    fn word(self) -> &'static str {
        match self {
            Mark::Destroyed => "destroyed",
            Mark::Stolen => "stolen",
        }
    }

    /// The line of a marked row: "Marked securely destroyed on <date>." and its twin.
    #[must_use]
    pub fn line(self, date: &str) -> String {
        match self {
            Mark::Destroyed => refugium_words::create::marked_securely_destroyed_on(date),
            Mark::Stolen => refugium_words::create::marked_stolen_or_lost_on(date),
        }
    }

    fn parse(word: &str) -> Option<Mark> {
        match word {
            "destroyed" => Some(Mark::Destroyed),
            "stolen" => Some(Mark::Stolen),
            _ => None,
        }
    }
}

/// One copy of a backup as A10 lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyRow {
    /// The copy's id (`root-1/1`).
    pub id: String,
    /// The line of the row's text: `<what>'s <form> (<status>)`.
    pub text: String,
    /// Its mark and the mark's date.
    pub mark: Option<(Mark, String)>,
}

/// One kit as A10 lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitRow {
    /// The kit's id (`kit-1`).
    pub id: String,
    /// The row's text (spec "Rows").
    pub text: String,
    /// The kit's copies, in the order the kit holds them.
    pub copies: Vec<CopyRow>,
    /// `public`: one of the four states.
    pub public: String,
    /// `Wallet restore page: <public>.`
    pub public_line: String,
    /// The Packed box.
    pub packed: bool,
    /// The heir's kit (the box reads "Sealed"); set by the model, which knows the heir's name.
    pub sealed: bool,
    /// Made by "Add a kit" (K3 words its line differently).
    pub added: bool,
    /// The box can be ticked (the page is made).
    pub packable: bool,
    /// The kit's mark and the mark's date.
    pub mark: Option<(Mark, String)>,
}

/// The `0x0011` record, parsed.
#[derive(Clone, Debug, PartialEq)]
pub struct KitsStatus(Value);

fn form_words(form: &str) -> &'static str {
    match form {
        "page" => refugium_words::create::BACKUP_PAGE,
        "hand-words" => refugium_words::create::HAND_COPY_OF_THE_WORDS,
        "hand-ms1" => refugium_words::create::HAND_COPY_OF_THE_MS1_STRING,
        "steel" => refugium_words::create::STEEL_PLATE,
        _ => refugium_words::create::RECOVERY_SHEET,
    }
}

/// `Root 1` -> `root 1`; the letter of `Seed B` stays.
fn lower_first(what: &str) -> String {
    let mut c = what.chars();
    c.next()
        .map(|f| f.to_lowercase().chain(c).collect())
        .unwrap_or_default()
}

fn mark_of(v: &Value) -> Option<(Mark, String)> {
    Some((
        Mark::parse(v["mark"].as_str()?)?,
        v["marked"].as_str().unwrap_or_default().to_owned(),
    ))
}

impl KitsStatus {
    /// Read the record's bytes; `None` when they are not the schema 1 record.
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Option<KitsStatus> {
        let v: Value = serde_json::from_slice(bytes).ok()?;
        (v["schema"] == 1 && v["backups"].is_array() && v["kits"].is_array())
            .then_some(KitsStatus(v))
    }

    /// The record's bytes.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(&self.0).unwrap_or_default()
    }

    fn copy(&self, id: &str) -> Option<(&Value, &Value)> {
        self.0["backups"].as_array()?.iter().find_map(|b| {
            b["copies"]
                .as_array()?
                .iter()
                .find(|c| c["id"] == id)
                .map(|c| (b, c))
        })
    }

    fn copy_mut(&mut self, id: &str) -> Option<&mut Value> {
        self.0["backups"].as_array_mut()?.iter_mut().find_map(|b| {
            b["copies"]
                .as_array_mut()?
                .iter_mut()
                .find(|c| c["id"] == id)
        })
    }

    fn kit_mut(&mut self, id: &str) -> Option<&mut Value> {
        self.0["kits"]
            .as_array_mut()?
            .iter_mut()
            .find(|k| k["id"] == id)
    }

    /// The kits as A10 lists them.
    #[must_use]
    pub fn rows(&self) -> Vec<KitRow> {
        let kits = self.0["kits"].as_array().cloned().unwrap_or_default();
        kits.iter()
            .map(|k| {
                let held: Vec<&str> = k["holds"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect();
                let copies: Vec<CopyRow> = held
                    .iter()
                    .filter_map(|id| self.copy(id))
                    .map(|(b, c)| CopyRow {
                        id: c["id"].as_str().unwrap_or_default().to_owned(),
                        text: refugium_words::create::s_2(
                            lower_first(b["what"].as_str().unwrap_or_default()),
                            form_words(c["form"].as_str().unwrap_or_default()),
                            c["status"].as_str().unwrap_or_default(),
                        ),
                        mark: mark_of(c),
                    })
                    .collect();
                let title = k["title"].as_str().unwrap_or_default();
                let text = if copies.is_empty() {
                    refugium_words::create::its_wallet_restore_page_only(title)
                } else {
                    let list: Vec<&str> = copies.iter().map(|c| c.text.as_str()).collect();
                    format!("{title}: {}, and its wallet restore page.", list.join(", "))
                };
                let public = k["public"].as_str().unwrap_or(PUBLIC_NOT_MADE).to_owned();
                let shown = match public.as_str() {
                    PUBLIC_MADE | PUBLIC_NOT_READ_BACK => {
                        refugium_words::create::MADE_NOT_READ_BACK
                    }
                    other => other,
                };
                KitRow {
                    id: k["id"].as_str().unwrap_or_default().to_owned(),
                    text,
                    copies,
                    public_line: refugium_words::create::wallet_restore_page(shown),
                    packable: public != PUBLIC_NOT_MADE,
                    public,
                    packed: k["packed"] == true,
                    sealed: false,
                    added: k["added"] == true,
                    mark: mark_of(k),
                }
            })
            .collect()
    }

    /// The backups kit `kit` holds a copy of: (backup id, the seed's letter when it is a seed's).
    #[must_use]
    pub fn kit_backups(&self, kit: &str) -> Vec<(String, Option<String>)> {
        let Some(k) = self.0["kits"]
            .as_array()
            .and_then(|a| a.iter().find(|k| k["id"] == kit))
        else {
            return Vec::new();
        };
        let mut out: Vec<(String, Option<String>)> = Vec::new();
        for id in k["holds"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if let Some((b, _)) = self.copy(id) {
                let entry = (
                    b["id"].as_str().unwrap_or_default().to_owned(),
                    b["seed"].as_str().map(str::to_owned),
                );
                if !out.contains(&entry) {
                    out.push(entry);
                }
            }
        }
        out
    }

    /// The name of backup `id` as the record words it (`Root 1`, `Seed B`).
    #[must_use]
    pub fn backup_what(&self, id: &str) -> Option<String> {
        self.0["backups"]
            .as_array()?
            .iter()
            .find(|b| b["id"] == id)
            .and_then(|b| b["what"].as_str().map(str::to_owned))
    }

    /// Whether any kit's wallet restore page is made and checked (E18).
    #[must_use]
    pub fn any_checked(&self) -> bool {
        self.rows().iter().any(|k| k.public == PUBLIC_CHECKED)
    }

    /// Whether every kit's Packed box is ticked (E17), added kits included.
    #[must_use]
    pub fn all_packed(&self) -> bool {
        self.rows().iter().all(|k| k.packed)
    }

    /// Set a kit's `public`; `false` for an unknown kit or state.
    pub fn set_public(&mut self, kit: &str, public: &str) -> bool {
        if ![
            PUBLIC_NOT_MADE,
            PUBLIC_MADE,
            PUBLIC_NOT_READ_BACK,
            PUBLIC_CHECKED,
        ]
        .contains(&public)
        {
            return false;
        }
        let Some(k) = self.kit_mut(kit) else {
            return false;
        };
        k["public"] = json!(public);
        true
    }

    /// Tick or untick a kit's Packed box. Ticking is refused (`false`) while the kit's page is
    /// not made; unticking is always allowed; the box never changes the check.
    pub fn set_packed(&mut self, kit: &str, packed: bool) -> bool {
        let Some(k) = self.kit_mut(kit) else {
            return false;
        };
        if packed && k["public"] == PUBLIC_NOT_MADE {
            return false;
        }
        k["packed"] = json!(packed);
        true
    }

    /// Mark or clear the mark of a kit; `date` is the ISO date shown as `<date>`.
    pub fn mark_kit(&mut self, kit: &str, mark: Option<Mark>, date: &str) -> bool {
        let Some(k) = self.kit_mut(kit) else {
            return false;
        };
        set_mark(k, mark, date);
        true
    }

    /// Mark or clear the mark of a copy.
    pub fn mark_copy(&mut self, copy: &str, mark: Option<Mark>, date: &str) -> bool {
        let Some(c) = self.copy_mut(copy) else {
            return false;
        };
        set_mark(c, mark, date);
        true
    }

    /// Add a kit titled `title` holding `copies` (none: a public-only kit); each copy leaves
    /// the kit that held it. The new kit's id; `None` for an empty title or an unknown copy.
    pub fn add_kit(&mut self, title: &str, copies: &[String]) -> Option<String> {
        let title = title.trim();
        if title.is_empty() || copies.iter().any(|c| self.copy(c).is_none()) {
            return None;
        }
        let kits = self.0["kits"].as_array_mut()?;
        let n = kits
            .iter()
            .filter_map(|k| k["id"].as_str()?.strip_prefix("kit-")?.parse::<u32>().ok())
            .max()
            .unwrap_or(0)
            + 1;
        let id = format!("kit-{n}");
        kits.push(
            json!({"id": id, "title": title, "holds": [], "public": PUBLIC_NOT_MADE,
            "packed": false, "mark": null, "marked": null, "added": true}),
        );
        for c in copies {
            self.move_copy(c, &id);
        }
        Some(id)
    }

    /// Move a copy into `kit` (a copy is in at most one kit).
    pub fn move_copy(&mut self, copy: &str, kit: &str) -> bool {
        if self.copy(copy).is_none() || self.kit_mut(kit).is_none() {
            return false;
        }
        if let Some(kits) = self.0["kits"].as_array_mut() {
            for k in kits.iter_mut() {
                if let Some(h) = k["holds"].as_array_mut() {
                    h.retain(|c| c != copy);
                }
            }
        }
        if let Some(h) = self.kit_mut(kit).and_then(|k| k["holds"].as_array_mut()) {
            h.push(json!(copy));
        }
        true
    }
}

fn set_mark(v: &mut Value, mark: Option<Mark>, date: &str) {
    match mark {
        Some(m) => {
            v["mark"] = json!(m.word());
            v["marked"] = json!(date);
        }
        None => {
            v["mark"] = Value::Null;
            v["marked"] = Value::Null;
        }
    }
}

impl super::CreateModel {
    /// A10's kits, `None` while no `0x0011` record is held (a wallet that is not a Create-made
    /// owner-heir wallet).
    #[must_use]
    pub fn kits_status(&self) -> Option<KitsStatus> {
        KitsStatus::from_bytes(self.sitting.backup_status.as_deref()?)
    }

    /// A10's rows, the heir's kit marked Sealed.
    #[must_use]
    pub fn kits_rows(&self) -> Vec<KitRow> {
        let heir = self.a5_names().1;
        self.kits_status()
            .map(|k| k.rows())
            .unwrap_or_default()
            .into_iter()
            .map(|mut r| {
                r.sealed = !heir.is_empty() && r.text.starts_with(&format!("{heir}'s kit"));
                r
            })
            .collect()
    }

    fn edit_kits(&mut self, f: impl FnOnce(&mut KitsStatus, &str) -> bool) -> bool {
        let Some(mut k) = self.kits_status() else {
            return false;
        };
        let date = chrono::DateTime::from_timestamp(i64::try_from(self.now).unwrap_or(0), 0)
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_default();
        if !f(&mut k, &date) {
            return false;
        }
        self.sitting.backup_status = Some(k.to_bytes());
        true
    }

    /// A kit's title (A10's row title), `None` for an id no kit has.
    #[must_use]
    pub fn kit_title(&self, kit: &str) -> Option<String> {
        self.kits_status()?.0["kits"]
            .as_array()?
            .iter()
            .find(|k| k["id"] == kit)
            .and_then(|k| k["title"].as_str().map(str::to_owned))
    }

    /// A kit's wallet restore page state (made, not read back, made and checked).
    pub fn kit_set_public(&mut self, kit: &str, public: &str) -> bool {
        self.edit_kits(|k, _| k.set_public(kit, public))
    }

    /// A kit's Packed (or Sealed) box; refused while the page is not made.
    pub fn kit_set_packed(&mut self, kit: &str, packed: bool) -> bool {
        self.edit_kits(|k, _| k.set_packed(kit, packed))
    }

    /// A kit's mark, dated with this computer's UTC date; `None` clears it.
    pub fn kit_mark(&mut self, kit: &str, mark: Option<Mark>) -> bool {
        self.edit_kits(|k, date| k.mark_kit(kit, mark, date))
    }

    /// A copy's mark, dated with this computer's UTC date; `None` clears it.
    pub fn copy_mark(&mut self, copy: &str, mark: Option<Mark>) -> bool {
        self.edit_kits(|k, date| k.mark_copy(copy, mark, date))
    }

    /// "Add a kit": a title and the copies to move into it (none: a public-only kit).
    pub fn add_kit(&mut self, title: &str, copies: &[String]) -> Option<String> {
        let mut id = None;
        self.edit_kits(|k, _| {
            id = k.add_kit(title, copies);
            id.is_some()
        });
        id
    }

    /// Move a copy to another kit.
    pub fn move_copy(&mut self, copy: &str, kit: &str) -> bool {
        self.edit_kits(|k, _| k.move_copy(copy, kit))
    }
}

/// The text above A10's rows (spec "Instruction").
pub const A10_INSTRUCTION: &str = refugium_words::create::SHOW_OR_PRINT_THE_FIRST_KITS;

impl super::CreateModel {
    /// Whether the Kits page is shown (A10 opens first after A8).
    #[must_use]
    pub fn kits_open(&self) -> bool {
        self.sitting.kits_open && self.sitting.backup_status.is_some()
    }

    /// Open the Kits page (the "Kits" button); `false` when the wallet has no kits record.
    pub fn open_kits(&mut self) -> bool {
        if self.sitting.backup_status.is_none() {
            return false;
        }
        self.sitting.kits_open = true;
        true
    }

    /// "Continue": leave the Kits page for A9.
    pub fn close_kits(&mut self) {
        self.sitting.kits_open = false;
        self.sitting.kits_menu = None;
        self.sitting.kits_add = None;
        self.sitting.k2 = None;
        self.sitting.k1_screen = false;
    }

    /// The id of the kit or copy whose Mark menu is open.
    #[must_use]
    pub fn kits_menu(&self) -> Option<&str> {
        self.sitting.kits_menu.as_deref()
    }

    /// Open (or close, pressed again) the Mark menu of a kit or copy.
    pub fn toggle_kits_menu(&mut self, id: &str) {
        self.sitting.kits_menu =
            (self.sitting.kits_menu.as_deref() != Some(id)).then(|| id.to_owned());
    }

    /// Choose a Mark menu entry for the open menu's kit or copy (`None`: "Clear mark").
    pub fn choose_mark(&mut self, id: &str, mark: Option<Mark>) -> bool {
        let done = if id.starts_with("kit-") {
            self.kit_mark(id, mark)
        } else {
            self.copy_mark(id, mark)
        };
        self.sitting.kits_menu = None;
        done
    }

    /// "Add a kit": open its title field and copy list.
    pub fn start_add_kit(&mut self) {
        self.sitting.kits_add = Some((String::new(), Vec::new()));
    }

    /// The open "Add a kit": its title and the copies picked.
    #[must_use]
    pub fn kits_add(&self) -> Option<&(String, Vec<String>)> {
        self.sitting.kits_add.as_ref()
    }

    /// Type the new kit's title.
    pub fn set_add_kit_title(&mut self, title: &str) {
        if let Some((t, _)) = self.sitting.kits_add.as_mut() {
            title.clone_into(t);
        }
    }

    /// Pick or unpick a copy to move into the new kit.
    pub fn toggle_add_kit_copy(&mut self, copy: &str) {
        if let Some((_, picked)) = self.sitting.kits_add.as_mut() {
            match picked.iter().position(|c| c == copy) {
                Some(i) => {
                    picked.remove(i);
                }
                None => picked.push(copy.to_owned()),
            }
        }
    }

    /// Make the kit: refused (`false`) with no title.
    pub fn finish_add_kit(&mut self) -> bool {
        let Some((title, picked)) = self.sitting.kits_add.clone() else {
            return false;
        };
        if self.add_kit(&title, &picked).is_none() {
            return false;
        }
        self.sitting.kits_add = None;
        true
    }

    /// "Cancel" of "Add a kit".
    pub fn cancel_add_kit(&mut self) {
        self.sitting.kits_add = None;
    }

    /// E17 (spec): the line shown on A9 and the wallet page until every kit row's box is ticked;
    /// empty for a wallet with no kits record.
    #[must_use]
    pub fn kits_reminder(&self) -> &'static str {
        match self.kits_status() {
            Some(k) if !k.all_packed() => refugium_words::create::KITS_NOT_MADE_YET_MAKE_EACH,
            _ => "",
        }
    }
}
