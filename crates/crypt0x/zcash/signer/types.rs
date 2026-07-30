use alloc::vec::Vec;

pub struct ZCashTransactionSigner;

pub struct TransparentInputSignature {
    pub input_index: usize,
    pub public_key: [u8; 33],
    pub signature_der: Vec<u8>,
    pub sighash_type: u8,
}

pub struct SaplingSpendSignature {
    pub spend_index: usize,
    pub signature: [u8; 64],
}

#[derive(Debug)]
pub struct OrchardActionSignature {
    pub action_index: usize,
    pub signature: [u8; 64],
}
