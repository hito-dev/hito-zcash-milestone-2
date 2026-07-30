use crate::keys::derivation::SeedFingerprint;
use crate::{Error, Result};

pub trait KeySource {
    fn seed_fingerprint(&self) -> Result<SeedFingerprint>;
}

pub struct BorrowedSeed<'a> {
    seed: &'a [u8],
}

impl<'a> BorrowedSeed<'a> {
    pub fn new(seed: &'a [u8]) -> Result<Self> {
        if seed.len() != 64 {
            return Err(Error::InvalidSeedLength);
        }
        Ok(Self { seed })
    }

    pub(crate) const fn expose_secret(&self) -> &'a [u8] {
        self.seed
    }
}

impl KeySource for BorrowedSeed<'_> {
    fn seed_fingerprint(&self) -> Result<SeedFingerprint> {
        SeedFingerprint::from_seed(self.seed)
    }
}
