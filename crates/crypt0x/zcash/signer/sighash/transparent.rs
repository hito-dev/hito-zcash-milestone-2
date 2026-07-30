use alloc::vec::Vec;

use crate::encoding::compact_size;
use crate::pczt::{Transparent, TransparentInput, TransparentOutput};
use crate::signer::constants::{
    SIGHASH_ALL, ZCASH_OUTPUTS_HASH_PERSONALIZATION, ZCASH_PREVOUTS_HASH_PERSONALIZATION,
    ZCASH_SEQUENCE_HASH_PERSONALIZATION, ZCASH_TRANSPARENT_AMOUNTS_HASH_PERSONALIZATION,
    ZCASH_TRANSPARENT_HASH_PERSONALIZATION, ZCASH_TRANSPARENT_INPUT_HASH_PERSONALIZATION,
    ZCASH_TRANSPARENT_SCRIPTS_HASH_PERSONALIZATION,
};
use crate::{Error, Result};

use libcrypt0_sys::blake2b::blake2b_256_personalized;

pub fn transparent_digest(
    bundle: &Transparent,
    input_index: usize,
    hash_type: u8,
) -> Result<[u8; 32]> {
    if hash_type != SIGHASH_ALL {
        return Err(Error::UnsupportedSighashType(hash_type));
    }

    let input = bundle
        .inputs
        .get(input_index)
        .ok_or(Error::TransparentInputIndexOutOfBounds {
            index: input_index,
            input_count: bundle.inputs.len(),
        })?;

    let prevouts_digest = hash_prevouts(&bundle.inputs);
    let amounts_digest = hash_amounts(&bundle.inputs)?;
    let scripts_digest = hash_scriptpubkeys(&bundle.inputs);
    let sequence_digest = hash_sequences(&bundle.inputs);
    let outputs_digest = hash_outputs(&bundle.outputs)?;
    let txin_sig_digest = hash_txin_signature_data(input)?;

    Ok(blake2b_256_personalized(
        ZCASH_TRANSPARENT_HASH_PERSONALIZATION,
        &[
            &[hash_type],
            &prevouts_digest,
            &amounts_digest,
            &scripts_digest,
            &sequence_digest,
            &outputs_digest,
            &txin_sig_digest,
        ],
    ))
}

pub(super) fn transparent_digest_for_shielded_signing(bundle: &Transparent) -> Result<[u8; 32]> {
    if bundle.inputs.is_empty() {
        return transparent_txid_digest(bundle);
    }

    let prevouts_digest = hash_prevouts(&bundle.inputs);
    let amounts_digest = hash_amounts(&bundle.inputs)?;
    let scripts_digest = hash_scriptpubkeys(&bundle.inputs);
    let sequence_digest = hash_sequences(&bundle.inputs);
    let outputs_digest = hash_outputs(&bundle.outputs)?;
    let txin_sig_digest = empty_txin_signature_digest();

    Ok(blake2b_256_personalized(
        ZCASH_TRANSPARENT_HASH_PERSONALIZATION,
        &[
            &[SIGHASH_ALL],
            &prevouts_digest,
            &amounts_digest,
            &scripts_digest,
            &sequence_digest,
            &outputs_digest,
            &txin_sig_digest,
        ],
    ))
}

fn transparent_txid_digest(bundle: &Transparent) -> Result<[u8; 32]> {
    if bundle.inputs.is_empty() && bundle.outputs.is_empty() {
        return Ok(blake2b_256_personalized(
            ZCASH_TRANSPARENT_HASH_PERSONALIZATION,
            &[],
        ));
    }

    let prevouts_digest = hash_prevouts(&bundle.inputs);
    let sequence_digest = hash_sequences(&bundle.inputs);
    let outputs_digest = hash_outputs(&bundle.outputs)?;

    Ok(blake2b_256_personalized(
        ZCASH_TRANSPARENT_HASH_PERSONALIZATION,
        &[&prevouts_digest, &sequence_digest, &outputs_digest],
    ))
}

fn hash_prevouts(inputs: &[TransparentInput]) -> [u8; 32] {
    let mut buf = Vec::new();

    for input in inputs {
        compact_size::write_outpoint(&mut buf, input);
    }

    blake2b_256_personalized(ZCASH_PREVOUTS_HASH_PERSONALIZATION, &[&buf])
}

fn hash_amounts(inputs: &[TransparentInput]) -> Result<[u8; 32]> {
    let mut buf = Vec::new();

    for input in inputs {
        let value_i64 = i64::try_from(input.value).map_err(|_| Error::AmountOutOfRange(input.value))?;

        buf.extend_from_slice(&value_i64.to_le_bytes());
    }

    Ok(blake2b_256_personalized(
        ZCASH_TRANSPARENT_AMOUNTS_HASH_PERSONALIZATION,
        &[&buf],
    ))
}

fn hash_scriptpubkeys(inputs: &[TransparentInput]) -> [u8; 32] {
    let mut buf = Vec::new();

    for input in inputs {
        compact_size::write_script(&mut buf, &input.script_pubkey);
    }

    blake2b_256_personalized(ZCASH_TRANSPARENT_SCRIPTS_HASH_PERSONALIZATION, &[&buf])
}

fn hash_sequences(inputs: &[TransparentInput]) -> [u8; 32] {
    let mut buf = Vec::new();

    for input in inputs {
        let sequence = input.sequence.unwrap_or(0xffff_ffff);
        buf.extend_from_slice(&sequence.to_le_bytes());
    }

    blake2b_256_personalized(ZCASH_SEQUENCE_HASH_PERSONALIZATION, &[&buf])
}

fn hash_outputs(outputs: &[TransparentOutput]) -> Result<[u8; 32]> {
    let mut buf = Vec::new();

    for output in outputs {
        write_txout(&mut buf, output)?;
    }

    Ok(blake2b_256_personalized(
        ZCASH_OUTPUTS_HASH_PERSONALIZATION,
        &[&buf],
    ))
}

fn write_txout(out: &mut Vec<u8>, output: &TransparentOutput) -> Result<()> {
    let value_i64 = i64::try_from(output.value).map_err(|_| Error::AmountOutOfRange(output.value))?;

    out.extend_from_slice(&value_i64.to_le_bytes());
    compact_size::write_script(out, &output.script_pubkey);

    Ok(())
}

fn hash_txin_signature_data(input: &TransparentInput) -> Result<[u8; 32]> {
    let mut buf = Vec::new();

    // prevout: txid + index
    compact_size::write_outpoint(&mut buf, input);

    // value: 8-byte signed little-endian
    let value_i64 = i64::try_from(input.value).map_err(|_| Error::AmountOutOfRange(input.value))?;

    buf.extend_from_slice(&value_i64.to_le_bytes());

    // scriptPubKey: compact-size length + bytes
    compact_size::write_script(&mut buf, &input.script_pubkey);

    // nSequence: 4-byte unsigned little-endian
    let sequence = input.sequence.unwrap_or(0xffff_ffff);
    buf.extend_from_slice(&sequence.to_le_bytes());

    Ok(blake2b_256_personalized(
        ZCASH_TRANSPARENT_INPUT_HASH_PERSONALIZATION,
        &[&buf],
    ))
}

fn empty_txin_signature_digest() -> [u8; 32] {
    blake2b_256_personalized(ZCASH_TRANSPARENT_INPUT_HASH_PERSONALIZATION, &[])
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use crate::pczt::{Pczt, Transparent};
    #[test]
    fn test_transparent_sig_digest() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/transparent_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");

        let pczt = Pczt::parse_and_validate(&payload_bytes, &[0u8; 64]).unwrap();

        let digest = transparent_digest(&pczt.transparent, 0, SIGHASH_ALL).unwrap();
        let expected_digest = [30, 243, 142, 29, 208, 51, 78, 143, 23, 30, 119, 34, 184, 15, 120, 207, 116, 117, 201, 59, 66, 231, 173, 201, 16, 168, 113, 237, 102, 19, 153, 86];
        assert_eq!(digest, expected_digest);
    }

    #[test]
    fn transparent_digest_reports_unsupported_sighash_type() {
        assert_eq!(
            transparent_digest(&Transparent::default(), 0, 0x02),
            Err(Error::UnsupportedSighashType(0x02))
        );
    }

    #[test]
    fn transparent_digest_reports_input_index() {
        assert_eq!(
            transparent_digest(&Transparent::default(), 3, SIGHASH_ALL),
            Err(Error::TransparentInputIndexOutOfBounds {
                index: 3,
                input_count: 0,
            })
        );
    }

    #[test]
    fn transparent_digest_reports_amount_out_of_range() {
        let input = TransparentInput {
            value: u64::MAX,
            ..TransparentInput::default()
        };

        assert_eq!(
            hash_amounts(&[input]),
            Err(Error::AmountOutOfRange(u64::MAX))
        );
    }
}
