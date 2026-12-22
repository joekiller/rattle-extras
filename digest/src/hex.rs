//! Bytes as hexadecimal digits.

/// Writes two lowercase digits for each byte.
pub fn encode(bytes: &[u8]) -> String {
    encode_with(bytes, b"0123456789abcdef")
}

/// Writes two uppercase digits for each byte.
pub fn encode_upper(bytes: &[u8]) -> String {
    encode_with(bytes, b"0123456789ABCDEF")
}

fn encode_with(bytes: &[u8], digits: &[u8; 16]) -> String {
    let mut text = String::with_capacity(bytes.len() * 2);

    for byte in bytes {
        text.push(digits[(byte >> 4) as usize] as char);
        text.push(digits[(byte & 0x0F) as usize] as char);
    }
    text
}

/// The value of one digit, in either case. `None` if it isn't one.
pub fn digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Reads two digits for each byte. `None` if a character isn't a digit, or if one is left over.
pub fn decode(text: &[u8]) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 {
        return None;
    }

    let mut bytes = Vec::with_capacity(text.len() / 2);

    for pair in text.chunks_exact(2) {
        bytes.push((digit(pair[0])? << 4) | digit(pair[1])?);
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_both_ways() {
        let bytes: Vec<u8> = (0..=255).collect();

        assert_eq!(decode(encode(&bytes).as_bytes()), Some(bytes.clone()));
        assert_eq!(decode(encode_upper(&bytes).as_bytes()), Some(bytes));
        assert_eq!(encode(&[0x0F, 0xA0]), "0fa0");
    }

    #[test]
    fn refuses_what_is_not_hexadecimal() {
        assert_eq!(decode(b"abc"), None);
        assert_eq!(decode(b"+f"), None);
        assert_eq!(decode("é".as_bytes()), None);
        assert_eq!(decode(b""), Some(vec![]));
    }
}
