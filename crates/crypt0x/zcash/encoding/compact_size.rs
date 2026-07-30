use alloc::vec;
use alloc::vec::Vec;

use crate::encoding::cursor::Cursor;
use crate::pczt::TransparentInput;
use crate::{Error, Result};

pub const MAX_COMPACT_SIZE: u32 = 0x02000000;

pub struct OutPoint {
    pub txid: [u8; 32],
    pub index: u32,
}

pub fn read_compact_size(cursor: &mut Cursor<'_>) -> Result<u64> {
    let tag = cursor.read_u8()?;

    let value = match tag {
        0x00..=0xfc => tag as u64,

        0xfd => {
            let value = cursor.read_u16_le()?;
            if value < 0xfd {
                return Err(Error::NonCanonicalCompactSize);
            }
            value as u64
        }

        0xfe => {
            let value = cursor.read_u32_le()?;
            if value < 0x10000 {
                return Err(Error::NonCanonicalCompactSize);
            }
            value as u64
        }

        0xff => {
            let value = cursor.read_u64_le()?;
            if value < 0x1_0000_0000 {
                return Err(Error::NonCanonicalCompactSize);
            }
            value
        }
    };

    if value > u64::from(MAX_COMPACT_SIZE) {
        return Err(Error::CompactSizeOverflow);
    }

    Ok(value)
}

pub fn write_compact_size(value: u64) -> Vec<u8> {
    if value < 0xfd {
        vec![value as u8]
    } else if value < 0x10000 {
        let mut out = vec![0xfd];
        out.extend_from_slice(&(value as u16).to_le_bytes());
        out
    } else if value < 0x1_0000_0000 {
        let mut out = vec![0xfe];
        out.extend_from_slice(&(value as u32).to_le_bytes());
        out
    } else {
        let mut out = vec![0xff];
        out.extend_from_slice(&value.to_le_bytes());
        out
    }
}

pub fn write_script(out: &mut Vec<u8>, script: &[u8]) {
    out.extend_from_slice(&write_compact_size(script.len() as u64));
    out.extend_from_slice(script);
}

pub fn write_outpoint(out: &mut Vec<u8>, input: &TransparentInput) {
    out.extend_from_slice(&input.prevout_txid);
    out.extend_from_slice(&input.prevout_index.to_le_bytes());
}

pub const fn compact_size_len(value: u64) -> usize {
    if value < 0xfd {
        1
    } else if value < 0x10000 {
        3
    } else if value < 0x1_0000_0000 {
        5
    } else {
        9
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compact_size_len() {
        assert_eq!(compact_size_len(0xfc), 1);
        assert_eq!(compact_size_len(0xfd), 3);
        assert_eq!(compact_size_len(0xffff), 3);
        assert_eq!(compact_size_len(0x10000), 5);
        assert_eq!(compact_size_len(0xffff_ffff), 5);
        assert_eq!(compact_size_len(0x1_0000_0000), 9);
    }

    #[test]
    fn test_read_compact_size() {
        let data = [
            0xfc, // 1 byte
            0xfd, 0xfd, 0x00, // 3 bytes (253)
            0xfe, 0x00, 0x00, 0x01, 0x00, // 5 bytes (65536)
        ];
        let mut cursor = Cursor::new(&data);

        assert_eq!(read_compact_size(&mut cursor).unwrap(), 0xfc);
        assert_eq!(read_compact_size(&mut cursor).unwrap(), 253);
        assert_eq!(read_compact_size(&mut cursor).unwrap(), 65536);
    }

    #[test]
    fn test_read_compact_size_max_allowed() {
        let data = [
            0xfe, 0x00, 0x00, 0x00, 0x02, // 0x02000000 = 33554432
        ];

        let mut cursor = Cursor::new(&data);

        assert_eq!(read_compact_size(&mut cursor).unwrap(), 0x02000000);
    }

    #[test]
    fn test_read_compact_size_overflow() {
        let data = [
            0xfe, 0x01, 0x00, 0x00, 0x02, // 0x02000001
        ];

        let mut cursor = Cursor::new(&data);

        assert_eq!(
            read_compact_size(&mut cursor),
            Err(Error::CompactSizeOverflow)
        );
    }

    #[test]
    fn test_read_compact_size_non_canonical() {
        let data = [
            0xfd, 0xfc, 0x00, // Non-canonical (should be 1 byte)
            0xfe, 0xff, 0xff, 0x00, 0x00, // Non-canonical (should be 3 bytes)
            0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00,
            0x00, // Non-canonical (should be 5 bytes)
        ];
        let mut cursor = Cursor::new(&data);

        assert!(read_compact_size(&mut cursor).is_err());
        assert!(read_compact_size(&mut cursor).is_err());
        assert!(read_compact_size(&mut cursor).is_err());
    }
}
