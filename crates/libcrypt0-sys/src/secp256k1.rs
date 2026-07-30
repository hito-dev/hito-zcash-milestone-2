use crate::{Crypt0Error, CRYPT0_OK};
use alloc::vec::Vec;
use alloc::vec;

const SECP256K1_PUBLIC_KEY_COMPRESSED_LEN: usize = 33;

pub fn public_key_compressed(
    privkey: &[u8],
) -> Result<[u8; SECP256K1_PUBLIC_KEY_COMPRESSED_LEN], Crypt0Error> {
    let mut pubkey = [0u8; SECP256K1_PUBLIC_KEY_COMPRESSED_LEN];
    let result = unsafe {
        crate::ffi::crypt0_secp256k1_public_key_compressed(
            privkey.as_ptr(),
            privkey.len(),
            pubkey.as_mut_ptr(),
            pubkey.len(),
        )
    };
    if result != CRYPT0_OK {
        return Err(Crypt0Error::CryptoError);
    }
    Ok(pubkey)
}

#[cfg(feature = "simulator")]
pub fn verify_signature_der(
    sig: &[u8],
    hash: &[u8],
    pubkey: &[u8],
) -> bool {
    if sig.len() != 0x46 && sig.len() != 0x47 && sig.len() != 0x48 {
        return false;
    }
    if pubkey.len() != 33 && pubkey.len() != 65 {
        return false;
    }
    unsafe {
        let result = crate::ffi::crypt0_secp256k1_verify_signature_der(
            sig.as_ptr(),
            sig.len(),
            hash.as_ptr(),
            hash.len(),
            pubkey.as_ptr(),
            pubkey.len()
        );
        result == CRYPT0_OK
    }
}

pub fn sign(
    hash: &[u8],
    privkey: &[u8],
    siglen: usize,
) -> Result<Vec<u8>, Crypt0Error> {
    let mut sig = vec![0u8; siglen];
    let siglen_got = unsafe {
        crate::ffi::crypt0_secp256k1_sign(
            hash.as_ptr(),
            hash.len(),
            privkey.as_ptr(),
            privkey.len(),
            sig.as_mut_ptr(),
            siglen,
        )
    };
    if siglen_got != 0x46 && siglen_got != 0x47 && siglen_got != 0x48 {
        return Err(Crypt0Error::CryptoError);
    }
    sig.truncate(siglen_got as usize);
    Ok(sig)
}
