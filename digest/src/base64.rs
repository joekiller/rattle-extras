//! Base64 (RFC 4648, section 4), with `+`, `/` and padding.

use std::fmt;

const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Why a text isn't Base64.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// The length isn't a multiple of 4, so padding is missing or a character is.
    InvalidLength,
    /// This byte, at this position, isn't a digit, or it is padding that isn't at the end.
    InvalidByte(usize, u8),
    /// The last digit has bits that no byte uses. Several texts would then mean the same bytes.
    UnusedBits,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLength => write!(f, "The length isn't a multiple of 4"),
            Self::InvalidByte(position, byte) => write!(f, "Invalid byte {byte} at {position}"),
            Self::UnusedBits => write!(f, "The last digit has bits that no byte uses"),
        }
    }
}

impl std::error::Error for DecodeError {}

/// Writes 4 digits for every 3 bytes, with `=` where the last 3 aren't complete.
pub fn encode(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);

    for group in bytes.chunks(3) {
        // Line up to 3 bytes up as 24 bits. The missing ones are zero.
        let first = group[0] as u32;
        let second = if group.len() > 1 { group[1] as u32 } else { 0 };
        let third = if group.len() > 2 { group[2] as u32 } else { 0 };
        let bits = first << 16 | second << 8 | third;

        // `n` bytes fill `n + 1` digits of 6 bits. Padding stands for the rest.
        for i in 0..4 {
            if i <= group.len() {
                text.push(DIGITS[(bits >> (18 - 6 * i) & 0x3F) as usize] as char);
            } else {
                text.push('=');
            }
        }
    }
    text
}

/// Reads Base64, and accepts only what [`encode`] can write.
pub fn decode(text: &[u8]) -> Result<Vec<u8>, DecodeError> {
    if text.len() % 4 != 0 {
        return Err(DecodeError::InvalidLength);
    }

    // Only the last two characters may be padding.
    let padding = if text.ends_with(b"==") {
        2
    } else if text.ends_with(b"=") {
        1
    } else {
        0
    };
    let digits = text.len() - padding;
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    // The bits that were read and not written yet, and how many there are, which is under 8.
    let mut bits = 0u32;
    let mut count = 0;

    for (i, &byte) in text[..digits].iter().enumerate() {
        let value = value_of(byte).ok_or(DecodeError::InvalidByte(i, byte))?;

        bits = bits << 6 | value as u32;
        count += 6;

        if count >= 8 {
            count -= 8;
            bytes.push((bits >> count) as u8);
            // Keep only what is left, so that `bits` never overflows.
            bits &= (1 << count) - 1;
        }
    }

    if bits != 0 {
        return Err(DecodeError::UnusedBits);
    }
    Ok(bytes)
}

/// The value of one digit.
fn value_of(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // From RFC 4648, section 10.
    #[test]
    fn encodes_the_standards_examples() {
        for (bytes, text) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(encode(bytes.as_bytes()), text);
            assert_eq!(decode(text.as_bytes()), Ok(bytes.as_bytes().to_vec()));
        }
    }

    #[test]
    fn goes_both_ways() {
        let bytes: Vec<u8> = (0..=255).rev().collect();

        for length in 0..bytes.len() {
            assert_eq!(decode(encode(&bytes[..length]).as_bytes()), Ok(bytes[..length].to_vec()));
        }
    }

    #[test]
    fn refuses_what_it_would_not_write() {
        assert_eq!(decode(b"Zg"), Err(DecodeError::InvalidLength));
        assert_eq!(decode(b"Zh=="), Err(DecodeError::UnusedBits));
        assert_eq!(decode(b"Z=g="), Err(DecodeError::InvalidByte(1, b'=')));
        assert_eq!(decode(b"===="), Err(DecodeError::InvalidByte(0, b'=')));
        assert_eq!(decode(b"Zm9\n"), Err(DecodeError::InvalidByte(3, b'\n')));
    }
}
