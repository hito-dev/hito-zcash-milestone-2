use alloc::vec::Vec;

use alloc::collections::BTreeMap;
use alloc::string::String;
use serde::{Deserialize, Serialize};
use serde_with::serde_as;

use crate::zip32::Zip32Derivation;

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrchardBundle {
    pub actions: Vec<OrchardAction>,
    pub flags: u8,
    pub value_sum: (u64, bool),
    pub anchor: [u8; 32],
    pub zkproof: Option<Vec<u8>>,
    pub bsk: Option<[u8; 32]>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrchardAction {
    pub cv_net: [u8; 32],
    pub spend: OrchardSpend,
    pub output: OrchardOutput,
    pub rcv: Option<[u8; 32]>,
}

#[serde_as]
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrchardSpend {
    pub nullifier: [u8; 32],
    pub rk: [u8; 32],
    #[serde_as(as = "Option<[_; 64]>")]
    pub spend_auth_sig: Option<[u8; 64]>,
    #[serde_as(as = "Option<[_; 43]>")]
    pub recipient: Option<[u8; 43]>,
    pub value: Option<u64>,
    pub rho: Option<[u8; 32]>,
    pub rseed: Option<[u8; 32]>,
    #[serde_as(as = "Option<[_; 96]>")]
    pub fvk: Option<[u8; 96]>,
    pub witness: Option<(u32, [[u8; 32]; 32])>,
    pub alpha: Option<[u8; 32]>,
    pub zip32_derivation: Option<Zip32Derivation>,
    pub dummy_sk: Option<[u8; 32]>,
    pub proprietary: BTreeMap<String, Vec<u8>>,
}

#[serde_as]
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrchardOutput {
    pub cmx: [u8; 32],
    pub ephemeral_key: [u8; 32],
    pub enc_ciphertext: Vec<u8>,
    pub out_ciphertext: Vec<u8>,
    #[serde_as(as = "Option<[_; 43]>")]
    pub recipient: Option<[u8; 43]>,
    pub value: Option<u64>,
    pub rseed: Option<[u8; 32]>,
    pub ock: Option<[u8; 32]>,
    pub zip32_derivation: Option<Zip32Derivation>,
    pub user_address: Option<String>,
    pub proprietary: BTreeMap<String, Vec<u8>>,
}
