use alloc::vec::Vec;

use crate::pczt::{OrchardAction, OrchardBundle};
use crate::signer::constants::{
    ZCASH_ORCHARD_ACTIONS_COMPACT_HASH_PERSONALIZATION,
    ZCASH_ORCHARD_ACTIONS_MEMOS_HASH_PERSONALIZATION,
    ZCASH_ORCHARD_ACTIONS_NONCOMPACT_HASH_PERSONALIZATION, ZCASH_ORCHARD_HASH_PERSONALIZATION,
};
use crate::{Error, Result};

use libcrypt0_sys::blake2b::blake2b_256_personalized;

const ENC_CIPHERTEXT_SIZE: usize = 580;
const OUT_CIPHERTEXT_SIZE: usize = 80;
const COMPACT_NOTE_SIZE: usize = 52;
const MEMO_END: usize = 564;

pub fn orchard_digest(bundle: &OrchardBundle) -> Result<[u8; 32]> {
    if bundle.actions.is_empty() {
        return Ok(blake2b_256_personalized(
            ZCASH_ORCHARD_HASH_PERSONALIZATION,
            &[],
        ));
    }

    let compact_digest = hash_orchard_actions_compact(&bundle.actions)?;
    let memos_digest = hash_orchard_actions_memos(&bundle.actions)?;
    let noncompact_digest = hash_orchard_actions_noncompact(&bundle.actions)?;
    let value_sum = orchard_value_sum_to_i64(bundle.value_sum)?;
    let value_sum = value_sum.to_le_bytes();

    Ok(blake2b_256_personalized(
        ZCASH_ORCHARD_HASH_PERSONALIZATION,
        &[
            &compact_digest,
            &memos_digest,
            &noncompact_digest,
            &[bundle.flags],
            &value_sum,
            &bundle.anchor,
        ],
    ))
}

fn hash_orchard_actions_compact(actions: &[OrchardAction]) -> Result<[u8; 32]> {
    let mut buf = Vec::new();

    for action in actions {
        let (compact_note, _, _) = split_enc_ciphertext(&action.output.enc_ciphertext)?;
        buf.extend_from_slice(&action.spend.nullifier);
        buf.extend_from_slice(&action.output.cmx);
        buf.extend_from_slice(&action.output.ephemeral_key);
        buf.extend_from_slice(compact_note);
    }

    Ok(blake2b_256_personalized(
        ZCASH_ORCHARD_ACTIONS_COMPACT_HASH_PERSONALIZATION,
        &[&buf],
    ))
}

fn hash_orchard_actions_memos(actions: &[OrchardAction]) -> Result<[u8; 32]> {
    let mut buf = Vec::new();

    for action in actions {
        let (_, memo, _) = split_enc_ciphertext(&action.output.enc_ciphertext)?;
        buf.extend_from_slice(memo);
    }

    Ok(blake2b_256_personalized(
        ZCASH_ORCHARD_ACTIONS_MEMOS_HASH_PERSONALIZATION,
        &[&buf],
    ))
}

fn hash_orchard_actions_noncompact(actions: &[OrchardAction]) -> Result<[u8; 32]> {
    let mut buf = Vec::new();

    for action in actions {
        let (_, _, post_memo) = split_enc_ciphertext(&action.output.enc_ciphertext)?;
        if action.output.out_ciphertext.len() != OUT_CIPHERTEXT_SIZE {
            return Err(Error::InvalidCiphertextLength {
                pool: "Orchard",
                field: "out_ciphertext",
                expected: OUT_CIPHERTEXT_SIZE,
                actual: action.output.out_ciphertext.len(),
            });
        }

        buf.extend_from_slice(&action.cv_net);
        buf.extend_from_slice(&action.spend.rk);
        buf.extend_from_slice(post_memo);
        buf.extend_from_slice(&action.output.out_ciphertext);
    }

    Ok(blake2b_256_personalized(
        ZCASH_ORCHARD_ACTIONS_NONCOMPACT_HASH_PERSONALIZATION,
        &[&buf],
    ))
}

fn split_enc_ciphertext(enc_ciphertext: &[u8]) -> Result<(&[u8], &[u8], &[u8])> {
    if enc_ciphertext.len() != ENC_CIPHERTEXT_SIZE {
        return Err(Error::Invalid(
            "invalid Orchard encrypted ciphertext length",
        ));
    }

    Ok((
        &enc_ciphertext[..COMPACT_NOTE_SIZE],
        &enc_ciphertext[COMPACT_NOTE_SIZE..MEMO_END],
        &enc_ciphertext[MEMO_END..],
    ))
}

fn orchard_value_sum_to_i64(value_sum: (u64, bool)) -> Result<i64> {
    let value = if value_sum.1 {
        -(i128::from(value_sum.0))
    } else {
        i128::from(value_sum.0)
    };

    i64::try_from(value).map_err(|_| Error::ValueSumOutOfRange {
        pool: "Orchard",
        value,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pczt::Pczt;

    extern crate std;

    const TEST_SEED: [u8; 64] = [0u8; 64];

    #[test]
    fn test_orchard_digest_v5_transparent_to_orchard() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/transparent_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");

        let pczt = Pczt::parse_and_validate(&payload_bytes, &TEST_SEED).unwrap();
        let digest = orchard_digest(&pczt.orchard).expect("should compute Orchard digest");
        let expected_digest = [0x2c, 0x20, 0x4b, 0x20, 0x2b, 0x7d, 0x17, 0xc2, 0x3a, 0xf4, 0xed, 0x46, 0x02, 0x61, 0x46, 0x8f, 0x72, 0x38, 0xbd, 0xca, 0x4b, 0xf2, 0x3a, 0x71, 0xc0, 0x7e, 0x08, 0x96, 0x66, 0x31, 0x62, 0x12];
        assert_eq!(digest, expected_digest);
    }

    #[test]
    fn test_orchard_digest_v5_sapling_to_orchard() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/sapling_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");

        let pczt = Pczt::parse_and_validate(&payload_bytes, &TEST_SEED).unwrap();
        let digest = orchard_digest(&pczt.orchard).expect("should compute Orchard digest");
        let expected_digest = [0x64, 0x1a, 0xf3, 0xb8, 0x6f, 0x6f, 0x84, 0xc1, 0x17, 0xae, 0x5d, 0xe4, 0x6b, 0x05, 0x8c, 0x5f, 0xa5, 0xb8, 0x6f, 0xc4, 0xe3, 0xad, 0xf1, 0xd6, 0x36, 0xb5, 0xc8, 0xc8, 0xf6, 0x08, 0xee, 0x97];
        assert_eq!(digest, expected_digest);
    }

    #[test]
    fn test_orchard_digest_v5_orchard_to_orchard() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/orchard_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");

        let pczt = Pczt::parse_and_validate(&payload_bytes, &TEST_SEED).unwrap();
        let digest = orchard_digest(&pczt.orchard).expect("should compute Orchard digest");
        let expected_digest = [0x3f, 0xfb, 0x9d, 0x38, 0x00, 0xf3, 0xff, 0x17, 0xcb, 0x90, 0x60, 0xb8, 0x2b, 0x1d, 0x94, 0x5d, 0xf5, 0x74, 0xfb, 0x07, 0xdb, 0x95, 0xd3, 0x61, 0x2c, 0xb5, 0xba, 0xb4, 0xa0, 0xbe, 0x4a, 0x55];
        assert_eq!(digest, expected_digest);
    }

    #[test]
    fn test_orchard_digest_v5_empty() {
        let bundle = OrchardBundle::default();
        let digest = orchard_digest(&bundle).expect("should compute empty Orchard digest");
        let expected_digest = [
            159, 190, 78, 209, 59, 12, 8, 230, 113, 193, 26, 52, 7, 216, 78, 17, 23, 205, 69, 2,
            138, 46, 238, 27, 159, 234, 231, 139, 72, 166, 226, 193,
        ];
        assert_eq!(digest, expected_digest);
    }

    #[test]
    fn orchard_value_sum_supports_i64_min() {
        assert_eq!(orchard_value_sum_to_i64((1_u64 << 63, true)), Ok(i64::MIN));
    }

    #[test]
    fn orchard_value_sum_reports_out_of_range() {
        assert_eq!(
            orchard_value_sum_to_i64((u64::MAX, false)),
            Err(Error::ValueSumOutOfRange {
                pool: "Orchard",
                value: i128::from(u64::MAX),
            })
        );
    }

    #[test]
    fn orchard_digest_reports_out_ciphertext_length() {
        let mut action = OrchardAction::default();
        action.output.enc_ciphertext = alloc::vec![0; ENC_CIPHERTEXT_SIZE];
        action.output.out_ciphertext = alloc::vec![0; OUT_CIPHERTEXT_SIZE + 1];

        assert_eq!(
            hash_orchard_actions_noncompact(&[action]),
            Err(Error::InvalidCiphertextLength {
                pool: "Orchard",
                field: "out_ciphertext",
                expected: OUT_CIPHERTEXT_SIZE,
                actual: OUT_CIPHERTEXT_SIZE + 1,
            })
        );
    }
}
