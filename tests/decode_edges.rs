use rlpenc::{decode, to_hex};

#[test]
fn rejects_single_byte_wrapped_in_string_prefix() {
    assert!(decode(&[0x81, 0x05]).is_err());
}

#[test]
fn rejects_short_payload_in_long_form() {
    assert!(decode(&[0xb8, 0x02, 0xaa, 0xbb]).is_err());
}

#[test]
fn accepts_canonical_two_byte_string() {
    let item = decode(&[0x82, 0x00, 0x80]).unwrap();
    assert_eq!(to_hex(&item.encode()), "0x820080");
}

#[test]
fn rejects_trailing_bytes() {
    assert!(decode(&[0x80, 0x00]).is_err());
}
