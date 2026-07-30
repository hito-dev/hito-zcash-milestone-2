use rand_core::{CryptoRng, RngCore};

#[cfg(feature = "zephyr")]
pub fn get_random_u32() -> u32 {
  unsafe { crate::ffi::hito_sys_rand32_get() }
}

#[cfg(feature = "simulator")]
pub fn get_random_u32() -> u32 {
  rand::random::<u32>()
}

pub struct Libcrypt0Rng;

impl RngCore for Libcrypt0Rng {
    fn next_u32(&mut self) -> u32 {
        let mut bytes = [0u8; 4];
        self.fill_bytes(&mut bytes);
        u32::from_le_bytes(bytes)
    }

    fn next_u64(&mut self) -> u64 {
        let mut bytes = [0u8; 8];
        self.fill_bytes(&mut bytes);
        u64::from_le_bytes(bytes)
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        self.try_fill_bytes(dest)
            .expect("crypt0_rng failed");
    }

    fn try_fill_bytes(
        &mut self,
        dest: &mut [u8],
    ) -> core::result::Result<(), rand_core::Error> {
        let ok = unsafe {
            crate::ffi::crypt0_rng(
                dest.as_mut_ptr(),
                dest.len(),
            )
        };

        if ok {
            Ok(())
        } else {
            Err(rand_core::Error::from(
                core::num::NonZeroU32::new(1).unwrap()
            ))
        }
    }
}

impl CryptoRng for Libcrypt0Rng {}