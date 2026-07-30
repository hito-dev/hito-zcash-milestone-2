use alloc::vec::Vec;

use crate::encoding::Cursor;
use crate::{Error, Result};

pub const MAGIC_BYTES: [u8; 4] = *b"PCZT";
pub const PCZT_VERSION_1: u32 = 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Envelope<'a> {
    pub version: u32,
    pub payload: &'a [u8],
}

impl<'a> Envelope<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self> {
        let mut cursor = Cursor::new(bytes);
        let magic = cursor.read_array::<4>()?;
        if magic != MAGIC_BYTES {
            return Err(Error::ExpectedPcztFormat);
        }

        let version = cursor.read_u32_le()?;
        if version != PCZT_VERSION_1 {
            return Err(Error::UnsupportedPcztVersion(version));
        }

        Ok(Self {
            version,
            payload: cursor.remaining_slice(),
        })
    }

    pub fn write_prefix(out: &mut Vec<u8>) {
        out.extend_from_slice(&MAGIC_BYTES);
        out.extend_from_slice(&PCZT_VERSION_1.to_le_bytes());
    }

    pub fn serialize_with_payload(payload: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(MAGIC_BYTES.len() + 4 + payload.len());
        Self::write_prefix(&mut out);
        out.extend_from_slice(payload);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_v1_envelope() {
        let bytes = Envelope::serialize_with_payload(&[1, 2, 3]);
        let envelope = Envelope::parse(&bytes).unwrap();

        assert_eq!(envelope.version, PCZT_VERSION_1);
        assert_eq!(envelope.payload, &[1, 2, 3]);
    }

    #[test]
    fn rejects_bad_magic() {
        let bytes = b"NOPE\x01\0\0\0";
        assert_eq!(Envelope::parse(bytes), Err(Error::ExpectedPcztFormat));
    }
}
