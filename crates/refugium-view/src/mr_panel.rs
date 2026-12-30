//! Showing what an mr call printed (UI spec §4.1.1 "Calling convention",
//! "Showing an `Outcome`", "Where mr names a flag"; plan lane D23, D23-1).
//!
//! Every `api` call's result is shown the same way: the screen's own result
//! (its success state, or [`Shown`]'s refusal or usage state), then the
//! panel "What mr printed" ([`Panel`]), then the legend lines for the flags
//! the panel names ([`Panel::legend`]). Nothing mr printed is reworded,
//! merged or dropped. The panel holds no secret this round: no request
//! carries a seed.

use mr_codec::api::{Outcome, ScriptedIo};

/// §4.1.1: the panel's title.
pub const TITLE: &str = refugium_words::variants::WHAT_MR_PRINTED;

/// §4.1.1 "Calling convention": shown while a call runs (it has no Cancel).
pub const WORKING: &str = refugium_words::variants::MR_IS_WORKING_THIS_CAN_TAKE;

/// §4.1.1 codes 1 to 63 (a refusal): why "Continue" stays disabled.
pub const REFUSED_REASON: &str = refugium_words::variants::MR_REFUSED_CORRECT_WHAT_ITS_TEXT;

/// §4.1.1 code 64 (usage): shown before the panel.
pub const USAGE_TEXT: &str = refugium_words::variants::REFUGIUM_WALLET_BUILT_A_REQUEST_THAT;

/// §4.1.1 code 101 (internal), and any code outside 0 to 64 (ended
/// abnormally, exit-code spec R12): shown before the panel.
pub const INTERNAL_TEXT: &str = refugium_words::variants::INTERNAL_TEXT;

/// §4.1.1 "Copy all": the panel's button.
pub const COPY_ALL: &str = refugium_words::variants::COPY_ALL_2;

/// D24-E33 (19): mr's characters that IBM Plex Mono maps only under another
/// code point, each with that code point: "Δ" (U+0394) is drawn as U+2206,
/// Plex Mono's same glyph.
pub const MONO_SUBSTITUTES: [(char, char); 1] = [('\u{0394}', '\u{2206}')];

/// `text` as a Plex Mono display of mr's text shows (and copies) it: each
/// character that is a `MONO_SUBSTITUTES` first replaced by its second, every
/// other character kept.
pub fn for_mono(text: &str) -> String {
    text.chars()
        .map(|c| {
            MONO_SUBSTITUTES
                .iter()
                .find(|(from, _)| *from == c)
                .map_or(c, |(_, to)| *to)
        })
        .collect()
}

/// mr's warning prefix (`warning: `): such a line gets the amber icon.
pub const WARNING_PREFIX: &str = "warning: ";

/// mr's failure prefix (`mr: `, API spec §3.2): such a line is also shown in
/// amber at the top of the panel.
pub const FAILURE_PREFIX: &str = "mr: ";

/// How a panel line is marked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// Shown as printed.
    Plain,
    /// Begins `warning: `: the amber icon.
    Warning,
    /// Begins `mr: `: shown in its place and, in amber, at the panel's top.
    Failure,
}

impl Mark {
    fn of(line: &str) -> Mark {
        if line.starts_with(FAILURE_PREFIX) {
            Mark::Failure
        } else if line.starts_with(WARNING_PREFIX) {
            Mark::Warning
        } else {
            Mark::Plain
        }
    }
}

/// One line of the panel, verbatim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelLine {
    /// The line as mr printed it, without its line end.
    pub text: String,
    /// Its mark.
    pub mark: Mark,
}

/// The panel "What mr printed": one line per line of `outcome.stdout()`,
/// then of `io.stderr()`, then of `outcome.stderr()`, in that order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Panel {
    lines: Vec<PanelLine>,
}

impl Panel {
    /// The panel of a call's three texts: the outcome's stdout, the `Io`'s
    /// stderr and the outcome's stderr.
    pub fn new(stdout: &str, io_stderr: &str, outcome_stderr: &str) -> Panel {
        let lines = [stdout, io_stderr, outcome_stderr]
            .into_iter()
            .flat_map(str::lines)
            .map(|l| PanelLine {
                text: l.to_owned(),
                mark: Mark::of(l),
            })
            .collect();
        Panel { lines }
    }

    /// The panel of a finished call.
    pub fn of<T>(outcome: &Outcome<T>, io: &ScriptedIo) -> Panel {
        Panel::new(&outcome.stdout(), io.stderr(), &outcome.stderr())
    }

    /// The panel without the lines that begin with `lead`.
    pub(crate) fn without(mut self, lead: &str) -> Panel {
        self.lines.retain(|l| !l.text.starts_with(lead));
        self
    }

    /// Every line, in order.
    pub fn lines(&self) -> &[PanelLine] {
        &self.lines
    }

    /// The failure lines (`mr: `), in order: shown in amber at the top of
    /// the panel as well as in their place.
    pub fn top(&self) -> Vec<&str> {
        self.lines
            .iter()
            .filter(|l| l.mark == Mark::Failure)
            .map(|l| l.text.as_str())
            .collect()
    }

    /// What "Copy all" copies: the lines joined by line breaks.
    pub fn copy_all(&self) -> String {
        self.lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The legend lines for the flags this panel's text names, in the fixed
    /// list's order (§4.1.1 "Where mr names a flag").
    pub fn legend(&self, context: LegendContext) -> Vec<&'static str> {
        legend(&self.copy_all(), context)
    }
}

/// Which screen a legend is shown on: lines read differently on Create's
/// steps 3 and 4 (§4.1.1 "Create's legend lines" [D24-E29]; PROVISIONAL
/// P-20), on create's Minted state (§4.1.1) and on Restore's screens
/// (§12.1 "What each field accepts").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegendContext {
    /// Every other screen: §4.1.1's fixed list.
    Default,
    /// Create's steps 3 and 4 before Minted: step 3's path call, a refused
    /// or usage Mint, "This Mint was refused" (§4.1.1 "Create's legend lines"
    /// [D24-E29]).
    Create,
    /// Create step 4's Minted state: the `--seeds` line is the holders'
    /// own check.
    Minted,
    /// Restore's screens: the `--keys` and `--seeds` lines name Plates.
    Restore,
}

/// The flags of §4.1.1's fixed list, in its order.
pub const LEGEND_FLAGS: [&str; 6] = [
    "--keys",
    "--seat-check",
    "--digest",
    "--set-id",
    "--seeds",
    "mr repair",
];

/// §4.1.1 (and §12.1 for Restore) legend line for `flag` on `context`.
fn legend_line(flag: &str, context: LegendContext) -> Option<&'static str> {
    Some(match (flag, context) {
        ("--keys", LegendContext::Restore) => refugium_words::variants::KEYS_IS_THE_FIELD_KEY_PLATE,
        ("--keys", LegendContext::Create) => refugium_words::variants::KEYS_IS_THE_KEY_RECORD_FIELD,
        ("--keys", LegendContext::Minted) => refugium_words::variants::KEYS_IN_THE_KIT_NOTES_THE,
        ("--keys", LegendContext::Default) => {
            refugium_words::variants::KEYS_IS_THE_FIELD_PLATES_AND
        }
        ("--seat-check", LegendContext::Create) => {
            refugium_words::variants::SEAT_CHECK_CREATE_DOES_NOT_ASK
        }
        ("--seat-check", LegendContext::Minted) => {
            refugium_words::variants::SEAT_CHECK_IN_THE_KIT_NOTES
        }
        ("--seat-check", _) => refugium_words::variants::SEAT_CHECK_IS_THE_FIELD_SEAT,
        ("--digest", LegendContext::Create) => {
            refugium_words::variants::DIGEST_CREATE_DOES_NOT_ASK_FOR
        }
        ("--digest", LegendContext::Minted) => {
            refugium_words::variants::DIGEST_IN_THE_KIT_NOTES_THIS
        }
        ("--digest", _) => refugium_words::variants::DIGEST_IS_THE_FIELD_REFUGIUM_DIGEST,
        ("--set-id", LegendContext::Minted) => refugium_words::variants::SET_ID_IN_THE_KIT_NOTES,
        ("--set-id", _) => refugium_words::variants::SET_ID_THIS_VERSION_DOES_NOT,
        ("--seeds", LegendContext::Minted) => refugium_words::variants::SEEDS_IN_THE_KIT_NOTES_A,
        ("--seeds", LegendContext::Restore) => {
            refugium_words::variants::SEEDS_REFUGIUM_WALLET_NEVER_TAKES_A
        }
        ("--seeds", LegendContext::Default | LegendContext::Create) => {
            refugium_words::variants::SEEDS_REFUGIUM_WALLET_NEVER_TAKES_A_2
        }
        ("mr repair", _) => refugium_words::variants::MR_REPAIR_NOT_PART_OF_THIS,
        _ => return None,
    })
}

/// The legend lines for the flags `text` contains, in the fixed list's
/// order, each once.
pub fn legend(text: &str, context: LegendContext) -> Vec<&'static str> {
    LEGEND_FLAGS
        .iter()
        .filter(|f| text.contains(*f))
        .filter_map(|f| legend_line(f, context))
        .collect()
}

/// A call's state by its exit code (§4.1.1; the constellation exit-code spec
/// §3 and R12: codes 1 to 63 are sums of bits, decoded, never keyed on as
/// whole numbers).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallState {
    /// Code 0: the call's own success state (each screen names it).
    Success,
    /// Codes 1 to 63 (any sum of a check said no, an input is invalid,
    /// refused, a file or helper failed): the call's refusal state.
    Refused,
    /// Code 64: the usage state (Refugium Wallet built a bad request).
    Usage,
    /// Code 101, and any other code (ended abnormally): the internal state.
    Internal,
}

impl CallState {
    /// The state of `code`.
    pub fn of_code(code: u8) -> CallState {
        use mr_codec::app::exit_codes::{OK, USAGE};
        match code {
            OK => CallState::Success,
            1..=63 => CallState::Refused,
            USAGE => CallState::Usage,
            // 101, and anything else: an `api` call returns a `u8` and has no prompt, so
            // 130 ("stopped", R12) and a signal cannot reach here; shown as internal.
            _ => CallState::Internal,
        }
    }
}

/// A finished call as a screen shows it: its state, the lines shown before
/// the panel, the panel, and whether the screen's "Continue" may be enabled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    state: CallState,
    lead: Vec<String>,
    panel: Panel,
}

impl Shown {
    /// A finished call.
    pub fn of<T>(outcome: &Outcome<T>, io: &ScriptedIo) -> Shown {
        Shown::new(outcome.code(), Panel::of(outcome, io))
    }

    /// A call that ended with `code` and printed `panel`.
    pub fn new(code: u8, panel: Panel) -> Shown {
        let state = CallState::of_code(code);
        let lead = match state {
            CallState::Success => Vec::new(),
            CallState::Refused => panel.top().into_iter().map(str::to_owned).collect(),
            CallState::Usage => vec![USAGE_TEXT.to_owned()],
            CallState::Internal => vec![INTERNAL_TEXT.to_owned()],
        };
        Shown { state, lead, panel }
    }

    /// The call's state.
    pub fn state(&self) -> CallState {
        self.state
    }

    /// What is shown before the panel: nothing on success (the screen shows
    /// its own success state), the failure line(s) on a refusal, the usage
    /// or internal text otherwise.
    pub fn lead(&self) -> &[String] {
        &self.lead
    }

    /// The panel.
    pub fn panel(&self) -> &Panel {
        &self.panel
    }

    /// Whether the screen's "Continue" may be enabled by this call: only on
    /// its success state.
    pub fn continue_enabled(&self) -> bool {
        self.state == CallState::Success
    }

    /// The reason shown beside a disabled "Continue": a refusal's text.
    pub fn continue_reason(&self) -> Option<&'static str> {
        (self.state == CallState::Refused).then_some(REFUSED_REASON)
    }
}

/// A screen's inputs and its latest call: showing a call never changes what
/// the holder typed (§4.1.1 usage, code 64: "The screen's inputs stay as typed").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallScreen<I> {
    inputs: I,
    shown: Option<Shown>,
}

impl<I> CallScreen<I> {
    /// A screen with these inputs and no call yet.
    pub fn new(inputs: I) -> CallScreen<I> {
        CallScreen {
            inputs,
            shown: None,
        }
    }

    /// Show a finished call; the inputs stay.
    pub fn show(&mut self, shown: Shown) {
        self.shown = Some(shown);
    }

    /// The inputs as typed.
    pub fn inputs(&self) -> &I {
        &self.inputs
    }

    /// The latest call, if any.
    pub fn shown(&self) -> Option<&Shown> {
        self.shown.as_ref()
    }
}
