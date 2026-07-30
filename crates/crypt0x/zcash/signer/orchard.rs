use crate::pczt::{OrchardAction, Pczt};
use crate::signer::sighash::v5::{hash_digest, SignableInput};
use crate::signer::types::{OrchardActionSignature, ZCashTransactionSigner};
use crate::validate::Validate;
use crate::zip32::{hardened, unharden, Zip32Derivation};
use crate::{Error, Result};

// // use orchard::keys::{SpendAuthorizingKey, SpendingKey};
use crate::keys::orchard::{OrchardSpendAuthorizingKey, OrchardSpendingKey};
// // use orchard::primitives::redpallas::{SigningKey, SpendAuth, VerificationKey};
use crate::primitives::redpallas::{SigningKey, SpendAuth, VerificationKey};
use pasta_curves::pallas;
// use crate::pasta_curves::pallas;
use ff::PrimeField;

use hito_core::info;

use libcrypt0_sys::hex;

impl ZCashTransactionSigner {
    pub fn sign_orchard_action(
        pczt: &Pczt<'_>,
        action_index: usize,
        seed: &[u8],
    ) -> Result<Option<OrchardActionSignature>> {
        let action =
            pczt.orchard
                .actions
                .get(action_index)
                .ok_or(Error::OrchardActionIndexOutOfBounds {
                    index: action_index,
                    action_count: pczt.orchard.actions.len(),
                })?;

        action.validate(seed, pczt.global.coin_type)?;

        let Some(ask) = orchard_spend_authorizing_key(action, seed)? else {
            return Ok(None);
        };

        let sighash = hash_digest(pczt, SignableInput::Shielded)?;
        let signature = sign_orchard_spend_auth(action, &ask, &sighash)?;

        info!("Sighash: {}", hex::encode(&sighash));

        info!("Singature hex: {}", hex::encode(&signature));

        Ok(Some(OrchardActionSignature {
            action_index,
            signature,
        }))
    }
}

fn orchard_spend_authorizing_key(action: &OrchardAction, seed: &[u8]) -> Result<Option<SigningKey<SpendAuth>>> {
    if let Some(derivation) = &action.spend.zip32_derivation {
        let spending_key = derive_orchard_spending_key(derivation, seed)?;
        return Ok(Some(orchard_ask_from_spending_key(&spending_key)));
    }

    let Some(dummy_sk) = action.spend.dummy_sk else {
        return Ok(None);
    };

    let spending_key = Option::<OrchardSpendingKey>::from(OrchardSpendingKey::from_bytes(dummy_sk))
        .ok_or(Error::InvalidSpendingKey)?;

    Ok(Some(orchard_ask_from_spending_key(&spending_key)))
}

fn derive_orchard_spending_key(derivation: &Zip32Derivation, seed: &[u8]) -> Result<OrchardSpendingKey> {
    let path = derivation.derivation_path.as_slice();

    if path.len() != 3 || path[0] != hardened(32) {
        return Err(Error::InvalidDerivationPath);
    }

    let coin_type = unharden(path[1])?;
    let account = crate::keys::AccountId::try_from(unharden(path[2])?)
        .map_err(|_| Error::InvalidDerivationPath)?;

    OrchardSpendingKey::from_zip32_seed(seed, coin_type, account.into())
        .map_err(|_| Error::InvalidDerivationPath)
}

fn orchard_ask_from_spending_key(spending_key: &OrchardSpendingKey) -> SigningKey<SpendAuth> {
    let ask = OrchardSpendAuthorizingKey::from(spending_key);
    ask.randomize(&pallas::Scalar::zero())
}

fn sign_orchard_spend_auth(
    action: &OrchardAction,
    ask: &SigningKey<SpendAuth>,
    sighash: &[u8; 32],
) -> Result<[u8; 64]> {
    
    let alpha = action.spend.alpha.ok_or(Error::MissingOrchardRandomizer)?;
    let alpha = Option::<pallas::Scalar>::from(pallas::Scalar::from_repr(alpha))
        .ok_or(Error::MissingOrchardRandomizer)?;

    let randomized_key = ask.randomize(&alpha);
    let randomized_public_key = VerificationKey::from(&randomized_key);
    let randomized_public_key_bytes: [u8; 32] = (&randomized_public_key).into();

    if randomized_public_key_bytes != action.spend.rk {
        return Err(Error::InvalidOrchardOwnership);
    }

    let signature = randomized_key.sign(sighash);
    Ok((&signature).into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::redpallas::Signature;

    extern crate std;

    fn orchard_to_orchard_pczt_bytes() -> std::vec::Vec<u8> {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        std::fs::read(current_dir.join("pczt/test-data/orchard_to_orchard_unsigned.pczt"))
            .expect("test data file should be present")
    }

    fn owned_first_action_pczt() -> Pczt<'static> {
        let payload_bytes = orchard_to_orchard_pczt_bytes();
        let bytes = std::boxed::Box::leak(payload_bytes.into_boxed_slice());
        let mut pczt = Pczt::parse_and_validate(bytes, &[0u8; 64]).unwrap();
        make_first_action_owned(&mut pczt);
        pczt
    }

    fn make_first_action_owned(pczt: &mut Pczt<'_>) {
        let derivation = Zip32Derivation {
            seed_fingerprint: [0; 32],
            derivation_path: alloc::vec![hardened(32), hardened(133), hardened(0)],
        };
        let seed = [0u8; 64]; // Replace with actual seed if available
        let spending_key = derive_orchard_spending_key(&derivation, &seed).unwrap();
        let ask = orchard_ask_from_spending_key(&spending_key);
        let alpha = pczt.orchard.actions[0].spend.alpha.unwrap();
        let alpha = Option::<pallas::Scalar>::from(pallas::Scalar::from_repr(alpha)).unwrap();
        let randomized_key = ask.randomize(&alpha);
        let randomized_public_key = VerificationKey::from(&randomized_key);

        pczt.orchard.actions[0].spend.rk = (&randomized_public_key).into();
        pczt.orchard.actions[0].spend.zip32_derivation = Some(derivation);
        pczt.orchard.actions[0].spend.dummy_sk = None;
    }

    fn sign_first_action(pczt: &Pczt<'_>) -> OrchardActionSignature {
        let seed = [0u8; 64]; // Replace with actual seed if available
        ZCashTransactionSigner::sign_orchard_action(pczt, 0, &seed)
            .expect("should sign Orchard action")
            .expect("action should have ZIP32-derived signing key")
    }

    fn verification_key_for_first_action(pczt: &Pczt<'_>) -> VerificationKey<SpendAuth> {
        VerificationKey::<SpendAuth>::try_from(pczt.orchard.actions[0].spend.rk)
            .expect("rk should be valid")
    }

    fn spend_auth_signature(bytes: [u8; 64]) -> Signature<SpendAuth> {
        Signature::<SpendAuth>::try_from(bytes).expect("signature should be valid")
    }

    #[test]
    fn signs_orchard_action_with_zip32_key_smoke_test() {
        let pczt = owned_first_action_pczt();
        let signature = sign_first_action(&pczt);

        assert_eq!(signature.action_index, 0);
        assert_ne!(signature.signature, [0; 64]);
    }

    #[test]
    fn signature_verifies_against_action_rk() {
        let pczt = owned_first_action_pczt();
        let signature = sign_first_action(&pczt);
        let rk = verification_key_for_first_action(&pczt);
        let sig = spend_auth_signature(signature.signature);
        let sighash =
            hash_digest(&pczt, SignableInput::Shielded).expect("should be able to compute sighash");

        assert!(rk.verify(&sighash, &sig).is_ok());
    }

    #[test]
    fn signature_does_not_verify_with_wrong_sighash() {
        let pczt = owned_first_action_pczt();
        let signature = sign_first_action(&pczt);
        let rk = verification_key_for_first_action(&pczt);
        let sig = spend_auth_signature(signature.signature);
        let wrong_sighash = [42u8; 32];

        assert!(rk.verify(&wrong_sighash, &sig).is_err());
    }

    #[test]
    fn fails_if_rk_does_not_match_derived_key() {
        let mut pczt = owned_first_action_pczt();
        pczt.orchard.actions[0].spend.rk[0] ^= 1;
        let seed = [0u8; 64]; // Replace with actual seed if available

        let err = ZCashTransactionSigner::sign_orchard_action(&pczt, 0, &seed)
            .expect_err("mismatched rk should fail");

        assert_eq!(err, Error::InvalidOrchardOwnership);
    }

    #[test]
    fn fails_if_alpha_is_missing() {
        let mut pczt = owned_first_action_pczt();
        pczt.orchard.actions[0].spend.alpha = None;
        let seed = [0u8; 64]; // Replace with actual seed if available

        let err = ZCashTransactionSigner::sign_orchard_action(&pczt, 0, &seed)
            .expect_err("missing alpha should fail");

        assert_eq!(err, Error::MissingOrchardRandomizer);
    }

    #[test]
    fn fails_if_action_has_no_derivation() {
        let mut pczt = owned_first_action_pczt();
        pczt.orchard.actions[0].spend.zip32_derivation = None;
        pczt.orchard.actions[0].spend.dummy_sk = None;
        let seed = [0u8; 64]; // Replace with actual seed if available

        let err = ZCashTransactionSigner::sign_orchard_action(&pczt, 0, &seed)
            .expect_err("action without derivation should fail");

        assert_eq!(err, Error::MissingOrchardDerivation);
    }
}
