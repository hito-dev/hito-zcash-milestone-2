use zeroize::Zeroize;

use crate::keys::derivation::{validate_coin_type, AccountId, TransparentAddressPath};
use crate::{Error, Result};

const HARDENED: u32 = 1 << 31;
const BIP44_PURPOSE: u32 = 44;

pub struct TransparentAccountSpendingKey {
    private_key: [u8; 32],
    chain_code: [u8; 32],
}

impl Drop for TransparentAccountSpendingKey {
    fn drop(&mut self) {
        self.private_key.zeroize();
        self.chain_code.zeroize();
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransparentAccountPubKey {
    chain_code: [u8; 32],
    public_key: [u8; 33],
}

impl TransparentAccountPubKey {
    /// Returns the ZIP 316 P2PKH FVK encoding: chain code followed by SEC1 public key.
    pub fn to_ufvk_bytes(&self) -> [u8; 65] {
        let mut bytes = [0; 65];
        bytes[..32].copy_from_slice(&self.chain_code);
        bytes[32..].copy_from_slice(&self.public_key);
        bytes
    }

    pub const fn public_key(&self) -> &[u8; 33] {
        &self.public_key
    }

    pub const fn chain_code(&self) -> &[u8; 32] {
        &self.chain_code
    }
}

pub struct TransparentSpendingKey([u8; 32]);

impl TransparentSpendingKey {
    pub fn public_key(&self) -> Result<[u8; 33]> {
        libcrypt0_sys::secp256k1::public_key_compressed(&self.0)
            .map_err(|_| Error::FailedDerivation)
    }

    pub(crate) const fn expose_secret(&self) -> &[u8; 32] {
        &self.0
    }
}

impl Drop for TransparentSpendingKey {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl TransparentAccountSpendingKey {
    pub fn from_seed(seed: &[u8], coin_type: u32, account: AccountId) -> Result<Self> {
        validate_coin_type(coin_type)?;
        let mut secret =
            libcrypt0_sys::bip32::seed_to_secret(seed).map_err(|_| Error::FailedDerivation)?;

        for index in [
            BIP44_PURPOSE | HARDENED,
            coin_type | HARDENED,
            account.value() | HARDENED,
        ] {
            if libcrypt0_sys::bip32::derive_secret_index(&mut secret, index).is_err() {
                secret.zeroize();
                return Err(Error::FailedDerivation);
            }
        }

        let mut private_key = [0; 32];
        let mut chain_code = [0; 32];
        private_key.copy_from_slice(&secret[..32]);
        chain_code.copy_from_slice(&secret[32..]);
        secret.zeroize();

        Ok(Self {
            private_key,
            chain_code,
        })
    }

    pub fn to_account_pubkey(&self) -> Result<TransparentAccountPubKey> {
        let public_key = libcrypt0_sys::secp256k1::public_key_compressed(&self.private_key)
            .map_err(|_| Error::FailedDerivation)?;
        Ok(TransparentAccountPubKey {
            chain_code: self.chain_code,
            public_key,
        })
    }

    fn derive_child(&self, path: TransparentAddressPath) -> Result<TransparentSpendingKey> {
        let mut secret = [0; 64];
        secret[..32].copy_from_slice(&self.private_key);
        secret[32..].copy_from_slice(&self.chain_code);

        for index in [path.scope().child_index(), path.address_index()] {
            if libcrypt0_sys::bip32::derive_secret_index(&mut secret, index).is_err() {
                secret.zeroize();
                return Err(Error::FailedDerivation);
            }
        }

        let mut private_key = [0; 32];
        private_key.copy_from_slice(&secret[..32]);
        secret.zeroize();
        Ok(TransparentSpendingKey(private_key))
    }
}

pub fn derive_spending_key(
    seed: &[u8],
    path: TransparentAddressPath,
) -> Result<TransparentSpendingKey> {
    let account_key =
        TransparentAccountSpendingKey::from_seed(seed, path.coin_type(), path.account())?;
    account_key.derive_child(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::derivation::ZCASH_MAINNET_COIN_TYPE;

    #[test]
    fn transparent_ufvk_component_is_chain_code_then_public_key() {
        let key = TransparentAccountSpendingKey::from_seed(
            &[0; 64],
            ZCASH_MAINNET_COIN_TYPE,
            AccountId::ZERO,
        )
        .unwrap();
        let public = key.to_account_pubkey().unwrap();
        let encoded = public.to_ufvk_bytes();

        assert_eq!(&encoded[..32], public.chain_code());
        assert_eq!(&encoded[32..], public.public_key());
        assert_eq!(
            encoded,
            [
                0xf3, 0xb3, 0xdc, 0xa7, 0x0d, 0x55, 0x68, 0x60, 0xdb, 0x75, 0x7d, 0x5e, 0x46, 0xd0,
                0x14, 0x9d, 0xbc, 0x3f, 0x0d, 0x96, 0x67, 0x39, 0x41, 0xe1, 0xb3, 0xcb, 0x28, 0x54,
                0x09, 0x1b, 0xce, 0x4f, 0x02, 0x11, 0x03, 0x9f, 0x27, 0x01, 0x9f, 0xa7, 0x6c, 0x6e,
                0x77, 0x6c, 0x34, 0x72, 0xf1, 0x09, 0x41, 0x43, 0x21, 0x96, 0xac, 0x7a, 0xa9, 0x31,
                0xcd, 0xcd, 0xd1, 0xee, 0xc7, 0x4a, 0x02, 0x0a, 0xc5,
            ]
        );
    }
}
