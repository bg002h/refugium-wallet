//! [W3d, W-A2-4 (a)] `holds_text`: what the watch wallet holds, in each of its three forms.
use refugium_view::restore::texts::holds_text;

#[test]
fn w_a2_4_holds_text_dated_none_one_many() {
    assert_eq!(
        holds_text(0),
        "When this run ended, this Refugium's watch wallet in Bitcoin Core held no transactions."
    );
    assert_eq!(
        holds_text(1),
        "When this run ended, this Refugium's watch wallet in Bitcoin Core held 1 transaction."
    );
    assert_eq!(
        holds_text(2),
        "When this run ended, this Refugium's watch wallet in Bitcoin Core held 2 transactions."
    );
    assert_eq!(
        holds_text(1234),
        "When this run ended, this Refugium's watch wallet in Bitcoin Core held 1,234 transactions."
    );
}
