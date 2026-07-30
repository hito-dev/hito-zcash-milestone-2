pub mod sapling;
use crate::{Error, Result};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

const HARDENED: u32 = 1 << 31;

#[derive(Debug, Clone)]
pub enum ChildIndex {
    NonHardened(u32),
    Hardened(u32),
}

impl ChildIndex {
    pub fn hardened(index: u32) -> Result<Self> {
        if index >= (1 << 31) {
            return Err(Error::InvalidChildIndex(index));
        }

        Ok(ChildIndex::Hardened(index))
    }

    pub fn non_hardened(index: u32) -> Result<Self> {
        if index >= (1 << 31) {
            return Err(Error::InvalidChildIndex(index));
        }

        Ok(ChildIndex::NonHardened(index))
    }

    pub fn from_index(index: u32) -> Result<Self> {
        if index >= (1 << 31) {
            Self::hardened(index - (1 << 31))
            //Ok(ChildIndex::Hardened(index - (1 << 31)))
        } else {
            Self::non_hardened(index)
            //Ok(ChildIndex::NonHardened(index))
        }
    }

    pub fn is_hardened(&self) -> bool {
        matches!(self, ChildIndex::Hardened(_))
    }

    pub fn raw_index(&self) -> u32 {
        match self {
            Self::NonHardened(i) => *i,
            Self::Hardened(i) => *i | HARDENED,
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Zip32Derivation {
    pub seed_fingerprint: [u8; 32],
    pub derivation_path: Vec<u32>,
}

impl Zip32Derivation {
    pub fn to_derivation_path(&self) -> Vec<u32> {
        self.derivation_path.clone()
    }
}

pub fn hardened(index: u32) -> u32 {
    index | HARDENED
}

pub fn unharden(index: u32) -> Result<u32> {
    if index & HARDENED == 0 {
        return Err(Error::InvalidDerivationPath);
    }
    Ok(index ^ HARDENED)
}

pub fn parse_zip32_path(derivation: &Zip32Derivation) -> Result<Vec<ChildIndex>> {
    derivation
        .derivation_path
        .iter()
        .map(|index| ChildIndex::from_index(*index))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn child_index_constructors_report_the_invalid_index() {
        let invalid_index = 1 << 31;

        assert!(matches!(
            ChildIndex::hardened(invalid_index),
            Err(Error::InvalidChildIndex(index)) if index == invalid_index
        ));
        assert!(matches!(
            ChildIndex::non_hardened(invalid_index),
            Err(Error::InvalidChildIndex(index)) if index == invalid_index
        ));
    }
}
