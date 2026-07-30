use crate::validate::{validate_pczt_for_signing, Validate};
use crate::{pczt::Pczt, signer::ZCashTransactionSigner, Error, Result};
use alloc::vec::Vec;
use hito_core::info;

const FLAG_TRANSPARENT_INPUTS_MODIFIABLE: u8 = 0b0000_0001;
const FLAG_TRANSPARENT_OUTPUTS_MODIFIABLE: u8 = 0b0000_0010;
const FLAG_SHIELDED_MODIFIABLE: u8 = 0b1000_0000;

pub trait Signer {
    fn sign(&mut self, seed: &[u8]) -> Result<()>;
}

impl Signer for Pczt<'_> {
    fn sign(&mut self, seed: &[u8]) -> Result<()> {
        sign_pczt(self, seed)
    }
}

fn update_tx_modifiable(tx_modifiable: &mut u8) {
    // Update the sighash type in the tx_modifiable buffer
    *tx_modifiable &=
        !(FLAG_TRANSPARENT_INPUTS_MODIFIABLE
            | FLAG_TRANSPARENT_OUTPUTS_MODIFIABLE
            | FLAG_SHIELDED_MODIFIABLE);
}

pub fn sign_pczt<'a>(pczt: &mut Pczt<'a>, seed: &[u8]) -> Result<()> {
    info!("Starting to sign PCZT transaction with {} transparent inputs, {} sapling spends, and {} orchard actions",
        pczt.transparent.inputs.len(),
        pczt.sapling.spends.len(),
        pczt.orchard.actions.len(),
    );
    validate_pczt_for_signing(pczt, seed)?;

    let mut signed_any = false;

    signed_any |= sign_pczt_transparent_inputs(pczt, seed)?;
    signed_any |= sign_pczt_sapling_spends(pczt, seed)?;
    signed_any |= sign_pczt_orchard_actions(pczt, seed)?;

    if !signed_any {
        return Err(Error::LengthOverflow);
    }

    Ok(())
}

fn sign_pczt_transparent_inputs<'a>(pczt: &mut Pczt<'a>, seed: &[u8]) -> Result<bool> {
    let mut signatures = Vec::new();

    for input_index in 0..pczt.transparent.inputs.len() {
        signatures.push(ZCashTransactionSigner::sign_transparent_input(
            pczt,
            input_index,
            seed,
        )?);
    }

    for signature in signatures {
        let input_count = pczt.transparent.inputs.len();
        let input = pczt
            .transparent
            .inputs
            .get_mut(signature.input_index)
            .ok_or(Error::TransparentInputIndexOutOfBounds {
                index: signature.input_index,
                input_count,
            })?;

        input
            .partial_signatures
            .insert(signature.public_key, signature.signature_der);

        update_tx_modifiable(&mut pczt.global.tx_modifiable);
    }

    Ok(!pczt.transparent.inputs.is_empty())
}

fn sign_pczt_sapling_spends<'a>(pczt: &mut Pczt<'a>, seed: &[u8]) -> Result<bool> {
    let mut signatures = Vec::new();

    for spend_index in 0..pczt.sapling.spends.len() {
        if let Some(signature) = ZCashTransactionSigner::sign_sapling_spend(pczt, spend_index, seed)? {
            signatures.push(signature);
        }
    }

    for signature in &signatures {
        let spend_count = pczt.sapling.spends.len();
        let spend = pczt.sapling.spends.get_mut(signature.spend_index).ok_or(
            Error::SaplingSpendIndexOutOfBounds {
                index: signature.spend_index,
                spend_count,
            },
        )?;

        spend.spend_auth_sig = Some(signature.signature);

        update_tx_modifiable(&mut pczt.global.tx_modifiable);
    }

    Ok(!signatures.is_empty())
}

fn sign_pczt_orchard_actions<'a>(pczt: &mut Pczt<'a>, seed: &[u8]) -> Result<bool> {
    let mut signatures = Vec::new();

    for (i, action) in pczt.orchard.actions.iter().enumerate() {
        if action.spend.dummy_sk.is_some() {
            return Err(Error::UnsupportedShieldedOwnershipValidation);
        }
        if action.spend.spend_auth_sig.is_some() {
            info!(
                "Skipping signing for Orchard output-only action at index {}",
                i
            );
            continue; // Skip signing for output-only actions
        }
        if action.validate(seed, pczt.global.coin_type).is_err() {
            info!("Skipping signing for Orchard action at index {} due to failed ownership validation", i);
            continue; // Skip signing if ownership validation fails
        }
        if let Some(signature) = ZCashTransactionSigner::sign_orchard_action(pczt, i, seed)? {
            info!("Signed Orchard action at index {}", i);
            signatures.push(signature);
        }
    }

    for signature in &signatures {
        let action_count = pczt.orchard.actions.len();
        let action = pczt.orchard.actions.get_mut(signature.action_index).ok_or(
            Error::OrchardActionIndexOutOfBounds {
                index: signature.action_index,
                action_count,
            },
        )?;

        action.spend.spend_auth_sig = Some(signature.signature);

        update_tx_modifiable(&mut pczt.global.tx_modifiable);
    }

    info!("Signatures: {}", signatures.len());

    Ok(!signatures.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;

    #[test]
    fn test_sign_pczt_transparent_to_orchard_rejects_dummy_orchard_key() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/transparent_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");
        let seed = [0u8; 64];

        let mut pczt = Pczt::parse_and_validate(&payload_bytes, &seed).unwrap();
        pczt.orchard.actions[0].spend.dummy_sk = Some(libcrypt0_sys::hex::decode("0000000000000000000000000000000000000000000000000000000000000000").unwrap().try_into().unwrap());
        let err = sign_pczt(&mut pczt, &seed).expect_err("dummy Orchard key must fail closed");

        assert_eq!(err, Error::UnsupportedShieldedOwnershipValidation);
    }

    #[test]
    fn test_sign_pczt_orchard_to_orchard_rejects_dummy_orchard_key() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/orchard_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");
        let seed = [0u8; 64];

        let mut pczt = Pczt::parse_and_validate(&payload_bytes, &seed).unwrap();
        pczt.orchard.actions[0].spend.dummy_sk = Some(libcrypt0_sys::hex::decode("0000000000000000000000000000000000000000000000000000000000000000").unwrap().try_into().unwrap());
        let before = pczt.clone();
        let err = sign_pczt(&mut pczt, &seed).expect_err("dummy Orchard key must fail closed");

        assert_eq!(err, Error::UnsupportedShieldedOwnershipValidation);
        assert_eq!(pczt, before, "PCZT should not be modified when signing fails");
    }
}
