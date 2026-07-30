use crate::Crypt0Error;
use alloc::string::String;
use alloc::vec::Vec;


/// Converts bytes to lowercase hex string (e.g. [0xDE, 0xAD] → "dead")
pub fn encode(bytes: &[u8]) -> String {
    const HEX_CHARS: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX_CHARS[(b >> 4) as usize] as char);
        s.push(HEX_CHARS[(b & 0x0f) as usize] as char);
    }
    s
}

/// Converts bytes to lowercase hex string (e.g. [0xDE, 0xAD] → "dead")
pub fn encode_uppercase(bytes: &[u8]) -> String {
    const HEX_CHARS: &[u8; 16] = b"0123456789ABCDEF";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX_CHARS[(b >> 4) as usize] as char);
        s.push(HEX_CHARS[(b & 0x0f) as usize] as char);
    }
    s
}

/// Converts hex string to bytes (returns `None` if invalid)
pub fn decode(hex: &str) -> Result<Vec<u8>, Crypt0Error> {
    let bytes = hex.as_bytes();
    if bytes.len() % 2 != 0 {
        return Err(Crypt0Error::CryptoError);
    }

    let mut out = Vec::with_capacity(bytes.len() / 2);
    for i in (0..bytes.len()).step_by(2) {
        let high = from_hex_digit(bytes[i]).ok_or(Crypt0Error::CryptoError)?;
        let low = from_hex_digit(bytes[i + 1]).ok_or(Crypt0Error::CryptoError)?;
        out.push((high << 4) | low);
    }
    Ok(out)
}

/// Converts a single hex digit (0-9, a-f, A-F) to its numeric value (0-15)
/// Returns `None` if the input is not a valid hex digit
fn from_hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}