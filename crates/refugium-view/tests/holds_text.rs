//! [W3d] `holds_text`: what the watch wallet holds, in each of its three forms.
use refugium_view::restore::texts::holds_text;

#[test]
fn w3d_holds_text_none_one_many() {
    assert_eq!(
        holds_text(0),
        "This Refugium's watch wallet in Bitcoin Core holds no transactions."
    );
    assert_eq!(
        holds_text(1),
        "This Refugium's watch wallet in Bitcoin Core holds 1 transaction."
    );
    assert_eq!(
        holds_text(2),
        "This Refugium's watch wallet in Bitcoin Core holds 2 transactions."
    );
    assert_eq!(
        holds_text(1234),
        "This Refugium's watch wallet in Bitcoin Core holds 1,234 transactions."
    );
}
