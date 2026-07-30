use crate::{Error, Result};
use alloc::vec::Vec;

use super::types::ZCashTransactionSigner;
use crate::keys::derivation::TransparentAddressPath;
use crate::keys::transparent::derive_spending_key;
use crate::zip32::ChildIndex;
use crate::zip32::Zip32Derivation;

impl ZCashTransactionSigner {
    pub fn derive_transparent_private_key(
        seed: &[u8],
        derivation: &Zip32Derivation,
        expected_coin_type: u32,
    ) -> Result<[u8; 32]> {
        let path = TransparentAddressPath::from_metadata(derivation, expected_coin_type)?;
        let key = derive_spending_key(seed, path)?;
        Ok(*key.expose_secret())
    }

    pub fn derive_private_key_from_seed(
        seed: &[u8],
        path: &Vec<ChildIndex>,
        expected_coin_type: u32,
    ) -> Result<[u8; 32]> {
        if path.len() != 5 {
            return Err(Error::InvalidDerivationPath);
        }
        let metadata = Zip32Derivation {
            seed_fingerprint: [0; 32],
            derivation_path: path.iter().map(ChildIndex::raw_index).collect(),
        };
        Self::derive_transparent_private_key(seed, &metadata, expected_coin_type)
    }

    pub fn transparent_public_key_compressed(private_key: &[u8]) -> Result<[u8; 33]> {
        libcrypt0_sys::secp256k1::public_key_compressed(private_key)
            .map_err(|_| Error::FailedDerivation)
    }

    pub fn sign_transparent_sighash_der(private_key: &[u8], sighash: &[u8; 32]) -> Result<Vec<u8>> {
        let signature = libcrypt0_sys::secp256k1::sign(sighash, private_key, 0x49)
            .map_err(|_| Error::FailedDerivation)?;

        Ok(signature.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signer::constants::ZCASH_MAINNET_COIN_TYPE;
    extern crate std;
    use alloc::vec;
    use hito_core::info;

    #[test]
    fn test_derive_transparent_public_key_compressed() {
        let seed = [0u8; 64];

        let expected_coin_type = ZCASH_MAINNET_COIN_TYPE; // ZCASH_MAINNET_COIN_TYPE

        let derivation = vec![
            ChildIndex::Hardened(44),
            ChildIndex::Hardened(expected_coin_type), // ZCASH_MAINNET_COIN_TYPE
            ChildIndex::Hardened(0),
            ChildIndex::NonHardened(0),
            ChildIndex::NonHardened(0),
        ];

        let priv_key = ZCashTransactionSigner::derive_private_key_from_seed(
            &seed,
            &derivation,
            expected_coin_type,
        )
        .unwrap();
        let pub_key = ZCashTransactionSigner::transparent_public_key_compressed(&priv_key).unwrap();

        assert_eq!(priv_key.len(), 32);
        assert_eq!(pub_key.len(), 33);

        assert_eq!(
            libcrypt0_sys::hex::encode(&pub_key),
            "020a7817627adfe153da8e291fe3eaeac0618cfb3d06d2df59e76a0311c23e7116"
        );
    }

    #[test]
    fn test_derive_transparent_public_key_compressed_zcash_fixture_path() {
        use crate::signer::constants::ZCASH_MAINNET_COIN_TYPE;

        let seed = [1u8; 64];

        let derivation = vec![
            ChildIndex::Hardened(44),
            ChildIndex::Hardened(ZCASH_MAINNET_COIN_TYPE), // ZCASH_MAINNET_COIN_TYPE
            ChildIndex::Hardened(0),
            ChildIndex::NonHardened(0),
            ChildIndex::NonHardened(0),
        ];

        let priv_key = ZCashTransactionSigner::derive_private_key_from_seed(
            &seed,
            &derivation,
            ZCASH_MAINNET_COIN_TYPE,
        )
        .unwrap();

        let pub_key = ZCashTransactionSigner::transparent_public_key_compressed(&priv_key).unwrap();

        info!("priv_key: {}", libcrypt0_sys::hex::encode(&priv_key));
        info!("pub_key:  {}", libcrypt0_sys::hex::encode(&pub_key));

        assert_eq!(priv_key.len(), 32);
        assert_eq!(pub_key.len(), 33);
    }

    #[test]
    #[cfg(feature = "simulator")]
    fn transparent_der_signature_verifies_for_derived_public_key() {
        let private_key = [1u8; 32];
        let sighash = [42u8; 32];
        let public_key = ZCashTransactionSigner::transparent_public_key_compressed(&private_key)
            .expect("private key should be valid");
        let signature =
            ZCashTransactionSigner::sign_transparent_sighash_der(&private_key, &sighash)
                .expect("signature should be produced");

        assert!((0x46..=0x48).contains(&signature.len()));
        assert!(libcrypt0_sys::secp256k1::verify_signature_der(
            &signature,
            &sighash,
            &public_key,
        ));

        let wrong_sighash = [43u8; 32];
        assert!(!libcrypt0_sys::secp256k1::verify_signature_der(
            &signature,
            &wrong_sighash,
            &public_key,
        ));
    }
}
