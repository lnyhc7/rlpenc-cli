//! Small RLP encoder used by the rlpenc command.

use std::fmt::Write;

/// One value in the input tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// A byte string.
    Bytes(Vec<u8>),
    /// A list of child items.
    List(Vec<Item>),
}

impl Item {
    /// Build a byte-string item from a slice.
    pub fn bytes(bytes: &[u8]) -> Self {
        Self::Bytes(bytes.to_vec())
    }
}

/// Encode one item as RLP bytes.
pub fn encode(item: &Item) -> Vec<u8> {
    match item {
        Item::Bytes(bytes) => encode_bytes(bytes),
        Item::List(items) => encode_list(items),
    }
}

/// Encode a byte string using the RLP string rules.
pub fn encode_bytes(bytes: &[u8]) -> Vec<u8> {
    if bytes.len() == 1 && bytes[0] < 0x80 {
        return bytes.to_vec();
    }

    let mut out = encode_length(bytes.len(), 0x80, 0xb7);
    out.extend_from_slice(bytes);
    out
}

/// Encode a list using the RLP list rules.
pub fn encode_list(items: &[Item]) -> Vec<u8> {
    let mut payload = Vec::new();
    for item in items {
        payload.extend(encode(item));
    }

    let mut out = encode_length(payload.len(), 0xc0, 0xf7);
    out.extend(payload);
    out
}

fn encode_length(len: usize, short_base: u8, long_base: u8) -> Vec<u8> {
    if len <= 55 {
        return vec![short_base + len as u8];
    }

    let bytes = len.to_be_bytes();
    let first = bytes
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(bytes.len() - 1);
    let significant = &bytes[first..];

    let mut out = Vec::with_capacity(1 + significant.len());
    out.push(long_base + significant.len() as u8);
    out.extend_from_slice(significant);
    out
}

/// Parse a comma-separated input string into top-level items.
pub fn parse(input: &str) -> Result<Vec<Item>, String> {
    let mut parser = Parser {
        chars: input.chars().collect(),
        pos: 0,
    };
    let items = parser.parse_items(false)?;
    parser.skip_whitespace();
    if parser.pos != parser.chars.len() {
        return Err("unexpected trailing characters".to_string());
    }
    Ok(items)
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) {
        self.pos += 1;
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(c) if c.is_whitespace()) {
            self.bump();
        }
    }

    fn parse_items(&mut self, inside_list: bool) -> Result<Vec<Item>, String> {
        let mut items = Vec::new();

        loop {
            self.skip_whitespace();
            match self.peek() {
                None => {
                    if inside_list {
                        return Err("unclosed list".to_string());
                    }
                    return Ok(items);
                }
                Some(']') => {
                    if inside_list {
                        self.bump();
                        return Ok(items);
                    }
                    return Err("unexpected closing bracket".to_string());
                }
                _ => {}
            }

            items.push(self.parse_item()?);
            self.skip_whitespace();

            match self.peek() {
                Some(',') => self.bump(),
                Some(']') if inside_list => {
                    self.bump();
                    return Ok(items);
                }
                None if !inside_list => return Ok(items),
                Some(c) => {
                    return Err(format!("expected comma or closing bracket, found {c}"));
                }
                None => return Err("unclosed list".to_string()),
            }
        }
    }

    fn parse_item(&mut self) -> Result<Item, String> {
        self.skip_whitespace();
        match self.peek() {
            Some('[') => {
                self.bump();
                let items = self.parse_items(true)?;
                Ok(Item::List(items))
            }
            Some('0') => self.parse_hex(),
            Some(c) => Err(format!("expected list or 0x hex string, found {c}")),
            None => Err("expected an item".to_string()),
        }
    }

    fn parse_hex(&mut self) -> Result<Item, String> {
        self.bump();
        match self.peek() {
            Some('x') | Some('X') => self.bump(),
            _ => return Err("hex literals must start with 0x".to_string()),
        }

        let mut digits = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_hexdigit() {
                digits.push(c);
                self.bump();
            } else {
                break;
            }
        }

        if digits.is_empty() {
            return Err("hex literal needs at least one byte".to_string());
        }
        if digits.len() % 2 != 0 {
            return Err("hex literal must contain whole bytes".to_string());
        }

        let mut bytes = Vec::with_capacity(digits.len() / 2);
        let chars: Vec<char> = digits.chars().collect();
        for pair in chars.chunks(2) {
            let high = pair[0]
                .to_digit(16)
                .ok_or_else(|| "invalid hex digit".to_string())?;
            let low = pair[1]
                .to_digit(16)
                .ok_or_else(|| "invalid hex digit".to_string())?;
            bytes.push((high * 16 + low) as u8);
        }

        Ok(Item::Bytes(bytes))
    }
}

/// Format bytes as lowercase hex without a 0x prefix.
pub fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut out, "{:02x}", *byte);
    }
    out
}

/// Parse input, encode the top-level list, and return lowercase hex.
pub fn encode_hex(input: &str) -> Result<String, String> {
    let items = parse(input)?;
    Ok(to_hex(&encode(&Item::List(items))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_low_single_byte_as_itself() {
        assert_eq!(encode(&Item::bytes(&[0x7f])), vec![0x7f]);
    }

    #[test]
    fn encodes_high_single_byte_with_prefix() {
        assert_eq!(encode(&Item::bytes(&[0x80])), vec![0x81, 0x80]);
    }

    #[test]
    fn encodes_empty_byte_string() {
        assert_eq!(encode(&Item::bytes(&[])), vec![0x80]);
    }

    #[test]
    fn encodes_empty_list() {
        assert_eq!(encode(&Item::List(Vec::new())), vec![0xc0]);
    }

    #[test]
    fn encodes_cli_example() {
        let items = parse("0x01,0x02,0x03").expect("input should parse");
        assert_eq!(to_hex(&encode(&Item::List(items))), "c3010203");
    }

    #[test]
    fn encodes_nested_list() {
        let items = parse("[0x01,0x02],0x03").expect("input should parse");
        assert_eq!(to_hex(&encode(&Item::List(items))), "c4c2010203");
    }

    #[test]
    fn encodes_long_byte_string() {
        let bytes = vec![0xaa; 56];
        let encoded = encode(&Item::Bytes(bytes));
        assert_eq!(encoded[0], 0xb8);
        assert_eq!(encoded[1], 56);
        assert_eq!(encoded.len(), 58);
    }

    #[test]
    fn rejects_odd_hex_digits() {
        assert!(parse("0x1").is_err());
    }

    #[test]
    fn rejects_unclosed_list() {
        assert!(parse("[0x01").is_err());
    }

    #[test]
    fn accepts_uppercase_prefix() {
        assert_eq!(encode_hex("0X01,0x02").expect("valid"), "c20102");
    }
}
