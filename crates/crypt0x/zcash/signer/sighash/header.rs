use alloc::vec::Vec;

use crate::pczt::Pczt;
use crate::signer::constants::ZCASH_HEADERS_HASH_PERSONALIZATION;
use crate::{Error, Result};

use libcrypt0_sys::blake2b::blake2b_256_personalized;

pub fn header_digest_v5(pczt: &Pczt<'_>) -> Result<[u8; 32]> {
    let mut buf = Vec::new();

    let version = pczt.global.tx_version;

    if version != 5 {
        return Err(Error::UnsupportedTransactionVersion(version));
    }

    let version_group_id = pczt.global.version_group_id;

    let consensus_branch_id = pczt.global.consensus_branch_id;

    let lock_time = pczt.global.fallback_lock_time.unwrap_or(0);

    let expiry_height = pczt.global.expiry_height;

    // T.1a: version including overwinter flag
    //
    // For v5 transactions, serialized header version is usually:
    // version | 0x8000_0000
    let header_version = version | 0x8000_0000;

    buf.extend_from_slice(&header_version.to_le_bytes());
    buf.extend_from_slice(&version_group_id.to_le_bytes());
    buf.extend_from_slice(&consensus_branch_id.to_le_bytes());
    buf.extend_from_slice(&lock_time.to_le_bytes());
    buf.extend_from_slice(&expiry_height.to_le_bytes());

    Ok(blake2b_256_personalized(
        ZCASH_HEADERS_HASH_PERSONALIZATION,
        &[&buf],
    ))
}

#[cfg(test)]
mod tests {
    use crate::pczt::Pczt;

    extern crate std;
    const TEST_SEED: [u8; 64] = [0u8; 64];
    #[test]
    fn test_header_digest_v5_transparent_to_orchard() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/transparent_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");
            

        let pczt = Pczt::parse_and_validate(&payload_bytes, &TEST_SEED).unwrap();
        let header_digest =
            super::header_digest_v5(&pczt).expect("should be able to compute header digest");
        let expected_digest = [0xe3, 0xb2, 0x78, 0xfd, 0xa7, 0xc4, 0xaa, 0x32, 0x28, 0xe2, 0xaf, 0xac, 0xa8, 0x01, 0x48, 0xec, 0xfa, 0x67, 0x16, 0xe2, 0x85, 0xb1, 0xc4, 0x5f, 0xbe, 0xb1, 0xe3, 0x0d, 0x17, 0xf1, 0x18, 0x5a];
        assert_eq!(header_digest, expected_digest);
    }
    #[test]
    fn test_header_digest_v5_sapling_to_orchard() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/sapling_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");

        let pczt = Pczt::parse_and_validate(&payload_bytes, &TEST_SEED).unwrap();
        let header_digest =
            super::header_digest_v5(&pczt).expect("should be able to compute header digest");
        let expected_digest = [
            0xe3, 0xb2, 0x78, 0xfd, 0xa7, 0xc4, 0xaa, 0x32, 0x28, 0xe2, 0xaf, 0xac, 0xa8, 0x01,
            0x48, 0xec, 0xfa, 0x67, 0x16, 0xe2, 0x85, 0xb1, 0xc4, 0x5f, 0xbe, 0xb1, 0xe3, 0x0d,
            0x17, 0xf1, 0x18, 0x5a,
        ];
        assert_eq!(header_digest, expected_digest);
    }

    #[test]
    fn test_header_digest_v5_orchard_to_orchard() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/orchard_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");

        let pczt = Pczt::parse_and_validate(&payload_bytes, &TEST_SEED).unwrap();
        let header_digest =
            super::header_digest_v5(&pczt).expect("should be able to compute header digest");
        let expected_digest = [
            0xe3, 0xb2, 0x78, 0xfd, 0xa7, 0xc4, 0xaa, 0x32, 0x28, 0xe2, 0xaf, 0xac, 0xa8, 0x01,
            0x48, 0xec, 0xfa, 0x67, 0x16, 0xe2, 0x85, 0xb1, 0xc4, 0x5f, 0xbe, 0xb1, 0xe3, 0x0d,
            0x17, 0xf1, 0x18, 0x5a,
        ];
        assert_eq!(header_digest, expected_digest);
    }

    #[test]
    fn test_header_digest_v5_invalid_version() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/transparent_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");

        let mut pczt = Pczt::parse_and_validate(&payload_bytes, &TEST_SEED).unwrap();
        pczt.global.tx_version = 4; // set to unsupported version

        let result = super::header_digest_v5(&pczt);
        assert!(result.is_err());
    }
}
