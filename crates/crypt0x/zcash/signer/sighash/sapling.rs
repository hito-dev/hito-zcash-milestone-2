use alloc::vec::Vec;

use crate::zcash::pczt::{SaplingBundle, SaplingOutput, SaplingSpend};
use crate::zcash::signer::constants::{
    ZCASH_SAPLING_HASH_PERSONALIZATION, ZCASH_SAPLING_OUTPUTS_COMPACT_HASH_PERSONALIZATION,
    ZCASH_SAPLING_OUTPUTS_HASH_PERSONALIZATION, ZCASH_SAPLING_OUTPUTS_MEMOS_HASH_PERSONALIZATION,
    ZCASH_SAPLING_OUTPUTS_NONCOMPACT_HASH_PERSONALIZATION,
    ZCASH_SAPLING_SPENDS_COMPACT_HASH_PERSONALIZATION, ZCASH_SAPLING_SPENDS_HASH_PERSONALIZATION,
    ZCASH_SAPLING_SPENDS_NONCOMPACT_HASH_PERSONALIZATION,
};
use crate::zcash::{Error, Result};

use libcrypt0_sys::blake2b::blake2b_256_personalized;

const ENC_CIPHERTEXT_SIZE: usize = 580;
const OUT_CIPHERTEXT_SIZE: usize = 80;
const COMPACT_NOTE_SIZE: usize = 52;
const MEMO_END: usize = 564;

pub fn sapling_digest(bundle: &SaplingBundle) -> Result<[u8; 32]> {
    if bundle.spends.is_empty() && bundle.outputs.is_empty() {
        return Ok(blake2b_256_personalized(
            ZCASH_SAPLING_HASH_PERSONALIZATION,
            &[],
        ));
    }

    let spends_digest = hash_sapling_spends(&bundle.spends, &bundle.anchor);
    let outputs_digest = hash_sapling_outputs(&bundle.outputs)?;
    let value_sum = i64::try_from(bundle.value_sum).map_err(|_| Error::ValueSumOutOfRange {
        pool: "Sapling",
        value: bundle.value_sum,
    })?;
    let value_sum = value_sum.to_le_bytes();

    Ok(blake2b_256_personalized(
        ZCASH_SAPLING_HASH_PERSONALIZATION,
        &[&spends_digest, &outputs_digest, &value_sum],
    ))
}

fn hash_sapling_spends(spends: &[SaplingSpend], anchor: &[u8; 32]) -> [u8; 32] {
    if spends.is_empty() {
        return blake2b_256_personalized(ZCASH_SAPLING_SPENDS_HASH_PERSONALIZATION, &[]);
    }

    let compact_digest = hash_sapling_spends_compact(spends);
    let noncompact_digest = hash_sapling_spends_noncompact(spends, anchor);

    blake2b_256_personalized(
        ZCASH_SAPLING_SPENDS_HASH_PERSONALIZATION,
        &[&compact_digest, &noncompact_digest],
    )
}

fn hash_sapling_spends_compact(spends: &[SaplingSpend]) -> [u8; 32] {
    let mut buf = Vec::new();

    for spend in spends {
        buf.extend_from_slice(&spend.nullifier);
    }

    blake2b_256_personalized(ZCASH_SAPLING_SPENDS_COMPACT_HASH_PERSONALIZATION, &[&buf])
}

fn hash_sapling_spends_noncompact(spends: &[SaplingSpend], anchor: &[u8; 32]) -> [u8; 32] {
    let mut buf = Vec::new();

    for spend in spends {
        buf.extend_from_slice(&spend.cv);
        buf.extend_from_slice(anchor);
        buf.extend_from_slice(&spend.rk);
    }

    blake2b_256_personalized(
        ZCASH_SAPLING_SPENDS_NONCOMPACT_HASH_PERSONALIZATION,
        &[&buf],
    )
}

fn hash_sapling_outputs(outputs: &[SaplingOutput]) -> Result<[u8; 32]> {
    if outputs.is_empty() {
        return Ok(blake2b_256_personalized(
            ZCASH_SAPLING_OUTPUTS_HASH_PERSONALIZATION,
            &[],
        ));
    }

    let compact_digest = hash_sapling_outputs_compact(outputs)?;
    let memos_digest = hash_sapling_outputs_memos(outputs)?;
    let noncompact_digest = hash_sapling_outputs_noncompact(outputs)?;

    Ok(blake2b_256_personalized(
        ZCASH_SAPLING_OUTPUTS_HASH_PERSONALIZATION,
        &[&compact_digest, &memos_digest, &noncompact_digest],
    ))
}

fn hash_sapling_outputs_compact(outputs: &[SaplingOutput]) -> Result<[u8; 32]> {
    let mut buf = Vec::new();

    for output in outputs {
        let (compact_note, _, _) = split_enc_ciphertext(&output.enc_ciphertext)?;
        buf.extend_from_slice(&output.cmu);
        buf.extend_from_slice(&output.ephemeral_key);
        buf.extend_from_slice(compact_note);
    }

    Ok(blake2b_256_personalized(
        ZCASH_SAPLING_OUTPUTS_COMPACT_HASH_PERSONALIZATION,
        &[&buf],
    ))
}

fn hash_sapling_outputs_memos(outputs: &[SaplingOutput]) -> Result<[u8; 32]> {
    let mut buf = Vec::new();

    for output in outputs {
        let (_, memo, _) = split_enc_ciphertext(&output.enc_ciphertext)?;
        buf.extend_from_slice(memo);
    }

    Ok(blake2b_256_personalized(
        ZCASH_SAPLING_OUTPUTS_MEMOS_HASH_PERSONALIZATION,
        &[&buf],
    ))
}

fn hash_sapling_outputs_noncompact(outputs: &[SaplingOutput]) -> Result<[u8; 32]> {
    let mut buf = Vec::new();

    for output in outputs {
        let (_, _, post_memo) = split_enc_ciphertext(&output.enc_ciphertext)?;
        if output.out_ciphertext.len() != OUT_CIPHERTEXT_SIZE {
            return Err(Error::InvalidCiphertextLength {
                pool: "Sapling",
                field: "out_ciphertext",
                expected: OUT_CIPHERTEXT_SIZE,
                actual: output.out_ciphertext.len(),
            });
        }

        buf.extend_from_slice(&output.cv);
        buf.extend_from_slice(post_memo);
        buf.extend_from_slice(&output.out_ciphertext);
    }

    Ok(blake2b_256_personalized(
        ZCASH_SAPLING_OUTPUTS_NONCOMPACT_HASH_PERSONALIZATION,
        &[&buf],
    ))
}

fn split_enc_ciphertext(enc_ciphertext: &[u8]) -> Result<(&[u8], &[u8], &[u8])> {
    if enc_ciphertext.len() != ENC_CIPHERTEXT_SIZE {
        return Err(Error::Invalid(
            "invalid Sapling encrypted ciphertext length",
        ));
    }

    Ok((
        &enc_ciphertext[..COMPACT_NOTE_SIZE],
        &enc_ciphertext[COMPACT_NOTE_SIZE..MEMO_END],
        &enc_ciphertext[MEMO_END..],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zcash::pczt::Pczt;

    extern crate std;

    const TEST_SEED: [u8; 64] = [0u8; 64];

    #[test]
    fn test_sapling_digest_v5_sapling_to_orchard() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/sapling_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");

        let pczt = Pczt::parse_and_validate(&payload_bytes, &TEST_SEED).unwrap();
        let digest = sapling_digest(&pczt.sapling).expect("should compute Sapling digest");
        let expected_digest = [0x6d, 0x22, 0x05, 0x98, 0x67, 0xc0, 0x58, 0x1f, 0xe7, 0x73, 0xbc, 0xd7, 0x95, 0x90, 0xea, 0x44, 0x7b, 0x6e, 0xdc, 0xc3, 0x18, 0x07, 0xff, 0xf2, 0x71, 0xc0, 0xef, 0x90, 0xb0, 0xcc, 0x43, 0xe4];
        assert_eq!(digest, expected_digest);
    }

    #[test]
    fn test_sapling_digest_v5_empty() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/transparent_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");

        let pczt = Pczt::parse_and_validate(&payload_bytes, &TEST_SEED).unwrap();
        let digest = sapling_digest(&pczt.sapling).expect("should compute Sapling digest");
        let expected_digest = [
            0x6f, 0x2f, 0xc8, 0xf9, 0x8f, 0xea, 0xfd, 0x94, 0xe7, 0x4a, 0x0d, 0xf4, 0xbe, 0xd7,
            0x43, 0x91, 0xee, 0x0b, 0x5a, 0x69, 0x94, 0x5e, 0x4c, 0xed, 0x8c, 0xa8, 0xa0, 0x95,
            0x20, 0x6f, 0x00, 0xae,
        ];
        assert_eq!(digest, expected_digest);
    }

    #[test]
    fn sapling_digest_reports_value_sum_out_of_range() {
        let bundle = SaplingBundle {
            spends: alloc::vec![SaplingSpend::default()],
            value_sum: i128::MAX,
            ..SaplingBundle::default()
        };

        assert_eq!(
            sapling_digest(&bundle),
            Err(Error::ValueSumOutOfRange {
                pool: "Sapling",
                value: i128::MAX,
            })
        );
    }

    #[test]
    fn sapling_digest_reports_out_ciphertext_length() {
        let output = SaplingOutput {
            enc_ciphertext: alloc::vec![0; ENC_CIPHERTEXT_SIZE],
            out_ciphertext: alloc::vec![0; OUT_CIPHERTEXT_SIZE - 1],
            ..SaplingOutput::default()
        };

        assert_eq!(
            hash_sapling_outputs_noncompact(&[output]),
            Err(Error::InvalidCiphertextLength {
                pool: "Sapling",
                field: "out_ciphertext",
                expected: OUT_CIPHERTEXT_SIZE,
                actual: OUT_CIPHERTEXT_SIZE - 1,
            })
        );
    }
}
