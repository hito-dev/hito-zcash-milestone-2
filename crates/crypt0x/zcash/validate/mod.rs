use crate::keys::derivation::{SeedFingerprint, ShieldedAccountPath, TransparentAddressPath};
use crate::pczt::Pczt;
use crate::zip32::Zip32Derivation;
use crate::Error;
use crate::Result;

pub mod orchard;
pub mod sapling;
pub mod transparent;

pub trait Validate {
    fn validate(&self, seed: &[u8], expected_coin_type: u32) -> Result<()>;
}

pub fn validate_pczt_for_signing(pczt: &Pczt, seed: &[u8]) -> Result<()> {
    // Transparent inputs validation
    for input in &pczt.transparent.inputs {
        input.validate(seed, pczt.global.coin_type)?;
    }

    // Sapling spends validation
    for spend in &pczt.sapling.spends {
        spend.validate(seed, pczt.global.coin_type)?;
    }

    // Orchard actions validation
    for action in &pczt.orchard.actions {
        if action.spend.spend_auth_sig.is_some() {
            continue;
        }
        action.validate(seed, pczt.global.coin_type)?;
    }
    Ok(())
}

pub fn verify_seed_fingerprint(derivation: &Zip32Derivation, seed: &[u8]) -> Result<()> {
    if SeedFingerprint::from_seed(seed)?.to_bytes() != derivation.seed_fingerprint {
        return Err(Error::InvalidSeedFingerprint);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShieldedZip32Path {
    coin_type: u32,
    account: u32,
}

pub fn validate_shielded_zip32_derivation(
    derivation: &Zip32Derivation,
    expected_coin_type: u32,
) -> Result<ShieldedZip32Path> {
    let path = ShieldedAccountPath::from_metadata(derivation, expected_coin_type)?;
    Ok(ShieldedZip32Path {
        coin_type: path.coin_type(),
        account: path.account().value(),
    })
}

pub(crate) fn validate_shielded_derivation_path(
    derivation: &Zip32Derivation,
    expected_coin_type: u32,
) -> Result<()> {
    validate_shielded_zip32_derivation(derivation, expected_coin_type).map(|_| ())
}

pub fn validate_transparent_derivation_path(
    derivation: &Zip32Derivation,
    expected_coin_type: u32,
) -> Result<()> {
    TransparentAddressPath::from_metadata(derivation, expected_coin_type).map(|_| ())
}

#[cfg(test)]
mod tests {
    use ff::PrimeField;
    use pasta_curves::pallas;

    use crate::keys::derivation::ZCASH_MAINNET_COIN_TYPE;
    use crate::pczt::{
        Envelope, Global, OrchardAction, OrchardBundle, OrchardOutput, OrchardSpend, SaplingBundle,
        SaplingSpend, Transparent, TransparentInput,
    };
    use crate::signer::vault::VaultDummy;
    use crate::zip32::{hardened, parse_zip32_path, sapling};

    use super::*;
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

    fn valid_sapling_spend() -> SaplingSpend {
        let seed = [0u8; 64];
        let derivation = valid_zip32_derivation(&seed);
        let path = parse_zip32_path(&derivation).unwrap();
        let spending_key = crate::keys::sapling::ExtendedSpendingKey::from_path(&seed, &path).unwrap();
        let ask = spending_key.spend_authorizing_key().unwrap();
        let alpha = jubjub::Scalar::from(7u64).to_repr();
        let randomized_key = ask.randomize(&jubjub::Scalar::from(7u64));
        let randomized_public_key = redjubjub::VerificationKey::from(&randomized_key);

        SaplingSpend {
            rk: randomized_public_key.into(),
            alpha: Some(alpha),
            zip32_derivation: Some(derivation),
            ..SaplingSpend::default()
        }
    }

    fn valid_orchard_action() -> OrchardAction {
        let seed = [0u8; 64];
        let derivation = valid_zip32_derivation(&seed);
        let ask = crate::keys::orchard::derive_ask(&seed, ZCASH_MAINNET_COIN_TYPE, 0).unwrap();
        let alpha = pallas::Scalar::from(11u64).to_repr();
        let randomized_key = ask.randomize(&pallas::Scalar::from(11u64));
        let randomized_public_key =
            crate::zcash::primitives::redpallas::VerificationKey::from(&randomized_key);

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

    fn empty_payload() -> Pczt<'static> {
        Pczt {
            envelope: Envelope {
                version: 1,
                payload: [0u8; 32].as_slice(),
            },
            global: Global {
                coin_type: ZCASH_MAINNET_COIN_TYPE,
                ..Global::default()
            },
            transparent: Transparent::default(),
            sapling: SaplingBundle::default(),
            orchard: OrchardBundle::default(),
        }
    }

    #[test]
    fn top_level_validation_invokes_sapling_validator() {
        let mut payload = empty_payload();
        let mut spend = valid_sapling_spend();
        spend.zip32_derivation = None;
        payload.sapling.spends.push(spend);
        let seed = [0u8; 64]; // Replace with actual seed if available

        assert_eq!(
            validate_pczt_for_signing(&payload, &seed),
            Err(Error::MissingSaplingDerivation)
        );
    }

    #[test]
    fn top_level_validation_invokes_orchard_validator() {
        let mut payload = empty_payload();
        let mut action = valid_orchard_action();
        action.spend.zip32_derivation = None;
        payload.orchard.actions.push(action);
        let seed = [0u8; 64]; // Replace with actual seed if available

        assert_eq!(
            validate_pczt_for_signing(&payload, &seed),
            Err(Error::MissingOrchardDerivation)
        );
    }

    #[test]
    fn top_level_validation_invokes_transparent_validator() {
        let mut payload = empty_payload();
        payload.transparent.inputs.push(TransparentInput::default());
        let seed = [0u8; 64]; // Replace with actual seed if available

        assert_eq!(
            validate_pczt_for_signing(&payload, &seed),
            Err(Error::InvalidTransparentBundle)
        );
    }
}
