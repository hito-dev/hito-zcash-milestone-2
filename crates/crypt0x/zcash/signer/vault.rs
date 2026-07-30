use crate::keys::derivation::SeedFingerprint;
use crate::{Error, Result};
use zeroize::Zeroize;

const SEED_SIZE_BYTES: usize = 64;
const PRIV_KEY_SIZE_BYTES: usize = 32;

#[allow(dead_code)]
pub struct VaultDummy {
    seed: [u8; SEED_SIZE_BYTES],
}

impl Drop for VaultDummy {
    fn drop(&mut self) {
        self.seed.zeroize();
    }
}

#[allow(dead_code)]
impl VaultDummy {
    pub fn new(seed: [u8; SEED_SIZE_BYTES]) -> Self {
        Self {
            seed,
        }
    }
    pub fn seed(&self) -> [u8; SEED_SIZE_BYTES] {
        self.seed
    }

    pub fn derive_private_key(&self, derivation: &[u32]) -> Result<[u8; PRIV_KEY_SIZE_BYTES]> {
        let mut sk = [0u8; PRIV_KEY_SIZE_BYTES];
        let mut secret = libcrypt0_sys::bip32::seed_to_secret(&self.seed)
            .map_err(|_| Error::FailedDerivation)?;

        for index in &derivation[0..] {
            if libcrypt0_sys::bip32::derive_secret_index(&mut secret, *index).is_err() {
                secret.zeroize();
                return Err(Error::FailedDerivation);
            }
        }
        sk.copy_from_slice(&secret[..PRIV_KEY_SIZE_BYTES]);
        secret.zeroize();
        Ok(sk)
    }

    pub fn get_seed_fingerprint(&self) -> [u8; 32] {
        SeedFingerprint::from_seed(&self.seed)
            .expect("64-byte seed has a valid fingerprint length")
            .to_bytes()
    }

    fn zero_zoo_seed() -> [u8; SEED_SIZE_BYTES] {
        [0u8; SEED_SIZE_BYTES]
    }
}
