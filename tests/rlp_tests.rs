use rlpenc::hexutil::parse_hex;
use rlpenc::{decode, parse, to_hex, Encoder, Item};

fn hex(item: &Item) -> String {
    to_hex(&item.encode())
}

#[test]
fn single_byte_under_offset_is_itself() {
    assert_eq!(hex(&Item::bytes(vec![0x00])), "0x00");
    assert_eq!(hex(&Item::bytes(vec![0x7f])), "0x7f");
    assert_eq!(hex(&Item::bytes(vec![0x80])), "0x8180");
}

#[test]
fn strings_get_a_length_prefix() {
    assert_eq!(hex(&Item::bytes(b"dog".to_vec())), "0x83646f67");
    assert_eq!(hex(&Item::bytes(Vec::new())), "0x80");
}

#[test]
fn long_strings_use_length_of_length() {
    let encoded = Item::bytes(vec![0x61; 56]).encode();
    assert_eq!(encoded[0], 0xb8);
    assert_eq!(encoded[1], 56);
    assert_eq!(encoded.len(), 58);
}

#[test]
fn lists_nest() {
    let item = Item::list(vec![
        Item::bytes(b"cat".to_vec()),
        Item::list(vec![Item::bytes(vec![0x01]), Item::bytes(vec![0x02])]),
    ]);
    assert_eq!(hex(&item), "0xc783636174c20102");
}

#[test]
fn cli_expressions_parse() {
    let flat = parse("0x01,0x02,0x03").unwrap();
    assert_eq!(to_hex(&flat.encode()), "0xc3010203");
    let nested = parse("[0x01,[0x02,0x03]]").unwrap();
    assert_eq!(to_hex(&nested.encode()), "0xc401c20203");
}

#[test]
fn decode_roundtrip() {
    let item = parse("[0xdeadbeef,[0x01,0x02],0x00]").unwrap();
    let encoded = item.encode();
    assert_eq!(decode(&encoded).unwrap(), item);
    assert!(decode(&encoded[..encoded.len() - 1]).is_err());
}

#[test]
fn memo_reuses_repeated_payloads() {
    let item = Item::list(vec![Item::bytes(b"dog".to_vec()); 3]);
    let mut encoder = Encoder::new();
    let encoded = encoder.encode(&item);
    assert_eq!(to_hex(&encoded), "0xcc83646f6783646f6783646f67");
    assert_eq!(encoder.stats(), (2, 1));
}

#[test]
fn hex_tokens_tolerate_odd_length() {
    assert_eq!(parse_hex("0x1").unwrap(), vec![0x01]);
    assert_eq!(parse_hex("ff").unwrap(), vec![0xff]);
    assert!(parse_hex("0xzz").is_err());
}
