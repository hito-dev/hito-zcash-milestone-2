pub const fn u16(bytes: [u8; 2]) -> u16 {
    u16::from_le_bytes(bytes)
}

pub const fn u32(bytes: [u8; 4]) -> u32 {
    u32::from_le_bytes(bytes)
}

pub const fn u64(bytes: [u8; 8]) -> u64 {
    u64::from_le_bytes(bytes)
}
