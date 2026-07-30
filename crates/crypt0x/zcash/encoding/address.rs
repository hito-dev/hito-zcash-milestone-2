use crate::{Error, Result};
use alloc::string::String;
use bech32::{self, Bech32, Hrp};
use zcash_address::unified::{Address, Encoding};
use zcash_protocol::consensus::NetworkType;

use crate::ZcashNetwork;

const P2PKH_MAINNET_PREFIX: [u8; 2] = [0x1c, 0xb8]; // t1...
const P2PKH_TESTNET_PREFIX: [u8; 2] = [0x1d, 0x25]; // tm...

const SAPLING_MAINNET_HRP: &str = "zs";
const SAPLING_TESTNET_HRP: &str = "ztestsapling";
const MAX_UNIFIED_ADDRESS_LEN: usize = 512;

pub fn encode_unified_address(address: &Address, network: ZcashNetwork) -> Result<String> {
    let encoding = match network {
        ZcashNetwork::Mainnet => NetworkType::Main,
        ZcashNetwork::Testnet => NetworkType::Test,
    };

    let encoded = address.encode(&encoding);

    if encoded.len() > MAX_UNIFIED_ADDRESS_LEN {
        return Err(Error::InvalidUnifiedAddress);
    }

    Ok(encoded)
}

pub fn encode_p2pkh_address(pubkey_hash: &[u8; 20], network: ZcashNetwork) -> Result<String> {
    let prefix: [u8; 2] = match network {
        ZcashNetwork::Mainnet => P2PKH_MAINNET_PREFIX, // t1...
        ZcashNetwork::Testnet => P2PKH_TESTNET_PREFIX, // tm...
    };

    libcrypt0_sys::base58::checksum_hash_with_prefix(pubkey_hash, &prefix)
        .map_err(|e| return Error::Libcrypt0Error(e))
}

pub fn encode_sapling_payment_address(
    network: ZcashNetwork,
    recipient: &[u8; 43],
) -> Result<String> {
    let hrp = match network {
        ZcashNetwork::Mainnet => SAPLING_MAINNET_HRP,
        ZcashNetwork::Testnet => SAPLING_TESTNET_HRP,
    };

    let hrp = Hrp::parse(hrp).map_err(|_| Error::InvalidSaplingRecipient)?;

    bech32::encode::<Bech32>(hrp, recipient).map_err(|_| Error::InvalidSaplingRecipient)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PUBKEY_HASH: [u8; 20] = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
        0x0f, 0x10, 0x11, 0x12, 0x13,
    ];

    const SAPLING_RECIPIENT: [u8; 43] = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
        0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d,
        0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a,
    ];

    #[test]
    fn encodes_mainnet_p2pkh_address() {
        let address = encode_p2pkh_address(&PUBKEY_HASH, ZcashNetwork::Mainnet).unwrap();

        assert_eq!(address, "t1HsdDMzmJfq4vc7T17XYjEkLMLvbgM1fCi");
    }

    #[test]
    fn encodes_testnet_p2pkh_address() {
        let address = encode_p2pkh_address(&PUBKEY_HASH, ZcashNetwork::Testnet).unwrap();

        assert_eq!(address, "tm9iNYCVAhLLa4rJtfqqHauR5xL1REdpiDs");
    }

    #[test]
    fn encodes_mainnet_sapling_payment_address() {
        let address =
            encode_sapling_payment_address(ZcashNetwork::Mainnet, &SAPLING_RECIPIENT).unwrap();

        assert_eq!(
            address,
            concat!(
                "zs1qqqsyqcyq5rqwzqfpg9scrgwpugpzysnzs23v9ccrydpk",
                "8qarc0jqgfzyvjz2f389q5j5ctfvp5"
            )
        );
    }

    #[test]
    fn encodes_testnet_sapling_payment_address() {
        let address =
            encode_sapling_payment_address(ZcashNetwork::Testnet, &SAPLING_RECIPIENT).unwrap();

        assert_eq!(
            address,
            concat!(
                "ztestsapling1qqqsyqcyq5rqwzqfpg9scrgwpugpzysnzs23v9cc",
                "rydpk8qarc0jqgfzyvjz2f389q5j5sum0xq"
            )
        );
    }

    #[test]
    fn networks_produce_different_p2pkh_addresses() {
        let mainnet = encode_p2pkh_address(&PUBKEY_HASH, ZcashNetwork::Mainnet).unwrap();
        let testnet = encode_p2pkh_address(&PUBKEY_HASH, ZcashNetwork::Testnet).unwrap();

        assert_ne!(mainnet, testnet);
        assert!(mainnet.starts_with("t1"));
        assert!(testnet.starts_with("tm"));
    }

    #[test]
    fn networks_produce_different_sapling_addresses() {
        let mainnet =
            encode_sapling_payment_address(ZcashNetwork::Mainnet, &SAPLING_RECIPIENT).unwrap();

        let testnet =
            encode_sapling_payment_address(ZcashNetwork::Testnet, &SAPLING_RECIPIENT).unwrap();

        assert_ne!(mainnet, testnet);
        assert!(mainnet.starts_with("zs1"));
        assert!(testnet.starts_with("ztestsapling1"));
    }
}
