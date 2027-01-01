//! [W3d, W-A2-4 (a)] `holds_text`: how many transactions were found, in each of its three forms.
use refugium_view::restore::texts::holds_text;

#[test]
fn w_a2_4_holds_text_dated_none_one_many() {
    assert_eq!(holds_text(0), "This Refugium has no transactions so far.");
    assert_eq!(holds_text(1), "This Refugium has 1 transaction.");
    assert_eq!(holds_text(2), "This Refugium has 2 transactions.");
    assert_eq!(holds_text(1234), "This Refugium has 1,234 transactions.");
}
