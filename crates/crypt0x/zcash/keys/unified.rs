use alloc::string::String;
use alloc::vec::Vec;

use zcash_address::unified::{Encoding, Fvk, Ufvk};
use zcash_protocol::consensus::NetworkType;

use crate::keys::account::AccountFullViewingKeys;
use crate::{Error, Result, ZcashNetwork};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnifiedFullViewingKey(Ufvk);

impl UnifiedFullViewingKey {
    pub fn from_account(account: &AccountFullViewingKeys) -> Result<Self> {
        let mut components = Vec::with_capacity(3);

        if let Some(transparent) = account.transparent() {
            components.push(Fvk::P2pkh(transparent.to_ufvk_bytes()));
        }
        if let Some(sapling) = account.sapling() {
            components.push(Fvk::Sapling(sapling.to_bytes()));
        }
        if let Some(orchard) = account.orchard() {
            components.push(Fvk::Orchard(orchard.to_bytes()));
        }

        if account.sapling().is_none() && account.orchard().is_none() {
            return Err(Error::UnifiedFullViewingKeyNeedsShieldedComponent);
        }

        Ufvk::try_from_items(components)
            .map(Self)
            .map_err(|_| Error::InvalidUnifiedAddress)
    }

    pub fn encode(&self, network: ZcashNetwork) -> String {
        let network = match network {
            ZcashNetwork::Mainnet => NetworkType::Main,
            ZcashNetwork::Testnet => NetworkType::Test,
        };
        self.0.encode(&network)
    }

    pub const fn as_inner(&self) -> &Ufvk {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use zcash_address::unified::{Container, Fvk};

    use super::*;
    use crate::keys::{AccountId, BorrowedSeed};

    #[test]
    fn account_ufvk_round_trips_through_zcash_address() {
        let seed = [0; 64];
        let source = BorrowedSeed::new(&seed).unwrap();
        let account = AccountFullViewingKeys::derive(&source, 133, AccountId::ZERO).unwrap();
        let ufvk = UnifiedFullViewingKey::from_account(&account).unwrap();
        let encoded = ufvk.encode(ZcashNetwork::Mainnet);
        let (network, decoded) = Ufvk::decode(&encoded).unwrap();

        assert_eq!(network, NetworkType::Main);
        let items = decoded.items();
        assert!(items.iter().any(|item| matches!(item, Fvk::P2pkh(_))));
        assert!(items.iter().any(|item| matches!(item, Fvk::Sapling(_))));
        assert!(items.iter().any(|item| matches!(item, Fvk::Orchard(_))));
        assert_eq!(decoded, ufvk.0);
    }

    #[test]
    fn account_ufvk_matches_official_reference_implementations() {
        let seed = [0; 64];
        let source = BorrowedSeed::new(&seed).unwrap();
        let account = AccountFullViewingKeys::derive(&source, 133, AccountId::ZERO).unwrap();
        let encoded = UnifiedFullViewingKey::from_account(&account)
            .unwrap()
            .encode(ZcashNetwork::Mainnet);

        // Generated independently with bip32 0.6.0-pre.1, sapling-crypto 0.7.0,
        // orchard 0.14.0, and zcash_address 0.11.0.
        assert_eq!(
            encoded,
            "uview1rtdnavzmppu6erg2a9vmkmr83pvf2x8pwxmmrprmhwcajd27pt9ppfrnaassvhlvt2quxaj0v0rgl9fvmprm8veucfrytuxxtn7ews2hkh4gcwz62et3r75cqfhy3pg7xpu8sxf3tnsxhmpfrynutrcf7s2ehqpfytgamp8nx2z68plgsdam30074kervycawp8hnd8xxd0l3rtscp435yx4v8vy2hddy6dejegqdhsx628vzktnmc6tu2qe8eux93d6aqpu5qumt96aaphlexldxjut9c2wxjc5msakhkjnxj7qqtws89p93mm03v7jk9svmxfn6juf227xvdv0kezsmf694pd8lk22alh86qk8qg7cx5kjq8uw4ck9m0ydn6vqe7dpapdg03nwjkvzxnrefwdzrsdfl0fwkgtgcrkl3wk9tq0e3x4fc52u42nwetktur8lz2uy848v2lrgw763fe08rf2dud6z6te9vcpgqhmfes7hw3mt"
        );
    }

    #[test]
    fn transparent_only_account_is_rejected_with_specific_error() {
        let seed = [0; 64];
        let transparent = crate::keys::transparent::TransparentAccountSpendingKey::from_seed(
            &seed,
            133,
            AccountId::ZERO,
        )
        .unwrap()
        .to_account_pubkey()
        .unwrap();
        let account = AccountFullViewingKeys::from_parts(Some(transparent), None, None);

        assert_eq!(
            UnifiedFullViewingKey::from_account(&account),
            Err(Error::UnifiedFullViewingKeyNeedsShieldedComponent)
        );
    }
}
