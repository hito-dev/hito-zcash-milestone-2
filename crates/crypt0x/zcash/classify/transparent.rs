use alloc::string::String;

use crate::classify::{ClassifyOutputOwnership, OutputOwnership, OwnershipContext, Pool};
use crate::encoding::address::encode_p2pkh_address;
use crate::keys::derivation::TransparentAddressPath;
use crate::keys::transparent::derive_spending_key;
use crate::pczt::TransparentOutput;
use crate::validate::{validate_transparent_derivation_path, verify_seed_fingerprint};
use crate::{Error, Result};

impl ClassifyOutputOwnership for TransparentOutput {
    fn classify_output_ownership(&self, ctx: &OwnershipContext<'_>) -> Result<OutputOwnership> {
        validate_user_address(self, ctx)?;
        classify_transparent_output_ownership(self, ctx.seed, ctx.expected_coin_type)
    }

    fn output_pool(&self) -> Pool {
        Pool::Transparent
    }

    fn output_amount_zat(&self) -> Result<u64> {
        Ok(self.value)
    }

    fn output_address(&self, ctx: &OwnershipContext<'_>) -> Result<Option<String>> {
        let pubkey_hash = p2pkh_pubkey_hash(&self.script_pubkey)?;
        let address = encode_p2pkh_address(&pubkey_hash, ctx.network)?;

        if self.user_address.as_deref().is_some_and(|candidate| {
            is_direct_transparent_address(candidate) && candidate != address
        }) {
            return Err(Error::InvalidTransparentOwnership);
        }

        Ok(Some(address))
    }
}

fn p2pkh_pubkey_hash(script_pubkey: &[u8]) -> Result<[u8; 20]> {
    if script_pubkey.len() != 25
        || script_pubkey[0] != 0x76
        || script_pubkey[1] != 0xa9
        || script_pubkey[2] != 0x14
        || script_pubkey[23] != 0x88
        || script_pubkey[24] != 0xac
    {
        return Err(Error::InvalidTransparentBundle);
    }

    script_pubkey[3..23]
        .try_into()
        .map_err(|_| Error::InvalidTransparentBundle)
}

fn validate_user_address(output: &TransparentOutput, ctx: &OwnershipContext<'_>) -> Result<()> {
    let Some(user_address) = output.user_address.as_deref() else {
        return Ok(());
    };

    if !is_direct_transparent_address(user_address) {
        return Ok(());
    }

    let pubkey_hash = p2pkh_pubkey_hash(&output.script_pubkey)?;
    if user_address != encode_p2pkh_address(&pubkey_hash, ctx.network)? {
        return Err(Error::InvalidTransparentOwnership);
    }

    Ok(())
}

fn is_direct_transparent_address(address: &str) -> bool {
    address.starts_with("t1") || address.starts_with("tm")
}

pub fn classify_transparent_output_ownership(
    output: &TransparentOutput,
    seed: &[u8],
    expected_coin_type: u32,
) -> Result<OutputOwnership> {
    let output_pubkey_hash = p2pkh_pubkey_hash(&output.script_pubkey)?;

    if output.bip32_derivation.is_empty() {
        return Ok(OutputOwnership::NotOwned);
    }

    let mut matched = None;

    for (metadata_pubkey, derivation) in &output.bip32_derivation {
        match verify_seed_fingerprint(derivation, seed) {
            Ok(()) => {}
            Err(Error::InvalidSeedFingerprint) => continue,
            Err(error) => return Err(error),
        }

        validate_transparent_derivation_path(derivation, expected_coin_type)?;
        let derivation_path =
            TransparentAddressPath::from_metadata(derivation, expected_coin_type)?;
        let spending_key = derive_spending_key(seed, derivation_path)?;
        let derived_pubkey = spending_key.public_key()?;

        // A matching fingerprint makes this an assertion about our wallet. If the map key
        // contradicts its path, the metadata is malformed rather than merely non-owned.
        if &derived_pubkey != metadata_pubkey {
            return Err(Error::InvalidTransparentOwnership);
        }

        let derived_pubkey_hash = libcrypt0_sys::sha::hash160(&derived_pubkey);
        if derived_pubkey_hash.as_slice() != output_pubkey_hash {
            return Err(Error::InvalidTransparentOwnership);
        }

        let ownership = match derivation_path.scope() {
            crate::keys::derivation::KeyScope::External => OutputOwnership::OwnedExternal,
            crate::keys::derivation::KeyScope::Internal => OutputOwnership::OwnedInternal,
        };

        if matched.replace(ownership).is_some() {
            return Err(Error::AmbiguousTransparentOwnership);
        }
    }

    Ok(matched.unwrap_or(OutputOwnership::NotOwned))
}

#[cfg(test)]
mod tests {
    use alloc::{collections::BTreeMap, vec, vec::Vec};

    use crate::classify::ClassifyOutputOwnership;
    use crate::signer::constants::ZCASH_MAINNET_COIN_TYPE;
    use crate::signer::vault::VaultDummy;
    use crate::signer::ZCashTransactionSigner;
    use crate::zip32::{hardened, Zip32Derivation};
    use crate::ZcashNetwork;

    use super::*;

    const SEED: [u8; 64] = [0; 64];
    const ORCHARD_ACCOUNTS: [u32; 1] = [0];

    fn context() -> OwnershipContext<'static> {
        OwnershipContext {
            seed: &SEED,
            expected_coin_type: ZCASH_MAINNET_COIN_TYPE,
            orchard_accounts: &ORCHARD_ACCOUNTS,
            network: ZcashNetwork::Mainnet,
        }
    }

    fn derivation(change: u32, index: u32) -> Zip32Derivation {
        Zip32Derivation {
            seed_fingerprint: VaultDummy::new(SEED).get_seed_fingerprint(),
            derivation_path: vec![
                hardened(44),
                hardened(ZCASH_MAINNET_COIN_TYPE),
                hardened(0),
                change,
                index,
            ],
        }
    }

    fn derived_pubkey(derivation: &Zip32Derivation) -> [u8; 33] {
        let private_key = ZCashTransactionSigner::derive_transparent_private_key(
            &SEED,
            derivation,
            ZCASH_MAINNET_COIN_TYPE,
        )
        .unwrap();
        ZCashTransactionSigner::transparent_public_key_compressed(&private_key).unwrap()
    }

    fn p2pkh_script(pubkey: &[u8; 33]) -> Vec<u8> {
        let hash = libcrypt0_sys::sha::hash160(pubkey);
        let mut script = vec![0x76, 0xa9, 0x14];
        script.extend_from_slice(&hash);
        script.extend_from_slice(&[0x88, 0xac]);
        script
    }

    fn owned_output(change: u32) -> TransparentOutput {
        let derivation = derivation(change, 0);
        let pubkey = derived_pubkey(&derivation);
        TransparentOutput {
            value: 12_345,
            script_pubkey: p2pkh_script(&pubkey),
            bip32_derivation: BTreeMap::from([(pubkey, derivation)]),
            ..TransparentOutput::default()
        }
    }

    #[test]
    fn classifies_owned_internal() {
        assert_eq!(
            owned_output(1).classify_output_ownership(&context()),
            Ok(OutputOwnership::OwnedInternal)
        );
    }

    #[test]
    fn classifies_owned_external() {
        assert_eq!(
            owned_output(0).classify_output_ownership(&context()),
            Ok(OutputOwnership::OwnedExternal)
        );
    }

    #[test]
    fn external_output_without_derivation_is_not_owned() {
        let mut output = owned_output(0);
        output.bip32_derivation.clear();

        assert_eq!(
            output.classify_output_ownership(&context()),
            Ok(OutputOwnership::NotOwned)
        );
    }

    #[test]
    fn mismatched_seed_fingerprint_is_not_owned() {
        let mut output = owned_output(0);
        output
            .bip32_derivation
            .values_mut()
            .next()
            .unwrap()
            .seed_fingerprint = [0x55; 32];

        assert_eq!(
            output.classify_output_ownership(&context()),
            Ok(OutputOwnership::NotOwned)
        );
    }

    #[test]
    fn invalid_own_derivation_path_is_rejected() {
        let mut output = owned_output(0);
        output
            .bip32_derivation
            .values_mut()
            .next()
            .unwrap()
            .derivation_path[3] = hardened(0);

        assert_eq!(
            output.classify_output_ownership(&context()),
            Err(Error::InvalidDerivationPath)
        );
    }

    #[test]
    fn foreign_invalid_derivation_path_is_ignored() {
        let mut output = owned_output(0);
        let metadata = output.bip32_derivation.values_mut().next().unwrap();
        metadata.seed_fingerprint = [0x55; 32];
        metadata.derivation_path.clear();

        assert_eq!(
            output.classify_output_ownership(&context()),
            Ok(OutputOwnership::NotOwned)
        );
    }

    #[test]
    fn derived_pubkey_mismatch_is_rejected_as_contradictory_metadata() {
        let mut output = owned_output(0);
        let metadata = output.bip32_derivation.values().next().unwrap().clone();
        output.bip32_derivation = BTreeMap::from([([2; 33], metadata)]);

        assert_eq!(
            output.classify_output_ownership(&context()),
            Err(Error::InvalidTransparentOwnership)
        );
    }

    #[test]
    fn derived_address_mismatch_is_rejected_as_contradictory_metadata() {
        let mut output = owned_output(0);
        output.script_pubkey[3] ^= 1;

        assert_eq!(
            output.classify_output_ownership(&context()),
            Err(Error::InvalidTransparentOwnership)
        );
    }

    #[test]
    fn malformed_script_is_rejected_without_panicking() {
        let mut output = owned_output(0);
        output.script_pubkey.clear();

        assert_eq!(
            output.classify_output_ownership(&context()),
            Err(Error::InvalidTransparentBundle)
        );
        assert_eq!(
            output.output_address(&context()),
            Err(Error::InvalidTransparentBundle)
        );
    }

    #[test]
    fn returns_address_derived_from_script() {
        let output = owned_output(0);
        let classified = output.classify_output(&context()).unwrap();

        assert_eq!(classified.ownership, OutputOwnership::OwnedExternal);
        assert_eq!(classified.amount_zat, 12_345);
        assert_eq!(
            classified.address.as_deref(),
            Some("t1JAS78eAgn8WKC1eAkExgL5ox7FERcEN4K")
        );
    }

    #[test]
    fn contradictory_user_address_is_rejected() {
        let mut output = owned_output(0);
        output.user_address = Some(String::from("t1not-the-script-address"));

        assert_eq!(
            output.classify_output_ownership(&context()),
            Err(Error::InvalidTransparentOwnership)
        );
    }
}
