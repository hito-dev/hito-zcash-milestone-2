use ff::PrimeField;

use crate::pczt::SaplingSpend;
use crate::validate::{validate_shielded_zip32_derivation, verify_seed_fingerprint, Validate};
use crate::keys::sapling::derive_ask;
use crate::{Error, Result};

impl Validate for SaplingSpend {
    fn validate(&self, seed: &[u8], expected_coin_type: u32) -> Result<()> {
        verify_sapling_spend_ownership(self, expected_coin_type, seed)
    }
}

fn verify_sapling_spend_ownership(spend: &SaplingSpend, coin_type: u32, seed: &[u8]) -> Result<()> {
    let derivation = match &spend.zip32_derivation {
        Some(derivation) => derivation,
        None if spend.dummy_ask.is_some() => {
            return Err(Error::UnsupportedShieldedOwnershipValidation);
        }
        None => return Err(Error::MissingSaplingDerivation),
    };

    validate_shielded_zip32_derivation(derivation, coin_type)?;

    verify_seed_fingerprint(derivation, seed)?;

    let alpha = spend.alpha.ok_or(Error::MissingSaplingRandomizer)?;
    let alpha = Option::<jubjub::Scalar>::from(jubjub::Scalar::from_repr(alpha))
        .ok_or(Error::MissingSaplingRandomizer)?;

    let ask = derive_ask(derivation, seed)?;
    let randomized_key = ask.randomize(&alpha);
    let randomized_public_key = redjubjub::VerificationKey::from(&randomized_key);
    let randomized_public_key_bytes: [u8; 32] = randomized_public_key.into();

    //info!("Verifying Sapling spend ownership: rk from transaction = {:02x?}, derived randomized public key = {:02x?}",
    //    spend.rk, randomized_public_key_bytes);

    if randomized_public_key_bytes != spend.rk {
        return Err(Error::InvalidSaplingOwnership);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        pczt::SaplingSpend,
        signer::{constants::ZCASH_MAINNET_COIN_TYPE, vault::VaultDummy},
        keys::sapling::ExtendedSpendingKey,
        zip32::{hardened, parse_zip32_path, Zip32Derivation},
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

    fn valid_sapling_spend() -> SaplingSpend {
        let seed = [0u8; 64];
        let derivation = valid_zip32_derivation(&seed);
        let path = parse_zip32_path(&derivation).unwrap();
        let spending_key = ExtendedSpendingKey::from_path(&seed, &path).unwrap();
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

    #[test]
    fn sapling_missing_derivation_is_rejected() {
        let mut spend = valid_sapling_spend();
        spend.zip32_derivation = None;

        let seed = [0u8; 64]; // Replace with actual seed if available

        assert_eq!(
            verify_sapling_spend_ownership(&spend, ZCASH_MAINNET_COIN_TYPE, &seed),
            Err(Error::MissingSaplingDerivation)
        );
    }

    #[test]
    fn sapling_invalid_path_is_rejected() {
        let mut spend = valid_sapling_spend();
        spend.zip32_derivation = Some(invalid_zip32_derivation());
        let seed = [0u8; 64]; // Replace with actual seed if available

        assert_eq!(
            verify_sapling_spend_ownership(&spend, ZCASH_MAINNET_COIN_TYPE, &seed),
            Err(Error::InvalidDerivationPath)
        );
    }

    #[test]
    fn sapling_missing_randomizer_is_rejected() {
        let mut spend = valid_sapling_spend();
        spend.alpha = None;
        let seed = [0u8; 64]; // Replace with actual seed if available

        assert_eq!(
            verify_sapling_spend_ownership(&spend, ZCASH_MAINNET_COIN_TYPE, &seed),
            Err(Error::MissingSaplingRandomizer)
        );
    }

    #[test]
    fn sapling_unsupported_dummy_key_fails_closed() {
        let mut spend = valid_sapling_spend();
        spend.zip32_derivation = None;
        spend.dummy_ask = Some([1; 32]);
        let seed = [0u8; 64]; // Replace with actual seed if available

        assert_eq!(
            verify_sapling_spend_ownership(&spend, ZCASH_MAINNET_COIN_TYPE, &seed),
            Err(Error::UnsupportedShieldedOwnershipValidation)
        );
    }
}
