use alloc::string::String;

use alloc::vec;
use pasta_curves::group::{Group, GroupEncoding};
use pasta_curves::pallas;
use zcash_address::unified::{Address, Encoding, Receiver};
use zcash_protocol::consensus::NetworkType;

use crate::classify::{ClassifyOutputOwnership, OutputOwnership, OwnershipContext, Pool};
use crate::encoding::address::encode_unified_address;
use crate::keys::orchard::OrchardSpendingKey;
use crate::pczt::OrchardOutput;
use crate::validate::{validate_shielded_derivation_path, verify_seed_fingerprint};
use crate::zip32::unharden;
use crate::{Error, Result, ZcashNetwork};

impl ClassifyOutputOwnership for OrchardOutput {
    fn classify_output_ownership(&self, ctx: &OwnershipContext<'_>) -> Result<OutputOwnership> {
        classify_orchard_output_ownership(self, ctx)
    }

    fn output_pool(&self) -> Pool {
        Pool::Orchard
    }

    fn output_amount_zat(&self) -> Result<u64> {
        self.value
            .ok_or(Error::Missing("missing Orchard output value"))
    }

    fn output_address(&self, ctx: &OwnershipContext<'_>) -> Result<Option<String>> {
        validated_recipient(self)?;

        let recipient = self.recipient.ok_or(Error::MissingOrchardRecipient)?;

        if let Some(user_address) = self.user_address.as_ref() {
            let (actual_network, address) =
                Address::decode(user_address).map_err(|_| Error::InvalidOrchardUserAddress)?;

            let expected_network = match ctx.network {
                ZcashNetwork::Mainnet => NetworkType::Main,
                ZcashNetwork::Testnet => NetworkType::Test,
            };

            if actual_network != expected_network {
                return Err(Error::InvalidOrchardUserAddress);
            }

            if !address.contains_receiver(&Receiver::Orchard(recipient)) {
                return Err(Error::OrchardRecipientMismatch);
            }

            return Ok(Some(user_address.clone()));
        }

        // The original Unified Address cannot be recovered, but an equivalent
        // Orchard-only Unified Address can be constructed from the recipient.
        let address = Address::try_from_items(vec![Receiver::Orchard(recipient)])
            .map_err(|_| Error::InvalidOrchardRecipient)?;

        Ok(Some(encode_unified_address(&address, ctx.network)?))
    }
}

fn validated_recipient(output: &OrchardOutput) -> Result<[u8; 43]> {
    let recipient = output
        .recipient
        .ok_or(Error::Missing("missing Orchard recipient"))?;
    let pk_d_bytes: [u8; 32] = recipient[11..]
        .try_into()
        .map_err(|_| Error::InvalidOrchardOwnership)?;
    let pk_d = Option::<pallas::Point>::from(pallas::Point::from_bytes(&pk_d_bytes))
        .ok_or(Error::InvalidOrchardOwnership)?;

    if bool::from(pk_d.is_identity()) {
        return Err(Error::InvalidOrchardOwnership);
    }

    Ok(recipient)
}

pub fn classify_orchard_output_ownership(
    output: &OrchardOutput,
    ctx: &OwnershipContext<'_>,
) -> Result<OutputOwnership> {
    let recipient = validated_recipient(output)?;

    if let Some(derivation) = &output.zip32_derivation {
        match verify_seed_fingerprint(derivation, ctx.seed) {
            Ok(()) => {
                validate_shielded_derivation_path(derivation, ctx.expected_coin_type)?;

                let account = unharden(derivation.derivation_path[2])?;

                let spending_key =
                    OrchardSpendingKey::from_zip32_seed(ctx.seed, ctx.expected_coin_type, account)?;

                return orchard_scope_for_recipient(&spending_key, &recipient);
            }

            Err(Error::InvalidSeedFingerprint) => {}

            Err(error) => return Err(error),
        }
    }

    for &account in ctx.orchard_accounts {
        let spending_key = OrchardSpendingKey::from_zip32_seed(ctx.seed, ctx.expected_coin_type, account)?;

        match orchard_scope_for_recipient(&spending_key, &recipient)? {
            OutputOwnership::NotOwned => {}

            ownership => return Ok(ownership),
        }
    }

    Ok(OutputOwnership::NotOwned)
}

fn orchard_scope_for_recipient(
    spending_key: &OrchardSpendingKey,
    recipient: &[u8; 43],
) -> Result<OutputOwnership> {
    let diversifier: [u8; 11] = recipient[..11]
        .try_into()
        .map_err(|_| Error::InvalidOrchardOwnership)?;
    let fvk = spending_key.to_full_viewing_key();
    let external = fvk
        .incoming_viewing_key(crate::keys::KeyScope::External)?
        .receiver(diversifier)?
        .to_bytes();
    let internal = fvk
        .incoming_viewing_key(crate::keys::KeyScope::Internal)?
        .receiver(diversifier)?
        .to_bytes();

    match (external == *recipient, internal == *recipient) {
        (true, false) => Ok(OutputOwnership::OwnedExternal),
        (false, true) => Ok(OutputOwnership::OwnedInternal),
        (false, false) => Ok(OutputOwnership::NotOwned),
        (true, true) => Err(Error::InvalidOrchardOwnership),
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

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

    fn derivation() -> Zip32Derivation {
        Zip32Derivation {
            seed_fingerprint: VaultDummy::new(SEED).get_seed_fingerprint(),
            derivation_path: vec![hardened(32), hardened(ZCASH_MAINNET_COIN_TYPE), hardened(0)],
        }
    }

    fn valid_recipient() -> [u8; 43] {
        let mut recipient = [0; 43];
        recipient[0] = 7;
        recipient[11..]
            .copy_from_slice(&(pallas::Point::generator() * pallas::Scalar::from(5)).to_bytes());
        recipient
    }

    fn output_without_derivation() -> OrchardOutput {
        OrchardOutput {
            recipient: Some(valid_recipient()),
            value: Some(999),
            ..OrchardOutput::default()
        }
    }

    #[test]
    fn missing_derivation_is_not_owned() {
        assert_eq!(
            output_without_derivation().classify_output_ownership(&context()),
            Ok(OutputOwnership::NotOwned)
        );
    }

    #[test]
    fn mismatched_seed_fingerprint_is_not_owned() {
        let mut output = output_without_derivation();
        let mut metadata = derivation();
        metadata.seed_fingerprint = [0x55; 32];
        output.zip32_derivation = Some(metadata);

        assert_eq!(
            output.classify_output_ownership(&context()),
            Ok(OutputOwnership::NotOwned)
        );
    }

    #[test]
    fn invalid_own_derivation_path_is_rejected_before_unimplemented_primitive() {
        let mut output = output_without_derivation();
        let mut metadata = derivation();
        metadata.derivation_path.push(hardened(0));
        output.zip32_derivation = Some(metadata);

        assert_eq!(
            output.classify_output_ownership(&context()),
            Err(Error::InvalidDerivationPath)
        );
    }

    #[test]
    fn foreign_invalid_path_is_ignored() {
        let mut output = output_without_derivation();
        output.zip32_derivation = Some(Zip32Derivation {
            seed_fingerprint: [0x55; 32],
            derivation_path: vec![],
        });

        assert_eq!(
            output.classify_output_ownership(&context()),
            Ok(OutputOwnership::NotOwned)
        );
    }

    #[test]
    fn missing_recipient_is_rejected() {
        let mut output = output_without_derivation();
        output.recipient = None;

        assert_eq!(
            output.classify_output_ownership(&context()),
            Err(Error::Missing("missing Orchard recipient"))
        );
    }

    #[test]
    fn invalid_recipient_is_rejected() {
        let mut output = output_without_derivation();
        output.recipient = Some([0; 43]);

        assert_eq!(
            output.classify_output_ownership(&context()),
            Err(Error::InvalidOrchardOwnership)
        );
    }

    #[test]
    fn orchard_receiver_is_encoded_as_unified_address() {
        let output = output_without_derivation();

        let address = output
            .output_address(&context())
            .unwrap()
            .expect("Orchard receiver should produce a Unified Address");

        let expected_prefix = match context().network {
            ZcashNetwork::Mainnet => "u1",
            ZcashNetwork::Testnet => "utest1",
        };

        assert!(address.starts_with(expected_prefix));
    }

    #[test]
    fn missing_value_only_prevents_full_classification() {
        let mut output = output_without_derivation();
        output.value = None;

        assert_eq!(
            output.classify_output_ownership(&context()),
            Ok(OutputOwnership::NotOwned)
        );
        assert!(matches!(
            output.classify_output(&context()),
            Err(Error::Missing("missing Orchard output value"))
        ));
    }
}
