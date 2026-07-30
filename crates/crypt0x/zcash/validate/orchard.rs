use ff::PrimeField;
use hito_core::info;
use pasta_curves::pallas;

use crate::pczt::OrchardAction;
use crate::primitives::redpallas::VerificationKey;
use crate::validate::{validate_shielded_zip32_derivation, verify_seed_fingerprint, Validate};
use crate::keys::orchard::derive_ask;
use crate::{Error, Result};

impl Validate for OrchardAction {
    fn validate(&self, seed: &[u8], expected_coin_type: u32) -> Result<()> {
        verify_orchard_action_ownership(self, expected_coin_type, seed)
    }
}

fn verify_orchard_action_ownership(
    action: &OrchardAction,
    coin_type: u32,
    seed: &[u8],
) -> Result<()> {
    let derivation = match &action.spend.zip32_derivation {
        Some(derivation) => derivation,
        None if action.spend.dummy_sk.is_some() => {
            return Err(Error::UnsupportedShieldedOwnershipValidation);
        }
        None => return Err(Error::MissingOrchardDerivation),
    };

    if action.spend.spend_auth_sig.is_some() {
        info!("Orchard action already has spend_auth_sig, skipping signing");
        return Ok(()); // Skip ownership validation for output-only actions
    }

    //info!("Derivation for Orchard action: {:?}", derivation);

    let path = validate_shielded_zip32_derivation(derivation, coin_type)?;

    let alpha = action.spend.alpha.ok_or(Error::MissingOrchardRandomizer)?;
    //info!("Orchard action alpha (randomizer): {:02x?}", alpha);
    let alpha = Option::<pallas::Scalar>::from(pallas::Scalar::from_repr(alpha))
        .ok_or(Error::MissingOrchardRandomizer)?;

    verify_seed_fingerprint(derivation, seed)?;

    let ask = derive_ask(seed, path.coin_type, path.account)?;
    let randomized_key = ask.randomize(&alpha);
    let randomized_public_key = VerificationKey::from(&randomized_key);
    let randomized_public_key_bytes: [u8; 32] = (&randomized_public_key).into();

    if randomized_public_key_bytes != action.spend.rk {
        return Err(Error::InvalidOrchardOwnership);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        pczt::{OrchardOutput, OrchardSpend},
        signer::{constants::ZCASH_MAINNET_COIN_TYPE, vault::VaultDummy},
        zip32::{hardened, Zip32Derivation},
    };

    fn valid_zip32_derivation(seed: &[u8]) -> Zip32Derivation {
        let vault_seed: [u8; 64] = seed.try_into().expect("seed must be 64 bytes");
        let vault = VaultDummy::new(vault_seed);
        Zip32Derivation {
            seed_fingerprint: vault.get_seed_fingerprint(),
            derivation_path: alloc::vec![
                hardened(32),
                hardened(ZCASH_MAINNET_COIN_TYPE),
                hardened(0),
            ],
        }
    }

    fn invalid_zip32_derivation() -> Zip32Derivation {
        Zip32Derivation {
            seed_fingerprint: [0; 32],
            derivation_path: alloc::vec![
                hardened(44),
                hardened(ZCASH_MAINNET_COIN_TYPE),
                hardened(0),
            ],
        }
    }

    fn valid_orchard_action() -> OrchardAction {
        let seed = [0u8; 64];
        let derivation = valid_zip32_derivation(&seed);
        let ask = derive_ask(&seed, ZCASH_MAINNET_COIN_TYPE, 0).unwrap();
        let alpha = pallas::Scalar::from(11u64).to_repr();
        let randomized_key = ask.randomize(&pallas::Scalar::from(11u64));
        let randomized_public_key = VerificationKey::from(&randomized_key);

        OrchardAction {
            spend: OrchardSpend {
                rk: (&randomized_public_key).into(),
                alpha: Some(alpha),
                zip32_derivation: Some(derivation),
                ..OrchardSpend::default()
            },
            output: OrchardOutput::default(),
            ..OrchardAction::default()
        }
    }

    #[test]
    fn missing_derivation_is_rejected() {
        let mut action = valid_orchard_action();
        action.spend.zip32_derivation = None;
        let seed = [0u8; 64]; // Replace with actual seed if available

        assert_eq!(
            action.validate(&seed, ZCASH_MAINNET_COIN_TYPE),
            Err(Error::MissingOrchardDerivation)
        );
    }

    #[test]
    fn invalid_path_is_rejected() {
        let mut action = valid_orchard_action();
        action.spend.zip32_derivation = Some(invalid_zip32_derivation());
        let seed = [0u8; 64]; // Replace with actual seed if available

        assert_eq!(
            action.validate(&seed, ZCASH_MAINNET_COIN_TYPE),
            Err(Error::InvalidDerivationPath)
        );
    }

    #[test]
    fn missing_randomizer_is_rejected() {
        let mut action = valid_orchard_action();
        action.spend.alpha = None;
        let seed = [0u8; 64]; // Replace with actual seed if available

        assert_eq!(
            action.validate(&seed, ZCASH_MAINNET_COIN_TYPE),
            Err(Error::MissingOrchardRandomizer)
        );
    }

    #[test]
    fn unsupported_dummy_key_fails_closed() {
        let mut action = valid_orchard_action();
        action.spend.zip32_derivation = None;
        action.spend.dummy_sk = Some([1; 32]);
        let seed = [0u8; 64]; // Replace with actual seed if available

        assert_eq!(
            action.validate(&seed, ZCASH_MAINNET_COIN_TYPE),
            Err(Error::UnsupportedShieldedOwnershipValidation)
        );
    }
}
