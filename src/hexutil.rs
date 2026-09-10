//! Hex parsing and formatting for CLI input.

use crate::Item;

/// Parse a CLI expression: bare comma separated tokens form a list, and
/// brackets nest deeper lists.
pub fn parse(input: &str) -> Result<Item, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("empty input".to_string());
    }
    if trimmed.starts_with('[') {
        let (item, rest) = parse_item(trimmed)?;
        if !rest.trim().is_empty() {
            return Err(format!("trailing data near {:?}", rest.trim()));
        }
        return Ok(item);
    }
    let mut items = Vec::new();
    for token in trimmed.split(',') {
        let token = token.trim();
        if !token.is_empty() {
            items.push(Item::Bytes(parse_hex(token)?));
        }
    }
    match items.len() {
        0 => Err("no tokens".to_string()),
        1 => Ok(items.remove(0)),
        _ => Ok(Item::List(items)),
    }
}

fn parse_item(s: &str) -> Result<(Item, &str), String> {
    let s = s.trim_start();
    if let Some(rest) = s.strip_prefix('[') {
        let mut items = Vec::new();
        let mut cursor = rest.trim_start();
        if let Some(after) = cursor.strip_prefix(']') {
            return Ok((Item::List(items), after));
        }
        loop {
            let (item, next) = parse_item(cursor)?;
            items.push(item);
            let next = next.trim_start();
            if let Some(after) = next.strip_prefix(',') {
                cursor = after.trim_start();
            } else if let Some(after) = next.strip_prefix(']') {
                return Ok((Item::List(items), after));
            } else {
                return Err("expected ',' or ']'".to_string());
            }
        }
    }
    let end = s.find(|c: char| c == ',' || c == ']').unwrap_or(s.len());
    let token = s[..end].trim();
    if token.is_empty() {
        return Err("missing token".to_string());
    }
    Ok((Item::Bytes(parse_hex(token)?), &s[end..]))
}

/// Decode a hex token. A leading `0x` is optional and odd digit counts are
/// left padded with a zero nibble.
pub fn parse_hex(token: &str) -> Result<Vec<u8>, String> {
    let body = token
        .strip_prefix("0x")
        .or_else(|| token.strip_prefix("0X"))
        .unwrap_or(token);
    if body.is_empty() {
        return Err(format!("empty hex token {token:?}"));
    }
    let mut digits: Vec<u8> = Vec::with_capacity(body.len() + 1);
    if body.len() % 2 == 1 {
        digits.push(b'0');
    }
    digits.extend_from_slice(body.as_bytes());
    let mut out = Vec::with_capacity(digits.len() / 2);
    for pair in digits.chunks(2) {
        let hi = nibble(pair[0])?;
        let lo = nibble(pair[1])?;
        out.push(hi << 4 | lo);
    }
    Ok(out)
}

fn nibble(byte: u8) -> Result<u8, String> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(format!("bad hex digit {:?}", byte as char)),
    }
}

pub fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(2 + bytes.len() * 2);
    out.push_str("0x");
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}
