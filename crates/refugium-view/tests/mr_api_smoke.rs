//! The GUI links the built mr API (plan lane D23, phase D23-0; UI spec
//! §4.1.1, §14 item 14): one smoke test per call this round makes, on the
//! signet test wallets bacon and zebra only.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use mr_codec::api::{self, MintedCard, Network, ScriptedIo};
use support::{
    DESC0, address_restore_set_index0, create_restore_set, create_spec_example, export_restore_set,
    on_stack_bytes_worker, verify_restore_set,
};

/// UI spec §8.3's example card, as printed there.
const SPEC_EXAMPLE_CARD: &str =
    "mr1ppgqs30yd2rzqqgl74anyqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmkjra00f9wjrukv";
/// UI spec §12.2 Receive item 3: the restore set's address at (0, 0, 0).
const ADDRESS0: &str = "tb1qpa9tgjmjwlauwrnny0c5g5am9xgxmcznk4pgyx5pav2gavml3tlstfsw2n";

/// What one call gave: its code, its stdout, its value and the `Io`'s stderr.
struct Ran<T> {
    code: u8,
    stdout: String,
    value: Option<T>,
    io_stderr: String,
}

fn run_create(req: fn() -> api::CreateRequest) -> Ran<Option<MintedCard>> {
    on_stack_bytes_worker(move || {
        let mut io = ScriptedIo::new("");
        let o = api::create(req(), Network::Signet, &mut io);
        Ran {
            code: o.code(),
            stdout: o.stdout(),
            value: o.result.ok().map(|(_, v)| v),
            io_stderr: io.stderr().to_owned(),
        }
    })
}

fn run_verify() -> Ran<()> {
    on_stack_bytes_worker(|| {
        let mut io = ScriptedIo::new("");
        let o = api::verify(verify_restore_set(), Network::Signet, &mut io);
        Ran {
            code: o.code(),
            stdout: o.stdout(),
            value: o.result.ok().map(|(_, v)| v),
            io_stderr: io.stderr().to_owned(),
        }
    })
}

fn run_export() -> Ran<Vec<api::WatchDescriptor>> {
    on_stack_bytes_worker(|| {
        let mut io = ScriptedIo::new("");
        let o = api::export(export_restore_set(), Network::Signet, &mut io);
        Ran {
            code: o.code(),
            stdout: o.stdout(),
            value: o.result.ok().map(|(_, v)| v),
            io_stderr: io.stderr().to_owned(),
        }
    })
}

fn run_address() -> Ran<Option<String>> {
    on_stack_bytes_worker(|| {
        let mut io = ScriptedIo::new("");
        let o = api::address(address_restore_set_index0(), Network::Signet, &mut io);
        Ran {
            code: o.code(),
            stdout: o.stdout(),
            value: o.result.ok().map(|(_, v)| v),
            io_stderr: io.stderr().to_owned(),
        }
    })
}

#[test]
fn api_create_spec_example_card() {
    let r = run_create(create_spec_example);
    assert_eq!(r.code, 0, "stdout: {}", r.stdout);
    assert_eq!(
        r.value,
        Some(Some(MintedCard {
            strings: vec![SPEC_EXAMPLE_CARD.to_owned()],
            set_id: "d4b55973d663a7a1".into(),
            digest: "aa92eb63129bd726".into(),
        }))
    );
}

#[test]
fn api_create_restore_set_card() {
    let r = run_create(create_restore_set);
    assert_eq!(r.code, 0, "stdout: {}", r.stdout);
    let card = r.value.flatten().expect("a minted card");
    assert_eq!(
        card.strings,
        vec![
            "mr1ppgpq30yd2rzsggl74anyqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmkg9yptw4vm6mac"
                .to_owned()
        ]
    );
}

#[test]
fn api_verify_restore_set_passes() {
    let r = run_verify();
    assert_eq!(r.code, 0, "stdout: {}", r.stdout);
    assert_eq!(r.stdout.lines().last(), Some("verify: passed"));
}

#[test]
fn api_export_restore_set_first_descriptor() {
    let r = run_export();
    assert_eq!(r.code, 0, "stdout: {}", r.stdout);
    let d = r.value.expect("descriptors");
    let first = d.first().expect("a first descriptor");
    assert_eq!(first.descriptor, DESC0);
    assert!(!first.change);
}

#[test]
fn api_address_restore_set_index0() {
    let r = run_address();
    assert_eq!(r.code, 0, "stdout: {}", r.stdout);
    assert_eq!(r.value.flatten().as_deref(), Some(ADDRESS0));
}

#[test]
fn api_scripted_io_empty_never_prompts() {
    let stderrs = [
        (
            "create (§8.3 example)",
            run_create(create_spec_example).io_stderr,
        ),
        (
            "create (restore set)",
            run_create(create_restore_set).io_stderr,
        ),
        ("verify", run_verify().io_stderr),
        ("export", run_export().io_stderr),
        ("address", run_address().io_stderr),
    ];
    for (call, s) in stderrs {
        assert_eq!(s, "", "{call}: io.stderr() is not empty");
    }
}

/// Uses `depth` frames of 64 KiB each: far more than a default thread's
/// stack (2 MiB for a spawned thread, 8 MiB for Linux's main thread), well
/// inside `STACK_BYTES` (64 MiB).
fn deep(depth: u32) -> u8 {
    let frame = std::hint::black_box([depth as u8; 64 << 10]);
    if depth == 0 {
        frame[0]
    } else {
        deep(depth - 1).wrapping_add(std::hint::black_box(frame[frame.len() - 1]))
    }
}

#[test]
fn api_runs_on_stack_bytes_worker() {
    let caller = std::thread::current().id();
    // The helper runs its closure on a thread of its own, with room for
    // 32 MiB of frames (a thread without `STACK_BYTES` overflows here).
    let (worker, _) = on_stack_bytes_worker(|| (std::thread::current().id(), deep(512)));
    assert_ne!(worker, caller);
    // The four calls, each on such a thread, return.
    assert_eq!(run_create(create_restore_set).code, 0);
    assert_eq!(run_verify().code, 0);
    assert_eq!(run_export().code, 0);
    assert_eq!(run_address().code, 0);
}
