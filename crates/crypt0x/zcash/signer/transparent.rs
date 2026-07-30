use crate::keys::derivation::TransparentAddressPath;
use crate::keys::transparent::derive_spending_key;
use crate::pczt::Pczt;
use crate::signer::constants::SIGHASH_ALL;
use crate::signer::sighash::v5::{hash_digest, SignableInput};
use crate::signer::types::{TransparentInputSignature, ZCashTransactionSigner};
use crate::{Error, Result};

impl ZCashTransactionSigner {
    pub fn sign_transparent_input(
        pczt: &Pczt<'_>,
        input_index: usize,
        seed: &[u8],
    ) -> Result<TransparentInputSignature> {
        let input = pczt.transparent.inputs.get(input_index).ok_or(
            Error::TransparentInputIndexOutOfBounds {
                index: input_index,
                input_count: pczt.transparent.inputs.len(),
            },
        )?;

        let (expected_public_key, derivation) = input
            .bip32_derivation
            .iter()
            .next()
            .ok_or(Error::MissingTransparentDerivation)?;

        let path = TransparentAddressPath::from_metadata(derivation, pczt.global.coin_type)?;
        let spending_key = derive_spending_key(seed, path)?;
        let actual_public_key = spending_key.public_key()?;

        if actual_public_key.as_slice() != expected_public_key {
            return Err(Error::Invalid(
                "derived public key does not match PCZT public key",
            ));
        }

        let sighash_type = input.sighash_type;

        if sighash_type != SIGHASH_ALL {
            return Err(Error::UnsupportedSighashType(sighash_type));
        }

        let sighash = hash_digest(pczt, SignableInput::Transparent { input_index, sighash_type })?;

        let mut signature_der =
            libcrypt0_sys::secp256k1::sign(&sighash, spending_key.expose_secret(), 0x49)
                .map_err(|_| Error::FailedDerivation)?;

        // Transparent signature format: DER-encoded ECDSA signature + sighash byte.
        signature_der.push(sighash_type);

        Ok(TransparentInputSignature {
            input_index,
            public_key: actual_public_key,
            signature_der,
            sighash_type,
        })
    }
}
