use rlpenc::parse;

#[test]
fn rejects_odd_hex_digits() {
    assert!(parse("0x1").is_err());
}

#[test]
fn rejects_unclosed_list() {
    assert!(parse("[0x01").is_err());
}
