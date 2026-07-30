use crate::pczt;
use crate::validate::validate_shielded_derivation_path;
use crate::validate::verify_seed_fingerprint;
use crate::zip32::unharden;
use crate::Error;
use crate::Result;
use crate::ZcashNetwork;
use alloc::string::String;
use alloc::vec::Vec;

pub mod orchard;
pub mod sapling;
pub mod transparent;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputOwnership {
    OwnedInternal,
    OwnedExternal,
    NotOwned,
}

pub fn collect_orchard_accounts(
    pczt: &pczt::Pczt,
    seed: &[u8],
    expected_coin_type: u32,
) -> Result<Vec<u32>> {
    let mut accounts = Vec::new();

    for action in &pczt.orchard.actions {
        let Some(derivation) = &action.spend.zip32_derivation else {
            continue;
        };

        match verify_seed_fingerprint(derivation, seed) {
            Ok(()) => {}
            Err(Error::InvalidSeedFingerprint) => continue,
            Err(error) => return Err(error),
        }

        validate_shielded_derivation_path(derivation, expected_coin_type)?;

        let account = unharden(derivation.derivation_path[2])?;

        if !accounts.contains(&account) {
            accounts.push(account);
        }
    }

    Ok(accounts)
}

impl OutputOwnership {
    pub fn is_owned(self) -> bool {
        matches!(self, Self::OwnedInternal | Self::OwnedExternal)
    }

    pub fn is_change_like(self) -> bool {
        matches!(self, Self::OwnedInternal)
    }

    pub fn is_recipient(self) -> bool {
        matches!(self, Self::NotOwned)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pool {
    Transparent,
    Sapling,
    Orchard,
}

#[derive(Debug, Clone)]
pub struct ClassifiedOutput {
    pub pool: Pool,
    pub ownership: OutputOwnership,
    pub amount_zat: u64,
    pub address: Option<String>,
}

pub struct OwnershipContext<'a> {
    pub seed: &'a [u8],
    pub orchard_accounts: &'a [u32],
    pub expected_coin_type: u32,
    pub network: ZcashNetwork,
}

pub trait ClassifyOutputOwnership {
    fn classify_output_ownership(&self, ctx: &OwnershipContext<'_>) -> Result<OutputOwnership>;

    fn output_pool(&self) -> Pool;

    fn output_amount_zat(&self) -> Result<u64>;

    fn output_address(&self, ctx: &OwnershipContext<'_>) -> Result<Option<String>> {
        // Address rendering is optional for shielded outputs.
        let _ = ctx;
        Ok(None)
    }

    fn classify_output(&self, ctx: &OwnershipContext<'_>) -> Result<ClassifiedOutput> {
        Ok(ClassifiedOutput {
            pool: self.output_pool(),
            ownership: self.classify_output_ownership(ctx)?,
            amount_zat: self.output_amount_zat()?,
            address: self.output_address(ctx)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::OutputOwnership;

    #[test]
    fn only_internal_outputs_are_change() {
        assert!(OutputOwnership::OwnedInternal.is_owned());
        assert!(OutputOwnership::OwnedInternal.is_change_like());
        assert!(!OutputOwnership::OwnedInternal.is_recipient());

        assert!(OutputOwnership::OwnedExternal.is_owned());
        assert!(!OutputOwnership::OwnedExternal.is_change_like());
        assert!(!OutputOwnership::OwnedExternal.is_recipient());

        assert!(!OutputOwnership::NotOwned.is_owned());
        assert!(!OutputOwnership::NotOwned.is_change_like());
        assert!(OutputOwnership::NotOwned.is_recipient());
    }
}
