//! W2 (design/SPEC_w2_mr_gui_sitting.md §W2-21), mr-gui's rows of the sitting that run
//! without a window: starting `mr-sitting` in a terminal (stub programs on a temporary
//! `PATH`) and the "Copy the command" button. No real terminal or `mr-sitting` runs.
#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

use crate::common;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use mr_codec::api::{
    CreateRequest, Failure as MrFailure, Io, MintedCard, Network as MrNetwork, Outcome, Report,
};
use mr_gui::clipboard::Clipboard;
use mr_gui::sitting_spawn::{self, EnvSnapshot, Launch};
use refugium_node::node::{Network, Node};
use refugium_view::create::menu::path::PathKind;
use refugium_view::create::menu::{Band, RefugeId};
use refugium_view::create::sitting::{ExportOutcome, Found, LabelOutcome, Platform, SitCommand};
use refugium_view::create::{CreateApi, CreateModel, Role, RowId};

const W2_SI_02: &str = "The sitting opened in a terminal. When it finishes, return here. Follow any comparison prompt before accepting the wallet.";
const W2_SI_03: &str =
    "The terminal could not be started (<os error>). Run this command in a terminal:";
const W2_SI_04: &str =
    "Run this command in a terminal on this computer (x-terminal-emulator was not found):";
const W2_SI_05: &str = "mr-sitting runs on Linux only: on the mr-sitting-stick or a Linux computer. Copy the approval file there, run this command in its folder, and bring the result file it writes (refugium-result-<id>.json) back here:";
const W2_SI_08: &str = "mr-sitting was not found on this computer. Copy the approval file to the mr-sitting-stick, or to a Linux computer that has mr-sitting, run this command in its folder, and bring the result file it writes (refugium-result-<id>.json) back here:";
const SCRIPT: &str = r#"p=$1 l=$2 x=$3 f=$4; shift 4; helper() { /usr/bin/env -i PATH="$p" TERM="$TERM" ${l:+"LANG=$l"} ${x:+"XDG_RUNTIME_DIR=$x"} mr-sitting "$@"; }; if [ "$1" = sit ] && [ "$f" != refugium-offline-sitting-3 ]; then printf "%s" "The selected mr-sitting did not confirm the required approval format. Check the copy beside Refugium Wallet and the first copy on PATH. Use the mr-sitting from this Refugium Wallet release and try again. "; s=64; else helper "$@"; s=$?; fi; [ "$s" -eq 0 ] && [ "$1" = sit ] || { printf "%s" "Press Enter to close this window."; read -r _; }; exit "$s""#;
const PROMPT: &str = "Press Enter to close this window.";
const W2_SI_09: &str = "The selected mr-sitting did not confirm the required approval format. Check the copy beside Refugium Wallet and the first copy on PATH. Use the mr-sitting from this Refugium Wallet release and try again. ";

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> TempDir {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "w2-spawn-test-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&p).unwrap();
        TempDir(p)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn script(dir: &Path, name: &str, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    let p = dir.join(name);
    std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// The stub terminal: records its argv and its exec-time environment, sets its own
/// environment as a terminal would, and runs its `-e` arguments with one newline on stdin.
const TERMINAL: &str = r#"d=$(dirname "$0")
tr '\0' '\n' < /proc/$$/environ | sort > "$d/term.env"
printf '%s\n' "$@" > "$d/term.argv"
shift
export TERM=stub PATH=/usr/bin:/bin LANG=other XDG_RUNTIME_DIR=/other LD_PRELOAD=/other.so
printf '\n' | "$@" > "$d/term.out" 2>/dev/null
exit $?"#;

/// The stub `mr-sitting`: records its argv and exec-time environment; exits with the code
/// in `sit.exit`.
const MR_SITTING: &str = r#"d=$(dirname "$0")
if [ "$1" = --sitting-format ]; then echo refugium-offline-sitting-3; exit 0; fi
tr '\0' '\n' < /proc/$$/environ | sort > "$d/sit.env"
printf '%s\n' "$@" > "$d/sit.argv"
exit "$(cat "$d/sit.exit" 2>/dev/null || echo 0)""#;

fn lines(p: &Path) -> Vec<String> {
    std::fs::read_to_string(p)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

fn env_map(p: &Path) -> BTreeMap<String, String> {
    lines(p)
        .into_iter()
        .filter_map(|l| l.split_once('=').map(|(k, v)| (k.to_owned(), v.to_owned())))
        .collect()
}

fn snapshot(path: &str, extra: &[(&str, &str)]) -> EnvSnapshot {
    let mut v: Vec<(String, OsString)> = vec![("PATH".into(), path.into())];
    v.extend(
        extra
            .iter()
            .map(|(k, x)| ((*k).to_owned(), OsString::from(*x))),
    );
    EnvSnapshot::from_pairs(v)
}

fn command() -> SitCommand {
    SitCommand {
        plan: PathBuf::from("/media/it's a drive/refugium-plan-2290d2c2.txt"),
        hand_back: PathBuf::from("/media/it's a drive/refugium-handback-2290d2c2.txt"),
        closing: None,
    }
}

/// A stub dir holding both programs.
fn stubs() -> TempDir {
    let d = TempDir::new();
    script(&d.0, "x-terminal-emulator", TERMINAL);
    script(&d.0, "mr-sitting", MR_SITTING);
    d
}

fn search(d: &TempDir) -> String {
    format!("{}:/usr/bin:/bin", d.0.display())
}

#[test]
fn w2_spawn_argv() {
    let d = TempDir::new();
    let weird = d.0.join("a dir = with space");
    std::fs::create_dir_all(&weird).unwrap();
    script(&weird, "x-terminal-emulator", TERMINAL);
    script(&weird, "mr-sitting", MR_SITTING);
    let sp = format!("{}:/usr/bin:/bin", weird.display());
    let extra = [
        ("LD_PRELOAD", "/nonexistent-preload.so"),
        ("DBUS_SESSION_BUS_ADDRESS", "unix:path=/x"),
        ("HOME", "/home/h"),
        ("DISPLAY", ":0"),
        ("XMODIFIERS", "@im=x"),
        ("LANG", "en_US.UTF-8"),
        ("XDG_RUNTIME_DIR", "/run/user/1"),
    ];
    let env = snapshot(&format!("{sp}:bin"), &extra);
    let cmd = command();
    assert_eq!(sitting_spawn::launch(&env, &cmd), Launch::Started);
    let want: Vec<String> = [
        "-e",
        "/bin/sh",
        "-c",
        SCRIPT,
        "sh",
        &sp,
        "en_US.UTF-8",
        "/run/user/1",
        "refugium-offline-sitting-3",
        "sit",
        "--plan",
        &cmd.plan.display().to_string(),
        "--hand-back",
        &cmd.hand_back.display().to_string(),
    ]
    .map(str::to_owned)
    .to_vec();
    assert_eq!(lines(&weird.join("term.argv")), want);
    let term = env_map(&weird.join("term.env"));
    let allowed = [
        "PATH",
        "HOME",
        "LANG",
        "XDG_RUNTIME_DIR",
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "XAUTHORITY",
    ];
    assert!(
        term.keys().all(|k| allowed.contains(&k.as_str())),
        "{term:?}"
    );
    assert_eq!(
        term["PATH"], sp,
        "the search path, without the relative entry"
    );
    assert_eq!(term["HOME"], "/home/h");
    assert_eq!(lines(&weird.join("sit.argv")), want[9..].to_vec());
    let sit = env_map(&weird.join("sit.env"));
    let exact: BTreeMap<String, String> = [
        ("PATH", sp.as_str()),
        ("LANG", "en_US.UTF-8"),
        ("XDG_RUNTIME_DIR", "/run/user/1"),
        ("TERM", "stub"),
    ]
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .into();
    assert_eq!(sit, exact);
    // LANG unset in mr-gui: mr-sitting gets no LANG key; the argument is empty.
    let d2 = TempDir::new();
    script(&d2.0, "x-terminal-emulator", TERMINAL);
    script(&d2.0, "mr-sitting", MR_SITTING);
    let env = snapshot(&search(&d2), &[("XDG_RUNTIME_DIR", "/run/user/1")]);
    assert_eq!(sitting_spawn::launch(&env, &cmd), Launch::Started);
    assert_eq!(lines(&d2.0.join("term.argv"))[6], "");
    assert!(!env_map(&d2.0.join("sit.env")).contains_key("LANG"));
    // The production constructor, with the process environment set.
    let d3 = stubs();
    // SAFETY: nextest runs each test in its own process, and nothing else runs here.
    unsafe {
        std::env::set_var("PATH", format!("{}:/usr/bin:/bin:bin", d3.0.display()));
        std::env::set_var("DBUS_SESSION_BUS_ADDRESS", "unix:path=/x");
        std::env::set_var("LANG", "C.UTF-8");
        std::env::remove_var("XDG_RUNTIME_DIR");
    }
    assert_eq!(
        sitting_spawn::launch(&EnvSnapshot::from_process(), &cmd),
        Launch::Started
    );
    let argv = lines(&d3.0.join("term.argv"));
    assert_eq!(argv[5], search(&d3));
    assert_eq!(argv[6], "C.UTF-8");
    assert_eq!(argv[7], "");
    let term = env_map(&d3.0.join("term.env"));
    assert!(
        term.keys().all(|k| allowed.contains(&k.as_str())),
        "{term:?}"
    );
    // B1: the plan with a `hot` block adds the closing pair to `mr-sitting sit`.
    let d4 = stubs();
    let (m, dir) = exported_model_with(Platform::Linux, true);
    let hot_cmd = m.sit_command().unwrap();
    let id = hot_cmd
        .plan
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .trim_start_matches("refugium-approval-")
        .to_owned();
    let env = snapshot(&search(&d4), &[]);
    assert_eq!(sitting_spawn::launch(&env, &hot_cmd), Launch::Started);
    let at = |name: &str, ext: &str| {
        dir.0
            .join(format!("{name}-{id}.{ext}"))
            .display()
            .to_string()
    };
    let want: Vec<String> = [
        "sit".to_owned(),
        "--plan".to_owned(),
        at("refugium-approval", "json"),
        "--hand-back".to_owned(),
        at("refugium-handback", "txt"),
        "--closing-in".to_owned(),
        at("refugium-closing-in", "txt"),
        "--closing-out".to_owned(),
        at("refugium-closing-out", "txt"),
    ]
    .to_vec();
    assert_eq!(lines(&d4.0.join("sit.argv")), want);
}

#[test]
fn w2_spawn_holds() {
    let d = stubs();
    let env = snapshot(&search(&d), &[]);
    let cmd = command();
    // The stub mr-sitting exits 2 for `sit`: the prompt, and the terminal exits 2.
    std::fs::write(d.0.join("sit.exit"), "2").unwrap();
    assert_eq!(
        sitting_spawn::launch(&env, &cmd),
        Launch::EndedEarly("exit status 2".to_owned())
    );
    assert!(
        std::fs::read_to_string(d.0.join("term.out"))
            .unwrap()
            .ends_with(PROMPT)
    );
    // Exit 0 for `sit`: no prompt, exit 0.
    std::fs::write(d.0.join("sit.exit"), "0").unwrap();
    assert_eq!(sitting_spawn::launch(&env, &cmd), Launch::Started);
    assert_eq!(std::fs::read_to_string(d.0.join("term.out")).unwrap(), "");
    // Exit 0 for `verify ... --hot`: the prompt, exit 0, argv ending `--hot`.
    let args: Vec<String> = ["verify", "--plan", "/x/plan.txt", "--hot"]
        .map(str::to_owned)
        .to_vec();
    assert_eq!(sitting_spawn::launch_args(&env, &args), Launch::Started);
    assert!(
        std::fs::read_to_string(d.0.join("term.out"))
            .unwrap()
            .ends_with(PROMPT)
    );
    assert_eq!(
        lines(&d.0.join("term.argv")).last().map(String::as_str),
        Some("--hot")
    );
}

/// The constellation exit codes (§7k, review I1 option (a)): the early status is the
/// terminal's, not mr-sitting's, so it is shown as the bare number even when the
/// mr-sitting found speaks the bit codes. Its `--help` is never run.
#[test]
fn exit_codes_early_status_stays_bare() {
    let legend = mr_codec::app::exit_codes::LEGEND;
    let d = TempDir::new();
    script(&d.0, "x-terminal-emulator", TERMINAL);
    // mr-sitting answers `--help` with the legend and records being asked.
    let sitting = |code: u8| {
        format!(
            "d=$(dirname \"$0\")\nif [ \"$1\" = --sitting-format ]; then echo refugium-offline-sitting-3; exit 0; fi\nif [ \"$1\" = --help ]; then : > \"$d/help.asked\"; \
             printf '%s\\n' '{legend}'; exit 0; fi\nexit {code}"
        )
    };
    script(&d.0, "mr-sitting", &sitting(34));
    let env = snapshot(&search(&d), &[]);
    assert_eq!(
        sitting_spawn::launch(&env, &command()),
        Launch::EndedEarly("exit status 34".to_owned())
    );
    // 16 alone: still bare, and never `Started`.
    script(&d.0, "mr-sitting", &sitting(16));
    assert_eq!(
        sitting_spawn::launch(&env, &command()),
        Launch::EndedEarly("exit status 16".to_owned())
    );
    // A terminal that fails on its own (no display): its 1 is not "a check said no".
    let t = TempDir::new();
    script(
        &t.0,
        "x-terminal-emulator",
        "echo \"Can't open display\" >&2; exit 1",
    );
    script(&t.0, "mr-sitting", &sitting(0));
    assert_eq!(
        sitting_spawn::launch(&snapshot(&search(&t), &[]), &command()),
        Launch::EndedEarly("exit status 1".to_owned())
    );
    // A terminal killed by a signal: R12's words (review N3).
    let k = TempDir::new();
    script(&k.0, "x-terminal-emulator", "kill -TERM $$");
    script(&k.0, "mr-sitting", &sitting(0));
    assert_eq!(
        sitting_spawn::launch(&snapshot(&search(&k), &[]), &command()),
        Launch::EndedEarly("killed by signal 15".to_owned())
    );
    assert!(
        !d.0.join("help.asked").exists(),
        "mr-sitting --help was run"
    );
    assert!(
        !t.0.join("help.asked").exists(),
        "mr-sitting --help was run"
    );
}

/// Walk H-8 interim: the femtovg UI child runs without `WAYLAND_DISPLAY`, but carries it as
/// `REFUGIUM_HOST_WAYLAND_DISPLAY`; the terminal it starts gets the host's value back, and
/// never the helper name.
#[test]
fn h8_terminal_gets_host_wayland_display() {
    let d = stubs();
    let env = snapshot(
        &search(&d),
        &[
            ("DISPLAY", ":0"),
            ("REFUGIUM_HOST_WAYLAND_DISPLAY", "wayland-7"),
        ],
    );
    assert_eq!(sitting_spawn::launch(&env, &command()), Launch::Started);
    let term = env_map(&d.0.join("term.env"));
    assert_eq!(
        term.get("WAYLAND_DISPLAY").map(String::as_str),
        Some("wayland-7")
    );
    assert_eq!(term.get("DISPLAY").map(String::as_str), Some(":0"));
    assert!(
        !term.contains_key("REFUGIUM_HOST_WAYLAND_DISPLAY"),
        "{term:?}"
    );
}

#[test]
fn w2_spawn_early_exit() {
    let d = TempDir::new();
    script(&d.0, "x-terminal-emulator", "exit 1");
    script(&d.0, "mr-sitting", "exit 0");
    let env = snapshot(&search(&d), &[]);
    let got = sitting_spawn::launch(&env, &command());
    assert_eq!(got, Launch::EndedEarly("exit status 1".to_owned()));
    let m = exported_model(Platform::Linux);
    let t = sitting_spawn::shown_after(&m.0, &got).unwrap();
    assert_eq!(t.lines, [W2_SI_03.replace("<os error>", "exit status 1")]);
    assert_eq!(
        t.command,
        m.0.sitting_start_text(Found {
            terminal: false,
            mr_sitting: true
        })
        .unwrap()
        .command
    );
    assert!(!t.lines.iter().any(|l| l == W2_SI_02));
}

#[test]
fn w2_spawn_fallback() {
    let m = exported_model(Platform::Linux).0;
    // No x-terminal-emulator: W2-SI-04 and the quoted command; nothing spawned.
    let d = TempDir::new();
    script(&d.0, "mr-sitting", MR_SITTING);
    let env = snapshot(&search(&d), &[]);
    let got = sitting_spawn::launch(&env, &command());
    assert_eq!(
        got,
        Launch::NotFound(Found {
            terminal: false,
            mr_sitting: true
        })
    );
    let t = sitting_spawn::shown_after(&m, &got).unwrap();
    assert_eq!(t.lines, [W2_SI_04]);
    let c = t.command.unwrap();
    assert!(c.starts_with("mr-sitting sit --plan '/"), "{c}");
    assert!(!d.0.join("sit.argv").exists(), "nothing was spawned");
    // No mr-sitting, or neither: W2-SI-08 and the relative command; no W2-SI-04 or -05.
    for with_terminal in [true, false] {
        let d = TempDir::new();
        if with_terminal {
            script(&d.0, "x-terminal-emulator", TERMINAL);
        }
        let env = snapshot(&search(&d), &[]);
        let got = sitting_spawn::launch(&env, &command());
        assert_eq!(
            got,
            Launch::NotFound(Found {
                terminal: with_terminal,
                mr_sitting: false
            })
        );
        let t = sitting_spawn::shown_after(&m, &got).unwrap();
        assert_eq!(t.lines, [fill_id(&m, W2_SI_08)]);
        assert!(
            t.command
                .unwrap()
                .starts_with("mr-sitting sit --plan ./refugium-approval-")
        );
        assert!(!d.0.join("term.argv").exists(), "nothing was spawned");
    }
    // Not Linux: W2-SI-05 (the model's platform), whatever was found.
    let m = exported_model(Platform::Other).0;
    let t = m
        .sitting_start_text(Found {
            terminal: true,
            mr_sitting: true,
        })
        .unwrap();
    assert_eq!(t.lines, [fill_id(&m, W2_SI_05)]);
}

struct MemClipboard(RefCell<Vec<String>>);

impl Clipboard for MemClipboard {
    fn text(&self) -> Option<String> {
        self.0.borrow().last().cloned()
    }
    fn set_text(&self, text: &str) {
        self.0.borrow_mut().push(text.to_owned());
    }
    fn set_text_excluded(&self, text: &str) {
        self.0.borrow_mut().push(format!("EXCLUDED {text}"));
    }
    fn clear(&self) {
        self.0.borrow_mut().clear();
    }
}

#[test]
fn w2p_copy_command() {
    let m = exported_model(Platform::Linux).0;
    let shown = m
        .sitting_start_text(Found {
            terminal: false,
            mr_sitting: true,
        })
        .unwrap();
    let clip = MemClipboard(RefCell::new(Vec::new()));
    sitting_spawn::copy_command(&clip, &shown);
    assert_eq!(
        *clip.0.borrow(),
        [shown.command.clone().unwrap()],
        "the string shown, as public text"
    );
}

// ---- a model with an exported plan ------------------------------------------------

struct PathApi(Mutex<()>);

impl CreateApi for PathApi {
    fn create(
        &self,
        _r: CreateRequest,
        _n: MrNetwork,
        _io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        let _g = self.0.lock().unwrap();
        let typed: Vec<String> = (0..4)
            .map(|i| format!("typed @{i} at m/270028'/1'/{i}'"))
            .collect();
        Outcome {
            report: Report::default(),
            result: Err(MrFailure::invalid(format!(
                "create needs a key for every seat: {}; `mr` never generates a seed",
                typed.join(", ")
            ))),
        }
    }
}

fn person(m: &mut CreateModel, name: &str, roles: &[Role]) -> RowId {
    let id = m.add_person();
    m.set_person_name(id, name);
    for r in roles {
        m.tick_role(id, *r, true);
    }
    id
}

fn add_path(m: &mut CreateModel, r: RefugeId, ticked: &[RowId], kind: PathKind) {
    m.open_picker(r);
    for t in ticked {
        m.picker_tick(*t, true);
    }
    m.picker_choose(kind);
    m.picker_add().expect("the path is added");
}

/// S4's example, exported to a folder; the model and the folder.
/// The approval digest `<id>` of the model's approval, filled into a spec text.
fn fill_id(m: &CreateModel, text: &str) -> String {
    let plan = m.sit_command().unwrap().plan;
    let name = plan.file_name().unwrap().to_str().unwrap().to_owned();
    let id = name
        .strip_prefix("refugium-approval-")
        .unwrap()
        .strip_suffix(".json")
        .unwrap()
        .to_owned();
    text.replace("<id>", &id)
}

fn exported_model(platform: Platform) -> (CreateModel, TempDir) {
    exported_model_with(platform, false)
}

/// The same, with the phone wallet question answered Yes when `phone`.
fn exported_model_with(platform: Platform, phone: bool) -> (CreateModel, TempDir) {
    exported_model_open(platform, phone, true)
}

/// The same; the sitting is approved only when `approve` (RW-2: an approved plan is not changed).
fn exported_model_open(platform: Platform, phone: bool, approve: bool) -> (CreateModel, TempDir) {
    let mut m = CreateModel::new();
    m.set_now(1_790_985_704);
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let b = person(&mut m, "Bob", &[Role::Cosigner]);
    let c = person(&mut m, "Carol", &[Role::Heir]);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(&mut m, v, &[a, b], PathKind::Multisig);
    add_path(&mut m, v, &[c], PathKind::PrimaryHeir);
    common::grow_non_cosigners(&mut m);
    m.set_platform(platform);
    if phone {
        assert!(m.set_phone_wallet(true));
    }
    let dir = TempDir::new();
    m.choose_sitting_folder(dir.0.clone());
    let node = Node::new(
        Network::signet(),
        PathBuf::from("/nonexistent/signet/.cookie"),
    );
    let out = m.export_plan(&node, &PathApi(Mutex::new(())));
    assert!(matches!(out, ExportOutcome::Written(_)), "{out:?}");
    if approve {
        approve_example(&mut m);
    }
    (m, dir)
}

fn approve_example(m: &mut CreateModel) {
    m.approve_offline_sitting(refugium_node::node::Tip {
        blocks: 200_000,
        mediantime: 1_790_985_704 - 600,
    })
    .expect("RW-2: the sitting runs from an approval");
}

/// RW-2: the sitting's v2 result for hand-back `text` at `path`.
fn put_result(m: &CreateModel, path: &std::path::Path, text: &str) {
    let a = m.retained_offline_approval().unwrap();
    std::fs::write(path, common::result_for(a, text).to_string()).unwrap();
}

/// RW-2: read the result; the compare note (RESULT_CHECK_ASK) is confirmed, as the holder does.
fn read_confirmed(
    m: &mut CreateModel,
    from: Option<&std::path::Path>,
) -> refugium_view::create::sitting::ReadOutcome {
    use refugium_view::create::sitting::ReadOutcome;
    match m.read_handback(from) {
        ReadOutcome::Refused(t) if t.starts_with("The wallet from the offline sitting is here") => {
            m.confirm_offline_result_check();
            m.read_handback(from)
        }
        other => other,
    }
}

// ---- Mint with the real api::create (phase A, step A6) --------------------------------

const HANDBACK_FIXTURE: &str =
    include_str!("../../refugium-view/tests/fixtures/w2/handback-example.txt");
/// ST-RR-12 (W1 §14.6): the report's first line of a `--root-record` run.
const ST_RR_12: &str = "root mode from a mr-sitting hand-back: this run reads no root and no seed; every closing-checklist line that types words runs on the offline computer, in a shell with history off";

struct FixedClock(u64);

impl refugium_node::node::Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

/// A node a Connect gave Synced, with its script (the Mint's tip read).
fn synced_pair() -> (Node, refugium_node::fake::ScriptedCore) {
    use refugium_node::core::Method;
    let info = serde_json::json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": 1_790_986_000u64,
        "mediantime": 1_790_985_000u64, "initialblockdownload": false,
        "pruned": false, "signet_challenge": "512103ad",
    });
    let sc = refugium_node::fake::ScriptedCore::new().synced_but(
        1_790_986_000,
        Method::GetBlockchainInfo,
        info.clone(),
    );
    let cookie = || PathBuf::from("/nonexistent/signet/.cookie");
    let mut node = Node::new(Network::signet(), cookie());
    node.connect_with(&sc.factory(), &FixedClock(1_790_986_000), &cookie)
        .unwrap();
    sc.reply(Method::GetBlockchainInfo, info);
    (node, sc)
}

/// Runs `f` on a thread with the codec's required stack.
fn big<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(s, f)
            .unwrap()
            .join()
            .unwrap()
    })
}

#[test]
fn w2_mint_real() {
    let (mut m, dir) = exported_model(Platform::Linux);
    let hb = m.offline_return_path().unwrap();
    put_result(&m, &hb, HANDBACK_FIXTURE);
    assert_eq!(
        read_confirmed(&mut m, None),
        refugium_view::create::sitting::ReadOutcome::Read
    );
    m.set_sibling_tick(true);
    let (mut node, sc) = synced_pair();
    let mut core = sc.clone();
    big(|| {
        m.mint(
            &mut node,
            &mut core,
            &FixedClock(1_790_986_000),
            &refugium_view::create::RealApi,
        )
    })
    .unwrap();
    let card = m.minted().expect("a card");
    assert!(!card.strings.is_empty());
    assert_eq!(
        card.panel.lines().first().map(|l| l.text.as_str()),
        Some(ST_RR_12)
    );
    drop(dir);
}

// ---- "Check this plate" (phase A, step A7) -----------------------------------------

// ---- The root label plate (phase A, step A9; §W2-11) ----------------------------------

const W2_L_01: &str = "Root 1's plate can have a second, optional plate beside it: a label with this card's set id. It is public; add it now or later.";
const W2_L_02_CARD1: &str = "Adding the label changed the card, so it was not added: card string 1 differs. The card stays as it was.";
const W2_L_03: &str =
    "Root 1's label plate is added to the Creator's kit (step 6); engrave it last.";

/// What one `create` call asked: (flag, two optional numbers).
type SpyCall = (bool, Option<u32>, Option<u32>);

/// The real `api::create`, recording what each call asked.
#[derive(Default)]
struct Spy {
    seen: Mutex<Vec<SpyCall>>,
}

impl CreateApi for Spy {
    fn create(
        &self,
        req: CreateRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        self.seen
            .lock()
            .unwrap()
            .push((req.root_label_set_id, req.height, req.time));
        refugium_view::create::RealApi.create(req, network, io)
    }
}

/// An api that answers like the real one but changes the card's first string.
struct Changing(Spy);

impl CreateApi for Changing {
    fn create(
        &self,
        req: CreateRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        let mut o = self.0.create(req, network, io);
        if let Ok((_, Some(card))) = &mut o.result {
            card.strings[0].push('x');
        }
        o
    }
}

/// The example exported, its hand-back read and a card Minted by the real api.
fn minted_model(api: &dyn CreateApi) -> (CreateModel, TempDir) {
    let (mut m, dir) = exported_model(Platform::Linux);
    let hb = m.offline_return_path().unwrap();
    put_result(&m, &hb, HANDBACK_FIXTURE);
    assert_eq!(
        read_confirmed(&mut m, None),
        refugium_view::create::sitting::ReadOutcome::Read
    );
    m.set_sibling_tick(true);
    let (mut node, sc) = synced_pair();
    let mut core = sc.clone();
    big(|| m.mint(&mut node, &mut core, &FixedClock(1_790_986_000), api)).unwrap();
    assert!(m.minted().is_some(), "a card");
    (m, dir)
}

/// Every kit card's notes, in order.
fn kit_notes(m: &CreateModel) -> Vec<String> {
    (0..).map_while(|i| m.kit_save_text(i)).collect()
}

#[test]
fn w2_label_offer() {
    let spy = Spy::default();
    let (mut m, _dir) = minted_model(&spy);
    let first = spy.seen.lock().unwrap().clone();
    assert_eq!(first.len(), 1);
    assert!(!first[0].0, "the Mint asks no label");
    // The offer, then T24's warning with its two actions; neither runs a request.
    let offer = m.label_offer().expect("the offer");
    assert_eq!(offer.action, "Add root 1's label plate");
    assert_eq!(offer.body, W2_L_01);
    let confirm = m.label_confirm().expect("T24's warning");
    assert_eq!(confirm.warning, mr_codec::error::t24_label_warning(1));
    assert_eq!(confirm.add, "Add the label plate");
    assert_eq!(confirm.cancel, "Cancel");
    assert_eq!(
        spy.seen.lock().unwrap().len(),
        1,
        "Cancel and the warning run nothing"
    );
    // A reload through the draft and the replay, then a new clock: the run still uses the
    // first Mint's tip and clock, so the card is the same.
    let card = m.minted().unwrap().clone();
    let draft = m.to_draft();
    let replay = m.mint_replay().unwrap();
    let kit_notes_text = m.save_text().unwrap();
    let before = kit_notes(&m);
    let call = CreateModel::replay_call(&draft, &replay).unwrap();
    let done = big(|| refugium_view::create::run_replay(call, &spy));
    let mut m2 = CreateModel::new()
        .replayed(
            &draft,
            &replay,
            done,
            &card.strings.join("\n"),
            &card.digest,
            &kit_notes_text,
        )
        .expect("the reloaded item");
    m2.set_now(1_790_999_999);
    assert!(m2.label_offer().is_some(), "the offer after the reload");
    let n = spy.seen.lock().unwrap().len();
    assert_eq!(big(|| m2.add_label_plate(&spy)), LabelOutcome::Added);
    let seen = spy.seen.lock().unwrap().clone();
    assert_eq!(seen.len(), n + 1);
    let last = seen.last().unwrap();
    assert!(last.0, "root_label_set_id");
    assert_eq!(
        last.1,
        u32::try_from(card.tip.blocks).ok(),
        "the first Mint's height"
    );
    assert_eq!(last.2, u32::try_from(card.tip.mediantime).ok(), "its time");
    let after = m2.minted().unwrap();
    assert_eq!(after.set_id, card.set_id, "the same set id");
    assert_eq!(after.strings, card.strings, "the same card");
    assert_eq!(m2.label_added_text(), Some(W2_L_03));
    assert!(m2.label_offer().is_none(), "added: no offer");
    assert_ne!(kit_notes(&m2), before, "step 6's kits are the second run's");
    // The label run in the first model, with the same result.
    assert_eq!(big(|| m.add_label_plate(&spy)), LabelOutcome::Added);
    assert_eq!(kit_notes(&m), kit_notes(&m2));
    // A changed card is refused: W2-L-02, the card and its kits stay, nothing else changes.
    let (mut m3, _d3) = minted_model(&spy);
    let kept = kit_notes(&m3);
    let changing = Changing(Spy::default());
    assert_eq!(
        big(|| m3.add_label_plate(&changing)),
        LabelOutcome::Refused(W2_L_02_CARD1.to_owned())
    );
    assert_eq!(m3.label_refusal().as_deref(), Some(W2_L_02_CARD1));
    assert_eq!(kit_notes(&m3), kept);
    assert!(m3.label_offer().is_some(), "the offer stays");
    assert_eq!(m3.label_added_text(), None);
    // No card, no offer.
    let (m4, _d4) = exported_model(Platform::Linux);
    assert!(m4.label_offer().is_none() && m4.label_confirm().is_none());
}

/// PROBE s1 (review only): W2-L-03 shows only while step 6's kits are a label run's.
#[test]
fn probe_s1_label_after_remint() {
    let spy = Spy::default();
    let (mut m, _dir) = minted_model(&spy);
    assert_eq!(big(|| m.add_label_plate(&spy)), LabelOutcome::Added);
    let with_label = kit_notes(&m);
    // A change at steps 1 to 4 that keeps the plan's bytes: Alice's name.
    let a = m.people()[0];
    m.set_person_name(a, "Alicia");
    assert!(m.minted().is_none(), "the card is cleared");
    if let Some(c) = m.anchor_call_due() {
        let d = big(|| refugium_view::create::run_path_call(c, &spy));
        m.finish_anchor_call(d);
    }
    let (mut node, sc) = synced_pair();
    let mut core = sc.clone();
    big(|| m.mint(&mut node, &mut core, &FixedClock(1_790_986_000), &spy)).unwrap();
    assert!(m.minted().is_some(), "a second card");
    let now = kit_notes(&m);
    eprintln!(
        "PROBE label_added_text={:?} offer={} kits_equal_label_run={}",
        m.label_added_text(),
        m.label_offer().is_some(),
        now == with_label
    );
    assert!(
        m.label_added_text().is_none() || now == with_label,
        "W2-L-03 only with the label run's kits"
    );
}

/// W2-11: an item reopened with its label plate added shows W2-L-03 and no offer.
#[test]
fn w2_label_added_survives_reload() {
    let spy = Spy::default();
    let (mut m, _dir) = minted_model(&spy);
    assert_eq!(big(|| m.add_label_plate(&spy)), LabelOutcome::Added);
    assert_eq!(m.label_added_text(), Some(W2_L_03));
    let card = m.minted().unwrap().clone();
    let draft = m.to_draft();
    let replay = m.mint_replay().unwrap();
    let kit_notes_text = m.save_text().unwrap();
    let call = CreateModel::replay_call(&draft, &replay).unwrap();
    let done = big(|| refugium_view::create::run_replay(call, &spy));
    let m2 = CreateModel::new()
        .replayed(
            &draft,
            &replay,
            done,
            &card.strings.join("\n"),
            &card.digest,
            &kit_notes_text,
        )
        .expect("the reloaded item");
    assert_eq!(
        m2.label_added_text(),
        Some(W2_L_03),
        "the label plate is added after the reload"
    );
    assert!(m2.label_offer().is_none(), "added: no offer");
}

// ---- The phone wallet (phase B; §W2-12) --------------------------------------------------

/// The four `hot-key` values of seed B's child 24/5 (the hot-wallet test vectors).
const HOT_KEYS: [&str; 4] = [
    "[7fc514ac/86h/1h/0h]tpubDDGBaz5h4AZkrcUF5YBYqmTxvKDdZV3bqCgW59fmgdbcKLRA1rkCsWg26WawgoBYDXeoNu3NDaLxbbxKoDr5B9NZdqaALfsPRUyn5cqLDg1",
    "[7fc514ac/84h/1h/0h]tpubDCvoHhSAPYRVn5ozh4NB9Ak1PHa2XnRuBSYAkPykEskARouivBtAbT5SC5UTsUKhhom3C6sJPxAxiJtBgwo3RuHCk5tUZowWVWdQTvVbTjY",
    "[7fc514ac/49h/1h/0h]tpubDD1gJWZgci2NPHGNCZdpz8uJJos2K2hSyuLNkkbxm25zGTeKJvCCipPVHMyQXVA81Mknmsgm8XnywXY7iUxZMjfEHJyLpPU3hYCLVqCP863",
    "[7fc514ac/44h/1h/0h]tpubDC6xBU757D6K21qHLnYvDSCszvFcjTXfiBQCVTCuid8WJbss6YoBMhoHUBEB9vMy64eBeP812tTX6rqqAmgusmEbGw6pQHskLUsQbMvWoZk",
];
/// Seed B's seat 0 record (the vectors' REC0).
const REC0_XPUB: &str = "tpubDDdi2r5yUWu5vCM9JqCGnynmaiofgwwU3p2B3ohankCUcxesyaoqZw5RgKgrgBdQVoB3XQHkytuAZHHNQkbBVTU9dgNzHFBM3bLoKpDD3YH";

fn sha_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A hand-back answering the exported plan of `m` (keys B, C and a third key), the fixture's
/// records by seat; with `hot` its `hot` block.
fn hot_handback(m: &CreateModel, hot: Option<mr_codec::sitting::handback::Hot>) -> Vec<u8> {
    use mr_codec::sitting::{handback, plan};
    let plan_bytes = m.exported_plan().unwrap();
    let p = plan::parse(plan_bytes).unwrap();
    let mut h = handback::parse(HANDBACK_FIXTURE.as_bytes()).unwrap();
    h.plan_id = p.plan_id.clone();
    h.plan_sha256 = sha_hex(plan_bytes);
    if p.roots.is_empty() {
        h.roots.clear();
    }
    h.hot = hot;
    for (hk, pk) in h.keys.iter_mut().zip(&p.keys) {
        hk.letter = pk.letter.unwrap();
        hk.verified = true;
    }
    handback::write(&h)
}

/// mr#267 (mr `HandBack::check_plan_coverage`, ST-V-10): a hand-back answering the plan mr-gui
/// exported passes the plan-coverage check, and one whose root lacks a planned grown child is
/// refused, as `mr-sitting verify` refuses it before any prompt. The check does not exist at the
/// earlier pin d61c4841 (this file then fails to compile), so the row is RED there.
#[test]
fn w2_handback_plan_coverage_mr267() {
    use mr_codec::sitting::{handback, plan};
    // A phone wallet makes the plan's grown root 1 (as the cross-repo row's plan has it).
    let (m, _dir) = exported_model_with(Platform::Linux, true);
    let p = plan::parse(m.exported_plan().unwrap()).unwrap();
    let mut h = handback::parse(&hot_handback(&m, None)).unwrap();
    assert!(!h.roots.is_empty() && !h.roots[0].children.is_empty());
    let whole = h.check_plan_coverage(&p);
    assert_eq!(whole, Ok(()), "the whole hand-back covers its plan");
    h.roots[0].children.pop();
    let err = h.check_plan_coverage(&p).unwrap_err();
    assert!(
        err.starts_with("root 1 differs from its planned children"),
        "{err}"
    );
}

#[test]
fn w2_hot_mint_real() {
    use mr_codec::sitting::{closing, handback};
    use refugium_view::create::menu::seeds::{Make, SeedId, SeedKind};
    let (mut m, dir) = exported_model_open(Platform::Linux, false, false);
    // Every seed drawn, Carol's seed on letter E (child 24/5's letter is D, which a seat's
    // letter must not be), a phone wallet for Alice's seed.
    for s in m.build_seeds() {
        assert!(m.set_seed_make(s, Make::Draws) || m.seed_make(s) == Some(Make::Draws));
    }
    let carol = SeedId {
        n: 1,
        person: m.people()[2],
        kind: SeedKind::Heir,
    };
    assert!(m.set_seed_letter(carol, 'E'));
    assert!(m.set_phone_wallet(true));
    let node = Node::new(
        Network::signet(),
        PathBuf::from("/nonexistent/signet/.cookie"),
    );
    let out = m.export_plan(&node, &PathApi(Mutex::new(())));
    assert!(matches!(out, ExportOutcome::Written(_)), "{out:?}");
    let plan_bytes = m.exported_plan().unwrap().to_vec();
    let text = String::from_utf8(plan_bytes.clone()).unwrap();
    assert!(text.contains("hot-taken C,E"), "{text}");
    // Key B is seed B of the vectors (fp 863fd901); its hot child is 24/5 (letter D).
    let mut h = handback::parse(&hot_handback(&m, None)).unwrap();
    h.keys[0].fingerprint = "863fd901".to_owned();
    h.keys[0].records[0].fingerprint = "863fd901".to_owned();
    h.keys[0].records[0].xpub = REC0_XPUB.to_owned();
    h.hot = Some(handback::Hot {
        letter: 'B',
        words: 24,
        index: 5,
        word1: "D".to_owned(),
        parent_passphrase: false,
        seat: None,
        keys: HOT_KEYS.map(str::to_owned).to_vec(),
        verified: Some(true),
    });
    approve_example(&mut m);
    let at = m.offline_return_path().unwrap();
    put_result(&m, &at, &String::from_utf8(handback::write(&h)).unwrap());
    assert_eq!(
        read_confirmed(&mut m, None),
        refugium_view::create::sitting::ReadOutcome::Read
    );
    m.set_sibling_tick(true);
    let (mut node, sc) = synced_pair();
    let mut core = sc.clone();
    big(|| {
        m.mint(
            &mut node,
            &mut core,
            &FixedClock(1_790_986_000),
            &refugium_view::create::RealApi,
        )
    })
    .unwrap();
    let why: Vec<String> = m
        .mint_shown()
        .map(|s| s.panel().lines().iter().map(|l| l.text.clone()).collect())
        .unwrap_or_default();
    let card = m
        .minted()
        .unwrap_or_else(|| panic!("a card (code 0): {why:?}"));
    assert!(!card.strings.is_empty());
    // The closing file: one `arg` per seat of key B after `--keys`, no `KEY_` word, the hot
    // words and no `--set-id`.
    let i8 =
        closing::parse_i8(&std::fs::read(m.sit_command().unwrap().closing.unwrap().0).unwrap())
            .unwrap();
    let at = i8.args.iter().position(|a| a == "--keys").unwrap();
    assert!(
        i8.args[at + 1].starts_with("@0=[863fd901/"),
        "{:?}",
        i8.args
    );
    assert_eq!(i8.args[at + 2], "--hot-record");
    assert!(
        !i8.args.iter().any(|a| a.starts_with("KEY_")),
        "{:?}",
        i8.args
    );
    assert!(!i8.args.iter().any(|a| a == "--set-id"));
    assert!(i8.args.iter().any(|a| a == "B/24/5"));
    let hk = i8.args.iter().position(|a| a == "--hot-key").unwrap();
    // mr prints the hot keys' paths with `'` for a hardened step.
    let printed = HOT_KEYS.map(|k| {
        let (head, xpub) = k.split_once(']').unwrap();
        format!("{}]{xpub}", head.replace('h', "'"))
    });
    assert_eq!(&i8.args[hk + 1..hk + 5], printed);
    assert_eq!(i8.cards, card.strings);
    drop(dir);
}

#[test]
fn w2_spawn_slow_format_probe_never_passes_the_plan() {
    let d = stubs();
    script(
        &d.0,
        "mr-sitting",
        r#"if [ "$1" = --sitting-format ]; then
    echo refugium-offline-sitting-3
    sleep 30 &
    echo $! > "$(dirname "$0")/child"
    wait
    exit 0
fi
touch "$(dirname "$0")/plan-passed""#,
    );
    let start = std::time::Instant::now();
    assert_eq!(
        sitting_spawn::launch(&snapshot(&search(&d), &[]), &command()),
        Launch::EndedEarly("exit status 64".to_owned())
    );
    let took = start.elapsed().as_secs();
    assert!((10..20).contains(&took), "{took} s");
    assert!(!d.0.join("plan-passed").exists());
    let output = std::fs::read_to_string(d.0.join("term.out")).unwrap();
    assert!(output.ends_with(&format!("{W2_SI_09}{PROMPT}")));
    // What the probe started ended with it (a zombie waits for its reaper only).
    let child = std::fs::read_to_string(d.0.join("child")).unwrap();
    let stat = std::fs::read_to_string(format!("/proc/{}/stat", child.trim()));
    assert!(
        stat.as_ref().map_or(true, |s| s.contains(") Z ")),
        "{stat:?}"
    );
}

/// The wallet keeps the time itself: a computer without `/usr/bin/timeout` (NixOS) still
/// starts a sitting. The script names no program but `env` by its path.
#[test]
fn w2_spawn_script_needs_no_other_program() {
    assert_eq!(SCRIPT.matches("/usr/bin/").count(), 1);
    assert!(SCRIPT.contains("/usr/bin/env -i"));
    assert!(!SCRIPT.contains("timeout"));
    assert_eq!(SCRIPT, sitting_spawn::SCRIPT);
}

#[test]
fn w2_spawn_requires_matching_format_before_passing_plan() {
    for result in [
        "exit 64",
        "exit 126",
        "exit 127",
        "echo legacy",
        // The approval of the release before this one.
        "echo refugium-offline-sitting-2",
        "echo refugium-offline-sitting-3; exit 2",
        "echo refugium-offline-sitting-4",
        "echo refugium-offline-sitting-30",
        "echo refugium-offline-sitting-3-extra",
        r"printf 'refugium-offline-sitting-3\r\n'",
        "echo refugium-offline-sitting-3; echo extra",
        "exit 0",
    ] {
        let d = stubs();
        let env = snapshot(&search(&d), &[]);
        script(
            &d.0,
            "mr-sitting",
            &format!(
                r#"d=$(dirname "$0")
if [ "$#" = 1 ] && [ "$1" = --sitting-format ]; then {result}; exit 0; fi
touch "$d/plan-passed"
exit 0"#
            ),
        );
        assert_eq!(
            sitting_spawn::launch(&env, &command()),
            Launch::EndedEarly("exit status 64".to_owned())
        );
        assert!(!d.0.join("plan-passed").exists());
        let output = std::fs::read_to_string(d.0.join("term.out")).unwrap();
        assert!(output.ends_with(&format!("{W2_SI_09}{PROMPT}")));
        assert!(output.ends_with(PROMPT));
    }
}

#[test]
#[cfg(target_os = "linux")]
fn w2_spawn_format_probe_is_private_quiet_and_sit_only() {
    let d = stubs();
    let env = snapshot(&search(&d), &[]);
    script(
        &d.0,
        "x-terminal-emulator",
        &TERMINAL.replace("2>/dev/null", "2>\"$d/terminal.err\""),
    );
    script(
        &d.0,
        "mr-sitting",
        r#"d=$(dirname "$0")
printf '%s\n' "$1" >> "$d/calls"
if [ "$1" = --sitting-format ]; then
    [ -z "$PROBE_SENTINEL" ] || exit 1
    [ "$(readlink /proc/$$/fd/0)" = /dev/null ] || exit 1
    [ "$(readlink /proc/$$/fd/2)" = /dev/null ] || exit 1
    echo refugium-offline-sitting-3
fi"#,
    );
    // The probe gets none of the wallet's own variables.
    // SAFETY: nextest runs this test alone in its process; no other thread reads the variable.
    unsafe { std::env::set_var("PROBE_SENTINEL", "1") };
    assert_eq!(sitting_spawn::launch(&env, &command()), Launch::Started);
    let args = ["verify", "--plan", "/x/plan.txt", "--hot"].map(str::to_owned);
    assert_eq!(sitting_spawn::launch_args(&env, &args), Launch::Started);
    assert_eq!(
        lines(&d.0.join("calls")),
        ["--sitting-format", "sit", "verify"]
    );
}

#[test]
fn w2_spec_holds_the_format_warning_and_launcher() {
    let spec = include_str!("../../../design/SPEC_w2_mr_gui_sitting.md");
    let warning = format!("| W2-SI-09 | body | `{}` |", W2_SI_09.trim_end());
    assert!(spec.lines().any(|line| line == warning));
    assert!(spec.contains(&format!(" -e /bin/sh -c '{SCRIPT}' sh <search path>")));
}
