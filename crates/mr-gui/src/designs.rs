#![deny(clippy::unwrap_used, clippy::expect_used)]
//! Installed presentations. The chooser, dashboard switcher and preferences use the same IDs.
use crate::ui::DesignOption;
use slint::{ModelRc, VecModel};

const CHOICES: &[(&str, &str, &str)] = &[
    (
        "Map",
        "Classic headings and an epoch timeline.",
        "M3 21h43m-6-5 6 5-6 5M11 14l6 7-6 7-6-7zM29 14l6 7-6 7-6-7z",
    ),
    (
        "Cards",
        "Rounded panels and a card for each wallet.",
        "M3 5h19v14H3zM28 5h19v14H28zM3 24h19v14H3zM28 24h19v14H28zM7 10h9m16 0h9M7 29h9m16 0h9",
    ),
    (
        "Register",
        "Compact margins and a wallet ledger.",
        "M3 6h44v30H3zM3 14h44M3 22h44M3 29h44M16 6v30",
    ),
    (
        "Guided",
        "Roomier pages and wallets grouped by priority.",
        "M3 5h44v12H3zM7 11h3m4 0h24M4 24h5m5 0h29M4 33h5m5 0h22",
    ),
];

pub(crate) fn known(id: &str) -> bool {
    CHOICES.iter().any(|choice| choice.0 == id)
}

pub(crate) fn choices() -> ModelRc<DesignOption> {
    let options: Vec<_> = CHOICES
        .iter()
        .map(|&(name, detail, drawing)| DesignOption {
            name: name.into(),
            detail: detail.into(),
            drawing: drawing.into(),
        })
        .collect();
    ModelRc::new(VecModel::from(options))
}
