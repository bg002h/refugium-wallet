//! The `mr-codec` pin holds the two kit files (kits slice 1, plan row P-B01): the request of
//! spec 3.1 and the check file of spec 3.2 read back with the library's own reader.

use mr_codec::sitting::kit_files::{check_code, read_check, read_request, request_sha256};

/// Spec 3.1.
const REQUEST: &str = concat!(
    "refugium-kit-request 1\n",
    "request 3f9c0a7de1b24c5886d2f0417b9e6a35\n",
    "network signet\n",
    "set 13c4b468c0602615\n",
    "card 6fcdb7f8d5f32c31\n",
    "seeds 2\n",
    "seed E fay\n",
    "key @1 c54303d1 m/270028'/1'/1' tpubDDMjX4f7Neaw4J4wGiuPrpQVXKnYFYcLtMbomxRZt2fkLueHMgrN66jDpJbzbJYkEk2U8uMe3RcLQr7FDr24rWdnuHB6nVE4mUvk114ehiC\n",
    "seed F bob\n",
    "key @2 0d9dbf98 m/270028'/1'/2' tpubDCytpUXawMApMn6CTyFkqrfhgR24YfgzRrChqX4LDAq99PpEEand4c7PMgtWMQVJHLgA48bjBd7qzqAH37SYCKaJXCgXzrChCdmwM7CwZkE\n",
    "end\n",
);

/// Spec 3.2.
const CHECK: &str = concat!(
    "refugium-kit-check 1\n",
    "request 3f9c0a7de1b24c5886d2f0417b9e6a35\n",
    "request-sha256 130cb0dca23269a7cdc9a99f928ba3852dc4663c23068576d6db09c069057da3\n",
    "network signet\n",
    "set 13c4b468c0602615\n",
    "card 6fcdb7f8d5f32c31\n",
    "seed F @2\n",
    "from plate\n",
    "passphrase none\n",
    "copy steel\n",
    "read-back full\n",
    "seedhammer erased\n",
    "end\n",
);

#[test]
fn kits_pin_reads_kit_files() {
    let request = read_request(REQUEST.as_bytes()).expect("the request reads");
    assert_eq!(request.to_text(), REQUEST);
    let check = read_check(CHECK.as_bytes()).expect("the check file reads");
    assert_eq!(check.to_text(), CHECK);
    assert_eq!(check.request_sha256, request_sha256(REQUEST.as_bytes()));
    // Spec 3.3.
    assert_eq!(check_code(CHECK.as_bytes()), "AF6E-5FA4");
}
