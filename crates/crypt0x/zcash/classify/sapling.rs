use alloc::string::String;

use crate::classify::{ClassifyOutputOwnership, OutputOwnership, OwnershipContext, Pool};
use crate::encoding::address::encode_sapling_payment_address;
use crate::pczt::SaplingOutput;
use crate::primitives::sapling_primitives::validate_sapling_payment_address_parts;
use crate::validate::{validate_shielded_derivation_path, verify_seed_fingerprint};
use crate::zip32::{parse_zip32_path};
use crate::keys::sapling::ExtendedSpendingKey;
use crate::{Error, Result};

impl ClassifyOutputOwnership for SaplingOutput {
    fn classify_output_ownership(&self, ctx: &OwnershipContext<'_>) -> Result<OutputOwnership> {
        validate_direct_user_address(self, ctx)?;
        classify_sapling_output_ownership(self, ctx)
    }

    fn output_pool(&self) -> Pool {
        Pool::Sapling
    }

    fn output_amount_zat(&self) -> Result<u64> {
        self.value
            .ok_or(Error::Missing("missing Sapling output value"))
    }

    fn output_address(&self, ctx: &OwnershipContext<'_>) -> Result<Option<String>> {
        let recipient = validated_recipient(self)?;
        let address = encode_sapling_payment_address(ctx.network, &recipient)?;

        if self
            .user_address
            .as_deref()
            .is_some_and(|candidate| is_direct_sapling_address(candidate) && candidate != address)
        {
            return Err(Error::InvalidSaplingOwnership);
        }

        Ok(Some(address))
    }
}

fn validated_recipient(output: &SaplingOutput) -> Result<[u8; 43]> {
    let recipient = output.recipient.ok_or(Error::MissingSaplingRecipient)?;
    let diversifier = recipient[..11]
        .try_into()
        .map_err(|_| Error::InvalidSaplingRecipient)?;
    let pk_d = recipient[11..]
        .try_into()
        .map_err(|_| Error::InvalidSaplingRecipient)?;

    validate_sapling_payment_address_parts(&diversifier, &pk_d)?;
    Ok(recipient)
}

fn is_direct_sapling_address(address: &str) -> bool {
    address.starts_with("zs1") || address.starts_with("ztestsapling1")
}

fn validate_direct_user_address(output: &SaplingOutput, ctx: &OwnershipContext<'_>) -> Result<()> {
    let Some(user_address) = output.user_address.as_deref() else {
        return Ok(());
    };

    if is_direct_sapling_address(user_address) {
        let recipient = validated_recipient(output)?;
        if encode_sapling_payment_address(ctx.network, &recipient)? != user_address {
            return Err(Error::InvalidSaplingOwnership);
        }
    }

    Ok(())
}

pub fn classify_sapling_output_ownership(
    output: &SaplingOutput,
    ctx: &OwnershipContext<'_>,
) -> Result<OutputOwnership> {
    let recipient = validated_recipient(output)?;

    let Some(derivation) = &output.zip32_derivation else {
        return Ok(OutputOwnership::NotOwned);
    };

    match verify_seed_fingerprint(derivation, ctx.seed) {
        Ok(()) => {}
        Err(Error::InvalidSeedFingerprint) => return Ok(OutputOwnership::NotOwned),
        Err(error) => return Err(error),
    }

    validate_shielded_derivation_path(derivation, ctx.expected_coin_type)?;
    let path = parse_zip32_path(derivation)?;
    let spending_key = ExtendedSpendingKey::from_path(ctx.seed, &path)?;

    let is_external = spending_key.owns_raw_payment_address(&recipient)?;
    let is_internal = spending_key.owns_raw_internal_payment_address(&recipient)?;

    match (is_external, is_internal) {
        (true, false) => Ok(OutputOwnership::OwnedExternal),
        (false, true) => Ok(OutputOwnership::OwnedInternal),
        (false, false) => Ok(OutputOwnership::NotOwned),
        (true, true) => Err(Error::InvalidSaplingOwnership),
    }
}

#[cfg(test)]
mod tests {
    use alloc::{string::String, vec};

    use crate::classify::ClassifyOutputOwnership;
    use crate::signer::constants::ZCASH_MAINNET_COIN_TYPE;
    use crate::signer::vault::VaultDummy;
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

    fn derivation(account: u32) -> Zip32Derivation {
        Zip32Derivation {
            seed_fingerprint: VaultDummy::new(SEED).get_seed_fingerprint(),
            derivation_path: vec![
                hardened(32),
                hardened(ZCASH_MAINNET_COIN_TYPE),
                hardened(account),
            ],
        }
    }

    fn recipient(account: u32, internal: bool) -> [u8; 43] {
        if account == 0 {
            let encoded = if internal {
                "0000000000000000000000f08a2d42c073ac966e37b0d176d24fb634ccb2a9baf098c584d851fae21b4d5b"
            } else {
                "00000000000000000000006c40b3e5ed8212f4ab1bd4a97e9f974def8af05d94934f25d27dc2ba22fc04d9"
            };

            return libcrypt0_sys::hex::decode(encoded)
                .unwrap()
                .try_into()
                .unwrap();
        }

        let derivation = derivation(account);
        let path = parse_zip32_path(&derivation).unwrap();
        let key = ExtendedSpendingKey::from_path(&SEED, &path).unwrap();

        for candidate in 0..=u8::MAX {
            let mut diversifier = [0; 11];
            diversifier[0] = candidate;
            if let Ok(address) = key.raw_payment_address(diversifier, internal) {
                return address;
            }
        }

        panic!("the fixed vector must have a valid diversifier")
    }

    fn owned_output(internal: bool) -> SaplingOutput {
        SaplingOutput {
            recipient: Some(recipient(0, internal)),
            value: Some(54_321),
            zip32_derivation: Some(derivation(0)),
            ..SaplingOutput::default()
        }
    }

    #[test]
    fn classifies_owned_internal() {
        assert_eq!(
            owned_output(true).classify_output_ownership(&context()),
            Ok(OutputOwnership::OwnedInternal)
        );
    }

    #[test]
    fn classifies_owned_external() {
        assert_eq!(
            owned_output(false).classify_output_ownership(&context()),
            Ok(OutputOwnership::OwnedExternal)
        );
    }

    #[test]
    fn external_output_without_derivation_is_not_owned() {
        let mut output = owned_output(false);
        output.zip32_derivation = None;

        assert_eq!(
            output.classify_output_ownership(&context()),
            Ok(OutputOwnership::NotOwned)
        );
    }

    #[test]
    fn mismatched_seed_fingerprint_is_not_owned() {
        let mut output = owned_output(false);
        output.zip32_derivation.as_mut().unwrap().seed_fingerprint = [0x55; 32];

        assert_eq!(
            output.classify_output_ownership(&context()),
            Ok(OutputOwnership::NotOwned)
        );
    }

    #[test]
    fn mismatched_derived_address_is_not_owned() {
        let mut output = owned_output(false);
        output.recipient = Some(recipient(1, false));

        assert_eq!(
            output.classify_output_ownership(&context()),
            Ok(OutputOwnership::NotOwned)
        );
    }

    #[test]
    fn invalid_own_derivation_path_is_rejected() {
        let mut output = owned_output(false);
        output
            .zip32_derivation
            .as_mut()
            .unwrap()
            .derivation_path
            .push(hardened(0));

        assert_eq!(
            output.classify_output_ownership(&context()),
            Err(Error::InvalidDerivationPath)
        );
    }

    #[test]
    fn foreign_invalid_derivation_path_is_ignored() {
        let mut output = owned_output(false);
        let metadata = output.zip32_derivation.as_mut().unwrap();
        metadata.seed_fingerprint = [0x55; 32];
        metadata.derivation_path.clear();

        assert_eq!(
            output.classify_output_ownership(&context()),
            Ok(OutputOwnership::NotOwned)
        );
    }

    #[test]
    fn missing_recipient_is_rejected() {
        let mut output = owned_output(false);
        output.recipient = None;

        assert_eq!(
            output.classify_output_ownership(&context()),
            Err(Error::MissingSaplingRecipient)
        );
    }

    #[test]
    fn invalid_recipient_is_rejected() {
        let mut output = owned_output(false);
        output.recipient = Some([0; 43]);

        assert!(matches!(
            output.classify_output_ownership(&context()),
            Err(Error::InvalidDiversifier | Error::InvalidSaplingRecipient)
        ));
    }

    #[test]
    fn returns_address_derived_from_recipient() {
        let output = owned_output(false);
        let classified = output.classify_output(&context()).unwrap();

        assert_eq!(classified.ownership, OutputOwnership::OwnedExternal);
        assert_eq!(classified.amount_zat, 54_321);
        assert_eq!(
            classified.address.as_deref(),
            Some("zs1qqqqqqqqqqqqqqqqqpkypvl9akpp9a9tr022jl5ljax7lzhstk2fxne96f7u9w3zlszdjpfwttd")
        );
    }

    #[test]
    fn contradictory_direct_user_address_is_rejected() {
        let mut output = owned_output(false);
        output.user_address = Some(String::from("zs1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq"));

        assert_eq!(
            output.classify_output_ownership(&context()),
            Err(Error::InvalidSaplingOwnership)
        );
    }

    #[test]
    fn missing_value_only_prevents_full_classification() {
        let mut output = owned_output(false);
        output.value = None;

        assert_eq!(
            output.classify_output_ownership(&context()),
            Ok(OutputOwnership::OwnedExternal)
        );
        assert!(matches!(
            output.classify_output(&context()),
            Err(Error::Missing("missing Sapling output value"))
        ));
    }
}
