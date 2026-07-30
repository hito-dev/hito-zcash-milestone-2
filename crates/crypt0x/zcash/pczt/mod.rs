use alloc::vec::Vec;

mod end_to_end;
pub mod envelope;
pub mod global;
pub mod orchard;
pub mod sapling;
pub mod transparent;

pub use envelope::{Envelope, MAGIC_BYTES, PCZT_VERSION_1};
pub use global::Global;
pub use orchard::{OrchardAction, OrchardBundle, OrchardOutput, OrchardSpend};
pub use sapling::{SaplingBundle, SaplingOutput, SaplingSpend};
pub use transparent::{Transparent, TransparentInput, TransparentOutput};

use serde::{Deserialize, Serialize};

use crate::{validate::Validate, Error, Result};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawField {
    pub key: Vec<u8>,
    pub value: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pczt<'a> {
    pub envelope: Envelope<'a>,
    pub global: Global,
    pub transparent: Transparent,
    pub sapling: SaplingBundle,
    pub orchard: OrchardBundle,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PcztPayload {
    pub global: Global,
    pub transparent: Transparent,
    pub sapling: SaplingBundle,
    pub orchard: OrchardBundle,
}

impl<'a> Pczt<'a> {
    pub fn parse_and_validate(bytes: &'a [u8], seed: &[u8]) -> Result<Self> {
        let envelope = Envelope::parse(bytes)?;
        let payload: PcztPayload =
            postcard::from_bytes(envelope.payload).map_err(|_| Error::InvalidPcztEncoding)?;

        for input in &payload.transparent.inputs {
            input.validate(&seed, payload.global.coin_type)?;
        }

        for spend in &payload.sapling.spends {
            spend.validate(&seed, payload.global.coin_type)?;
        }

        for action in &payload.orchard.actions {
            if action.spend.spend_auth_sig.is_some() {
                continue;
            }
            action.validate(&seed, payload.global.coin_type)?;
        }

        Ok(Self {
            envelope,
            global: payload.global,
            transparent: payload.transparent,
            sapling: payload.sapling,
            orchard: payload.orchard,
        })
    }

    pub fn serialize(&self) -> Vec<u8> {
        let payload = PcztPayload {
            global: self.global.clone(),
            transparent: self.transparent.clone(),
            sapling: self.sapling.clone(),
            orchard: self.orchard.clone(),
        };
        let bytes = postcard::to_allocvec(&payload).expect("PCZT serialization into memory");
        Envelope::serialize_with_payload(&bytes)
    }

    pub fn payload(&self) -> &'a [u8] {
        self.envelope.payload
    }
}

#[cfg(test)]
mod tests {
    use crate::zip32::Zip32Derivation;
    use serde_with::serde_as;

    use crate::pczt::transparent::{TransparentInput, TransparentOutput};

    use super::*;
    extern crate std;

    mod pubkey_derivation_map {
        use super::JsonZip32Derivation;
        use alloc::{collections::BTreeMap, format};
        use serde::{Deserialize, Deserializer, Serialize, Serializer};

        pub fn serialize<S>(
            map: &BTreeMap<[u8; 33], JsonZip32Derivation>,
            serializer: S,
        ) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            let as_hex_map: BTreeMap<alloc::string::String, &JsonZip32Derivation> = map
                .iter()
                .map(|(pubkey, derivation)| (libcrypt0_sys::hex::encode(pubkey), derivation))
                .collect();

            as_hex_map.serialize(serializer)
        }

        pub fn deserialize<'de, D>(
            deserializer: D,
        ) -> Result<BTreeMap<[u8; 33], JsonZip32Derivation>, D::Error>
        where
            D: Deserializer<'de>,
        {
            let as_hex_map: BTreeMap<alloc::string::String, JsonZip32Derivation> =
                BTreeMap::deserialize(deserializer)?;

            let mut result = BTreeMap::new();

            for (pubkey_hex, derivation) in as_hex_map {
                let bytes = libcrypt0_sys::hex::decode(&pubkey_hex).map_err(|_| {
                    serde::de::Error::custom(format!(
                        "invalid hex for bip32_derivation key: {}",
                        pubkey_hex
                    ))
                })?;

                let pubkey: [u8; 33] = bytes.try_into().map_err(|_| {
                    serde::de::Error::custom(format!(
                        "invalid compressed pubkey length for bip32_derivation key: {}",
                        pubkey_hex
                    ))
                })?;

                result.insert(pubkey, derivation);
            }

            Ok(result)
        }
    }

    use alloc::string::String;
    use alloc::collections::BTreeMap;

    #[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
    pub struct JsonZip32Derivation {
        //#[serde(with = "hex_32")]
        pub seed_fingerprint: [u8; 32],
        pub derivation_path: Vec<u32>,
    }

    #[serde_as]
    #[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
    pub struct JsonTransparentInput {
        pub prevout_txid: [u8; 32],
        pub prevout_index: u32,
        pub sequence: Option<u32>,
        pub required_time_lock_time: Option<u32>,
        pub required_height_lock_time: Option<u32>,
        pub script_sig: Option<Vec<u8>>,
        pub value: u64,
        pub script_pubkey: Vec<u8>,
        pub redeem_script: Option<Vec<u8>>,
        #[serde_as(as = "BTreeMap<[_; 33], _>")]
        pub partial_signatures: BTreeMap<[u8; 33], Vec<u8>>,
        pub sighash_type: u8,
        #[serde(with = "pubkey_derivation_map")]
        pub bip32_derivation: BTreeMap<[u8; 33], JsonZip32Derivation>,
        pub ripemd160_preimages: BTreeMap<[u8; 20], Vec<u8>>,
        pub sha256_preimages: BTreeMap<[u8; 32], Vec<u8>>,
        pub hash160_preimages: BTreeMap<[u8; 20], Vec<u8>>,
        pub hash256_preimages: BTreeMap<[u8; 32], Vec<u8>>,
        pub proprietary: BTreeMap<String, Vec<u8>>,
    }

    #[serde_as]
    #[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
    pub struct JsonTransparentOutput {
        pub value: u64,
        pub script_pubkey: Vec<u8>,
        pub redeem_script: Option<Vec<u8>>,
        #[serde(with = "pubkey_derivation_map")]
        pub bip32_derivation: BTreeMap<[u8; 33], JsonZip32Derivation>,
        pub user_address: Option<String>,
        pub proprietary: BTreeMap<String, Vec<u8>>,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct JsonTransparent {
        pub inputs: Vec<JsonTransparentInput>,
        pub outputs: Vec<JsonTransparentOutput>,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct JsonPcztPayload {
        pub global: Global,
        pub transparent: JsonTransparent,
        pub sapling: SaplingBundle,
        pub orchard: OrchardBundle,
    }

    impl From<JsonZip32Derivation> for Zip32Derivation {
        fn from(value: JsonZip32Derivation) -> Self {
            // let hex = value.seed_fingerprint;
            // let mut slice: [u8; 32] = [0; 32];
            // let bytes = libcrypt0_sys::hex::decode(&hex).expect("should be able to decode hex");
            // slice.copy_from_slice(&bytes);
            Self {
                seed_fingerprint: value.seed_fingerprint,
                derivation_path: value.derivation_path,
            }
        }
    }

    fn convert_bip32_derivation(
        map: BTreeMap<[u8; 33], JsonZip32Derivation>,
    ) -> BTreeMap<[u8; 33], Zip32Derivation> {
        map.into_iter()
            .map(|(pubkey, derivation)| (pubkey, derivation.into()))
            .collect()
    }

    impl From<JsonTransparentInput> for TransparentInput {
        fn from(input: JsonTransparentInput) -> Self {
            Self {
                prevout_txid: input.prevout_txid,
                prevout_index: input.prevout_index,
                sequence: input.sequence,
                required_time_lock_time: input.required_time_lock_time,
                required_height_lock_time: input.required_height_lock_time,
                script_sig: input.script_sig,
                value: input.value,
                script_pubkey: input.script_pubkey,
                redeem_script: input.redeem_script,
                partial_signatures: input.partial_signatures,
                sighash_type: input.sighash_type,
                bip32_derivation: convert_bip32_derivation(input.bip32_derivation),
                ripemd160_preimages: input.ripemd160_preimages,
                sha256_preimages: input.sha256_preimages,
                hash160_preimages: input.hash160_preimages,
                hash256_preimages: input.hash256_preimages,
                proprietary: input.proprietary,
            }
        }
    }

    impl From<JsonTransparentOutput> for TransparentOutput {
        fn from(output: JsonTransparentOutput) -> Self {
            Self {
                value: output.value,
                script_pubkey: output.script_pubkey,
                redeem_script: output.redeem_script,
                bip32_derivation: convert_bip32_derivation(output.bip32_derivation),
                user_address: output.user_address,
                proprietary: output.proprietary,
            }
        }
    }

    impl From<JsonTransparent> for Transparent {
        fn from(transparent: JsonTransparent) -> Self {
            Self {
                inputs: transparent
                    .inputs
                    .into_iter()
                    .map(TransparentInput::from)
                    .collect(),

                outputs: transparent
                    .outputs
                    .into_iter()
                    .map(TransparentOutput::from)
                    .collect(),
            }
        }
    }

    fn assert_transparent_bundle(got: &Transparent, expected: &Transparent) {
        fn assert_transparent_input(got: &TransparentInput, expected: &TransparentInput) {
            assert_eq!(
                got.prevout_txid, expected.prevout_txid,
                "Expected prevout_txid to match"
            );
            assert_eq!(
                got.prevout_index, expected.prevout_index,
                "Expected prevout_index to match"
            );
            assert_eq!(
                got.sequence, expected.sequence,
                "Expected sequence to match"
            );
            assert_eq!(
                got.required_time_lock_time, expected.required_time_lock_time,
                "Expected required_time_lock_time to match"
            );
            assert_eq!(
                got.required_height_lock_time, expected.required_height_lock_time,
                "Expected required_height_lock_time to match"
            );
            assert_eq!(
                got.script_sig, expected.script_sig,
                "Expected script_sig to match"
            );
            assert_eq!(got.value, expected.value, "Expected value to match");
            assert_eq!(
                got.script_pubkey, expected.script_pubkey,
                "Expected script_pubkey to match"
            );
            assert_eq!(
                got.redeem_script, expected.redeem_script,
                "Expected redeem_script to match"
            );
            assert_eq!(
                got.partial_signatures, expected.partial_signatures,
                "Expected partial_signatures to match"
            );
            assert_eq!(
                got.sighash_type, expected.sighash_type,
                "Expected sighash_type to match"
            );
            assert_eq!(
                got.bip32_derivation, expected.bip32_derivation,
                "Expected bip32_derivation to match"
            );
            assert_eq!(
                got.ripemd160_preimages, expected.ripemd160_preimages,
                "Expected ripemd160_preimages to match"
            );
            assert_eq!(
                got.sha256_preimages, expected.sha256_preimages,
                "Expected sha256_preimages to match"
            );
            assert_eq!(
                got.hash160_preimages, expected.hash160_preimages,
                "Expected hash160_preimages to match"
            );
            assert_eq!(
                got.hash256_preimages, expected.hash256_preimages,
                "Expected hash256_preimages to match"
            );
            assert_eq!(
                got.proprietary, expected.proprietary,
                "Expected proprietary to match"
            );
        }

        fn assert_transparent_output(got: &TransparentOutput, expected: &TransparentOutput) {
            assert_eq!(got.value, expected.value, "Expected value to match");
            assert_eq!(
                got.script_pubkey, expected.script_pubkey,
                "Expected script_pubkey to match"
            );
            assert_eq!(
                got.redeem_script, expected.redeem_script,
                "Expected redeem_script to match"
            );
            assert_eq!(
                got.bip32_derivation, expected.bip32_derivation,
                "Expected bip32_derivation to match"
            );
            assert_eq!(
                got.user_address, expected.user_address,
                "Expected user_address to match"
            );
            assert_eq!(
                got.proprietary, expected.proprietary,
                "Expected proprietary to match"
            );
        }
        assert_eq!(
            got.inputs.len(),
            expected.inputs.len(),
            "Expected number of transparent inputs to match"
        );
        for (i, input) in got.inputs.iter().enumerate() {
            assert_transparent_input(input, &expected.inputs[i]);
        }
        assert_eq!(
            got.outputs.len(),
            expected.outputs.len(),
            "Expected number of transparent outputs to match"
        );
        for (i, output) in got.outputs.iter().enumerate() {
            assert_transparent_output(output, &expected.outputs[i]);
        }
    }

    fn load_json_to_pczt(json_path: &str) -> PcztPayload {
        let json_str =
            std::fs::read_to_string(json_path).expect("should be able to read JSON file");

        let json_payload: JsonPcztPayload =
            serde_json::from_str(&json_str).expect("should be able to parse JSON");

        PcztPayload {
            global: json_payload.global,
            transparent: json_payload.transparent.into(),
            sapling: json_payload.sapling,
            orchard: json_payload.orchard,
        }
    }

    fn assert_sapling_bundle(got: &SaplingBundle, expected: &SaplingBundle) {
        fn assert_sapling_spend(got: &SaplingSpend, expected: &SaplingSpend) {
            // Chech sapling first spend
            assert_eq!(got.cv, expected.cv, "Expected cv to match");
            assert_eq!(
                got.nullifier, expected.nullifier,
                "Expected nullifier to match"
            );
            assert_eq!(got.rk, expected.rk, "Expected rk to match");
            assert_eq!(
                got.spend_auth_sig, expected.spend_auth_sig,
                "Expected spend_auth_sig to match"
            );
            assert_eq!(got.zkproof, expected.zkproof, "Expected zkproof to match");
            assert_eq!(
                got.recipient, expected.recipient,
                "Expected recipient to match"
            );
            assert_eq!(got.value, expected.value, "Expected value to match");
            assert_eq!(got.rcm, expected.rcm, "Expected rcm to match");
            assert_eq!(got.rseed, expected.rseed, "Expected rseed to match");
            assert_eq!(got.rcv, expected.rcv, "Expected rcv to match");
            assert_eq!(
                got.proof_generation_key, expected.proof_generation_key,
                "Expected proof_generation_key to match"
            );
            // Expected witness
            if let Some(witness) = &got.witness {
                assert_eq!(
                    witness.0,
                    expected.witness.as_ref().unwrap().0,
                    "Expected witness.0 to match"
                );
                assert_eq!(
                    witness.1.len(),
                    expected.witness.as_ref().unwrap().1.len(),
                    "Expected witness.1 length to match"
                );
                for (i, chunk) in witness.1.iter().enumerate() {
                    assert_eq!(
                        chunk,
                        &expected.witness.as_ref().unwrap().1[i],
                        "Expected witness.1[{}] to match",
                        i
                    );
                }
            } else {
                panic!("Expected witness for the first spend action");
            }
            // Expected alpha
            assert_eq!(got.alpha, expected.alpha, "Expected alpha to match");
            // Expected zip32_derivation
            assert_eq!(
                got.zip32_derivation, expected.zip32_derivation,
                "Expected zip32_derivation to match"
            );
            // Expected dummy_ask should be None
            assert_eq!(
                got.dummy_ask, expected.dummy_ask,
                "Expected dummy_ask to match"
            );
        }

        fn assert_sapling_output(got: &SaplingOutput, expected: &SaplingOutput) {
            assert_eq!(got.cv, expected.cv, "Expected cv to match");
            assert_eq!(got.cmu, expected.cmu, "Expected cmu to match");
            assert_eq!(
                got.ephemeral_key, expected.ephemeral_key,
                "Expected ephemeral_key to match"
            );
            assert_eq!(
                got.enc_ciphertext, expected.enc_ciphertext,
                "Expected enc_ciphertext to match"
            );
            assert_eq!(
                got.out_ciphertext, expected.out_ciphertext,
                "Expected out_ciphertext to match"
            );
            assert_eq!(got.zkproof, expected.zkproof, "Expected zkproof to match");
            assert_eq!(
                got.recipient, expected.recipient,
                "Expected recipient to match"
            );
            assert_eq!(got.value, expected.value, "Expected value to match");
            assert_eq!(got.rseed, expected.rseed, "Expected rseed to match");
            assert_eq!(got.rcv, expected.rcv, "Expected rcv to match");
            assert_eq!(got.ock, expected.ock, "Expected ock to match");
            assert_eq!(
                got.zip32_derivation, expected.zip32_derivation,
                "Expected zip32_derivation to match"
            );
            assert_eq!(
                got.user_address, expected.user_address,
                "Expected user_address to match"
            );
            assert_eq!(
                got.proprietary, expected.proprietary,
                "Expected proprietary to match"
            );
        }

        assert_eq!(
            got.spends.len(),
            expected.spends.len(),
            "Expected number of sapling spends to match"
        );
        for (i, spend) in got.spends.iter().enumerate() {
            assert_sapling_spend(spend, &expected.spends[i]);
        }
        assert_eq!(
            got.outputs.len(),
            expected.outputs.len(),
            "Expected number of sapling outputs to match"
        );
        for (i, output) in got.outputs.iter().enumerate() {
            assert_sapling_output(output, &expected.outputs[i]);
        }
        assert_eq!(
            got.value_sum, expected.value_sum,
            "Expected sapling value_sum to match"
        );
        assert_eq!(
            got.anchor, expected.anchor,
            "Expected sapling anchor to match"
        );
        assert_eq!(got.bsk, expected.bsk, "Expected sapling bsk to match");
    }

    fn assert_global_bundle(got: &Global, expected: &Global) {
        assert_eq!(
            got.tx_version, expected.tx_version,
            "Expected tx_version to match"
        );
        assert_eq!(
            got.version_group_id, expected.version_group_id,
            "Expected version_group_id to match"
        );
        assert_eq!(
            got.consensus_branch_id, expected.consensus_branch_id,
            "Expected consensus_branch_id to match"
        );
        assert_eq!(
            got.fallback_lock_time, expected.fallback_lock_time,
            "Expected consensus_lock_time to match"
        );
        assert_eq!(
            got.expiry_height, expected.expiry_height,
            "Expected expiry_height to match"
        );
        assert_eq!(
            got.coin_type, expected.coin_type,
            "Expected coin_type to match"
        );
        assert_eq!(
            got.tx_modifiable, expected.tx_modifiable,
            "Expected tx_modifiable to match"
        );
        assert_eq!(
            got.proprietary, expected.proprietary,
            "Expected proprietary to match"
        );
    }

    fn assert_orchard_bundle(got: &OrchardBundle, expected: &OrchardBundle) {
        assert_eq!(
            got.actions.len(),
            expected.actions.len(),
            "Expected number of orchard actions to match"
        );
        for (i, action) in got.actions.iter().enumerate() {
            assert_orchard_action(action, &expected.actions[i]);
        }
        assert_eq!(got.flags, expected.flags, "Expected orchard flags to match");
        assert_eq!(
            got.value_sum, expected.value_sum,
            "Expected orchard value_sum to match"
        );
        assert_eq!(
            got.anchor, expected.anchor,
            "Expected orchard anchor to match"
        );
        assert_eq!(
            got.zkproof, expected.zkproof,
            "Expected orchard zkproof to match"
        );
        assert_eq!(got.bsk, expected.bsk, "Expected orchard bsk to match");
    }

    fn assert_orchard_action(got: &OrchardAction, expected: &OrchardAction) {
        assert_eq!(got.cv_net, expected.cv_net, "Expected cv_net to match");
        assert_eq!(
            got.spend.nullifier, expected.spend.nullifier,
            "Expected nullifier to match"
        );
        assert_eq!(got.spend.rk, expected.spend.rk, "Expected rk to match");
        assert_eq!(
            got.spend.spend_auth_sig, expected.spend.spend_auth_sig,
            "Expected spend_auth_sig to match"
        );
        // Expected recepient
        assert_eq!(
            got.spend.recipient, expected.spend.recipient,
            "Expected recipient to match"
        );
        // Expected value
        assert_eq!(
            got.spend.value, expected.spend.value,
            "Expected value to match"
        );
        // Expected rho
        assert_eq!(got.spend.rho, expected.spend.rho, "Expected rho to match");
        // Expected rseed
        assert_eq!(
            got.spend.rseed, expected.spend.rseed,
            "Expected rseed to match"
        );
        // Expected fvk
        assert_eq!(got.spend.fvk, expected.spend.fvk, "Expected fvk to match");
        // Expected witness
        if let Some(witness) = &got.spend.witness {
            assert_eq!(
                witness.0,
                expected.spend.witness.as_ref().unwrap().0,
                "Expected witness.0 to match"
            );
            assert_eq!(
                witness.1.len(),
                expected.spend.witness.as_ref().unwrap().1.len(),
                "Expected witness.1 length to match"
            );
            for (i, chunk) in witness.1.iter().enumerate() {
                assert_eq!(
                    chunk,
                    &expected.spend.witness.as_ref().unwrap().1[i],
                    "Expected witness.1[{}] to match",
                    i
                );
            }
        } else {
            panic!("Expected witness for the first spend action");
        }
        // Expected alpha
        assert_eq!(
            got.spend.alpha, expected.spend.alpha,
            "Expected alpha to match"
        );
        // Expected zip32 derivation should be None for spend actions
        assert_eq!(
            got.spend.zip32_derivation, expected.spend.zip32_derivation,
            "Expected zip32_derivation to match"
        );
        assert_eq!(
            got.spend.dummy_sk, expected.spend.dummy_sk,
            "Expected dummy_sk to match"
        );
        assert_eq!(
            got.spend.proprietary, expected.spend.proprietary,
            "Expected proprietary to match"
        );
        // Check output of the first action
        assert_eq!(
            got.output.cmx, expected.output.cmx,
            "Expected output.cmx to match"
        );
        assert_eq!(
            got.output.ephemeral_key, expected.output.ephemeral_key,
            "Expected output.ephemeral_key to match"
        );
        assert_eq!(
            got.output.enc_ciphertext, expected.output.enc_ciphertext,
            "Expected output.enc_ciphertext to match"
        );
        assert_eq!(
            got.output.out_ciphertext, expected.output.out_ciphertext,
            "Expected output.out_ciphertext to match"
        );
        assert_eq!(
            got.output.recipient, expected.output.recipient,
            "Expected output.recipient to match"
        );
        assert_eq!(
            got.output.value, expected.output.value,
            "Expected output.value to match"
        );
        assert_eq!(
            got.output.rseed, expected.output.rseed,
            "Expected output.rseed to match"
        );
        assert_eq!(
            got.output.ock, expected.output.ock,
            "Expected output.ock to match"
        );
        assert_eq!(
            got.output.zip32_derivation, expected.output.zip32_derivation,
            "Expected output.zip32_derivation to match"
        );
        assert_eq!(
            got.output.user_address, expected.output.user_address,
            "Expected output.user_address to match"
        );
        assert_eq!(
            got.output.proprietary, expected.output.proprietary,
            "Expected output.proprietary to match"
        );
        assert_eq!(got.rcv, expected.rcv, "Expected rcv to match");
    }

    fn assert_pczt_matches(got: &Pczt, expected: &PcztPayload) {
        assert_eq!(
            got.envelope.version, PCZT_VERSION_1,
            "Expected envelope version to be PCZT_VERSION_1"
        );
        assert_global_bundle(&got.global, &expected.global);
        assert_transparent_bundle(&got.transparent, &expected.transparent);
        assert_sapling_bundle(&got.sapling, &expected.sapling);
        assert_orchard_bundle(&got.orchard, &expected.orchard);
    }

    #[test]
    fn test_pczt_transparent_to_orchard_parses() {
        let expected_pczt =
            load_json_to_pczt("pczt/test-data/transparent_to_orchard_unsigned.json");
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/transparent_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");

        let pczt = Pczt::parse_and_validate(&payload_bytes, &[0u8; 64]).unwrap();

        assert_pczt_matches(&pczt, &expected_pczt);

        assert_eq!(
            pczt.serialize(),
            payload_bytes,
            "Expected serialized PCZT to match original bytes"
        );
    }

    #[test]
    fn test_pczt_sapling_to_orchard_parses() {
        let expected_pczt = load_json_to_pczt("pczt/test-data/sapling_to_orchard_unsigned.json");
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/sapling_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");

        let pczt = Pczt::parse_and_validate(&payload_bytes, &[0u8; 64]).unwrap();

        assert_pczt_matches(&pczt, &expected_pczt);

        assert_eq!(
            pczt.serialize(),
            payload_bytes,
            "Expected serialized PCZT to match original bytes"
        );
    }

    #[test]
    fn test_pczt_orchard_to_orchard_parses() {
        let expected_pczt = load_json_to_pczt("pczt/test-data/orchard_to_orchard_unsigned.json");
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/orchard_to_orchard_unsigned.pczt"))
                .expect("test data file should be present");

        let pczt = Pczt::parse_and_validate(&payload_bytes, &[0u8; 64]).unwrap();

        assert_pczt_matches(&pczt, &expected_pczt);

        assert_eq!(
            pczt.serialize(),
            payload_bytes,
            "Expected serialized PCZT to match original bytes"
        );
    }

    #[test]
    fn test_pczt_orchard_to_transparent_parses() {
        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/orchard_to_transparent.pczt"))
                .expect("test data file should be present");
        let seed = libcrypt0_sys::hex::decode("38b6a363e88b28138cc71f0145ab429c251baa8cd8fa6d80bcfb39c35076f1766e24dfc01ce0e22e8dfec185ad7a67ce748cd6551ad1b738619b8859808bbf88")
            .expect("should be able to decode seed hex");

        let pczt = Pczt::parse_and_validate(&payload_bytes, &seed).unwrap();

        assert_eq!(
            pczt.serialize(),
            payload_bytes,
            "Expected serialized PCZT to match original bytes"
        );
    }

    #[test]
    fn test_pczt_orchard_to_transparent_signs() {

        use crate::signer::sign_pczt;

        let current_dir = std::env::current_dir().expect("should be able to get current directory");
        let payload_bytes =
            std::fs::read(current_dir.join("pczt/test-data/orchard_to_orchard.pczt"))
                .expect("test data file should be present");

        let seed_hex = "38b6a363e88b28138cc71f0145ab429c251baa8cd8fa6d80bcfb39c35076f1766e24dfc01ce0e22e8dfec185ad7a67ce748cd6551ad1b738619b8859808bbf88";

        let seed: [u8; 64] = libcrypt0_sys::hex::decode(seed_hex)
            .expect("should be able to decode seed hex")
            .try_into()
            .expect("seed should be 64 bytes");

        let mut pczt = Pczt::parse_and_validate(&payload_bytes, &seed).unwrap();

        sign_pczt(&mut pczt, &seed).expect("should be able to sign PCZT");

        // save transaction to file for inspection
        let signed_bytes = pczt.serialize();

        std::fs::write(current_dir.join("pczt/test-data/orchard_to_orchard.hito-signed.pczt"), &signed_bytes)
            .expect("should be able to write signed PCZT to file");

    }


    #[test]
    fn test_pczt_rejects_invalid_postcard_payload() {
        let bytes = Envelope::serialize_with_payload(&[0xff]);

        assert_eq!(Pczt::parse_and_validate(&bytes, &[0u8; 64]), Err(Error::InvalidPcztEncoding));
    }
}
