use crate::{Error, Result};

#[derive(Clone, Copy, Debug)]
pub struct Cursor<'a> {
    input: &'a [u8],
    offset: usize,
}

impl<'a> Cursor<'a> {
    pub const fn new(input: &'a [u8]) -> Self {
        Self { input, offset: 0 }
    }

    pub const fn position(&self) -> usize {
        self.offset
    }

    pub fn remaining(&self) -> usize {
        self.input.len().saturating_sub(self.offset)
    }

    pub fn is_empty(&self) -> bool {
        self.remaining() == 0
    }

    pub fn remaining_slice(&self) -> &'a [u8] {
        &self.input[self.offset..]
    }

    pub fn read_u8(&mut self) -> Result<u8> {
        Ok(self.read_exact(1)?[0])
    }

    pub fn read_u16_le(&mut self) -> Result<u16> {
        Ok(crate::zcash::encoding::le::u16(self.read_array()?))
    }

    pub fn read_u32_le(&mut self) -> Result<u32> {
        Ok(crate::zcash::encoding::le::u32(self.read_array()?))
    }

    pub fn read_u64_le(&mut self) -> Result<u64> {
        Ok(crate::zcash::encoding::le::u64(self.read_array()?))
    }

    pub fn read_compact_size(&mut self) -> Result<u64> {
        crate::zcash::encoding::compact_size::read_compact_size(self)
    }

    pub fn read_array<const N: usize>(&mut self) -> Result<[u8; N]> {
        let mut out = [0u8; N];
        out.copy_from_slice(self.read_exact(N)?);
        Ok(out)
    }

    pub fn read_exact(&mut self, len: usize) -> Result<&'a [u8]> {
        let end = self.offset.checked_add(len).ok_or(Error::LengthOverflow)?;
        if end > self.input.len() {
            return Err(Error::EndOfInput {
                needed: len,
                remaining: self.remaining(),
            });
        }

        let out = &self.input[self.offset..end];
        self.offset = end;
        Ok(out)
    }

    pub fn finish(self) -> Result<()> {
        if self.is_empty() {
            Ok(())
        } else {
            Err(Error::TrailingData {
                remaining: self.remaining(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cursor() {
        let data = [0x01, 0x02, 0x03, 0x04];
        let mut cursor = Cursor::new(&data);

        assert_eq!(cursor.read_u8().unwrap(), 0x01);
        assert_eq!(cursor.read_u16_le().unwrap(), 0x0302);
        assert_eq!(cursor.read_u8().unwrap(), 0x04);
        assert!(cursor.finish().is_ok());
    }

    #[test]
    fn test_cursor_errors() {
        let data = [0x01, 0x02];
        let mut cursor = Cursor::new(&data);

        assert_eq!(cursor.read_u16_le().unwrap(), 0x0201);
        assert!(cursor.read_u8().is_err());
        assert!(cursor.finish().is_ok());
    }

    #[test]
    fn test_read_exact() {
        let data = [0x01, 0x02, 0x03];
        let mut cursor = Cursor::new(&data);

        assert_eq!(cursor.read_exact(2).unwrap(), &[0x01, 0x02]);
        assert_eq!(cursor.read_exact(1).unwrap(), &[0x03]);
        assert!(cursor.read_exact(1).is_err());
    }

    #[test]
    fn test_remaining_slice() {
        let data = [0x01, 0x02, 0x03];
        let mut cursor = Cursor::new(&data);

        assert_eq!(cursor.remaining(), 3);
        assert_eq!(cursor.remaining_slice(), &[0x01, 0x02, 0x03]);
        cursor.read_u8().unwrap();
        assert_eq!(cursor.remaining(), 2);
        assert_eq!(cursor.remaining_slice(), &[0x02, 0x03]);
        cursor.read_u16_le().unwrap();
        assert_eq!(cursor.remaining(), 0);
        assert!(cursor.remaining_slice().is_empty());
    }

    #[test]
    fn test_length_overflow() {
        let data = [0x01, 0x02];
        let mut cursor = Cursor::new(&data);

        assert!(cursor.read_exact(usize::MAX).is_err());
    }

    #[test]
    fn test_trailing_data() {
        let data = [0x01, 0x02];
        let cursor = Cursor::new(&data);

        assert!(cursor.finish().is_err());
    }

    #[test]
    fn test_empty_input() {
        let data = [];
        let mut cursor = Cursor::new(&data);

        assert!(cursor.read_u8().is_err());
        assert!(cursor.read_u16_le().is_err());
        assert!(cursor.read_u64_le().is_err());
        assert!(cursor.read_compact_size().is_err());
        assert!(cursor.finish().is_ok());
    }

    #[test]
    fn test_read_array() {
        let data = [0x01, 0x02, 0x03, 0x04];
        let mut cursor = Cursor::new(&data);

        assert_eq!(cursor.read_array::<2>().unwrap(), [0x01, 0x02]);
        assert_eq!(cursor.read_array::<2>().unwrap(), [0x03, 0x04]);
        assert!(cursor.read_array::<1>().is_err());
    }

    #[test]
    fn test_read_compact_size() {
        let data = [
            0xfc, // 1 byte
            0xfd, 0xfd, 0x00, // 3 bytes (253)
            0xfe, 0x00, 0x00, 0x01, 0x00, // 5 bytes (65536)
        ];
        let mut cursor = Cursor::new(&data);

        assert_eq!(cursor.read_compact_size().unwrap(), 0xfc);
        assert_eq!(cursor.read_compact_size().unwrap(), 253);
        assert_eq!(cursor.read_compact_size().unwrap(), 65536);
    }
}
