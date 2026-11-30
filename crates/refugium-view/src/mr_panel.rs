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
pub const TITLE: &str = "What mr printed";

/// §4.1.1 "Calling convention": shown while a call runs (it has no Cancel).
pub const WORKING: &str = "mr is working. This can take a minute.";

/// §4.1.1 codes 1 to 63 (a refusal): why "Continue" stays disabled.
pub const REFUSED_REASON: &str = "mr refused: correct what its text names, then try again.";

/// §4.1.1 code 64 (usage): shown before the panel.
pub const USAGE_TEXT: &str = "Refugium Wallet built a request that mr refuses as a usage error. This is a bug in Refugium Wallet; nothing was saved.";

/// §4.1.1 code 101 (internal), and any code outside 0 to 64 (ended
/// abnormally, exit-code spec R12): shown before the panel.
pub const INTERNAL_TEXT: &str = "mr stopped on an internal error. This is a bug in mr, not in what you gave it; nothing was saved.";

/// §4.1.1 "Copy all": the panel's button.
pub const COPY_ALL: &str = "Copy all";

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
        ("--keys", LegendContext::Restore) => "`--keys` is the field Key plate.",
        ("--keys", LegendContext::Create) => {
            "`--keys` is the Key record field of each seat at step 3."
        }
        ("--keys", LegendContext::Minted) => {
            "`--keys` (in the kit notes): the mk1 plates or key records each holder gives `mr` \
             at their own kit."
        }
        ("--keys", LegendContext::Default) => "`--keys` is the field Plates and key records.",
        ("--seat-check", LegendContext::Create) => "`--seat-check`: Create does not ask for it.",
        ("--seat-check", LegendContext::Minted) => {
            "`--seat-check` (in the kit notes): the seat-check values each holder's kit notes \
             give."
        }
        ("--seat-check", _) => "`--seat-check` is the field Seat checks.",
        ("--digest", LegendContext::Create) => "`--digest`: Create does not ask for it.",
        ("--digest", LegendContext::Minted) => {
            "`--digest` (in the kit notes): this Refugium's digest, shown above as Refugium digest."
        }
        ("--digest", _) => "`--digest` is the field Refugium digest.",
        ("--set-id", LegendContext::Minted) => {
            "`--set-id` (in the kit notes): this Refugium's set id, shown above as Set id."
        }
        ("--set-id", _) => "`--set-id`: this version does not ask for it.",
        ("--seeds", LegendContext::Minted) => {
            "`--seeds` (in the kit notes): a check each holder runs with `mr` on their own offline computer, typing their own seed at its seeds prompt (`--seeds -`), never on the command line. Refugium Wallet does not run it and cannot (D13). It must pass before the first deposit."
        }
        ("--seeds", LegendContext::Restore) => {
            "`--seeds`: Refugium Wallet never takes a seed on this computer (D13); give the seat's mk1 plate instead."
        }
        ("--seeds", LegendContext::Default | LegendContext::Create) => {
            "`--seeds`: Refugium Wallet never takes a seed on this computer (D13); give the seat's mk1 plate or key record instead."
        }
        ("mr repair", _) => {
            "`mr repair`: not part of this version: re-read the string from the steel and type \
             it again."
        }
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
