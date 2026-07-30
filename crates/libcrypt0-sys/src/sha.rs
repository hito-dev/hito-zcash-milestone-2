pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    unsafe {
        crate::ffi::crypt0_sha256(
            data.as_ptr(),
            data.len(),
            out.as_mut_ptr(),
            out.len(),
        );
    }
    out
}

pub fn hash160(data: &[u8]) -> [u8; 20] {
    let hash = sha256(data);
    let mut out = [0u8; 20];
    unsafe {
        crate::ffi::ripemd160(
            hash.as_ptr(),
            hash.len(),
            out.as_mut_ptr(),
        );
    }
    out
}