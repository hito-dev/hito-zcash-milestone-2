use crate::pczt::Pczt;
use crate::signer::sighash::header::header_digest_v5;
use crate::signer::sighash::orchard::orchard_digest;
use crate::signer::sighash::sapling::sapling_digest;
use crate::signer::sighash::transparent::transparent_digest_for_shielded_signing;
use crate::signer::sighash::transparent::transparent_digest;
use crate::Result;

use libcrypt0_sys::blake2b::blake2b_256_personalized;

pub enum SignableInput {
    Transparent {
        input_index: usize,
        sighash_type: u8,
    },
    Shielded,
}

const ZCASH_TX_HASH_PERSONALIZATION_PREFIX: &[u8; 12] = b"ZcashTxHash_";

pub fn hash_digest(pczt: &Pczt<'_>, signable_input: SignableInput) -> Result<[u8; 32]> {
    let transparent_sig_digest = match signable_input {
        SignableInput::Shielded => {
            transparent_digest_for_shielded_signing(&pczt.transparent)
        }
        SignableInput::Transparent { input_index, sighash_type } => {
            transparent_digest(&pczt.transparent, input_index,sighash_type)
        }
    }?;
    signature_digest_from_transparent_sig_digest(pczt, &transparent_sig_digest)
}

fn signature_digest_from_transparent_sig_digest(
    pczt: &Pczt<'_>,
    transparent_sig_digest: &[u8; 32],
) -> Result<[u8; 32]> {
    let header_digest = header_digest_v5(pczt)?;
    let sapling_digest = sapling_digest(&pczt.sapling)?;
    let orchard_digest = orchard_digest(&pczt.orchard)?;
    let personalization = tx_hash_personalization(pczt.global.consensus_branch_id);

    Ok(blake2b_256_personalized(
        &personalization,
        &[
            &header_digest,
            transparent_sig_digest,
            &sapling_digest,
            &orchard_digest,
        ],
    ))
}

fn tx_hash_personalization(consensus_branch_id: u32) -> [u8; 16] {
    let mut personalization = [0u8; 16];
    personalization[..ZCASH_TX_HASH_PERSONALIZATION_PREFIX.len()]
        .copy_from_slice(ZCASH_TX_HASH_PERSONALIZATION_PREFIX);
    personalization[ZCASH_TX_HASH_PERSONALIZATION_PREFIX.len()..]
        .copy_from_slice(&consensus_branch_id.to_le_bytes());
    personalization
}

#[cfg(test)]
mod tests {
    use crate::signer::constants::SIGHASH_ALL;

use super::*;

    extern crate std;

    const TEST_SEED: [u8; 64] = [0u8; 64];

    #[test]
    fn test_hash_digest_v5_transparent_to_orchard() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/transparent_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");
        

        let pczt = Pczt::parse_and_validate(&payload_bytes, &TEST_SEED).unwrap();
        let digest = hash_digest(&pczt, SignableInput::Transparent { input_index: 0, sighash_type: SIGHASH_ALL }).expect("should compute ZIP-244 signature digest");
        let expected_digest = [0xb4, 0x41, 0x74, 0x8d, 0x8f, 0x37, 0x5a, 0x80, 0xb, 0x23, 0x5f, 0x95, 0xfd, 0xa1, 0xad, 0x49, 0x88, 0x3a, 0xf7, 0xf7, 0xf5, 0xe, 0xd4, 0x3c, 0xa1, 0x75, 0x9d, 0x5c, 0xcf, 0xff, 0x91, 0x78];
        assert_eq!(digest, expected_digest);
    }

    #[test]
    fn test_hash_digest_v5_sapling_to_orchard() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/sapling_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");

        let pczt = Pczt::parse_and_validate(&payload_bytes, &TEST_SEED).unwrap();
        let digest = hash_digest(&pczt, SignableInput::Shielded).expect("should compute ZIP-244 signature digest");
        let expected_digest = [0x4f, 0xb6, 0xde, 0xa8, 0x6d, 0xdd, 0xe5, 0xc4, 0x3c, 0xc9, 0xd6, 0x2d, 0x63, 0x21, 0x21, 0xf2, 0x27, 0xcf, 0x79, 0x76, 0x24, 0xfe, 0xfe, 0x13, 0xa4, 0x45, 0xe1, 0x33, 0x9b, 0x5b, 0xcc, 0x75];
        assert_eq!(digest, expected_digest);
    }

    #[test]
    fn test_hash_digest_v5_orchard_to_orchard() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/orchard_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");

        let pczt = Pczt::parse_and_validate(&payload_bytes, &TEST_SEED).unwrap();
        let digest = hash_digest(&pczt, SignableInput::Shielded).expect("should compute ZIP-244 signature digest");
        let expected_digest = [0x25, 0x4d, 0xf7, 0x25, 0x3a, 0x4e, 0xfb, 0x54, 0x95, 0xba, 0xa4, 0xbd, 0xb1, 0x26, 0x1f, 0xfe, 0x6e, 0x17, 0xd9, 0xf8, 0xfc, 0xc4, 0xd9, 0x78, 0x50, 0x52, 0x7b, 0x38, 0x85, 0x37, 0xf7, 0x7b];
        assert_eq!(digest, expected_digest);
    }
}
