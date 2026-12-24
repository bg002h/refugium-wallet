//! A Shape that holds a taproot (`-tr`) preset. Create lets none be chosen while
//! `TAPROOT_PRESETS_OFFERED` is off, so a test gets one the way a holder's file does: a saved
//! draft that names it.

use refugium_view::create::CreateModel;

/// `m` with every refuge of the preset `wsh` turned into its `-tr` form, by saving `m`,
/// renaming the preset in the draft and opening it again.
pub fn as_taproot(m: &CreateModel, wsh: &str) -> CreateModel {
    let draft = String::from_utf8(m.to_draft()).expect("a draft is UTF-8");
    let from = format!("\"catalog\":\"{wsh}\"");
    assert!(draft.contains(&from), "no {wsh} refuge in {draft}");
    let draft = draft.replace(&from, &format!("\"catalog\":\"{wsh}-tr\""));
    let mut out = m.clone();
    assert!(out.from_draft(draft.as_bytes()), "the draft opens");
    out
}
