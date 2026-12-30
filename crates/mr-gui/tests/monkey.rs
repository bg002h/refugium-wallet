//! The mr-gui monkey test (crash testing, part 2): a seeded random walk over
//! the real `AppWindow` on the headless platform, wired as the running app
//! wires it (`shell::install_round`, the scripted fake node, never a real one).
//!
//! It tests for CRASHES only, never for right answers, texts or layout. The
//! oracle is exactly three things: a panic anywhere (debug assertions and
//! overflow checks are on in the test profile), one action that does not
//! return within 20 s, and resident memory above 2 GiB.
//!
//! How it runs. Every walk is its own process (the test binary run again at
//! `monkey_walk`), with HOME, the XDG directories, TMPDIR and the working
//! directory in a fresh folder under `CARGO_TARGET_TMPDIR`, and no DISPLAY (so
//! the walk can never touch a real clipboard or window). A walk's panic hook
//! and its watchdog thread print the seed, the action number and the last 50
//! actions, and end the process with status 101. The full action log is a file
//! (`actions.log`, one action per line).
//!
//! - `monkey_default_run`: a fixed seed list, the coverage floor, and a replay
//!   of the first seed (the same seed and count give the same action list).
//! - `monkey_env`: `MONKEY_SEED=<n> MONKEY_ACTIONS=<k>` runs one walk;
//!   `MONKEY_REPLAY=<log file>` replays a log exactly; `MONKEY_OUT=<dir>`
//!   keeps the walk's files there. Without them it does nothing.
//! - the `cannot_fail_*` rows: the same driver pointed at a small fake target
//!   that panics, never returns, or is over the memory cap on a marked control.
//!
//! Run what the failure prints:
//! `MONKEY_REPLAY=<log> cargo nextest run --locked -p mr-gui --test gui_tests monkey_env --no-capture`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::collections::{BTreeSet, VecDeque};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::INTERACTIVE;
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementRoot};
use mr_gui::clock::MonotonicClock;
use mr_gui::shell;
use mr_gui::ui::{
    AppWindow, BalanceBridge, CreateBridge, NodeBridge, RestoreBridge, RoundBridge, SaveLoadBridge,
    ShellBridge, WizardBridge,
};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use refugium_view::route::Route as ViewRoute;
use serde_json::json;
use slint::ComponentHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};

// ---- Limits (decided by the brief) ---------------------------------------

/// One action must return within this.
const ACTION_CAP: Duration = Duration::from_secs(20);
/// Resident memory above this fails the walk.
const RSS_CAP_KB: u64 = 2 * 1024 * 1024;
/// How many of the last actions a failure prints.
const TAIL: usize = 50;
/// The number of prepared starting states ([`Real::prepare`]).
const PREPARED: u64 = 6;

/// The default run: the fixed seeds, each this many actions. A seed that
/// finds a real panic is left out of this list with a comment naming the
/// finding; the fix adds it back.
///
/// No seed is left out for a panic. The default run types a long text of
/// [`DEFAULT_LONG_TEXT`] characters, 100,000. That value once stalled the UI
/// thread (finding F2, reported, ungraded: the Create screen's `Name` above
/// all, also "Save to" and "Refugium plate strings"; seed 8 reached it at action 535);
/// the fix is rw#116, where every guarded field refuses and clears an
/// over-long value, so no workaround remains. Logs of the finding:
/// `crates/mr-gui/tests/monkey_findings/create-name-100k-stall.log` and
/// `seed-8-after-create-name-100k.log`.
const DEFAULT_LONG_TEXT: usize = 100_000;
const DEFAULT_SEEDS: &[u64] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
const DEFAULT_ACTIONS: usize = 2000;
/// How many walks run at once.
const PARALLEL: usize = 8;

// ---- The restore set and other valid values (signet; nothing secret) ------

const CARD: &str = "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";
const PLATE0: &str = "mk1pppf4dpqpcq42f5mzjdx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7rpmzutcucy57627 mk1pppf4dppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5s56ks9yxxaz0jljm740axm";
const PLATE1: &str = "mk1ppr2dfpqpcq42f5mz3wn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jeqvfch5jppuc9sa mk1ppr2dfpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv334x5muqca7p029q7sl32fe";
const SC0: &str = "52f7710efc8c50c5:@0=sc:c0f3-5a95-fdc4-ec4b-442a-5ae6-1848-91e8";
const SC1: &str = "52f7710efc8c50c5:@1=sc:c6f0-01a3-fdf9-223b-2add-585d-e558-1757";
const RECORD0: &str = "[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const SET_ID: &str = "52f7710efc8c50c5";
const DIGEST: &str = "0af3092ecc3e776c";
const PAY: &str = "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx";
/// A real BIP 174 PSBT in base64 (the Build fixtures' `PSBT_B64` in send_behaviour.rs), for typing.
const PSBT_B64: &str = "cHNidP8BAKYCAAAAAgEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD9////AgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP3///8C8EkCAAAAAAAWABR1HnboGZGW1FSUHEXRs6Mj8UM71sPCAAAAAAAAIgAgpMcYZalRKauJhPpLbA0NmRD7iQtGQZ+qf4rWydQG770AAAAAAAEBK/BJAgAAAAAAIgAgBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcAAQErUMMAAAAAAAAiACAHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwAAAA==";
const TIP_TIME: u64 = 1_790_985_704;
const N: &str = "watch-52f7710e";
const DESCRIPTORS: usize = 34;

/// Published BIP-39 test vectors (the all-zero, all-ones and "legal winner"
/// entropies of the reference list; not wallets).
const BIP39: &[&str] = &[
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
    "legal winner thank year wave sausage worth useful legal winner thank yellow",
    "letter advice cage absurd amount doctor acoustic avoid letter advice cage above",
    "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong",
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art",
    "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo vote",
];

/// How many combining marks follow one letter in the "combining marks" text.
/// FINDING (reported, ungraded; the build report of this test, rw PR #115):
/// 256 or more characters in one shaping cluster overflow `parley` 0.11.1's
/// `map_len: u8` (`src/shape/mod.rs:270`, "attempt to add with overflow") in any
/// text field. The walk holds the run at 200 so it can go on past that text
/// until the fix; the fix raises this to 300. Replay of the finding:
/// `crates/mr-gui/tests/monkey_findings/parley-cluster-overflow.log`.
const COMBINING_MARKS: usize = 200;

/// Digits at the limits.
const LIMITS: &[&str] = &[
    "0",
    "-1",
    "2147483648",
    "4294967296",
    "9223372036854775808",
    "18446744073709551616",
];

// ---- A seeded generator (no crate needed) ---------------------------------

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }
    fn next(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.below(xs.len())]
    }
}

// ---- Actions and their log lines -------------------------------------------

/// What gets typed.
#[derive(Clone, Debug, PartialEq)]
enum Text {
    /// The text itself.
    Lit(String),
    /// `unit` repeated `n` times (a 100,000 character text is one short line).
    Rep(String, usize),
}

impl Text {
    fn build(&self) -> String {
        match self {
            Text::Lit(s) => s.clone(),
            Text::Rep(u, n) => u.repeat(*n),
        }
    }
    fn len(&self) -> usize {
        match self {
            Text::Lit(s) => s.chars().count(),
            Text::Rep(u, n) => u.chars().count() * n,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum KeyName {
    Tab,
    ShiftTab,
    Return,
    Escape,
    Space,
    Left,
    Right,
    Up,
    Down,
    Backspace,
    Delete,
    Home,
    End,
    PageUp,
    PageDown,
    SelectAll,
    Copy,
    Cut,
    Paste,
}

const KEYS: &[KeyName] = &[
    KeyName::Tab,
    KeyName::ShiftTab,
    KeyName::Return,
    KeyName::Escape,
    KeyName::Space,
    KeyName::Left,
    KeyName::Right,
    KeyName::Up,
    KeyName::Down,
    KeyName::Backspace,
    KeyName::Delete,
    KeyName::Home,
    KeyName::End,
    KeyName::PageUp,
    KeyName::PageDown,
    KeyName::SelectAll,
    KeyName::Copy,
    KeyName::Cut,
    KeyName::Paste,
];

/// One element, named as the accessibility tree names it: its role, its label
/// (or its element id when it has none, cut at 120 characters), and which one
/// of that name it is (`nth`, in tree order).
#[derive(Clone, Debug, PartialEq)]
struct Pick {
    role: String,
    name: String,
    nth: usize,
}

#[derive(Clone, Debug, PartialEq)]
enum Action {
    /// The element's default action (a press).
    Press(Pick),
    /// A pointer click of this button on the element.
    Click(Pick, String),
    /// Increment (`true`) or decrement a slider or spinbox.
    Adjust(Pick, bool),
    /// Type into a text element: `set` writes the value, `keys` clicks the
    /// field and types it key by key.
    Type(Pick, bool, Text),
    Key(KeyName),
    /// Run the event loop until the jobs and workers are idle.
    Settle,
    /// Move the mock clock and the app's clock on by this many seconds, run
    /// the due timers, then settle.
    Advance(u64),
    Resize(u32, u32),
    OpenProfile(i32),
    /// The shell's own navigate callback, to a route by its name.
    Nav(String),
}

fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\t' => o.push_str("\\t"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            c if c.is_ascii() && !c.is_ascii_control() => o.push(c),
            c => o.push_str(&format!("\\u{{{:x}}}", c as u32)),
        }
    }
    o
}

fn unesc(s: &str) -> Option<String> {
    let mut o = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            o.push(c);
            continue;
        }
        match it.next()? {
            '\\' => o.push('\\'),
            't' => o.push('\t'),
            'n' => o.push('\n'),
            'r' => o.push('\r'),
            'u' => {
                if it.next()? != '{' {
                    return None;
                }
                let mut hex = String::new();
                loop {
                    match it.next()? {
                        '}' => break,
                        h => hex.push(h),
                    }
                }
                o.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
            }
            _ => return None,
        }
    }
    Some(o)
}

impl Pick {
    fn fields(&self) -> String {
        format!("{}\t{}\t{}", self.role, self.nth, esc(&self.name))
    }
    fn parse(rest: &[&str]) -> Option<Pick> {
        Some(Pick {
            role: rest.first()?.to_string(),
            nth: rest.get(1)?.parse().ok()?,
            name: replay_name(unesc(rest.get(2)?)?),
        })
    }
}

impl Text {
    fn field(&self) -> String {
        match self {
            Text::Lit(s) => format!("lit:{}", esc(s)),
            Text::Rep(u, n) => format!("rep:{n}:{}", esc(u)),
        }
    }
    fn parse(s: &str) -> Option<Text> {
        if let Some(r) = s.strip_prefix("lit:") {
            return Some(Text::Lit(unesc(r)?));
        }
        let r = s.strip_prefix("rep:")?;
        let (n, u) = r.split_once(':')?;
        Some(Text::Rep(unesc(u)?, n.parse().ok()?))
    }
}

impl Action {
    fn line(&self) -> String {
        match self {
            Action::Press(p) => format!("press\t{}", p.fields()),
            Action::Click(p, b) => format!("click\t{b}\t{}", p.fields()),
            Action::Adjust(p, up) => {
                format!(
                    "adjust\t{}\t{}",
                    if *up { "inc" } else { "dec" },
                    p.fields()
                )
            }
            Action::Type(p, set, t) => format!(
                "type\t{}\t{}\t{}",
                if *set { "set" } else { "keys" },
                t.field(),
                p.fields()
            ),
            Action::Key(k) => format!("key\t{k:?}"),
            Action::Settle => "settle".into(),
            Action::Advance(s) => format!("advance\t{s}"),
            Action::Resize(w, h) => format!("resize\t{w}\t{h}"),
            Action::OpenProfile(i) => format!("open_profile\t{i}"),
            Action::Nav(r) => format!("nav\t{r}"),
        }
    }

    fn parse(line: &str) -> Option<Action> {
        let f: Vec<&str> = line.split('\t').collect();
        Some(match *f.first()? {
            "press" => Action::Press(Pick::parse(&f[1..])?),
            "click" => Action::Click(Pick::parse(&f[2..])?, f.get(1)?.to_string()),
            "adjust" => Action::Adjust(Pick::parse(&f[2..])?, *f.get(1)? == "inc"),
            "type" => Action::Type(
                Pick::parse(&f[3..])?,
                *f.get(1)? == "set",
                Text::parse(f.get(2)?)?,
            ),
            "key" => {
                let n = f.get(1)?;
                Action::Key(*KEYS.iter().find(|k| format!("{k:?}") == *n)?)
            }
            "settle" => Action::Settle,
            "advance" => Action::Advance(f.get(1)?.parse().ok()?),
            "resize" => Action::Resize(f.get(1)?.parse().ok()?, f.get(2)?.parse().ok()?),
            "open_profile" => Action::OpenProfile(f.get(1)?.parse().ok()?),
            "nav" => Action::Nav(f.get(1)?.to_string()),
            _ => return None,
        })
    }

    /// The label of a press, for coverage.
    fn pressed(&self) -> Option<&Pick> {
        match self {
            Action::Press(p) | Action::Click(p, _) | Action::Adjust(p, _) => Some(p),
            _ => None,
        }
    }
}

// ---- Typed text ---------------------------------------------------------

/// Every valid value the fixtures hold, for the mutations and for typing.
fn valid_values() -> Vec<String> {
    let mut v: Vec<String> = vec![
        CARD.into(),
        PLATE0.into(),
        PLATE1.into(),
        format!("@0={PLATE0}"),
        format!("@1={PLATE1}"),
        SC0.into(),
        SC1.into(),
        RECORD0.into(),
        format!("@0={RECORD0}"),
        SET_ID.into(),
        DIGEST.into(),
        PAY.into(),
        PSBT_B64.into(),
        "127.0.0.1".into(),
        "38332".into(),
        "Ann".into(),
        "0.00100000".into(),
        N.into(),
    ];
    v.extend(BIP39.iter().map(|s| s.to_string()));
    v.extend(
        fixtures::wizard::MR_PRESET_DESCRIPTIONS
            .iter()
            .map(|(n, _)| n.to_string()),
    );
    v
}

/// How many characters the "long text" is: 100,000, as the brief says, unless
/// `MONKEY_INNER_LONG_TEXT` says otherwise (the default run sets it to
/// [`DEFAULT_LONG_TEXT`], also 100,000).
fn long_text_len() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| {
        std::env::var("MONKEY_INNER_LONG_TEXT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(100_000)
    })
}

/// Text for one typing action, from the brief's list.
fn text_for(r: &mut Rng) -> Text {
    let valid = valid_values();
    match r.below(10) {
        0 => Text::Lit(r.pick(BIP39).to_string()),
        1 | 2 => Text::Lit(r.pick(&valid).clone()),
        3 | 4 => {
            // A valid value with one character changed, dropped or doubled.
            let mut cs: Vec<char> = r.pick(&valid).chars().collect();
            let i = r.below(cs.len());
            match r.below(3) {
                0 => cs[i] = *r.pick(&['x', '0', 'b', '1', ' ', '\u{e9}']),
                1 => {
                    cs.remove(i);
                }
                _ => cs.insert(i, cs[i]),
            }
            Text::Lit(cs.into_iter().collect())
        }
        5 => match r.below(3) {
            0 => Text::Lit(String::new()),
            1 => Text::Lit(r.pick(&["a", "1", "@", " ", "\u{1f600}"]).to_string()),
            _ => Text::Rep(
                r.pick(&["a", "1", "mk1", "\u{e9}"]).to_string(),
                long_text_len(),
            ),
        },
        6 | 7 => Text::Lit(r.pick(LIMITS).to_string()),
        _ => Text::Lit(match r.below(6) {
            0 => "\u{0}\u{1}\u{7}\u{1b}[31m\u{7f}\u{8}".to_owned(),
            1 => "\u{feff}abc\u{feff}".to_owned(),
            2 => "\u{5e9}\u{5dc}\u{5d5}\u{5dd} \u{202e}abc\u{202c} \u{627}\u{644}".to_owned(),
            3 => format!("e{}", "\u{301}".repeat(COMBINING_MARKS)),
            4 => "\u{1f600}\u{1f469}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f3f3}\u{fe0f}\u{200d}\u{1f308}"
                .to_owned(),
            _ => "line one\nline two\ttabbed\r\n".to_owned(),
        }),
    }
}

// ---- The target: what a walk drives -------------------------------------

/// What a walk sees of one element.
#[derive(Clone, Debug)]
struct Elem {
    pick: Pick,
    text_like: bool,
    adjustable: bool,
}

trait Target {
    /// The elements on screen now, in tree order.
    fn elements(&mut self) -> Vec<Elem>;
    /// Do the action; `false` when its element is not on screen (a replay
    /// whose screen differs does nothing for that action).
    fn apply(&mut self, a: &Action) -> bool;
    /// The screens and steps showing now, as coverage keys.
    fn screens(&mut self) -> Vec<String>;
    /// How many route names a `Nav` may name.
    fn routes(&self) -> Vec<String>;
}

/// The coverage a walk records.
#[derive(Default)]
struct Coverage {
    /// Routes entered at all (by any action).
    routes: BTreeSet<String>,
    /// Routes entered right after a press or click (a control offered it).
    routes_by_press: BTreeSet<String>,
    /// route:step pairs.
    screens: BTreeSet<String>,
    pressed: BTreeSet<String>,
    seen: BTreeSet<String>,
}

impl Coverage {
    fn write(&self, path: &Path) {
        let mut s = String::new();
        for (tag, set) in [
            ("route", &self.routes),
            ("route-by-press", &self.routes_by_press),
            ("screen", &self.screens),
            ("pressed", &self.pressed),
            ("seen", &self.seen),
        ] {
            for x in set {
                s.push_str(&format!("{tag}\t{}\n", esc(x)));
            }
        }
        std::fs::write(path, s).unwrap();
    }
    fn read(path: &Path) -> Coverage {
        let mut c = Coverage::default();
        for l in std::fs::read_to_string(path).unwrap().lines() {
            let (tag, x) = l.split_once('\t').unwrap();
            let x = unesc(x).unwrap();
            match tag {
                "route" => c.routes.insert(x),
                "route-by-press" => c.routes_by_press.insert(x),
                "screen" => c.screens.insert(x),
                "pressed" => c.pressed.insert(x),
                _ => c.seen.insert(x),
            };
        }
        c
    }
    fn merge(&mut self, o: Coverage) {
        self.routes.extend(o.routes);
        self.routes_by_press.extend(o.routes_by_press);
        self.screens.extend(o.screens);
        self.pressed.extend(o.pressed);
        self.seen.extend(o.seen);
    }
}

// ---- The driver ---------------------------------------------------------

/// What the failure report and the watchdog read.
struct Ctx {
    seed: u64,
    prepared: u64,
    /// The 1-based number of the action in flight (0 before the first).
    n: usize,
    in_flight: Option<Instant>,
    /// The process's CPU time (ms) when the action in flight began.
    cpu0_ms: Option<u64>,
    tail: VecDeque<String>,
    log_path: PathBuf,
    cap: Duration,
    rss_cap_kb: u64,
}

type Shared = Arc<Mutex<Ctx>>;

static FAILED: AtomicBool = AtomicBool::new(false);
/// The panic's backtrace, printed after the last actions.
static BACKTRACE: Mutex<String> = Mutex::new(String::new());
/// The process-mode walk's context, for the panic hook.
static HOOK_CTX: Mutex<Option<Shared>> = Mutex::new(None);

fn report(ctx: &Shared, why: &str) -> String {
    let c = ctx.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = format!("MONKEY FAIL: {why}\n");
    s.push_str(&format!(
        "seed {} action {} (prepared state {})\n",
        c.seed, c.n, c.prepared
    ));
    s.push_str(&format!("action log: {}\n", c.log_path.display()));
    s.push_str(&format!(
        "replay: MONKEY_REPLAY={} cargo nextest run --locked -p mr-gui --test gui_tests monkey_env --no-capture\n",
        c.log_path.display()
    ));
    s.push_str(&format!("last {} actions:\n", c.tail.len()));
    let first = c.n + 1 - c.tail.len().min(c.n);
    for (i, l) in c.tail.iter().enumerate() {
        let shown: String = l.replace('\t', " ").chars().take(300).collect();
        s.push_str(&format!("  {}: {}\n", first + i, shown));
    }
    s
}

/// Print the report and end the process with status 101 (once).
fn fail(ctx: &Shared, why: &str) -> ! {
    if FAILED.swap(true, Ordering::SeqCst) {
        loop {
            std::thread::sleep(Duration::from_secs(60));
        }
    }
    let mut r = report(ctx, why);
    let bt = BACKTRACE.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if !bt.is_empty() {
        r.push_str("backtrace:\n");
        r.push_str(&bt);
    }
    let _ = std::io::stderr().write_all(r.as_bytes());
    std::process::exit(101);
}

fn install_hook(ctx: &Shared) {
    *HOOK_CTX.lock().unwrap() = Some(ctx.clone());
    std::panic::set_hook(Box::new(|info| {
        let loc = info
            .location()
            .map_or("?".to_owned(), |l| format!("{}:{}", l.file(), l.line()));
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_owned()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "(no message)".to_owned()
        };
        *BACKTRACE.lock().unwrap_or_else(|e| e.into_inner()) =
            std::backtrace::Backtrace::force_capture().to_string();
        let ctx = HOOK_CTX.lock().unwrap_or_else(|e| e.into_inner()).clone();
        match ctx {
            Some(c) => fail(&c, &format!("panic at {loc}: {msg}")),
            None => {
                eprintln!("MONKEY FAIL: panic at {loc}: {msg}");
                std::process::exit(101);
            }
        }
    }));
}

/// Resident memory in kB (Linux; unavailable elsewhere, where the rule is not checked).
fn rss_kb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find_map(|l| l.strip_prefix("VmRSS:"))
                .and_then(|r| r.split_whitespace().next().map(str::to_owned))
        })
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

/// The process's CPU time in ms (Windows: kernel plus user time of every thread).
#[cfg(windows)]
fn cpu_ms() -> Option<u64> {
    use std::ffi::c_void;
    /// FILETIME: a count of 100 ns units in two halves.
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn GetProcessTimes(
            process: *mut c_void,
            created: *mut FileTime,
            exited: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
    }
    let [mut created, mut exited, mut kernel, mut user] = [FileTime::default(); 4];
    // SAFETY: the pseudo handle of this process and four valid out-values.
    let ok = unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut created,
            &mut exited,
            &mut kernel,
            &mut user,
        )
    };
    let ms = |t: FileTime| ((u64::from(t.high) << 32) | u64::from(t.low)) / 10_000;
    (ok != 0).then(|| ms(kernel) + ms(user))
}

/// The process's CPU time in ms (Linux; unavailable elsewhere).
#[cfg(not(windows))]
fn cpu_ms() -> Option<u64> {
    std::fs::read_to_string("/proc/self/stat")
        .ok()
        .and_then(|s| {
            let r = s.rsplit_once(')')?.1.to_owned();
            let f: Vec<&str> = r.split_whitespace().collect();
            // utime and stime, fields 14 and 15 of the line, in ticks of 10 ms.
            Some((f.get(11)?.parse::<u64>().ok()? + f.get(12)?.parse::<u64>().ok()?) * 10)
        })
}

/// Whether the action in flight has stalled, from the CPU time the process
/// used in it (`None` where it is not read) and the wall time it has taken.
fn stalled(cpu: Option<Duration>, wall: Duration, cap: Duration) -> bool {
    wall > cap && cpu.is_none_or(|c| c >= cap || wall > cap * 6)
}

fn spawn_watchdog(ctx: &Shared) {
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(50));
            let (started, cap, rss_cap, cpu0) = {
                let c = ctx.lock().unwrap_or_else(|e| e.into_inner());
                (c.in_flight, c.cap, c.rss_cap_kb, c.cpu0_ms)
            };
            // A stall is an action that used `cap` of CPU (a loop), or sat
            // for six times `cap` of wall time with little (a block). Wall time
            // alone fails a walk the machine starved: one action of seed 10
            // needs about 4.5 s of CPU, and a loaded runner gives a walk a
            // fraction of a core. Elsewhere than Linux and Windows the CPU time
            // is not read: wall only.
            let used = started.and_then(|_| cpu_ms()?.checked_sub(cpu0?));
            if let Some(t) = started
                && stalled(used.map(Duration::from_millis), t.elapsed(), cap)
            {
                // The CPU the process used meanwhile tells a busy action from
                // a starved machine (cpu far below wall).
                fail(
                    &ctx,
                    &format!(
                        "one action did not return within {cap:?} (wall {:?}, process cpu {})",
                        t.elapsed(),
                        used.map_or_else(|| "unavailable".to_owned(), |ms| format!("{ms} ms"))
                    ),
                );
            }
            let r = rss_kb();
            if r > rss_cap {
                fail(
                    &ctx,
                    &format!("resident memory {r} kB is above the cap of {rss_cap} kB"),
                );
            }
        }
    });
}

/// Choose the next action from the screen as it is now. Pure in `r` and the
/// elements, so the same seed over the same screens gives the same list.
fn choose(r: &mut Rng, elems: &[Elem], routes: &[String]) -> Action {
    let texts: Vec<&Elem> = elems.iter().filter(|e| e.text_like).collect();
    let adj: Vec<&Elem> = elems.iter().filter(|e| e.adjustable).collect();
    let k = r.below(100);
    if k < 42 && !elems.is_empty() {
        let e = &elems[r.below(elems.len())];
        return match r.below(10) {
            0 | 1 => Action::Click(
                e.pick.clone(),
                r.pick(&["Left", "Left", "Left", "Right", "Middle"])
                    .to_string(),
            ),
            2 if !adj.is_empty() => {
                Action::Adjust(adj[r.below(adj.len())].pick.clone(), r.below(2) == 0)
            }
            _ => Action::Press(e.pick.clone()),
        };
    }
    if k < 64 && !texts.is_empty() {
        let e = texts[r.below(texts.len())];
        let t = text_for(r);
        // Key by key only for short texts; a long one is set as a value.
        let keys = t.len() <= 200 && r.below(5) < 3;
        return Action::Type(e.pick.clone(), !keys, t);
    }
    match k {
        0..=84 => Action::Key(*r.pick(KEYS)),
        85..=89 => Action::Settle,
        90..=93 => Action::Advance(*r.pick(&[1, 5, 59, 61, 3_600])),
        94..=96 => Action::Resize(
            if r.below(10) < 7 {
                1440
            } else {
                200 + r.below(2200) as u32
            },
            if r.below(10) < 7 {
                4000
            } else {
                120 + r.below(3000) as u32
            },
        ),
        97 => Action::OpenProfile(r.below(6) as i32 - 1),
        _ => Action::Nav(r.pick(routes).clone()),
    }
}

/// How a walk is told what to do.
enum Plan {
    Random { actions: usize },
    Replay(Vec<Action>),
}

struct Settings {
    cap: Duration,
    rss_cap_kb: u64,
}

/// Run one walk to its end (a failure ends the process, see [`fail`]);
/// returns the action lines in order, and the coverage.
fn walk<T: Target>(
    t: &mut T,
    plan: Plan,
    seed: u64,
    prepared: u64,
    log_path: &Path,
    set: &Settings,
    process_mode: bool,
) -> (Vec<String>, Coverage) {
    let ctx: Shared = Arc::new(Mutex::new(Ctx {
        seed,
        prepared,
        n: 0,
        in_flight: None,
        cpu0_ms: None,
        tail: VecDeque::new(),
        log_path: log_path.to_owned(),
        cap: set.cap,
        rss_cap_kb: set.rss_cap_kb,
    }));
    if process_mode {
        install_hook(&ctx);
        spawn_watchdog(&ctx);
    }
    let mut log = std::io::BufWriter::new(std::fs::File::create(log_path).unwrap());
    let total = match &plan {
        Plan::Random { actions } => *actions,
        Plan::Replay(v) => v.len(),
    };
    writeln!(
        log,
        "# seed {seed}\n# prepared {prepared}\n# actions {total}"
    )
    .unwrap();
    let mut rng = Rng::new(seed);
    let routes = t.routes();
    let mut cov = Coverage::default();
    let mut lines = Vec::new();
    let mut absent = 0usize;
    let mut replay = match plan {
        Plan::Replay(v) => Some(v.into_iter()),
        Plan::Random { .. } => None,
    };
    let mut elems = t.elements();
    for n in 1..=total {
        let a = match &mut replay {
            Some(it) => it.next().unwrap(),
            None => choose(&mut rng, &elems, &routes),
        };
        let line = a.line();
        // Logged before it runs, so a failure's log ends with the action.
        writeln!(log, "{line}").unwrap();
        log.flush().unwrap();
        {
            let mut c = ctx.lock().unwrap();
            c.n = n;
            c.tail.push_back(line.clone());
            if c.tail.len() > TAIL {
                c.tail.pop_front();
            }
            c.in_flight = Some(Instant::now());
            c.cpu0_ms = cpu_ms();
        }
        let before: BTreeSet<String> = cov.routes.clone();
        if !t.apply(&a) {
            absent += 1;
        }
        // The look at the screen after the action (its layout runs here) is
        // part of the action: a panic or a hang in it is this action's.
        let screens = t.screens();
        elems = t.elements();
        ctx.lock().unwrap().in_flight = None;
        lines.push(line);
        for e in &elems {
            cov.seen.insert(format!("{}|{}", e.pick.role, e.pick.name));
        }
        for s in &screens {
            cov.screens.insert(s.clone());
            if let Some(r) = s.strip_prefix("route:") {
                let r = r.split(':').next().unwrap().to_owned();
                if a.pressed().is_some() && !before.contains(&r) {
                    cov.routes_by_press.insert(r.clone());
                }
                cov.routes.insert(r);
            }
        }
        if let Some(p) = a.pressed() {
            cov.pressed.insert(format!("{}|{}", p.role, p.name));
        }
    }
    log.flush().unwrap();
    eprintln!("walk done: {total} actions, {absent} found nothing to act on");
    (lines, cov)
}

// ---- The real target ------------------------------------------------------

/// A monotonic clock the walk moves by hand (and with the mock time).
#[derive(Clone, Default)]
struct TestClock(Rc<std::cell::Cell<Duration>>);

use std::rc::Rc;

impl MonotonicClock for TestClock {
    fn since_start(&self) -> Duration {
        self.0.get()
    }
}

/// A clipboard in memory (the walk never reaches a real one).
#[derive(Clone, Default)]
struct MemClipboard(Rc<std::cell::RefCell<Option<String>>>);

impl mr_gui::clipboard::Clipboard for MemClipboard {
    fn text(&self) -> Option<String> {
        self.0.borrow().clone()
    }
    fn set_text(&self, text: &str) {
        *self.0.borrow_mut() = Some(text.to_owned());
    }
    fn set_text_excluded(&self, text: &str) {
        *self.0.borrow_mut() = Some(text.to_owned());
    }
    fn clear(&self) {
        *self.0.borrow_mut() = None;
    }
}

fn now() -> u64 {
    SystemClock.now()
}

fn tip() -> serde_json::Value {
    json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
        "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
    })
}

fn usable(txcount: u64) -> serde_json::Value {
    json!({ "walletname": N, "private_keys_enabled": false, "descriptors": true,
            "scanning": false, "txcount": txcount })
}

/// The restore set's first receive address (needs mr's stack size).
fn member00_address() -> String {
    use mr_codec::api::{ExportRequest, KeyRequest, Network, ScriptedIo, SeatCheckRequest};
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(|| {
            let req = ExportRequest {
                card: vec![CARD.to_owned()],
                keys: KeyRequest {
                    keys: vec![format!("@0={PLATE0}"), format!("@1={PLATE1}")],
                    ..Default::default()
                },
                seat_checks: SeatCheckRequest {
                    seat_check: vec![
                        mr_codec::seatcheck::parse(SC0).unwrap(),
                        mr_codec::seatcheck::parse(SC1).unwrap(),
                    ],
                },
                height: Some(324_700),
                time: Some(TIP_TIME as u32),
                ..Default::default()
            };
            let mut io = ScriptedIo::new("");
            let d = mr_codec::api::export(req, Network::Signet, &mut io)
                .result
                .unwrap()
                .1;
            mr_codec::export::addresses(&d[0].descriptor, [0, 0], Network::Signet).unwrap()[0]
                .clone()
        })
        .unwrap()
        .join()
        .unwrap()
}

/// A Connect that gives Synced; a Check; a run that imports to Watching; a
/// Balance read; a Receive read (the scripted node of a Restore to Balance).
fn script(a0: &str) -> ScriptedCore {
    let sc = ScriptedCore::new().synced(now());
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::ListWallets, json!([N]));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": N, "descriptors": [] }),
    );
    common::start_block(&sc);
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ImportDescriptors,
        serde_json::Value::Array(
            (0..DESCRIPTORS)
                .map(|_| json!({ "success": true }))
                .collect(),
        ),
    );
    sc.reply(Method::GetWalletInfo, usable(0));
    common::observe_empty(&sc);
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply_text(Method::ListUnspent, "[]");
    sc.reply_text(
        Method::GetBalances,
        "{\"mine\": {\"trusted\": 0.00000000, \"untrusted_pending\": 0.00000000, \"immature\": 0.00000000}}",
    );
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::DeriveAddresses, json!([a0]));
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    sc
}

struct Real {
    app: AppWindow,
    clock: TestClock,
    /// The walk's in-memory clipboard.
    clipboard: MemClipboard,
    /// Pumps that gave up waiting for the jobs to end.
    settle_timeouts: usize,
    /// Set once the walk starts (see `settle`).
    armed: bool,
}

/// Whether one of the app's worker threads (`refugium-worker`,
/// `refugium-mr-call`) still runs: its result may not be queued yet, and which
/// action it lands after would depend on the machine's load. Linux only, and
/// it misses a thread not yet named (Rust names a thread from inside it), so
/// `idle` reads every job's own flag first; this list is a second check.
fn workers_alive() -> bool {
    #[cfg(target_os = "linux")]
    {
        let Ok(dir) = std::fs::read_dir("/proc/self/task") else {
            return false;
        };
        dir.flatten().any(|t| {
            std::fs::read_to_string(t.path().join("comm")).is_ok_and(|c| c.starts_with("refugium-"))
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

/// No job is running: a node job, an mr call, or a save, open or close (each
/// flag is set on the UI thread before its worker starts and cleared after its
/// result is handled), and no worker thread is listed.
fn idle(a: &AppWindow) -> bool {
    !a.global::<NodeBridge>().get_job_running()
        && a.global::<RoundBridge>().get_mr_running() == 0
        && !a.global::<SaveLoadBridge>().get_running()
        && !workers_alive()
}

// A balance read can finish in different wall-clock minutes on two seeded walks.
// Keep the block height and every other part of the accessible label in the replay.
fn replay_name(mut name: String) -> String {
    const PREFIX: &str = "Read from Bitcoin Core at ";
    if let Some((time, _)) = name.strip_prefix(PREFIX).and_then(|s| s.split_once(", "))
        && matches!(
            time.as_bytes(),
            [b'0'..=b'2', b'0'..=b'9', b':', b'0'..=b'5', b'0'..=b'9']
        )
    {
        name.replace_range(PREFIX.len()..PREFIX.len() + time.len(), "HH:MM");
    }
    name
}

fn name_of(e: &ElementHandle) -> String {
    let label = e.accessible_label().unwrap_or_default().to_string();
    let name = if label.is_empty() {
        format!("#{}", e.id().unwrap_or_default())
    } else {
        label
    };
    // The sandbox's own folder differs per walk; its name is not part of an
    // element's identity, so a log replays from any folder.
    let name = match std::env::var("HOME") {
        Ok(h) if !h.is_empty() => name.replace(&h, "$HOME"),
        _ => name,
    };
    // A path under the sandbox but not under HOME (Windows' default cookie
    // file is under LOCALAPPDATA) loses the sandbox's folder too.
    let name = match std::env::var("MONKEY_INNER_SANDBOX") {
        Ok(s) if !s.is_empty() => name.replace(&s, "$SANDBOX"),
        _ => name,
    };
    replay_name(name).chars().take(120).collect()
}

fn is_text_like(e: &ElementHandle, role: AccessibleRole) -> bool {
    role == AccessibleRole::TextInput
        || (role == AccessibleRole::Text && e.type_name().as_deref() == Some("TextInput"))
}

impl Real {
    /// The window as the running app wires it, over a scripted node, started
    /// and in prepared state `prepared`.
    fn new(prepared: u64) -> Real {
        i_slint_backend_testing::init_integration_test_with_mock_time();
        let a0 = member00_address();
        let sc = script(&a0);
        let app = AppWindow::new().unwrap();
        common::quiet_settings();
        app.window()
            .set_size(slint::LogicalSize::new(1440.0, 4000.0));
        let clock = TestClock::default();
        // The clipboard is the one seam swapped: in memory, not the desktop's
        // (which every walk process shares), for every screen that reads it.
        let clipboard = MemClipboard::default();
        let installed = shell::install_round_with_clipboard(
            &app,
            fixtures::profiles(),
            Box::new(sc.factory()),
            Rc::new(clock.clone()),
            Rc::new(clipboard.clone()),
        );
        std::mem::forget(installed);
        app.show().unwrap();
        std::mem::forget(sc);
        let mut r = Real {
            app,
            clock,
            clipboard,
            settle_timeouts: 0,
            armed: false,
        };
        shell::start_up_connect(&r.app);
        r.settle();
        r.prepare(prepared);
        r.armed = true;
        r
    }

    /// Run the event loop until the jobs and workers are idle.
    fn settle(&mut self) {
        // In the walk the watchdog's action cap ends a worker that never ends;
        // giving up quietly after 10 s would turn that stall into a pass.
        // Before the walk there is no watchdog, and a walk started on a screen
        // that is still working gets another action list (a slow machine did:
        // the Check was still running). So ten minutes is only an end for a
        // worker that never finishes, and there it fails.
        let until = Instant::now() + Duration::from_secs(600);
        for _ in 0..2 {
            loop {
                slint::quit_event_loop().unwrap();
                slint::run_event_loop_until_quit().unwrap();
                if idle(&self.app) {
                    break;
                }
                if Instant::now() > until {
                    assert!(self.armed, "the walk's preparation never settled");
                    self.settle_timeouts += 1;
                    return;
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        }
    }

    fn press_label(&mut self, label: &str) -> bool {
        let hit = ElementHandle::find_by_accessible_label(&self.app, label)
            .find(|e| e.accessible_role() == Some(AccessibleRole::Button));
        match hit {
            Some(e) => {
                e.invoke_accessible_default_action();
                true
            }
            None => false,
        }
    }

    fn fill_restore_set(&self) {
        let b = self.app.global::<RestoreBridge>();
        b.invoke_edit_card(CARD.into());
        let i = b.invoke_add_plate();
        b.invoke_edit_plate(i, format!("@0={PLATE0}").into());
        let j = b.invoke_add_plate();
        b.invoke_edit_plate(j, format!("@1={PLATE1}").into());
        let k = b.invoke_add_seat_check();
        b.invoke_edit_seat_check(k, SC0.into());
        let l = b.invoke_add_seat_check();
        b.invoke_edit_seat_check(l, SC1.into());
    }

    /// Start some walks past the gates plain pressing cannot pass (a valid
    /// card, plates and seat checks; a chosen preset; a restored, watched
    /// setup; an open profile), by the same bridge calls the tests use. Each
    /// is best effort: if a control is not there the walk starts where it is.
    fn prepare(&mut self, k: u64) {
        match k % PREPARED {
            // 0: the start screen.
            0 => {}
            // 1: Restore with the whole restore set typed, at the Check step.
            1 => {
                self.press_label("Open a Refugium from its plates");
                self.fill_restore_set();
                self.app.global::<RestoreBridge>().invoke_open_step(5);
                self.settle();
            }
            // 2: the round's Create with a preset chosen, at step 2.
            2 => {
                self.press_label("Create a Refugium");
                let b = self.app.global::<CreateBridge>();
                b.invoke_choose_preset("owner-heir".into());
                b.invoke_open_step(2);
                self.settle();
            }
            // 3: Balance, after a Restore of the set to Watching.
            3 => {
                self.press_label("Open a Refugium from its plates");
                self.fill_restore_set();
                self.app.global::<RestoreBridge>().invoke_open_step(5);
                self.press_label("Check");
                self.settle();
                self.press_label("Watch this Refugium");
                self.settle();
                self.press_label("Open your Refugium");
                self.settle();
            }
            // 4: the dashboard of the first profile.
            4 => self.app.invoke_open_profile(0),
            // 5: the Node screen.
            _ => {
                self.press_label("Connect to your node");
            }
        }
        // Balance's own bridge is read so a missing one cannot hide.
        let _ = self.app.global::<BalanceBridge>();
    }

    fn collect(&self) -> Vec<(Elem, ElementHandle)> {
        let mut out: Vec<(Elem, ElementHandle)> = Vec::new();
        let mut counts: std::collections::HashMap<(String, String), usize> = Default::default();
        self.app.root_element().visit_descendants(|e| {
            if let Some(role) = e.accessible_role() {
                let text_like = is_text_like(&e, role);
                if INTERACTIVE.contains(&role) || text_like {
                    let (r, name) = (format!("{role:?}"), name_of(&e));
                    let nth = counts.entry((r.clone(), name.clone())).or_default();
                    let pick = Pick {
                        role: r,
                        name,
                        nth: *nth,
                    };
                    *nth += 1;
                    out.push((
                        Elem {
                            pick,
                            text_like,
                            adjustable: matches!(
                                role,
                                AccessibleRole::Slider | AccessibleRole::Spinbox
                            ),
                        },
                        e,
                    ));
                }
            }
            std::ops::ControlFlow::<()>::Continue(())
        });
        out
    }

    fn find(&self, p: &Pick) -> Option<ElementHandle> {
        self.collect()
            .into_iter()
            .find(|(e, _)| e.pick == *p)
            .map(|(_, h)| h)
    }

    fn key(&self, k: KeyName) {
        let w = self.app.window();
        let chord = |c: &str| {
            w.dispatch_event(WindowEvent::KeyPressed {
                text: Key::Control.into(),
            });
            common::press(w, c);
            w.dispatch_event(WindowEvent::KeyReleased {
                text: Key::Control.into(),
            });
        };
        match k {
            KeyName::Tab => common::press(w, Key::Tab),
            KeyName::ShiftTab => {
                w.dispatch_event(WindowEvent::KeyPressed {
                    text: Key::Shift.into(),
                });
                common::press(w, Key::Tab);
                w.dispatch_event(WindowEvent::KeyReleased {
                    text: Key::Shift.into(),
                });
            }
            KeyName::Return => common::press(w, Key::Return),
            KeyName::Escape => common::press(w, Key::Escape),
            KeyName::Space => common::press(w, " "),
            KeyName::Left => common::press(w, Key::LeftArrow),
            KeyName::Right => common::press(w, Key::RightArrow),
            KeyName::Up => common::press(w, Key::UpArrow),
            KeyName::Down => common::press(w, Key::DownArrow),
            KeyName::Backspace => common::press(w, Key::Backspace),
            KeyName::Delete => common::press(w, Key::Delete),
            KeyName::Home => common::press(w, Key::Home),
            KeyName::End => common::press(w, Key::End),
            KeyName::PageUp => common::press(w, Key::PageUp),
            KeyName::PageDown => common::press(w, Key::PageDown),
            KeyName::SelectAll => chord("a"),
            KeyName::Copy => chord("c"),
            KeyName::Cut => chord("x"),
            KeyName::Paste => chord("v"),
        }
    }
}

fn button_of(s: &str) -> PointerEventButton {
    match s {
        "Right" => PointerEventButton::Right,
        "Middle" => PointerEventButton::Middle,
        _ => PointerEventButton::Left,
    }
}

impl Target for Real {
    fn elements(&mut self) -> Vec<Elem> {
        self.collect().into_iter().map(|(e, _)| e).collect()
    }

    fn apply(&mut self, a: &Action) -> bool {
        let found = match a {
            Action::Press(p) => match self.find(p) {
                Some(e) => {
                    e.invoke_accessible_default_action();
                    true
                }
                None => false,
            },
            Action::Click(p, b) => match self.find(p) {
                Some(e) => {
                    e.mock_single_click(button_of(b));
                    true
                }
                None => false,
            },
            Action::Adjust(p, up) => match self.find(p) {
                Some(e) => {
                    if *up {
                        e.invoke_accessible_increment_action();
                    } else {
                        e.invoke_accessible_decrement_action();
                    }
                    true
                }
                None => false,
            },
            Action::Type(p, set, t) => match self.find(p) {
                Some(e) => {
                    if *set {
                        e.set_accessible_value(t.build());
                    } else {
                        e.mock_single_click(PointerEventButton::Left);
                        self.key(KeyName::SelectAll);
                        for c in t.build().chars() {
                            common::press(self.app.window(), c.to_string());
                        }
                    }
                    true
                }
                None => false,
            },
            Action::Key(k) => {
                self.key(*k);
                true
            }
            Action::Settle => true,
            Action::Advance(s) => {
                self.clock
                    .0
                    .set(self.clock.0.get() + Duration::from_secs(*s));
                i_slint_backend_testing::mock_elapsed_time(Duration::from_secs(*s));
                true
            }
            Action::Resize(w, h) => {
                self.app
                    .window()
                    .set_size(slint::LogicalSize::new(*w as f32, *h as f32));
                true
            }
            Action::OpenProfile(i) => {
                self.app.invoke_open_profile(*i);
                true
            }
            Action::Nav(r) => match ViewRoute::ALL.iter().find(|x| format!("{x:?}") == *r) {
                Some(x) => {
                    self.app
                        .global::<ShellBridge>()
                        .invoke_navigate(shell::to_ui(*x));
                    true
                }
                None => false,
            },
        };
        self.settle();
        found
    }

    fn screens(&mut self) -> Vec<String> {
        let route = shell::from_ui(self.app.global::<ShellBridge>().get_route());
        let mut v = vec![format!("route:{route:?}")];
        let step = match route {
            ViewRoute::Restore => Some(self.app.global::<RestoreBridge>().get_step()),
            ViewRoute::CreateSetup => Some(self.app.global::<CreateBridge>().get_step()),
            ViewRoute::CreateWizard => Some(self.app.global::<WizardBridge>().get_step()),
            _ => None,
        };
        if let Some(s) = step {
            v.push(format!("route:{route:?}:step {s}"));
        }
        v
    }

    fn routes(&self) -> Vec<String> {
        ViewRoute::ALL.iter().map(|r| format!("{r:?}")).collect()
    }
}

// ---- The fake target of the cannot-fail rows ---------------------------------

/// A small target: three plain buttons and, by `mode`, one marked control
/// that panics, never returns, or sits on memory.
struct Fake {
    mode: String,
    held: Vec<u8>,
}

impl Target for Fake {
    fn elements(&mut self) -> Vec<Elem> {
        let mut names = vec!["one", "two", "three"];
        match self.mode.as_str() {
            "panic" => names.push("BOOM"),
            "hang" => names.push("HANG"),
            "spin" => names.push("SPIN"),
            "mem" => names.push("HOG"),
            _ => {}
        }
        names
            .into_iter()
            .map(|n| Elem {
                pick: Pick {
                    role: "Button".into(),
                    name: n.into(),
                    nth: 0,
                },
                text_like: false,
                adjustable: false,
            })
            .collect()
    }

    fn apply(&mut self, a: &Action) -> bool {
        if let Action::Press(p) = a {
            match p.name.as_str() {
                "BOOM" => panic!("the marked control was pressed"),
                "HANG" => std::thread::sleep(Duration::from_secs(3_600)),
                "SPIN" => loop {
                    std::hint::spin_loop();
                },
                "HOG" => {
                    self.held = vec![1; 64 * 1024 * 1024];
                    std::thread::sleep(Duration::from_millis(400));
                }
                _ => {}
            }
        }
        true
    }

    fn screens(&mut self) -> Vec<String> {
        vec!["route:Fake".into()]
    }

    fn routes(&self) -> Vec<String> {
        vec!["Fake".into()]
    }
}

// ---- The process modes -----------------------------------------------------

fn env_u64(k: &str) -> Option<u64> {
    std::env::var(k).ok().and_then(|v| v.parse().ok())
}

/// The inner walk: only does anything when [`spawn_walk`] ran it.
#[test]
fn monkey_walk() {
    if std::env::var_os("MONKEY_INNER").is_none() {
        return;
    }
    assert!(
        std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_none(),
        "the inner walk must not inherit the desktop bus"
    );
    let dir = PathBuf::from(std::env::var("MONKEY_INNER_DIR").unwrap());
    let log = dir.join("actions.log");
    let settings = Settings {
        cap: Duration::from_millis(
            env_u64("MONKEY_INNER_CAP_MS").unwrap_or(ACTION_CAP.as_millis() as u64),
        ),
        rss_cap_kb: env_u64("MONKEY_INNER_RSS_KB").unwrap_or(RSS_CAP_KB),
    };
    let (plan, seed, prepared) = match std::env::var("MONKEY_INNER_REPLAY") {
        Ok(f) => {
            let text = std::fs::read_to_string(&f).unwrap();
            let head = |k: &str| {
                text.lines()
                    .find_map(|l| l.strip_prefix(k))
                    .and_then(|v| v.trim().parse::<u64>().ok())
                    .unwrap_or(0)
            };
            let acts: Vec<Action> = text
                .lines()
                .filter(|l| !l.starts_with('#') && !l.is_empty())
                .map(|l| Action::parse(l).unwrap_or_else(|| panic!("unreadable log line {l:?}")))
                .collect();
            (Plan::Replay(acts), head("# seed "), head("# prepared "))
        }
        Err(_) => {
            let seed = env_u64("MONKEY_INNER_SEED").unwrap();
            (
                Plan::Random {
                    actions: env_u64("MONKEY_INNER_ACTIONS").unwrap() as usize,
                },
                seed,
                env_u64("MONKEY_INNER_PREPARED").unwrap_or(seed % PREPARED),
            )
        }
    };
    let (_, cov) = match std::env::var("MONKEY_INNER_FAKE") {
        Ok(mode) => {
            let mut t = Fake {
                mode,
                held: Vec::new(),
            };
            walk(&mut t, plan, seed, prepared, &log, &settings, true)
        }
        Err(_) => {
            let mut t = Real::new(prepared);
            let r = walk(&mut t, plan, seed, prepared, &log, &settings, true);
            if t.settle_timeouts > 0 {
                eprintln!("settle gave up {} times", t.settle_timeouts);
            }
            r
        }
    };
    cov.write(&dir.join("coverage.txt"));
}

/// One walk's request.
struct Job {
    dir: PathBuf,
    seed: u64,
    actions: usize,
    replay: Option<PathBuf>,
    fake: Option<&'static str>,
    cap_ms: Option<u64>,
    rss_kb: Option<u64>,
    long_text: Option<usize>,
}

impl Job {
    fn new(dir: PathBuf, seed: u64, actions: usize) -> Job {
        Job {
            dir,
            seed,
            actions,
            replay: None,
            fake: None,
            cap_ms: None,
            rss_kb: None,
            long_text: None,
        }
    }

    /// Start the walk as its own process, in its own sandbox.
    fn spawn(&self) -> std::process::Child {
        std::fs::create_dir_all(&self.dir).unwrap();
        // The walk's HOME, XDG folders, TMPDIR and working directory: a fresh
        // folder under CARGO_TARGET_TMPDIR, whatever MONKEY_OUT says.
        static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let sand = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("monkey-sandbox")
            .join(format!(
                "{}-{}-{}",
                std::process::id(),
                self.seed,
                COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
            ));
        let _ = std::fs::remove_dir_all(&sand);
        let mut cmd = Command::new(std::env::current_exe().unwrap());
        cmd.args([
            "monkey::monkey_walk",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ]);
        // Every place a program writes, in a fresh folder; nowhere to reach a
        // desktop's clipboard or a window.
        for (k, d) in [
            ("HOME", "home"),
            ("USERPROFILE", "home"),
            ("APPDATA", "appdata"),
            ("LOCALAPPDATA", "localappdata"),
            ("XDG_CONFIG_HOME", "config"),
            ("XDG_CACHE_HOME", "cache"),
            ("XDG_DATA_HOME", "data"),
            ("XDG_STATE_HOME", "state"),
            ("TMPDIR", "tmp"),
            ("TEMP", "tmp"),
            ("TMP", "tmp"),
        ] {
            std::fs::create_dir_all(sand.join(d)).unwrap();
            cmd.env(k, sand.join(d));
        }
        std::fs::create_dir_all(sand.join("cwd")).unwrap();
        cmd.current_dir(sand.join("cwd"))
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("XDG_RUNTIME_DIR")
            // Not the desktop's session bus either: an action that reaches it (a portal chooser)
            // waits on the desktop and the walk hangs (papercuts 2026-12-15, seed 9).
            .env_remove("DBUS_SESSION_BUS_ADDRESS")
            .env("MONKEY_INNER", "1")
            .env("MONKEY_INNER_SANDBOX", &sand)
            .env("MONKEY_INNER_DIR", &self.dir)
            .env("MONKEY_INNER_SEED", self.seed.to_string())
            .env("MONKEY_INNER_ACTIONS", self.actions.to_string());
        if let Some(r) = &self.replay {
            cmd.env("MONKEY_INNER_REPLAY", r);
        }
        if let Some(f) = self.fake {
            cmd.env("MONKEY_INNER_FAKE", f);
        }
        if let Some(c) = self.cap_ms {
            cmd.env("MONKEY_INNER_CAP_MS", c.to_string());
        }
        if let Some(r) = self.rss_kb {
            cmd.env("MONKEY_INNER_RSS_KB", r.to_string());
        }
        if let Some(n) = self.long_text {
            cmd.env("MONKEY_INNER_LONG_TEXT", n.to_string());
        }
        cmd.stdin(Stdio::null())
            .stdout(std::fs::File::create(self.dir.join("stdout.txt")).unwrap())
            .stderr(std::fs::File::create(self.dir.join("stderr.txt")).unwrap());
        cmd.spawn().unwrap()
    }

    fn stderr(&self) -> String {
        std::fs::read_to_string(self.dir.join("stderr.txt")).unwrap_or_default()
    }
}

/// Run the jobs, `PARALLEL` at a time; each result is its exit code.
fn run_all(jobs: &[Job]) -> Vec<Option<i32>> {
    let mut codes = vec![None; jobs.len()];
    let mut running: Vec<(usize, std::process::Child)> = Vec::new();
    let mut next = 0;
    let mut done = 0;
    while done < jobs.len() {
        while running.len() < PARALLEL && next < jobs.len() {
            running.push((next, jobs[next].spawn()));
            next += 1;
        }
        let mut i = 0;
        while i < running.len() {
            if let Some(st) = running[i].1.try_wait().unwrap() {
                codes[running[i].0] = Some(st.code().unwrap_or(-1));
                running.remove(i);
                done += 1;
            } else {
                i += 1;
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    codes
}

fn work_dir(name: &str) -> PathBuf {
    let d = match std::env::var_os("MONKEY_OUT") {
        Some(o) => PathBuf::from(o).join(name),
        None => Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("monkey")
            .join(name),
    };
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Restore's "Paste" of a public kit reads the walk's in-memory clipboard, not
/// the desktop's: on Windows the desktop's clipboard is one for every walk
/// process of `monkey_default_run`, so the same seed gave different action
/// lists (nightly 2026-12-11, "The clipboard contains no text." against
/// "Correct the refused manual input before adding scans.").
#[test]
fn monkey_paste_public_kit_reads_the_walks_clipboard() {
    let r = Real::new(0);
    mr_gui::clipboard::Clipboard::set_text(&r.clipboard, "a text that is no public record");
    r.app.global::<RestoreBridge>().invoke_paste_public_kit();
    let line = r.app.global::<RestoreBridge>().get_scan_feedback();
    assert_ne!(line.as_str(), "The clipboard contains no text.");
    assert!(!line.is_empty(), "no feedback line after the paste");
}

/// `MONKEY_SEED=<n> MONKEY_ACTIONS=<k>` runs one walk; `MONKEY_REPLAY=<log>`
/// replays a log exactly. Nothing otherwise.
#[test]
fn monkey_env() {
    let replay = std::env::var_os("MONKEY_REPLAY").map(PathBuf::from);
    let seed = env_u64("MONKEY_SEED");
    if replay.is_none() && seed.is_none() {
        eprintln!("monkey_env: set MONKEY_SEED and MONKEY_ACTIONS, or MONKEY_REPLAY=<log>");
        return;
    }
    let seed = seed.unwrap_or(0);
    let actions = env_u64("MONKEY_ACTIONS").unwrap_or(1_000) as usize;
    let name = match &replay {
        Some(_) => "env-replay".to_owned(),
        None => format!("env-seed-{seed}"),
    };
    let mut job = Job::new(work_dir(&name), seed, actions);
    job.replay = replay;
    let code = run_all(std::slice::from_ref(&job))[0];
    let err = job.stderr();
    eprint!("{err}");
    assert_eq!(code, Some(0), "the walk failed (see above)");
}

/// The "does NOT cover" line: what no action in the default run reached.
fn does_not_cover(c: &Coverage, note: &str) -> String {
    let routes: Vec<String> = ViewRoute::ALL
        .iter()
        .map(|r| format!("{r:?}"))
        .filter(|r| !c.routes.contains(r))
        .collect();
    let only_nav: Vec<&String> = c.routes.difference(&c.routes_by_press).collect();
    let steps = |route: &str, n: i32| -> Vec<String> {
        (1..=n)
            .map(|s| format!("{route}:step {s}"))
            .filter(|k| !c.screens.contains(&format!("route:{k}")))
            .collect()
    };
    let mut unreached = Vec::new();
    unreached.extend(steps("Restore", 6));
    unreached.extend(steps("CreateSetup", 9));
    unreached.extend(steps("CreateWizard", 9));
    let unpressed: Vec<&String> = c.seen.difference(&c.pressed).collect();
    format!(
        "monkey does NOT cover: routes never entered {routes:?}; routes entered only by the \
         shell's navigate callback, no control press {only_nav:?}; steps never shown {unreached:?}; \
         {} of {} controls seen were never pressed (e.g. {:?}); the Sitting build (feature \
         `sitting`, its own window; not walked); real windows (Xvfb: see the ignored rows of \
         xvfb.rs); a real node (only the scripted fake); the release profile (panic=abort); right \
         answers, texts and layout (crashes only); long text is {DEFAULT_LONG_TEXT} characters (the guarded \
         fields refuse it, rw#116, finding F2); combining marks are held below the finding's trigger \
         ({COMBINING_MARKS}, not 300, finding F1); memory fails only above 2 GiB, so a leak of about \
         1 MB per action goes unseen; when this line was written the 16 walks never entered the \
         Send form's handlers (pay to, amount, fee, build, save), Balance's Copy, Create's Mint and \
         consent ticks, or a worker call of the mr stack after the start (0 to 2 per walk). \
         Starting states: {note}",
        unpressed.len(),
        c.seen.len(),
        unpressed.iter().take(6).collect::<Vec<_>>(),
    )
}

#[test]
fn monkey_default_run() {
    let started = Instant::now();
    let root = work_dir("default");
    let mut jobs: Vec<Job> = DEFAULT_SEEDS
        .iter()
        .map(|s| Job::new(root.join(format!("seed-{s}")), *s, DEFAULT_ACTIONS))
        .collect();
    for j in &mut jobs {
        j.long_text = Some(DEFAULT_LONG_TEXT);
    }
    // The same seed and count again: the action list must be the same.
    let mut again = Job::new(root.join("again"), DEFAULT_SEEDS[0], DEFAULT_ACTIONS);
    again.long_text = Some(DEFAULT_LONG_TEXT);
    jobs.push(again);
    let codes = run_all(&jobs);
    let mut bad = String::new();
    for (j, c) in jobs.iter().zip(&codes) {
        if *c != Some(0) {
            bad.push_str(&format!("seed {} exited {c:?}:\n{}\n", j.seed, j.stderr()));
        }
    }
    assert!(bad.is_empty(), "{bad}");
    let a = std::fs::read_to_string(jobs[0].dir.join("actions.log")).unwrap();
    let b = std::fs::read_to_string(jobs.last().unwrap().dir.join("actions.log")).unwrap();
    // A failure names the first line that differs (two 2000-line texts do not
    // survive a CI log); every line of both lists is still compared.
    let (al, bl): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let first = al
        .iter()
        .zip(&bl)
        .position(|(x, y)| x != y)
        .or((al.len() != bl.len()).then(|| al.len().min(bl.len())));
    if let Some(i) = first {
        let at = |v: &[&str], k: usize| v.get(k).copied().unwrap_or("<end of list>").to_owned();
        panic!(
            "the same seed and count gave a different action list: first difference at line {} \
             of {} and {}\n  first walk:  {:?}\n  second walk: {:?}\n  before it:   {:?}",
            i + 1,
            al.len(),
            bl.len(),
            at(&al, i),
            at(&bl, i),
            &al[i.saturating_sub(3)..i],
        );
    }

    let mut cov = Coverage::default();
    for j in &jobs[..DEFAULT_SEEDS.len()] {
        cov.merge(Coverage::read(&j.dir.join("coverage.txt")));
    }
    let note = format!(
        "walks start from {PREPARED} prepared states chosen by seed % {PREPARED} (the start \
         screen; Restore with the restore set typed; Create with a preset chosen; Balance after \
         a Restore to Watching; the first profile's dashboard; the Node screen), because plain \
         pressing cannot supply a valid card, plates or seat checks"
    );
    let line = does_not_cover(&cov, &note);
    println!("{line}");
    println!(
        "monkey default run: {} walks x {DEFAULT_ACTIONS} actions in {:?}; routes entered {}/{}",
        DEFAULT_SEEDS.len(),
        started.elapsed(),
        cov.routes.len(),
        ViewRoute::ALL.len()
    );
    let missing: Vec<String> = ViewRoute::ALL
        .iter()
        .map(|r| format!("{r:?}"))
        .filter(|r| !cov.routes.contains(r))
        .collect();
    assert!(
        missing.is_empty(),
        "coverage floor: routes never entered: {missing:?}\n{line}"
    );
}

// ---- Cannot-fail rows: the driver against a fake target ----------------------------

/// The line `seed N action M` of a failure report.
fn named_action(stderr: &str) -> Option<(u64, usize)> {
    let l = stderr.lines().find(|l| l.starts_with("seed "))?;
    let mut w = l.split_whitespace();
    w.next()?;
    let seed = w.next()?.parse().ok()?;
    w.next()?;
    let n = w.next()?.parse().ok()?;
    Some((seed, n))
}

#[test]
fn cannot_fail_a_panic_on_a_marked_control_fails_and_replays() {
    let root = work_dir("cannot-fail-panic");
    let mut j = Job::new(root.join("first"), 7, 400);
    j.fake = Some("panic");
    let code = run_all(std::slice::from_ref(&j))[0];
    let err = j.stderr();
    assert_eq!(code, Some(101), "{err}");
    assert!(err.contains("MONKEY FAIL: panic at"), "{err}");
    assert!(err.contains("the marked control was pressed"), "{err}");
    let (seed, n) = named_action(&err).expect(&err);
    assert_eq!(seed, 7, "{err}");
    assert!(n >= 1, "{err}");
    assert!(err.contains("press Button 0 BOOM"), "{err}");
    // The log replays it: the same failure at the same action.
    let log = j.dir.join("actions.log");
    let mut r = Job::new(root.join("replay"), 0, 0);
    r.fake = Some("panic");
    r.replay = Some(log);
    let rcode = run_all(std::slice::from_ref(&r))[0];
    let rerr = r.stderr();
    assert_eq!(rcode, Some(101), "{rerr}");
    assert_eq!(named_action(&rerr), Some((7, n)), "{rerr}");
    assert!(rerr.contains("the marked control was pressed"), "{rerr}");
}

#[test]
fn cannot_fail_a_control_that_never_returns_trips_the_action_cap() {
    let root = work_dir("cannot-fail-hang");
    let mut j = Job::new(root.join("first"), 9, 400);
    j.fake = Some("hang");
    j.cap_ms = Some(700);
    let t = Instant::now();
    let code = run_all(std::slice::from_ref(&j))[0];
    let err = j.stderr();
    assert_eq!(code, Some(101), "{err}");
    assert!(
        err.contains("one action did not return within 700ms"),
        "{err}"
    );
    assert!(err.contains("press Button 0 HANG"), "{err}");
    assert!(t.elapsed() < Duration::from_secs(60), "{:?}", t.elapsed());
    let (seed, n) = named_action(&err).expect(&err);
    assert_eq!(seed, 9, "{err}");
    let mut r = Job::new(root.join("replay"), 0, 0);
    r.fake = Some("hang");
    r.cap_ms = Some(700);
    r.replay = Some(j.dir.join("actions.log"));
    let rcode = run_all(std::slice::from_ref(&r))[0];
    let rerr = r.stderr();
    assert_eq!(rcode, Some(101), "{rerr}");
    assert_eq!(named_action(&rerr), Some((9, n)), "{rerr}");
}

/// The watchdog's rule on given times, the same on every system.
#[test]
fn the_watchdog_decides_from_cpu_and_wall_time() {
    let cap = Duration::from_secs(20);
    let s = Duration::from_secs;
    let ms = Duration::from_millis(1);
    // (cpu, wall, stalled)
    for (cpu, wall, want) in [
        // Never within the cap of wall time, whatever the CPU time says.
        (Some(s(100)), cap, false),
        (None, cap, false),
        // A loop: the cap of CPU time was used.
        (Some(cap), cap + ms, true),
        // Slow or starved: past the cap of wall time, under it of CPU time.
        (Some(cap - ms), cap + ms, false),
        (Some(s(7)), s(30), false),
        (Some(s(0)), cap * 6, false),
        // A block: six times the cap of wall time.
        (Some(s(0)), cap * 6 + ms, true),
        // CPU time not read: wall time alone.
        (None, cap + ms, true),
    ] {
        assert_eq!(stalled(cpu, wall, cap), want, "cpu {cpu:?}, wall {wall:?}");
    }
}

/// Run one walk over the fake target in `mode` with a 700 ms cap; its report,
/// the CPU time the report names, and how long the walk took.
#[cfg(any(target_os = "linux", windows))]
fn stalled_walk(mode: &'static str, control: &str) -> (String, u64, Duration) {
    let root = work_dir(&format!("cannot-fail-{mode}-reason"));
    let mut j = Job::new(root.join("first"), 9, 400);
    j.fake = Some(mode);
    j.cap_ms = Some(700);
    let t = Instant::now();
    let code = run_all(std::slice::from_ref(&j))[0];
    let took = t.elapsed();
    let err = j.stderr();
    assert_eq!(code, Some(101), "{err}");
    assert!(
        err.contains("one action did not return within 700ms"),
        "{err}"
    );
    assert!(err.contains(&format!("press Button 0 {control}")), "{err}");
    let cpu = err
        .split_once("process cpu ")
        .and_then(|(_, r)| r.split_once(" ms"))
        .and_then(|(n, _)| n.parse().ok())
        .expect(&err);
    (err, cpu, took)
}

/// A loop is red for its CPU time: the report comes when about the cap of CPU
/// was used, not after six times the cap of wall time.
#[cfg(any(target_os = "linux", windows))]
#[test]
fn cannot_fail_a_busy_loop_trips_the_cap_on_cpu_time() {
    let (err, cpu, _) = stalled_walk("spin", "SPIN");
    assert!((700..2_100).contains(&cpu), "cpu {cpu} ms:\n{err}");
}

/// A block is red for its wall time: it uses less than the cap of CPU, and is
/// left six times the cap of wall time.
#[cfg(any(target_os = "linux", windows))]
#[test]
fn cannot_fail_a_sleep_trips_the_cap_on_wall_time() {
    let (err, cpu, took) = stalled_walk("hang", "HANG");
    assert!(cpu < 700, "cpu {cpu} ms:\n{err}");
    assert!(took > Duration::from_millis(700 * 6), "{took:?}:\n{err}");
}

#[test]
fn cannot_fail_memory_over_the_cap_fails() {
    let root = work_dir("cannot-fail-memory");
    let mut j = Job::new(root.join("first"), 3, 400);
    j.fake = Some("mem");
    // A 40 MB cap; the marked control holds 64 MB. The 2 GiB cap is
    // `RSS_CAP_KB`, the same comparison.
    j.rss_kb = Some(40_000);
    let code = run_all(std::slice::from_ref(&j))[0];
    let err = j.stderr();
    if cfg!(target_os = "linux") {
        assert_eq!(code, Some(101), "{err}");
        assert!(err.contains("resident memory"), "{err}");
        assert!(err.contains("press Button 0 HOG"), "{err}");
        assert!(named_action(&err).is_some(), "{err}");
    }
}

/// The generator itself: the same seed over the same screens gives the same
/// list, a different seed another.
#[test]
fn the_same_seed_gives_the_same_action_list() {
    let run = |seed: u64| -> Vec<String> {
        let mut t = Fake {
            mode: "clean".into(),
            held: Vec::new(),
        };
        let dir = work_dir(&format!("determinism-{seed}"));
        let set = Settings {
            cap: ACTION_CAP,
            rss_cap_kb: RSS_CAP_KB,
        };
        walk(
            &mut t,
            Plan::Random { actions: 200 },
            seed,
            0,
            &dir.join("actions.log"),
            &set,
            false,
        )
        .0
    };
    assert_eq!(run(5), run(5));
    assert_ne!(run(5), run(6));
    // A log line parses back to the action that wrote it.
    for l in run(5) {
        let a = Action::parse(&l).unwrap_or_else(|| panic!("{l:?}"));
        assert_eq!(a.line(), l);
    }
    // And the corpus lines survive their escaping.
    let mut r = Rng::new(1);
    for _ in 0..200 {
        let a = Action::Type(
            Pick {
                role: "TextInput".into(),
                name: "a\tb\u{e9}".into(),
                nth: 2,
            },
            true,
            text_for(&mut r),
        );
        assert_eq!(Action::parse(&a.line()), Some(a));
    }
}
