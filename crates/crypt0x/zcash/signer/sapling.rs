use crate::pczt::{Pczt, SaplingSpend};
use crate::signer::sighash::v5::{hash_digest, SignableInput};
use crate::signer::types::{SaplingSpendSignature, ZCashTransactionSigner};
use crate::validate::Validate;
use crate::zip32::sapling::spend_authorizing_key;
use crate::{Error, Result};

use libcrypt0_sys::rng::Libcrypt0Rng;

use ff::PrimeField;
use redjubjub::{SigningKey, SpendAuth, VerificationKey};

impl ZCashTransactionSigner {
    pub fn sign_sapling_spend(
        pczt: &Pczt<'_>,
        spend_index: usize,
        seed: &[u8],
    ) -> Result<Option<SaplingSpendSignature>> {
        let spend =
            pczt.sapling
                .spends
                .get(spend_index)
                .ok_or(Error::SaplingSpendIndexOutOfBounds {
                    index: spend_index,
                    spend_count: pczt.sapling.spends.len(),
                })?;

        spend.validate(seed, pczt.global.coin_type)?;

        let Some(ask) = spend_authorizing_key(spend, seed)? else {
            return Ok(None);
        };

        let sighash = hash_digest(pczt, SignableInput::Shielded)?;
        let signature = sign_sapling_spend_auth(spend, &ask, &sighash)?;

        Ok(Some(SaplingSpendSignature {
            spend_index,
            signature,
        }))
    }
}

fn sign_sapling_spend_auth(
    spend: &SaplingSpend,
    ask: &SigningKey<SpendAuth>,
    sighash: &[u8; 32],
) -> Result<[u8; 64]> {
    let alpha = spend.alpha.ok_or(Error::InvalidSpendingKey)?;
    let alpha = Option::<jubjub::Scalar>::from(jubjub::Scalar::from_repr(alpha))
        .ok_or(Error::InvalidSpendingKey)?;

    let randomized_key = ask.randomize(&alpha);
    let randomized_public_key = VerificationKey::from(&randomized_key);
    let randomized_public_key_bytes: [u8; 32] = randomized_public_key.into();

    if randomized_public_key_bytes != spend.rk {
        return Err(Error::InvalidSpendingKey);
    }

    let mut rng = Libcrypt0Rng;
    Ok(randomized_key.sign(&mut rng, sighash).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    extern crate std;

    #[test]
    fn sign_sapling_spend_without_derivation_is_rejected() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/sapling_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");

        let mut pczt = Pczt::parse_and_validate(&payload_bytes, &[0u8; 64]).unwrap();
        pczt.sapling.spends[0].zip32_derivation = None;
        let seed = [0u8; 64]; // Replace with actual seed if available
        let err = match ZCashTransactionSigner::sign_sapling_spend(&pczt, 0, &seed) {
            Ok(_) => panic!("sapling spend without derivation should fail"),
            Err(err) => err,
        };

        assert_eq!(err, Error::MissingSaplingDerivation);
    }
}
