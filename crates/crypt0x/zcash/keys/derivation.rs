use crate::zip32::{ChildIndex, Zip32Derivation};
use crate::{Error, Result};

pub const ZCASH_MAINNET_COIN_TYPE: u32 = 133;
pub const ZCASH_TESTNET_COIN_TYPE: u32 = 1;

const HARDENED: u32 = 1 << 31;
pub const ZIP32_PURPOSE: u32 = 32;
const BIP44_PURPOSE: u32 = 44;
const SEED_FINGERPRINT_PERSONALIZATION: &[u8; 16] = b"Zcash_HD_Seed_FP";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SeedFingerprint([u8; 32]);

impl SeedFingerprint {
    pub fn from_seed(seed: &[u8]) -> Result<Self> {
        let seed_len = u8::try_from(seed.len()).map_err(|_| Error::InvalidSeedLength)?;

        Ok(Self(libcrypt0_sys::blake2b::blake2b_256_personalized(
            SEED_FINGERPRINT_PERSONALIZATION,
            &[&[seed_len], seed],
        )))
    }

    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub const fn to_bytes(self) -> [u8; 32] {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct AccountId(u32);

impl AccountId {
    pub const ZERO: Self = Self(0);

    pub fn try_from_u32(value: u32) -> Result<Self> {
        Self::try_new(value)
    }

    pub fn try_new(value: u32) -> Result<Self> {
        if value >= HARDENED {
            Err(Error::InvalidAccountId(value))
        } else {
            Ok(Self(value))
        }
    }

    pub const fn value(self) -> u32 {
        self.0
    }
}

impl TryFrom<u32> for AccountId {
    type Error = Error;

    fn try_from(value: u32) -> Result<Self> {
        Self::try_new(value)
    }
}

impl From<AccountId> for u32 {
    fn from(value: AccountId) -> Self {
        value.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyScope {
    External,
    Internal,
}

impl KeyScope {
    pub const fn child_index(self) -> u32 {
        match self {
            Self::External => 0,
            Self::Internal => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShieldedAccountPath {
    coin_type: u32,
    account: AccountId,
}

impl ShieldedAccountPath {
    pub fn new(coin_type: u32, account: AccountId) -> Result<Self> {
        validate_coin_type(coin_type)?;
        Ok(Self { coin_type, account })
    }

    pub fn from_metadata(metadata: &Zip32Derivation, expected_coin_type: u32) -> Result<Self> {
        let [purpose, coin_type, account]: [u32; 3] = metadata
            .derivation_path
            .as_slice()
            .try_into()
            .map_err(|_| Error::InvalidDerivationPath)?;

        if unharden(purpose)? != ZIP32_PURPOSE || unharden(coin_type)? != expected_coin_type {
            return Err(Error::InvalidDerivationPath);
        }

        Self::new(expected_coin_type, AccountId::try_new(unharden(account)?)?)
    }

    pub const fn coin_type(self) -> u32 {
        self.coin_type
    }

    pub const fn account(self) -> AccountId {
        self.account
    }

    pub fn child_indices(self) -> Result<[ChildIndex; 3]> {
        Ok([
            ChildIndex::hardened(ZIP32_PURPOSE)?,
            ChildIndex::hardened(self.coin_type)?,
            ChildIndex::hardened(self.account.value())?,
        ])
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TransparentAddressPath {
    coin_type: u32,
    account: AccountId,
    scope: KeyScope,
    address_index: u32,
}

impl TransparentAddressPath {
    pub fn new(
        coin_type: u32,
        account: AccountId,
        scope: KeyScope,
        address_index: u32,
    ) -> Result<Self> {
        validate_coin_type(coin_type)?;
        if address_index >= HARDENED {
            return Err(Error::InvalidChildIndex(address_index));
        }
        Ok(Self {
            coin_type,
            account,
            scope,
            address_index,
        })
    }

    pub fn from_metadata(metadata: &Zip32Derivation, expected_coin_type: u32) -> Result<Self> {
        let [purpose, coin_type, account, change, address_index]: [u32; 5] = metadata
            .derivation_path
            .as_slice()
            .try_into()
            .map_err(|_| Error::InvalidDerivationPath)?;

        if unharden(purpose)? != BIP44_PURPOSE || unharden(coin_type)? != expected_coin_type {
            return Err(Error::InvalidDerivationPath);
        }

        let scope = match change {
            0 => KeyScope::External,
            1 => KeyScope::Internal,
            _ => return Err(Error::InvalidDerivationPath),
        };

        Self::new(
            expected_coin_type,
            AccountId::try_new(unharden(account)?)?,
            scope,
            address_index,
        )
    }

    pub const fn coin_type(self) -> u32 {
        self.coin_type
    }

    pub const fn account(self) -> AccountId {
        self.account
    }

    pub const fn scope(self) -> KeyScope {
        self.scope
    }

    pub const fn address_index(self) -> u32 {
        self.address_index
    }
}

pub fn validate_coin_type(coin_type: u32) -> Result<()> {
    if coin_type == ZCASH_MAINNET_COIN_TYPE || coin_type == ZCASH_TESTNET_COIN_TYPE {
        Ok(())
    } else {
        Err(Error::InvalidCoinType(coin_type))
    }
}

fn unharden(index: u32) -> Result<u32> {
    if index & HARDENED == 0 {
        Err(Error::InvalidDerivationPath)
    } else {
        Ok(index ^ HARDENED)
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;
    use crate::zip32::hardened;

    #[test]
    fn account_id_rejects_hardened_range() {
        assert_eq!(
            AccountId::try_new(1 << 31),
            Err(Error::InvalidAccountId(1 << 31))
        );
    }

    #[test]
    fn typed_paths_reject_wrong_lengths_without_panicking() {
        let metadata = Zip32Derivation {
            seed_fingerprint: [0; 32],
            derivation_path: vec![hardened(32)],
        };
        assert_eq!(
            ShieldedAccountPath::from_metadata(&metadata, ZCASH_MAINNET_COIN_TYPE),
            Err(Error::InvalidDerivationPath),
        );
        assert_eq!(
            TransparentAddressPath::from_metadata(&metadata, ZCASH_MAINNET_COIN_TYPE),
            Err(Error::InvalidDerivationPath),
        );
    }
}
