//! The two `api::create` calls of Create (UI §8.3): step 3's path line, at
//! the session tip with no Core call (MD24-8), and step 4's Mint, a job whose
//! first call is `getblockchaininfo` (§4.2.1 jobs table; row R14). Each runs
//! on a thread the caller gives `STACK_BYTES` of stack (§4.1.1 "Calling
//! convention"); the model takes the result back on its own thread.

use mr_codec::api::{
    self, CreateRequest, Io, KeyRequest, MintedCard, Network, Outcome, ScriptedIo,
};
use refugium_node::core::{Core, Method};
use refugium_node::identity::Identity;
use refugium_node::job::{JobEnd, JobRun};
use refugium_node::node::{Clock, Ticket, Tip};

use super::{Consent, set_end_words};
use crate::mr_panel::Panel;

/// Default network used by the standalone Signet examples.
pub const NETWORK: Network = Network::Signet;

/// `api::create`, as Create calls it: the real call in the app, a recording
/// or constructing stand-in in tests.
pub trait CreateApi: Send + Sync {
    /// One `api::create` call.
    fn create(
        &self,
        req: CreateRequest,
        network: Network,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>>;
}

/// The real `mr_codec::api::create`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RealApi;

impl CreateApi for RealApi {
    fn create(
        &self,
        req: CreateRequest,
        network: Network,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        api::create(req, network, io)
    }
}

/// The request fields steps 1 to 4 set (§8.3 "Step by step"), as plain data
/// a worker thread can take.
#[derive(Clone, Debug, Default)]
pub(crate) struct Inputs {
    pub(crate) template_preset: Option<String>,
    pub(crate) preset: Option<String>,
    pub(crate) role: Vec<String>,
    pub(crate) seat_map: String,
    pub(crate) heir_card: Vec<String>,
    pub(crate) keys: Vec<String>,
    /// `same_seed`, `reorder_slot`, `lockup_slot`, `lockup_no_window`,
    /// `hot_cold_seed`, `accept_set_end`.
    pub(crate) consents: [bool; 6],
    /// Build my own: the Creator's seed letter M and emergency key letter E, as the
    /// request's seat map has them (S6-4).
    pub(crate) creator_letters: Option<(Option<char>, Option<char>)>,
    /// Build my own: what the shapes file is written from at the call's tip.
    pub(crate) shapes: Option<ShapesSource>,
    /// W2: the hand-back's bytes when it has a `root` block (§W2-9 `root_record`).
    pub(crate) root_record: Option<Vec<u8>>,
    /// W2: a Co-signer seed is grown (§W2-9 `accept_grown_cosigner`).
    pub(crate) accept_grown_cosigner: bool,
    /// W2 phase B: the hand-back's `hot` block as `create` takes it (§W2-12).
    pub(crate) hot: Option<HotRequest>,
}

/// The `hot_*` fields a Mint sends (§W2-12 "The hand-back's `hot` block").
#[derive(Clone, Debug, Default)]
pub(crate) struct HotRequest {
    /// `hot_child`: `<L>:<len>`.
    pub(crate) child: String,
    /// `hot_record`: `<L>/<len>/<i>=<C>`.
    pub(crate) record: String,
    /// `hot_key`: I2's `hot-key` values.
    pub(crate) keys: Vec<String>,
    /// `hot_parent_passphrase`.
    pub(crate) parent_passphrase: bool,
    /// `hot_parent_fp`: key `<L>`'s fingerprint.
    pub(crate) parent_fp: String,
    /// `first_hot_child`: `<L>`.
    pub(crate) first: String,
    /// The label `create` asks for on stdin: the device that holds the hot child.
    pub(crate) device: String,
}

impl Inputs {
    /// What `create` reads on stdin: the phone wallet's device name, one line, when the
    /// request has a hot child (`create`'s last question), else nothing.
    pub(crate) fn stdin(&self) -> String {
        self.hot
            .as_ref()
            .map_or_else(String::new, |h| format!("{}\n", h.device))
    }
}

/// Build my own's plane, as the shapes file (S4-8) is written from it.
#[derive(Clone, Debug)]
pub(crate) struct ShapesSource {
    pub(crate) people: crate::create::menu::people::People,
    pub(crate) plane: crate::create::menu::plane::Plane,
    pub(crate) advanced: bool,
    pub(crate) now: u64,
}

/// The next shapes-file counter (per process).
static SHAPES_NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Whether [`write_temp`] may use memory (SPEC_no_trace 4.8). Tests turn it off.
static MEMORY_FILES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Tests only: `false` makes every working file a file in the temporary folder, as on a system with
/// no memory files. For the whole process.
#[doc(hidden)]
pub fn set_memory_files(on: bool) {
    MEMORY_FILES.store(on, std::sync::atomic::Ordering::Relaxed);
}

#[cfg(target_os = "linux")]
const MEMORY_DIR: &str = "/proc/self/fd/";

/// `bytes` in a file that is only in this process's memory; `None` when the system gives none.
#[cfg(target_os = "linux")]
fn write_memory(prefix: &str, bytes: &[u8]) -> Option<std::path::PathBuf> {
    use std::io::Write;
    use std::os::fd::{FromRawFd, IntoRawFd};
    if !std::path::Path::new(MEMORY_DIR).exists() {
        return None;
    }
    let name = std::ffi::CString::new(prefix).ok()?;
    // SAFETY: `name` ends with a nul and lives for the call.
    let fd = unsafe { libc::memfd_create(name.as_ptr(), libc::MFD_CLOEXEC) };
    if fd < 0 {
        return None;
    }
    // SAFETY: the call gave `fd`, and nothing else has it.
    let mut f = unsafe { std::fs::File::from_raw_fd(fd) };
    f.write_all(bytes).ok()?;
    // Open until [`drop_temp`].
    Some(std::path::PathBuf::from(format!(
        "{MEMORY_DIR}{}",
        f.into_raw_fd()
    )))
}

/// Take back a file that [`write_temp`] made: memory is given back, a file is removed.
fn drop_temp(path: &std::path::Path) {
    #[cfg(target_os = "linux")]
    if let Some(fd) = (path.to_str())
        .and_then(|p| p.strip_prefix(MEMORY_DIR))
        .and_then(|n| n.parse().ok())
    {
        use std::os::fd::FromRawFd;
        // SAFETY: only `write_memory` makes such a path; it left the number open, and each path is
        // dropped once.
        drop(unsafe { std::os::fd::OwnedFd::from_raw_fd(fd) });
        return;
    }
    let _ = std::fs::remove_file(path);
}

/// A new working file holding `text` (taken back by [`call`] after the `api::create` call
/// returns).
fn write_shapes(text: &str) -> Option<std::path::PathBuf> {
    write_temp("refugium-shapes", text.as_bytes())
}

/// A new working file holding `bytes`, for [`drop_temp`]: in memory on Linux; elsewhere, and when
/// there is none, a file `<prefix>-<pid>-<n>.txt` under the OS temporary directory.
fn write_temp(prefix: &str, bytes: &[u8]) -> Option<std::path::PathBuf> {
    #[cfg(target_os = "linux")]
    if MEMORY_FILES.load(std::sync::atomic::Ordering::Relaxed)
        && let Some(path) = write_memory(prefix, bytes)
    {
        return Some(path);
    }
    use std::io::Write;
    use std::sync::atomic::Ordering;
    // A stale file of the same name (a killed process with a reused pid) is
    // skipped, never overwritten: create_new fails with AlreadyExists.
    for _ in 0..1000 {
        let path = std::env::temp_dir().join(format!(
            "{prefix}-{}-{}.txt",
            std::process::id(),
            SHAPES_NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match crate::saveload::file::private(
            std::fs::OpenOptions::new().write(true).create_new(true),
        )
        .open(&path)
        {
            Ok(mut f) => {
                if f.write_all(bytes).is_err() {
                    // A half-written file is not left behind (closed first,
                    // so Windows can remove it).
                    drop(f);
                    let _ = std::fs::remove_file(&path);
                    return None;
                }
                return Some(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return None,
        }
    }
    None
}

/// Build my own: the shapes file could not be written, so `api::create` is not
/// called (a request without it would be refused by mr for another reason).
pub(crate) const SHAPES_FILE_TEXT: &str = refugium_words::create::SHAPES_FILE_TEXT;

/// The least seconds a Secondary heir path's Date may lie past the tip's time
/// (455 days, plus the 65,535-unit older() granularity; U9, S4-9).
const SECONDARY_DATE_GAP: u64 = 39_321_000;

impl Inputs {
    /// What the `hot_cold_seed` box says for a Mint at `tip`: the seeds, or the flag when
    /// the wallet names none ([`CreateModel::hot_cold_label`] at the same tip).
    pub(super) fn hot_cold_words(&self, tip: Tip) -> String {
        self.shapes
            .as_ref()
            .and_then(|s| {
                let seeds = crate::create::menu::consent::hot_cold_seeds(
                    &s.people,
                    &s.plane,
                    tip.blocks,
                    tip.mediantime,
                    s.now,
                );
                (!seeds.is_empty()).then(|| {
                    crate::create::menu::consent::hot_cold_label(&s.people, &s.plane, &seeds)
                })
            })
            .unwrap_or_else(|| Consent::HotColdSeed.flag().to_owned())
    }

    /// Build my own, before the call (S4-9): the text of the first Secondary
    /// heir path whose Date lies under [`SECONDARY_DATE_GAP`] s past the
    /// tip's time, in refuge and path order.
    pub(crate) fn secondary_date_refusal(&self, tip: Tip) -> Option<String> {
        let s = self.shapes.as_ref()?;
        for r in s.plane.ordered() {
            for id in s.plane.paths(r.id) {
                let p = s.plane.path(id)?;
                if p.kind() != crate::create::menu::path::PathKind::SecondaryHeir
                    || p.nb_counts(s.now) != Some(crate::create::menu::path::NbMode::Date)
                {
                    continue;
                }
                let date = p.after_value(tip.blocks, s.now)?;
                if date < tip.mediantime.saturating_add(SECONDARY_DATE_GAP) {
                    return Some(refugium_words::create::spending_path_of_its_date_must(
                        s.plane.path_number(id)?,
                        s.plane.name(r.id),
                    ));
                }
            }
        }
        None
    }

    /// A preset heir path's absolute deadline against the tip (Brian 2026-12-06): each path of
    /// the plane that carries one, as (path number, refuge name, deadline, least blocks past
    /// the tip). The least is the custom path's own lower Not-before: 1 block, and 65,535 for
    /// a secondary heir.
    fn catalog_deadlines(&self, tip: Tip) -> Vec<(usize, String, u64, u64)> {
        let Some(s) = self.shapes.as_ref() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for r in s.plane.ordered() {
            for id in s.plane.paths(r.id) {
                let Some(p) = s.plane.path(id) else { continue };
                if !p.catalog_deadline {
                    continue;
                }
                let (Some(deadline), Some(number)) =
                    (p.after_value(tip.blocks, s.now), s.plane.path_number(id))
                else {
                    continue;
                };
                let least = if p.kind() == crate::create::menu::path::PathKind::SecondaryHeir {
                    65_535
                } else {
                    1
                };
                out.push((number, s.plane.name(r.id).to_owned(), deadline, least));
            }
        }
        out
    }

    /// Before the call: the text of the first preset heir deadline that is not far enough past
    /// the tip for the custom path's own Not-before rule.
    pub(crate) fn catalog_deadline_refusal(&self, tip: Tip) -> Option<String> {
        self.catalog_deadlines(tip)
            .into_iter()
            .find(|(_, _, deadline, least)| *deadline < tip.blocks.saturating_add(*least))
            .map(|(number, name, deadline, least)| {
                let how = if least == 1 {
                    "after".to_owned()
                } else {
                    refugium_words::create::at_least_blocks_after(
                        crate::create::menu::path::commas(least),
                    )
                };
                refugium_words::create::spending_path_of_its_earliest_spending(
                    tip.blocks, number, &name, deadline, &how,
                )
            })
    }

    /// The warning lines for a preset heir deadline less than 144 blocks past the tip (about a
    /// day): allowed, never quiet.
    pub(crate) fn catalog_deadline_warnings(&self, tip: Tip) -> Vec<String> {
        self.catalog_deadlines(tip)
            .into_iter()
            .filter(|(_, _, deadline, least)| {
                *deadline >= tip.blocks.saturating_add(*least)
                    && *deadline < tip.blocks.saturating_add(144)
            })
            .map(|(number, name, deadline, _)| {
                let gap = deadline - tip.blocks;
                format!(
                    "warning: Spending path {number} of {name}: its earliest spending block {deadline} is only {gap} {} the current block {}, less than about a day (144 blocks). The heir could spend almost as soon as the wallet exists. Pick a later block unless that is what you mean.",
                    if gap == 1 { refugium_words::create::BLOCK_AFTER } else { refugium_words::create::BLOCKS_AFTER },
                    tip.blocks
                )
            })
            .collect()
    }

    fn needs_shapes(&self) -> bool {
        self.shapes.is_some()
    }

    /// The request at `tip`; with `keys` false, `keys.keys` stays empty
    /// (step 3's path line). Every other field is `CreateRequest::default()`'s
    /// (§8.3 "Fields left at their default").
    pub(crate) fn request(&self, tip: Option<Tip>, keys: bool) -> CreateRequest {
        let mut r = CreateRequest::default();
        r.template_preset = self.template_preset.clone();
        r.preset = self.preset.clone();
        r.accept_grown_cosigner = self.accept_grown_cosigner;
        if keys && let Some(b) = &self.root_record {
            // §W2-9: written first; a failure ends the request here (the caller refuses).
            let Some(path) = write_temp("refugium-handback", b) else {
                return r;
            };
            r.root_record = Some(path);
            r.root_first_card = true;
        }
        if let Some(s) = &self.shapes {
            let height = tip.map_or(0, |t| t.blocks);
            let text = crate::create::menu::derive::shapes_file(
                &s.people, &s.plane, s.advanced, height, s.now,
            );
            r.shapes = write_shapes(&text);
        }
        if keys && let Some(h) = &self.hot {
            r.hot_child = Some(h.child.clone());
            r.hot_record = vec![h.record.clone()];
            r.hot_key.clone_from(&h.keys);
            r.hot_parent_passphrase =
                Some(if h.parent_passphrase { "yes" } else { "no" }.to_owned());
            r.hot_parent_fp = Some(h.parent_fp.clone());
            r.first_hot_child = vec![h.first.clone()];
        }
        r.role = self.role.clone();
        r.seat_map = Some(self.seat_map.clone());
        r.heir_card = self.heir_card.clone();
        // §8.3 [D24-E24]: every call attests; a Mint runs only while the
        // other-cards tick is ticked (Mint's gate).
        r.no_other_cards_on_these_paths = true;
        if keys {
            r.keys = KeyRequest {
                keys: self.keys.clone(),
                ..KeyRequest::default()
            };
        }
        if let Some(t) = tip {
            r.height = u32::try_from(t.blocks).ok();
            r.time = u32::try_from(t.mediantime).ok();
        }
        let [
            same_seed,
            reorder_slot,
            lockup_slot,
            lockup_no_window,
            hot_cold_seed,
            accept_set_end,
        ] = self.consents;
        r.hot_cold_seed = hot_cold_seed;
        r.accept_set_end = accept_set_end;
        r.same_seed = same_seed;
        r.reorder_slot = reorder_slot;
        r.lockup_slot = lockup_slot;
        r.lockup_no_window = lockup_no_window;
        r
    }
}

/// What one `api::create` call gave, as the model keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Called {
    pub(crate) code: u8,
    pub(crate) panel: Panel,
    pub(crate) stdout: Vec<String>,
    pub(crate) card: Option<MintedCard>,
    /// The request's tip (`run_mint`: the job's read; `run_path_call`: the
    /// session tip), kept with a Minted card [D24-E27].
    pub(crate) tip: Option<Tip>,
    /// The request's `keys.keys`, kept with a Minted card (Create's finish plates them, D1b).
    pub(crate) keys: Vec<String>,
}

impl Called {
    /// Whether this is the path call's expected result (§8.3 "The path for each
    /// seat"): mr's "create needs a key for every seat" refusal, which mr-codec
    /// classes as an invalid input (exit-code spec §7g, §7k: the INVALID bit,
    /// decoded, never the whole number).
    pub(crate) fn is_path_refusal(&self) -> bool {
        use mr_codec::app::exit_codes::{Bits, INVALID};
        Bits::from_code(self.code).is_some_and(|b| b.contains(INVALID))
    }

    /// The code a result is shown under: a code 0 that gave no card (or not
    /// the path line) is shown as usage (§4.1.1, fails closed).
    pub(crate) fn shown_code(&self) -> u8 {
        use mr_codec::app::exit_codes::{OK, USAGE};
        if self.code == OK { USAGE } else { self.code }
    }
}

/// One call, on the calling thread, with `ScriptedIo::new("")` (§4.1.1 "The
/// `Io`").
pub(crate) fn call(
    api: &dyn CreateApi,
    req: CreateRequest,
    tip: Option<Tip>,
    stdin: &str,
) -> Called {
    let mut io = ScriptedIo::new(stdin);
    let shapes = req.shapes.clone();
    let root_record = req.root_record.clone();
    let keys = req.keys.keys.clone();
    let o = api.create(req, crate::restore::session_network(), &mut io);
    for f in [shapes, root_record].into_iter().flatten() {
        drop_temp(&f);
    }
    let panel = Panel::of(&o, &io);
    let stdout = o.stdout().lines().map(str::to_owned).collect();
    let code = o.code();
    let card = o.result.ok().and_then(|(_, c)| c);
    Called {
        code,
        panel,
        stdout,
        card,
        tip,
        keys,
    }
}

/// `call` through `api::create_typed`: the same `Called` and the kits the run captured. The
/// finalizer (spec 4.3) takes `refuges` and the Executor-mode heirs from them, so the run is
/// always the real codec.
fn call_typed(
    req: CreateRequest,
    tip: Option<Tip>,
    stdin: &str,
) -> (Called, Vec<api::typed::KitView>) {
    let mut io = ScriptedIo::new(stdin);
    let shapes = req.shapes.clone();
    let root_record = req.root_record.clone();
    let keys = req.keys.keys.clone();
    let t = api::create_typed(req, crate::restore::session_network(), &mut io);
    for f in [shapes, root_record].into_iter().flatten() {
        drop_temp(&f);
    }
    let o = t.outcome;
    let panel = Panel::of(&o, &io);
    let stdout = o.stdout().lines().map(str::to_owned).collect();
    let code = o.code();
    let card = o.result.ok().and_then(|(_, c)| c);
    (
        Called {
            code,
            panel,
            stdout,
            card,
            tip,
            keys,
        },
        t.kits,
    )
}

/// `mint_at_tip` through `create_typed` (the finalizer's minting call, spec 4.3).
pub(super) fn mint_typed_at_tip(
    inputs: &Inputs,
    tip: Tip,
) -> Result<(Called, Vec<api::typed::KitView>), String> {
    if let Some(reason) = inputs.secondary_date_refusal(tip) {
        return Err(reason);
    }
    if let Some(reason) = inputs.catalog_deadline_refusal(tip) {
        return Err(reason);
    }
    let request = checked_mint_request(inputs, tip)?;
    Ok(call_typed(request, Some(tip), &inputs.stdin()))
}

/// Prepare every required policy and root input before invoking the codec.
fn checked_mint_request(inputs: &Inputs, tip: Tip) -> Result<CreateRequest, String> {
    let req = inputs.request(Some(tip), true);
    if inputs.root_record.is_some() && req.root_record.is_none() {
        return Err(crate::create::texts::W2_M_02.to_owned());
    }
    if inputs.needs_shapes() && req.shapes.is_none() {
        if let Some(f) = &req.root_record {
            drop_temp(f);
        }
        return Err(SHAPES_FILE_TEXT.to_owned());
    }
    Ok(req)
}

/// Finalize a mint against the caller's selected chain reference without a node call.
pub(super) fn mint_at_tip(
    inputs: &Inputs,
    tip: Tip,
    api: &dyn CreateApi,
) -> Result<Called, String> {
    if let Some(reason) = inputs.secondary_date_refusal(tip) {
        return Err(reason);
    }
    if let Some(reason) = inputs.catalog_deadline_refusal(tip) {
        return Err(reason);
    }
    let request = checked_mint_request(inputs, tip)?;
    Ok(call(api, request, Some(tip), &inputs.stdin()))
}

/// The consents whose box says what they accept. A tick of one covers only those words.
const WORDED: [Consent; 2] = [Consent::AcceptSetEnd, Consent::HotColdSeed];

/// The words the worded boxes showed when the Mint was pressed.
#[derive(Clone, Debug, Default)]
pub(crate) struct BoxWords {
    pub(crate) set_end: Option<String>,
    pub(crate) hot_cold: Option<String>,
}

/// Whether this refusal asks for `hot_cold_seed`.
pub(super) fn asks_hot_cold(panel: &Panel) -> bool {
    let flag = Consent::HotColdSeed.flag();
    panel.lines().iter().any(|l| l.text.contains(flag))
}

/// A call at `tip` as the holder ticked it, `mr` asked through `mr`. A ticked worded box covers only the words it
/// showed (`shown`), so `mr` is asked without its consent first. A refusal that asks for it
/// with those very words is answered with it; any other refusal is the result. A card `mr`
/// makes without a consent is returned as made without it. With the call, the consents it was
/// made with: for a refusal, the ticked ones.
///
/// `hot_cold_seed`'s words are the wallet's, naming every seed: `mr`'s refusal names one pair.
pub(super) fn as_ticked(
    inputs: &Inputs,
    tip: Tip,
    shown: &BoxWords,
    mr: &dyn Fn(&Inputs) -> Result<Called, String>,
) -> Result<(Called, [bool; 6]), String> {
    let mut ask = inputs.clone();
    for c in WORDED {
        ask.consents[c.index()] = false;
    }
    loop {
        let asked = mr(&ask)?;
        if asked.code == 0 {
            return Ok((asked, ask.consents));
        }
        let mut more = false;
        for c in WORDED {
            let i = c.index();
            if !inputs.consents[i] || ask.consents[i] {
                continue;
            }
            let (now, box_said) = match c {
                Consent::AcceptSetEnd => (set_end_words(&asked.panel), &shown.set_end),
                _ => (
                    asks_hot_cold(&asked.panel).then(|| inputs.hot_cold_words(tip)),
                    &shown.hot_cold,
                ),
            };
            if now.is_none() {
                continue;
            }
            if now != *box_said {
                return Ok((asked, inputs.consents));
            }
            ask.consents[i] = true;
            more = true;
        }
        if !more {
            return Ok((asked, inputs.consents));
        }
    }
}

/// What `mr` answers for the policy at `tip` before any key exists: each seat holds the
/// stand-in key `mr` itself gives a keyless policy, and no key or seed record is sent. What
/// `mr` asks of the policy reads here, a seat used at two places included; that two seats hold
/// the same seed (`same_seed`) cannot, as no seed is known.
pub(super) fn policy_call(inputs: &Inputs, seats: usize, tip: Tip) -> Result<Called, String> {
    let network = crate::restore::session_network();
    let keys = (0..seats)
        .map(|j| {
            let j = u32::try_from(j).map_err(|e| e.to_string())?;
            let key = mr_codec::template::synthetic_key(j, network).map_err(|e| e.to_string())?;
            Ok(format!("@{j}={key}"))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let mut req = inputs.request(Some(tip), false);
    if inputs.needs_shapes() && req.shapes.is_none() {
        return Err(SHAPES_FILE_TEXT.to_owned());
    }
    req.keys.keys = keys;
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(scope, move || {
                call(&crate::create::RealApi, req, Some(tip), "")
            })
            .map_err(|e| e.to_string())?
            .join()
            .map_err(|_| refugium_words::create::MR_DID_NOT_FINISH.to_owned())
    })
}

/// The words `mr` has for the set ending early at `tip`, asked without the consent for it.
pub(super) fn set_end_asked(inputs: &Inputs, tip: Tip, api: &dyn CreateApi) -> Option<String> {
    let mut without = inputs.clone();
    without.consents[Consent::AcceptSetEnd.index()] = false;
    let asked = mint_at_tip(&without, tip, api).ok()?;
    set_end_words(&asked.panel)
}

/// W2-11 item 2: the Mint's request again at `tip` with `root_label_set_id`; `Err` is the
/// refusal text when a working file could not be written (no call is made).
pub(crate) fn label_call(inputs: &Inputs, tip: Tip, api: &dyn CreateApi) -> Result<Called, String> {
    let mut req = checked_mint_request(inputs, tip)?;
    req.root_label_set_id = true;
    Ok(call(api, req, Some(tip), &inputs.stdin()))
}

/// Step 3's path line call: the inputs of steps 1 and 2 at the session tip.
#[derive(Debug)]
pub struct PathCall {
    pub(crate) inputs: Inputs,
    pub(crate) tip: Tip,
    pub(crate) generation: Identity,
}

/// A path line call's result, for [`crate::create::CreateModel::finish_path_call`].
#[derive(Debug)]
pub struct PathDone {
    /// `None` when the call was not made (`refusal`).
    pub(crate) result: Option<Called>,
    pub(crate) generation: Identity,
    /// Build my own: the shapes file could not be written.
    pub(crate) refusal: Option<String>,
}

/// Run a path line call (on a `STACK_BYTES` thread). It makes no Core call.
pub fn run_path_call(c: PathCall, api: &dyn CreateApi) -> PathDone {
    let req = c.inputs.request(Some(c.tip), false);
    let unwritten = c.inputs.needs_shapes() && req.shapes.is_none();
    PathDone {
        result: (!unwritten).then(|| call(api, req, Some(c.tip), "")),
        generation: c.generation,
        refusal: unwritten.then(|| SHAPES_FILE_TEXT.to_owned()),
    }
}

/// A Mint job, started: the lock it holds and the inputs it mints.
#[derive(Debug)]
pub struct MintCall {
    pub(crate) ticket: Ticket,
    pub(crate) inputs: Inputs,
    /// The wallet the Mint was started for, and the state of its inputs.
    pub(crate) wallet: Identity,
    pub(crate) generation: Identity,
    /// The model's clock when the job started (the replay record's).
    pub(crate) now: u64,
    /// The words the worded boxes showed ([`as_ticked`]).
    pub(crate) shown: BoxWords,
}

impl MintCall {
    /// The values the job uses ("Which values a job uses"): the GUI makes
    /// its Core from them.
    pub fn values(&self) -> &refugium_node::node::NodeValues {
        self.ticket.values()
    }

    /// A Mint that never ran (its thread could not start): the lock is given
    /// back and nothing else changes.
    pub fn abandon(self, node: &mut refugium_node::node::Node) {
        node.abandon(self.ticket);
    }
}

/// A Mint job, ended, for [`crate::create::CreateModel::finish_mint`].
#[derive(Debug)]
pub struct MintDone {
    pub(crate) ticket: Ticket,
    pub(crate) end: JobEnd,
    pub(crate) result: Option<Called>,
    pub(crate) wallet: Identity,
    pub(crate) generation: Identity,
    /// The consents the call was made with (STOP 2: a card minted under
    /// them keeps them).
    pub(crate) consents: [bool; 6],
    /// The Creator's letters (M, E) the call was made with (S6-4).
    pub(crate) creator_letters: Option<(Option<char>, Option<char>)>,
    /// Build my own: the refusal made before the call, which was not made.
    pub(crate) refusal: Option<String>,
    /// The clock the call's request was built with.
    pub(crate) now: u64,
}

/// Run a Mint job (on a `STACK_BYTES` thread): `getblockchaininfo` first,
/// classified by "Replies after Connect" (rows R14, R10 and the others end
/// it with no `api::create` call), then `api::create` at that reply's
/// `blocks` and `mediantime`, and no other Core call.
pub fn run_mint(
    c: MintCall,
    core: &mut dyn Core,
    clock: &dyn Clock,
    api: &dyn CreateApi,
) -> MintDone {
    let MintCall {
        ticket,
        inputs,
        wallet,
        generation,
        now,
        shown,
    } = c;
    let mut consents = inputs.consents;
    let creator_letters = inputs.creator_letters;
    let mut refusal = None;
    let (end, result) = {
        let mut run = JobRun::new(&ticket, core, clock);
        let read = run.call(None, Method::GetBlockchainInfo, vec![]);
        let result = match (read, run.tip()) {
            (Ok(_), Some(tip)) => {
                match as_ticked(&inputs, tip, &shown, &|i| mint_at_tip(i, tip, api)) {
                    Ok((result, made_with)) => {
                        consents = made_with;
                        Some(result)
                    }
                    Err(reason) => {
                        refusal = Some(reason);
                        None
                    }
                }
            }
            _ => None,
        };
        (run.end(), result)
    };
    MintDone {
        ticket,
        end,
        result,
        wallet,
        generation,
        consents,
        creator_letters,
        refusal,
        now,
    }
}

#[cfg(test)]
mod write_shapes_tests {
    use super::*;

    /// The switch is one for the process: with `cargo test` these rows share it.
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

    // Leave the startup default intact for the memory test, even in a shared process.
    struct DiskFiles(bool);

    impl DiskFiles {
        fn only() -> Self {
            Self(MEMORY_FILES.swap(false, std::sync::atomic::Ordering::Relaxed))
        }
    }

    impl Drop for DiskFiles {
        fn drop(&mut self) {
            set_memory_files(self.0);
        }
    }

    /// NT 4.8: the working file is in memory, leaves the temporary folder as it was, and is gone
    /// after `drop_temp`.
    #[cfg(target_os = "linux")]
    #[test]
    fn nt_temp_memory() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let ours = || {
            let mine = format!("refugium-shapes-{}-", std::process::id());
            std::fs::read_dir(std::env::temp_dir())
                .unwrap()
                .filter(|e| {
                    let name = e.as_ref().unwrap().file_name();
                    name.to_string_lossy().starts_with(&mine)
                })
                .count()
        };
        let got = write_shapes("the shapes").unwrap();
        if !got.starts_with(MEMORY_DIR) {
            drop_temp(&got);
            panic!(
                "expected an in-memory file at startup, got {}",
                got.display()
            );
        }
        assert_eq!(ours(), 0);
        // Read twice: each open starts at the first byte.
        for _ in 0..2 {
            assert_eq!(std::fs::read(&got).unwrap(), b"the shapes");
        }
        drop_temp(&got);
        assert!(std::fs::read(&got).is_err());
        // No memory file: today's file, which `drop_temp` removes.
        let _disk = DiskFiles::only();
        let got = write_shapes("the shapes").unwrap();
        assert!(got.starts_with(std::env::temp_dir()), "{}", got.display());
        assert_eq!(ours(), 1);
        drop_temp(&got);
        assert_eq!(ours(), 0);
    }

    #[test]
    fn write_shapes_skips_existing_file() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let _disk = DiskFiles::only();
        let next = SHAPES_NEXT.load(std::sync::atomic::Ordering::Relaxed);
        let stale = std::env::temp_dir().join(format!(
            "refugium-shapes-{}-{}.txt",
            std::process::id(),
            next
        ));
        std::fs::write(&stale, b"stale").unwrap();
        let got = write_shapes("x");
        let _ = std::fs::remove_file(&stale);
        let got = got.expect("AlreadyExists must advance the counter and retry");
        assert_ne!(got, stale);
        assert_eq!(std::fs::read_to_string(&got).unwrap(), "x");
        let _ = std::fs::remove_file(&got);
    }

    #[cfg(unix)]
    #[test]
    fn write_shapes_file_is_0600() {
        use std::os::unix::fs::PermissionsExt;
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let _disk = DiskFiles::only();
        let got = write_shapes("x").expect("written");
        let mode = std::fs::metadata(&got).unwrap().permissions().mode() & 0o777;
        let _ = std::fs::remove_file(&got);
        assert_eq!(mode, 0o600, "the shapes file is private (R4)");
    }
}
