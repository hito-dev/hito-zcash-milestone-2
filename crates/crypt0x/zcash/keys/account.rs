use crate::keys::derivation::{AccountId, ShieldedAccountPath};
use crate::keys::orchard::{OrchardFullViewingKey, OrchardSpendingKey};
use crate::keys::sapling::{DiversifiableFullViewingKey, ExtendedSpendingKey};
use crate::keys::source::BorrowedSeed;
use crate::keys::transparent::{TransparentAccountPubKey, TransparentAccountSpendingKey};
use crate::Result;

pub struct AccountFullViewingKeys {
    transparent: Option<TransparentAccountPubKey>,
    sapling: Option<DiversifiableFullViewingKey>,
    orchard: Option<OrchardFullViewingKey>,
}

impl AccountFullViewingKeys {
    pub fn derive(source: &BorrowedSeed<'_>, coin_type: u32, account: AccountId) -> Result<Self> {
        let seed = source.expose_secret();

        let transparent = {
            let spending_key = TransparentAccountSpendingKey::from_seed(seed, coin_type, account)?;
            Some(spending_key.to_account_pubkey()?)
        };

        let shielded_path = ShieldedAccountPath::new(coin_type, account)?;
        let sapling = {
            let spending_key = ExtendedSpendingKey::from_account(seed, shielded_path)?;
            Some(spending_key.to_diversifiable_full_viewing_key()?)
        };

        let orchard = {
            let spending_key =
                OrchardSpendingKey::from_zip32_seed(seed, coin_type, account.value())?;
            Some(spending_key.to_full_viewing_key())
        };

        Ok(Self {
            transparent,
            sapling,
            orchard,
        })
    }

    pub fn from_parts(
        transparent: Option<TransparentAccountPubKey>,
        sapling: Option<DiversifiableFullViewingKey>,
        orchard: Option<OrchardFullViewingKey>,
    ) -> Self {
        Self {
            transparent,
            sapling,
            orchard,
        }
    }

    pub const fn transparent(&self) -> Option<&TransparentAccountPubKey> {
        self.transparent.as_ref()
    }

    pub const fn sapling(&self) -> Option<&DiversifiableFullViewingKey> {
        self.sapling.as_ref()
    }

    pub const fn orchard(&self) -> Option<&OrchardFullViewingKey> {
        self.orchard.as_ref()
    }
}
