//! RW-2 port fixture: a wallet made the only way left, by the import of the offline sitting's
//! result (spec 3.3.1). The Mint page is gone, so every row that began with a Mint begins here.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use std::path::PathBuf;

use refugium_node::node::{Network, Node, Tip};
use refugium_view::create::sitting::{ExportOutcome, Platform, ReadOutcome};

/// The sitting's folder for one fixture: a fresh directory under the system temp dir.
pub fn sitting_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "rw2-imported-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&p).unwrap();
    p
}

/// Build the sitting's example (Alice, Bob, Carol), export and approve it, write the sitting's
/// v2 result for the fixture hand-back where the model looks for it, and read it: the import
/// makes the card and the walk starts at step 6. `m` must be a fresh Build my own model.
pub fn import_example(m: &mut refugium_view::create::CreateModel, tag: &str) {
    crate::w2_sitting_wiring::example(m);
    m.set_platform(Platform::Other);
    m.set_now(crate::w2_sitting_wiring::EXPORT_T);
    m.choose_sitting_folder(sitting_dir(tag));
    let node = Node::new(
        Network::signet(),
        PathBuf::from("/nonexistent/signet/.cookie"),
    );
    let ExportOutcome::Written(_) = m.export_plan(&node, &crate::w2_sitting_wiring::PathApi) else {
        panic!("Export made no plan")
    };
    m.set_sibling_tick(true);
    m.approve_offline_sitting(Tip {
        blocks: 200_000,
        mediantime: 1_790_985_400,
    })
    .unwrap();
    let hb = m.offline_return_path().unwrap();
    let a = m.retained_offline_approval().cloned().unwrap();
    std::fs::write(
        hb,
        super::result_for(&a, crate::w2_sitting_wiring::HANDBACK_FIXTURE).to_string(),
    )
    .unwrap();
    let mut out = m.read_handback(None);
    if matches!(&out, ReadOutcome::Refused(t) if t == crate::w2_sitting_wiring::RESULT_CHECK_ASK) {
        m.confirm_offline_result_check();
        out = m.read_handback(None);
    }
    assert_eq!(out, ReadOutcome::Read, "the import");
    assert!(m.minted().is_some(), "the import made the card");
}
