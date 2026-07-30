//! Compatibility exports for the Sapling key implementation.

// pub use crate::keys::sapling::*;

use crate::keys::sapling::ExtendedSpendingKey;
use crate::{keys::sapling::derive_ask, pczt::SaplingSpend};
use crate::Result;
use redjubjub::{SigningKey, SpendAuth};

pub fn spend_authorizing_key(
    spend: &SaplingSpend,
    seed: &[u8],
) -> Result<Option<SigningKey<SpendAuth>>> {
    if let Some(derivation) = &spend.zip32_derivation {
        return Ok(Some(derive_ask(derivation, seed)?));
    }

    spend
        .dummy_ask
        .map(crate::keys::sapling::parse_sapling_ask)
        .transpose()
}

pub fn derive_sapling_spending_key(
    seed: &[u8],
    coin_type: u32,
    account: u32,
) -> Result<ExtendedSpendingKey> {
    let account = crate::keys::derivation::AccountId::try_new(account)?;
    let path = crate::keys::derivation::ShieldedAccountPath::new(coin_type, account)?;
    ExtendedSpendingKey::from_path(seed, &path.child_indices()?)
}
