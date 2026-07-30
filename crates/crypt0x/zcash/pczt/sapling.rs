use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};
use serde_with::serde_as;

use crate::zip32::Zip32Derivation;

const GROTH_PROOF_SIZE: usize = 48 + 96 + 48;

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct SaplingBundle {
    pub spends: Vec<SaplingSpend>,
    pub outputs: Vec<SaplingOutput>,
    pub value_sum: i128,
    pub anchor: [u8; 32],
    pub bsk: Option<[u8; 32]>,
}

#[serde_as]
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct SaplingSpend {
    pub cv: [u8; 32],
    pub nullifier: [u8; 32],
    pub rk: [u8; 32],
    #[serde_as(as = "Option<[_; GROTH_PROOF_SIZE]>")]
    pub zkproof: Option<[u8; GROTH_PROOF_SIZE]>,
    #[serde_as(as = "Option<[_; 64]>")]
    pub spend_auth_sig: Option<[u8; 64]>,
    #[serde_as(as = "Option<[_; 43]>")]
    pub recipient: Option<[u8; 43]>,
    pub value: Option<u64>,
    pub rcm: Option<[u8; 32]>,
    pub rseed: Option<[u8; 32]>,
    pub rcv: Option<[u8; 32]>,
    pub proof_generation_key: Option<([u8; 32], [u8; 32])>,
    pub witness: Option<(u32, [[u8; 32]; 32])>,
    pub alpha: Option<[u8; 32]>,
    pub zip32_derivation: Option<Zip32Derivation>,
    pub dummy_ask: Option<[u8; 32]>,
    pub proprietary: BTreeMap<String, Vec<u8>>,
}

#[serde_as]
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct SaplingOutput {
    pub cv: [u8; 32],
    pub cmu: [u8; 32],
    pub ephemeral_key: [u8; 32],
    pub enc_ciphertext: Vec<u8>,
    pub out_ciphertext: Vec<u8>,
    #[serde_as(as = "Option<[_; GROTH_PROOF_SIZE]>")]
    pub zkproof: Option<[u8; GROTH_PROOF_SIZE]>,
    #[serde_as(as = "Option<[_; 43]>")]
    pub recipient: Option<[u8; 43]>,
    pub value: Option<u64>,
    pub rseed: Option<[u8; 32]>,
    pub rcv: Option<[u8; 32]>,
    pub ock: Option<[u8; 32]>,
    pub zip32_derivation: Option<Zip32Derivation>,
    pub user_address: Option<String>,
    pub proprietary: BTreeMap<String, Vec<u8>>,
}
