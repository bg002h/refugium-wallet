//! `BUTTON_LABEL` of the Move step (T-VM-06), moved from `refugium-view`'s `variants.rs`.

/// T-VM-06: the button, the crumb part and step 1's title.
pub const BUTTON_LABEL: &str = "Move them into this wallet";

/// Planted for the RED commit; removed in GREEN.
pub fn planted_for_red(n: u64) -> String {
    n.to_string()
}
