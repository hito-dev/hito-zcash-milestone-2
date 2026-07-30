extern crate alloc;

use alloc::vec::Vec;

use crypt0x::zcash::{
    pczt::Pczt,
    signer::sign_pczt,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SigningReport {
    pub transparent_signatures: usize,
    pub sapling_signatures: usize,
    pub orchard_signatures: usize,
}

impl SigningReport {
    pub fn total_signatures(&self) -> usize {
        self.transparent_signatures + self.sapling_signatures + self.orchard_signatures
    }
}

pub fn sign_pczt_payload(payload: &[u8], seed: &[u8; 64]) -> Result<(Vec<u8>, SigningReport), crypt0x::zcash::Error> {
    let mut pczt = Pczt::parse_and_validate(payload, seed)?;

    sign_pczt(&mut pczt, seed)?;

    let report = count_signatures(&pczt);
    let signed_bytes = pczt.serialize();

    Ok((signed_bytes, report))
}

pub fn count_signatures(pczt: &Pczt) -> SigningReport {
    let transparent_signatures = pczt
        .transparent
        .inputs
        .iter()
        .filter(|input| !input.partial_signatures.is_empty())
        .count();

    let sapling_signatures = pczt
        .sapling
        .spends
        .iter()
        .filter(|spend| spend.spend_auth_sig.is_some())
        .count();

    let orchard_signatures = pczt
        .orchard
        .actions
        .iter()
        .filter(|action| action.spend.spend_auth_sig.is_some())
        .count();

    SigningReport {
        transparent_signatures,
        sapling_signatures,
        orchard_signatures,
    }
}