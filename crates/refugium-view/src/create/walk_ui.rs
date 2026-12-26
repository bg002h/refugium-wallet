//! What the Open walk shows and what its buttons do (spec 3.3.2 to 3.3.7, DS-22): one page
//! (`WalkView`) for the screen the walk is at, or for the seed screen the holder is inside, and
//! `press`, the one place the buttons act. The texts are the walk's; this file adds only the
//! page's frame (a notice line after an answer, the rows of Signing devices).

use super::walk::{Screen, SeedScreen, Walk};

/// What a press asks of the screen besides what it changed in the walk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalkAction {
    /// "Connect" on the node screen: the existing node-connect path runs.
    Connect,
    /// OP-REG "Save the registration file…" on refuge `k`'s screen: the screen opens its save dialog.
    SaveRegistration(usize),
    /// OP-REG "Show it as a QR code" on refuge `k`'s screen: the screen shows the file's QR.
    RegistrationQr(usize),
}

/// One row of a page (a device row of Signing devices, an account row of the phone wallet).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalkRowView {
    /// The row's text.
    pub text: String,
    /// Its buttons.
    pub buttons: Vec<String>,
}

/// What the walk shows now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalkView {
    /// The page's title.
    pub title: String,
    /// The page's text, after a notice line (the text an answer gave) when there is one.
    pub text: String,
    /// The rows under the text.
    pub rows: Vec<WalkRowView>,
    /// The page's buttons.
    pub buttons: Vec<String>,
    /// The page's More text, behind the instruction line (empty when there is none).
    pub more: String,
    /// The command under a W1 regrow line (copy button), empty when there is none.
    pub command: String,
}

/// Where the holder is inside one seed's screens (not kept: a closed wallet reopens at the
/// walk's screen).
#[derive(Clone, Debug, Default)]
pub struct WalkUi {
    seed: Option<(char, bool, usize)>,
    notice: Option<String>,
}

/// Whether a seed's screen is shown now: OP-COUNTED only once the device counts for its refuge.
fn shows(w: &Walk, screen: SeedScreen) -> bool {
    match screen {
        SeedScreen::Counted(l, k) => w.is_counted(l, k),
        _ => true,
    }
}

impl WalkUi {
    /// Not inside any seed's screens.
    #[must_use]
    pub fn new() -> WalkUi {
        WalkUi::default()
    }

    /// The refuge whose OP-ADDR screen the holder is on (its address is wanted), if any.
    #[must_use]
    pub fn address_wanted(&self, w: &Walk) -> Option<usize> {
        match self.seed_screen(w)? {
            SeedScreen::Addr(_, k) => Some(k),
            _ => None,
        }
    }

    /// The seed screen the holder is on, when inside a seed's screens.
    fn seed_screen(&self, w: &Walk) -> Option<SeedScreen> {
        let (letter, register_only, at) = self.seed?;
        w.seed_screens(letter, register_only).get(at).copied()
    }

    /// The page for the walk's screen, or the seed screen the holder is inside. `accounts` are
    /// the phone wallet screen's rows.
    #[must_use]
    pub fn view(&self, w: &Walk, accounts: &[String]) -> WalkView {
        let with_notice = |text: String| match &self.notice {
            Some(n) => format!("{n}\n\n{text}"),
            None => text,
        };
        if let Some(s) = self.seed_screen(w) {
            return WalkView {
                title: refugium_words::create::SIGNING_DEVICES.to_owned(),
                text: with_notice(w.seed_instruction(s)),
                rows: Vec::new(),
                buttons: w.seed_buttons(s),
                more: w.seed_more(s).unwrap_or_default(),
                command: w.seed_command(s).unwrap_or_default(),
            };
        }
        match w.screen() {
            Screen::Node => {
                let (title, buttons) = w.node_screen().unwrap_or_default();
                WalkView {
                    more: String::new(),
                    command: String::new(),
                    title,
                    text: with_notice(String::new()),
                    rows: Vec::new(),
                    buttons,
                }
            }
            Screen::Devices => WalkView {
                title: refugium_words::create::SIGNING_DEVICES_2.to_owned(),
                text: with_notice(w.devices_intro()),
                rows: w
                    .device_rows()
                    .into_iter()
                    .map(|r| WalkRowView {
                        text: r.text,
                        buttons: r.buttons,
                    })
                    .collect(),
                buttons: vec!["Done".to_owned(), "Skip".to_owned()],
                more: if w.devices_intro() == w.devices_more() {
                    String::new()
                } else {
                    w.devices_more()
                },
                command: String::new(),
            },
            Screen::Phone => match w.phone_screen(accounts) {
                Some(p) => {
                    let mut rows: Vec<WalkRowView> = p
                        .rows
                        .iter()
                        .map(|r| WalkRowView {
                            text: r.clone(),
                            buttons: vec!["This one".to_owned()],
                        })
                        .collect();
                    rows.push(WalkRowView {
                        text: p.none_label,
                        buttons: vec![refugium_words::create::NONE_OF_THESE.to_owned()],
                    });
                    WalkView {
                        more: String::new(),
                        command: String::new(),
                        title: p.title,
                        text: with_notice(p.text),
                        rows,
                        buttons: p.buttons,
                    }
                }
                None => WalkView {
                    more: String::new(),
                    command: String::new(),
                    title: String::new(),
                    text: String::new(),
                    rows: Vec::new(),
                    buttons: Vec::new(),
                },
            },
            Screen::Test => {
                let t = w.test_screen();
                WalkView {
                    more: String::new(),
                    command: String::new(),
                    title: t.title,
                    text: with_notice(t.text),
                    rows: Vec::new(),
                    buttons: t.buttons,
                }
            }
            Screen::Finish => {
                let f = w.finish_screen(true);
                WalkView {
                    more: String::new(),
                    command: String::new(),
                    title: refugium_words::create::FINISH.to_owned(),
                    text: with_notice(f.ready_note),
                    rows: Vec::new(),
                    // What was put off at Signing devices is done there later (Receive names it).
                    buttons: vec![
                        f.button,
                        refugium_words::create::SIGNING_DEVICES_2.to_owned(),
                    ],
                }
            }
        }
    }

    /// Press button `button` of `row` (a row of the page), or of the page when `row` is `None`.
    /// Presses that name nothing on the page do nothing.
    pub fn press(
        &mut self,
        w: &mut Walk,
        accounts: &[String],
        row: Option<usize>,
        button: usize,
    ) -> Option<WalkAction> {
        let view = self.view(w, accounts);
        let label = (match row {
            Some(r) => view.rows.get(r).and_then(|r| r.buttons.get(button)),
            None => view.buttons.get(button),
        })
        .cloned()?;
        self.notice = None;
        if let Some(s) = self.seed_screen(w) {
            return self.press_seed(w, s, &label);
        }
        match (w.screen(), row, label.as_str()) {
            (Screen::Devices, Some(r), _) => {
                let letter = w.device_rows().get(r).map(|d| d.letter);
                if let Some(l) = letter {
                    self.press_device(w, l, &label);
                }
            }
            (Screen::Phone, Some(r), "This one") => {
                let account = accounts
                    .get(r)
                    .and_then(|a| a.strip_prefix("BIP "))
                    .and_then(|a| a.split(':').next())
                    .and_then(|a| a.parse::<u16>().ok());
                self.notice = Some(w.answer_phone(account));
                if account.is_some() {
                    w.done();
                }
            }
            (Screen::Phone, Some(_), _) => self.notice = Some(w.answer_phone(None)),
            (_, None, "Skip") => w.skip(),
            (Screen::Node, None, "Connect") => return Some(WalkAction::Connect),
            (Screen::Finish, None, refugium_words::create::SIGNING_DEVICES_2) => {
                w.back_to_devices();
            }
            (Screen::Finish, None, _) => w.leave(),
            (_, None, "Done") => w.done(),
            _ => {}
        }
        None
    }

    fn press_device(&mut self, w: &mut Walk, letter: char, label: &str) {
        if label == "Later" {
            return;
        }
        if label.starts_with("This device no longer holds seed") {
            w.clear_device(letter);
        } else {
            // "Register" and "Register another refuge" skip OP-LOAD; "Load and register" does not.
            let register_only = !label.starts_with("Load");
            self.seed = Some((letter, register_only, 0));
        }
    }

    /// To the seed's next screen, or out of its screens after the last.
    fn forward(&mut self, w: &Walk) {
        if let Some((letter, register_only, at)) = self.seed {
            let screens = w.seed_screens(letter, register_only);
            self.seed = (at + 1..screens.len())
                .find(|i| shows(w, screens[*i]))
                .map(|i| (letter, register_only, i));
        }
    }

    fn press_seed(&mut self, w: &mut Walk, screen: SeedScreen, label: &str) -> Option<WalkAction> {
        let (letter, register_only, at) = self.seed?;
        match (screen, label) {
            (_, "Back") => {
                let screens = w.seed_screens(letter, register_only);
                self.seed = (0..at.min(screens.len()))
                    .rfind(|i| shows(w, screens[*i]))
                    .map(|i| (letter, register_only, i));
            }
            (SeedScreen::Fp(l), "It matches") => {
                let _ = w.answer_fp(l, true);
                self.forward(w);
            }
            (SeedScreen::Fp(l), "It does not match") => {
                self.notice = w.answer_fp(l, false);
                self.seed = None;
            }
            (SeedScreen::Reg(_, k), "Save the registration file…") => {
                return Some(WalkAction::SaveRegistration(k));
            }
            (SeedScreen::Reg(_, k), "Show it as a QR code") => {
                return Some(WalkAction::RegistrationQr(k));
            }
            (SeedScreen::Reg(l, k), "The device refused it") => {
                self.notice = Some(w.reg_refused_text(l, k));
                self.seed = None;
            }
            (SeedScreen::Addr(l, k), "Yes, it matches") => {
                self.notice = w.answer_addr(l, k, true);
                self.forward(w);
            }
            (SeedScreen::Addr(l, k), "No, it is different") => {
                self.notice = w.answer_addr(l, k, false);
                self.forward(w);
            }
            (_, "Done" | "My device now holds my seed" | "Skip") => {
                if let SeedScreen::Reg(_, k) = screen {
                    w.clear_address_line(k);
                }
                self.forward(w);
            }
            _ => {}
        }
        None
    }
}
