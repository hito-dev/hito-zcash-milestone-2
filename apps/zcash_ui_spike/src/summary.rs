use alloc::{string::String, vec::Vec};

use crypt0x::zcash::{
    Error, ZcashNetwork, classify::{ClassifyOutputOwnership, OutputOwnership, OwnershipContext, Pool, collect_orchard_accounts}, pczt::Pczt, signer::constants::{ZCASH_TESTNET_COIN_TYPE, ZCASH_MAINNET_COIN_TYPE},
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PoolSet {
    pub transparent: bool,
    pub sapling: bool,
    pub orchard: bool,
}

impl PoolSet {
    pub fn insert(&mut self, pool: Pool) {
        match pool {
            Pool::Transparent => self.transparent = true,
            Pool::Sapling => self.sapling = true,
            Pool::Orchard => self.orchard = true,
        }
    }

    pub fn is_empty(&self) -> bool {
        !self.transparent && !self.sapling && !self.orchard
    }
}

pub fn format_pool_set(pools: &PoolSet) -> String {
    let mut result = String::new();

    if pools.transparent {
        result.push_str("Transparent");
    }

    if pools.sapling {
        if !result.is_empty() {
            result.push_str(", ");
        }

        result.push_str("Sapling");
    }

    if pools.orchard {
        if !result.is_empty() {
            result.push_str(", ");
        }

        result.push_str("Orchard");
    }

    result
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipientSummary {
    pub address: String,
    pub amount_zat: u64,
    pub pool: Pool,
}

#[derive(Debug)]
pub enum TransactionSummaryError {
    Pczt(Error),
    MissingRecipientAddress(Pool),
    MissingInputValue(Pool),
    MissingOutputValue(Pool),
    InvalidFee,
    AmountOverflow,
}

impl From<Error> for TransactionSummaryError {
    fn from(error: Error) -> Self {
        Self::Pczt(error)
    }
}

impl From<TransactionSummaryError> for Error {
    fn from(error: TransactionSummaryError) -> Self {
        match error {
            TransactionSummaryError::Pczt(e) => e,
            TransactionSummaryError::MissingRecipientAddress(p) => match p {
                Pool::Transparent => Error::Missing("missing transparent output address"),
                Pool::Sapling => Error::Missing("missing sapling output address"),
                Pool::Orchard => Error::Missing("missing orchard output address"),
            },
            TransactionSummaryError::MissingInputValue(p) => match p {
                Pool::Transparent => Error::Missing("missing transparent input value"),
                Pool::Sapling => Error::Missing("missing sapling input value"),
                Pool::Orchard => Error::Missing("missing orchard input value"),
            },
            TransactionSummaryError::MissingOutputValue(p) => match p {
                Pool::Transparent => Error::Missing("missing transparent output value"),
                Pool::Sapling => Error::Missing("missing sapling output value"),
                Pool::Orchard => Error::Missing("missing orchard output value"),
            },
            TransactionSummaryError::InvalidFee => Error::Invalid("invalid fee"),
            TransactionSummaryError::AmountOverflow => Error::Invalid("amount overflow"),
        }
    }
}

type SummaryResult<T> = core::result::Result<T, TransactionSummaryError>;

#[derive(Debug, Clone)]
pub struct TransactionSummary {
    pub network: ZcashNetwork,

    /// Outputs that do not belong to the wallet.
    pub recipients: Vec<RecipientSummary>,

    /// Sum of outputs that do not belong to the wallet.
    pub sent_amount_zat: u64,

    pub fee_zat: u64,

    /// Net amount leaving the wallet: external outputs plus the fee.
    pub total_debit_zat: u64,

    /// Sum of all outputs verified as belonging to this seed.
    ///
    /// This includes both internal-scope change and self-transfers to an
    /// external-scope address owned by the wallet.
    pub change_amount_zat: u64,

    /// Owned outputs using the external scope. This is a subset of
    /// `change_amount_zat` and can be displayed as a self-transfer.
    pub self_transfer_amount_zat: u64,

    pub source_pools: PoolSet,
    pub destination_pools: PoolSet,
    pub change_pools: PoolSet,
    pub self_transfer_pools: PoolSet,

    pub expiry_height: u32,
}

impl TransactionSummary {
    fn checked_add(total: &mut u64, value: u64) -> SummaryResult<()> {
        *total = total
            .checked_add(value)
            .ok_or(TransactionSummaryError::AmountOverflow)?;
        Ok(())
    }

    fn required_address(address: Option<String>, pool: Pool) -> SummaryResult<String> {
        address.ok_or(TransactionSummaryError::MissingRecipientAddress(pool))
    }

    fn required_value(value: Option<u64>, pool: Pool) -> SummaryResult<u64> {
        //debug!("required_value: value={:?}, pool={:?}", value, pool);
        value.ok_or(TransactionSummaryError::MissingOutputValue(pool))
    }

    fn required_input_value(value: Option<u64>, pool: Pool) -> SummaryResult<u64> {
        //debug!("required_value: value={:?}, pool={:?}", value, pool);
        value.ok_or(TransactionSummaryError::MissingInputValue(pool))
    }

    fn calculate_fee(pczt: &Pczt) -> SummaryResult<u64> {
        let mut input_value = 0_u64;
        let mut output_value = 0_u64;

        for input in &pczt.transparent.inputs {
            Self::checked_add(&mut input_value, input.value)?;
        }

        for spend in &pczt.sapling.spends {
            let value =
                Self::required_input_value(spend.value, Pool::Sapling)?;

            Self::checked_add(&mut input_value, value)?;
        }

        for action in &pczt.orchard.actions {
            let value = Self::required_input_value(
                action.spend.value,
                Pool::Orchard,
            )?;

            Self::checked_add(&mut input_value, value)?;
        }

        for output in &pczt.transparent.outputs {
            Self::checked_add(&mut output_value, output.value)?;
        }

        for output in &pczt.sapling.outputs {
            let value =
                Self::required_value(output.value, Pool::Sapling)?;

            Self::checked_add(&mut output_value, value)?;
        }

        for action in &pczt.orchard.actions {
            let value = Self::required_value(
                action.output.value,
                Pool::Orchard,
            )?;

            Self::checked_add(&mut output_value, value)?;
        }

        input_value
            .checked_sub(output_value)
            .ok_or(TransactionSummaryError::InvalidFee)
    }

    fn collect_source_pools(pczt: &Pczt) -> SummaryResult<PoolSet> {
        let mut source_pools = PoolSet::default();

        if pczt.transparent.inputs.iter().any(|input| input.value > 0) {
            source_pools.insert(Pool::Transparent);
        }

        for spend in &pczt.sapling.spends {
            let value = Self::required_input_value(spend.value, Pool::Sapling)?;
            if value > 0 {
                source_pools.insert(Pool::Sapling);
                break;
            }
        }

        for action in &pczt.orchard.actions {
            let value = Self::required_input_value(action.spend.value, Pool::Orchard)?;
            if value > 0 {
                source_pools.insert(Pool::Orchard);
                break;
            }
        }

        Ok(source_pools)
    }

    fn record_owned_output(
        ownership: OutputOwnership,
        value: u64,
        pool: Pool,
        change_amount_zat: &mut u64,
        self_transfer_amount_zat: &mut u64,
        change_pools: &mut PoolSet,
        self_transfer_pools: &mut PoolSet,
    ) -> SummaryResult<()> {
        Self::checked_add(change_amount_zat, value)?;
        change_pools.insert(pool);

        if matches!(ownership, OutputOwnership::OwnedExternal) {
            Self::checked_add(self_transfer_amount_zat, value)?;
            self_transfer_pools.insert(pool);
        }

        Ok(())
    }

    fn collect_transparent_outputs(
        pczt: &Pczt,
        ctx: &OwnershipContext<'_>,
        recipients: &mut Vec<RecipientSummary>,
        change_amount_zat: &mut u64,
        self_transfer_amount_zat: &mut u64,
        destination_pools: &mut PoolSet,
        change_pools: &mut PoolSet,
        self_transfer_pools: &mut PoolSet,
    ) -> SummaryResult<()> {
        for output in &pczt.transparent.outputs {
            let ownership = output.classify_output_ownership(ctx)?;

            match ownership {
                OutputOwnership::OwnedInternal | OutputOwnership::OwnedExternal => {
                    Self::record_owned_output(
                        ownership,
                        output.value,
                        Pool::Transparent,
                        change_amount_zat,
                        self_transfer_amount_zat,
                        change_pools,
                        self_transfer_pools,
                    )?;
                }
                OutputOwnership::NotOwned => {
                    let address =
                        Self::required_address(output.output_address(ctx)?, Pool::Transparent)?;

                    recipients.push(RecipientSummary {
                        address,
                        amount_zat: output.value,
                        pool: Pool::Transparent,
                    });
                    destination_pools.insert(Pool::Transparent);
                }
            }
        }

        Ok(())
    }

    fn collect_sapling_outputs(
        pczt: &Pczt,
        ctx: &OwnershipContext<'_>,
        recipients: &mut Vec<RecipientSummary>,
        change_amount_zat: &mut u64,
        self_transfer_amount_zat: &mut u64,
        destination_pools: &mut PoolSet,
        change_pools: &mut PoolSet,
        self_transfer_pools: &mut PoolSet,
    ) -> SummaryResult<()> {
        for output in &pczt.sapling.outputs {
            if output.value == Some(0) {
                continue;
            }
            let ownership = output.classify_output_ownership(ctx)?;
            let value = Self::required_value(output.value, Pool::Sapling)?;

            match ownership {
                OutputOwnership::OwnedInternal | OutputOwnership::OwnedExternal => {
                    Self::record_owned_output(
                        ownership,
                        value,
                        Pool::Sapling,
                        change_amount_zat,
                        self_transfer_amount_zat,
                        change_pools,
                        self_transfer_pools,
                    )?;
                }
                OutputOwnership::NotOwned => {
                    let address = Self::required_address(output.output_address(ctx)?, Pool::Sapling)?;

                    recipients.push(RecipientSummary {
                        address,
                        amount_zat: value,
                        pool: Pool::Sapling,
                    });
                    destination_pools.insert(Pool::Sapling);
                }
            }
        }

        Ok(())
    }

    fn collect_orchard_outputs(
        pczt: &Pczt,
        ctx: &OwnershipContext<'_>,
        recipients: &mut Vec<RecipientSummary>,
        change_amount_zat: &mut u64,
        self_transfer_amount_zat: &mut u64,
        destination_pools: &mut PoolSet,
        change_pools: &mut PoolSet,
        self_transfer_pools: &mut PoolSet,
    ) -> SummaryResult<()> {
        for action in &pczt.orchard.actions {
            let output = &action.output;
            // Zero-valued Orchard outputs are dummy outputs.
            if output.value == Some(0) {
                continue;
            }
            let value = Self::required_value(output.value, Pool::Orchard)?;

            let ownership = output.classify_output_ownership(ctx)?;

            match ownership {
                OutputOwnership::OwnedExternal | OutputOwnership::OwnedInternal => {
                    Self::record_owned_output(
                        ownership,
                        value,
                        Pool::Orchard,
                        change_amount_zat,
                        self_transfer_amount_zat,
                        change_pools,
                        self_transfer_pools,
                    )?;
                }

                OutputOwnership::NotOwned => {
                    let address = Self::required_address(
                        output.output_address(ctx)?,
                        Pool::Orchard,
                    )?;

                    recipients.push(RecipientSummary {
                        address,
                        amount_zat: value,
                        pool: Pool::Orchard,
                    });

                    destination_pools.insert(Pool::Orchard);
                }
            }
        }

        Ok(())
    }

    /// Builds a transaction summary from a PCZT.
    pub fn from_pczt(pczt: &Pczt, seed: &[u8; 64]) -> core::result::Result<Self, TransactionSummaryError> {
        let network = match pczt.global.coin_type {
            ZCASH_MAINNET_COIN_TYPE => ZcashNetwork::Mainnet,
            ZCASH_TESTNET_COIN_TYPE => ZcashNetwork::Testnet,
            coin_type => {
                return Err(TransactionSummaryError::Pczt(Error::InvalidCoinType(
                    coin_type,
                )))
            }
        };

        let candidate_accounts = collect_orchard_accounts(pczt, seed, pczt.global.coin_type)?;

        let ctx = OwnershipContext {
            seed,
            expected_coin_type: pczt.global.coin_type,
            orchard_accounts: &candidate_accounts,
            network,
        };

        let mut recipients = Vec::new();
        let mut change_amount_zat = 0;
        let mut self_transfer_amount_zat = 0;
        let mut destination_pools = PoolSet::default();
        let mut change_pools = PoolSet::default();
        let mut self_transfer_pools = PoolSet::default();
        let source_pools = Self::collect_source_pools(pczt)?;

        Self::collect_transparent_outputs(
            pczt,
            &ctx,
            &mut recipients,
            &mut change_amount_zat,
            &mut self_transfer_amount_zat,
            &mut destination_pools,
            &mut change_pools,
            &mut self_transfer_pools,
        )?;

        Self::collect_sapling_outputs(
            pczt,
            &ctx,
            &mut recipients,
            &mut change_amount_zat,
            &mut self_transfer_amount_zat,
            &mut destination_pools,
            &mut change_pools,
            &mut self_transfer_pools,
        )?;

        Self::collect_orchard_outputs(
            pczt,
            &ctx,
            &mut recipients,
            &mut change_amount_zat,
            &mut self_transfer_amount_zat,
            &mut destination_pools,
            &mut change_pools,
            &mut self_transfer_pools,
        )?;

        let mut sent_amount_zat = 0;
        for recipient in &recipients {
            Self::checked_add(&mut sent_amount_zat, recipient.amount_zat)?;
        }

        let fee_zat = Self::calculate_fee(pczt)?;
        let total_debit_zat = sent_amount_zat
            .checked_add(fee_zat)
            .ok_or(TransactionSummaryError::AmountOverflow)?;

        Ok(Self {
            network,
            recipients,
            sent_amount_zat,
            fee_zat,
            total_debit_zat,
            change_amount_zat,
            self_transfer_amount_zat,
            source_pools,
            destination_pools,
            change_pools,
            self_transfer_pools,
            expiry_height: pczt.global.expiry_height,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    const FIXTURES_DIR: &str = "tests/fixtures";
    const TEST_SEED: [u8; 64] = [
        56, 182, 163, 99, 232, 139, 40, 19, 140, 199, 31, 1, 69, 171, 66, 156, 37, 27, 170, 140,
        216, 250, 109, 128, 188, 251, 57, 195, 80, 118, 241, 118, 110, 36, 223, 192, 28, 224, 226,
        46, 141, 254, 193, 133, 173, 122, 103, 206, 116, 140, 214, 85, 26, 209, 183, 56, 97, 155,
        136, 89, 128, 139, 191, 136,
    ];

    fn summary_from_pczt(fixture: &str) -> TransactionSummary {
        let path = std::env::current_dir()
            .expect("Failed to get current directory")
            .join(FIXTURES_DIR)
            .join(format!("{fixture}.pczt"));
        //info!("Reading PCZT file: {}", path.to_str().unwrap());

        let pczt_bytes = std::fs::read(&path).expect("Failed to read PCZT file");
        let pczt =
            Pczt::parse_and_validate(&pczt_bytes, &TEST_SEED).expect("Failed to parse PCZT file");
        TransactionSummary::from_pczt(&pczt, &TEST_SEED).expect("Failed to summarize PCZT file")
    }

    fn pools(transparent: bool, sapling: bool, orchard: bool) -> PoolSet {
        PoolSet {
            transparent,
            sapling,
            orchard,
        }
    }

    #[test]
    fn test_first_orchard() {
        let summary = summary_from_pczt("first_orchard");

        assert_eq!(summary.network, ZcashNetwork::Testnet);
        assert_eq!(summary.expiry_height, 4092336);
        assert_eq!(summary.recipients, vec![RecipientSummary {
            address: "utest148msw3a7lh5n980xugthp7acemuuwcqszaz355jxp0alackrzvc6cnnhhuw9vpg7jhnhm6045zdwv3l09ckta6lss89r6g68pqw0u4cf".into(),
            amount_zat: 1234567,
            pool: Pool::Orchard,
        }]);

        assert_eq!(summary.sent_amount_zat, 1234567);
        assert_eq!(summary.fee_zat, 10000);
        assert_eq!(summary.total_debit_zat, 1244567);
        assert_eq!(summary.change_amount_zat, 8459433);
        assert_eq!(summary.self_transfer_amount_zat, 0);

        assert_eq!(summary.source_pools, pools(false, false, true));
        assert_eq!(summary.destination_pools, pools(false, false, true));
        assert_eq!(summary.change_pools, pools(false, false, true));
        assert_eq!(summary.self_transfer_pools, pools(false, false, false));
    }

    #[test]
    fn test_orchard_orchard() {
        let summary = summary_from_pczt("orchard_orchard");

        assert_eq!(summary.network, ZcashNetwork::Testnet);
        assert_eq!(summary.expiry_height, 4087809);
        assert_eq!(summary.recipients, vec![RecipientSummary {
            address: "utest148msw3a7lh5n980xugthp7acemuuwcqszaz355jxp0alackrzvc6cnnhhuw9vpg7jhnhm6045zdwv3l09ckta6lss89r6g68pqw0u4cf".into(),
            amount_zat: 100001,
            pool: Pool::Orchard,
        }]);

        assert_eq!(summary.sent_amount_zat, 100001);
        assert_eq!(summary.fee_zat, 15000);
        assert_eq!(summary.total_debit_zat, 115001);
        assert_eq!(summary.change_amount_zat, 29884999);
        assert_eq!(summary.self_transfer_amount_zat, 0);

        assert_eq!(summary.source_pools, pools(false, false, true));
        assert_eq!(summary.destination_pools, pools(false, false, true));
        assert_eq!(summary.change_pools, pools(false, false, true));
        assert_eq!(summary.self_transfer_pools, pools(false, false, false));
    }

    #[test]
    fn test_orchard_sapling() {
        let summary = summary_from_pczt("orchard_sapling");

        assert_eq!(summary.network, ZcashNetwork::Testnet);
        assert_eq!(summary.expiry_height, 4092289);
        assert!(summary.recipients.is_empty());

        assert_eq!(summary.sent_amount_zat, 0);
        assert_eq!(summary.fee_zat, 25000);
        assert_eq!(summary.total_debit_zat, 25000);
        assert_eq!(summary.change_amount_zat, 69563999);
        assert_eq!(summary.self_transfer_amount_zat, 60088999);

        assert_eq!(summary.source_pools, pools(false, true, true));
        assert_eq!(summary.destination_pools, pools(false, false, false));
        assert_eq!(summary.change_pools, pools(false, false, true));
        assert_eq!(summary.self_transfer_pools, pools(false, false, true));
    }

    #[test]
    fn test_orchard_sapling2() {
        let summary = summary_from_pczt("orchard_sapling2");

        assert_eq!(summary.network, ZcashNetwork::Testnet);
        assert_eq!(summary.expiry_height, 4092292);
        assert_eq!(summary.recipients, vec![RecipientSummary {
            address: "ztestsapling1p7w29pcdgch04yskp3u7s90nyr2clk3n7cwt8zfpd4qwhcx499s2u0vc0ka2p304dxz7jjvwsjn".into(),
            amount_zat: 60088999,
            pool: Pool::Sapling,
        }]);

        assert_eq!(summary.sent_amount_zat, 60088999);
        assert_eq!(summary.fee_zat, 25000);
        assert_eq!(summary.total_debit_zat, 60113999);
        assert_eq!(summary.change_amount_zat, 9475000);
        assert_eq!(summary.self_transfer_amount_zat, 0);

        assert_eq!(summary.source_pools, pools(false, true, true));
        assert_eq!(summary.destination_pools, pools(false, true, false));
        assert_eq!(summary.change_pools, pools(false, false, true));
        assert_eq!(summary.self_transfer_pools, pools(false, false, false));
    }

    #[test]
    fn test_orchard_transparent() {
        let summary = summary_from_pczt("orchard_transparent");

        assert_eq!(summary.network, ZcashNetwork::Testnet);
        assert_eq!(summary.expiry_height, 4092284);
        assert_eq!(
            summary.recipients,
            vec![RecipientSummary {
                address: "tmNv4nwhi3hVjau7LxF93hBd9U5j1oodx4z".into(),
                amount_zat: 69088999,
                pool: Pool::Transparent,
            }]
        );

        assert_eq!(summary.sent_amount_zat, 69088999);
        assert_eq!(summary.fee_zat, 30000);
        assert_eq!(summary.total_debit_zat, 69118999);
        assert_eq!(summary.change_amount_zat, 470000);
        assert_eq!(summary.self_transfer_amount_zat, 0);

        assert_eq!(summary.source_pools, pools(false, true, true));
        assert_eq!(summary.destination_pools, pools(true, false, false));
        assert_eq!(summary.change_pools, pools(false, false, true));
        assert_eq!(summary.self_transfer_pools, pools(false, false, false));
    }

    #[test]
    fn test_orchard2() {
        let summary = summary_from_pczt("orchard2");

        assert_eq!(summary.network, ZcashNetwork::Testnet);
        assert_eq!(summary.expiry_height, 4092217);
        assert_eq!(summary.recipients, vec![RecipientSummary {
            address: "utest148msw3a7lh5n980xugthp7acemuuwcqszaz355jxp0alackrzvc6cnnhhuw9vpg7jhnhm6045zdwv3l09ckta6lss89r6g68pqw0u4cf".into(),
            amount_zat: 100002,
            pool: Pool::Orchard,
        }]);

        assert_eq!(summary.sent_amount_zat, 100002);
        assert_eq!(summary.fee_zat, 10000);
        assert_eq!(summary.total_debit_zat, 110002);
        assert_eq!(summary.change_amount_zat, 9593998);
        assert_eq!(summary.self_transfer_amount_zat, 0);

        assert_eq!(summary.source_pools, pools(false, false, true));
        assert_eq!(summary.destination_pools, pools(false, false, true));
        assert_eq!(summary.change_pools, pools(false, false, true));
        assert_eq!(summary.self_transfer_pools, pools(false, false, false));
    }

    #[test]
    fn test_shield() {
        let summary = summary_from_pczt("shield");

        assert_eq!(summary.network, ZcashNetwork::Testnet);
        assert_eq!(summary.expiry_height, 4092254);
        assert_eq!(summary.recipients, vec![RecipientSummary {
            address: "utest17rkfaaupmhhtxde6y55g6cyn0r38g8a80daun89kfhxqxd95rpty9xl29qp680nn0fxjvl8wc3nx0tpewprp0t6guvtphckppgl6n88c".into(),
            amount_zat: 30080000,
            pool: Pool::Orchard,
        }]);

        assert_eq!(summary.sent_amount_zat, 30080000);
        assert_eq!(summary.fee_zat, 20000);
        assert_eq!(summary.total_debit_zat, 30100000);
        assert_eq!(summary.change_amount_zat, 0);
        assert_eq!(summary.self_transfer_amount_zat, 0);

        assert_eq!(summary.source_pools, pools(true, false, false));
        assert_eq!(summary.destination_pools, pools(false, false, true));
        assert_eq!(summary.change_pools, pools(false, false, false));
        assert_eq!(summary.self_transfer_pools, pools(false, false, false));
    }
}
