use core::ffi::c_int;

use alloc::string::String;
use alloc::vec::Vec;
use crate::Crypt0Error;
use crate::ffi::crypt0_base58_checksum_hash_with_prefix;

const MAX_BASE58_LEN: usize = 8192;

pub fn checksum_hash_with_prefix(
    hash: &[u8],
    prefix: &[u8],
) -> Result<String, Crypt0Error> {
    if hash.len() != 20 && hash.len() != 32 {
        return Err(Crypt0Error::Base58EncodingError);
    }

    if prefix.is_empty() || prefix.len() > 2 {
        return Err(Crypt0Error::Base58EncodingError);
    }

    let mut out = [0 as u8; MAX_BASE58_LEN];

    let written = unsafe {
        crypt0_base58_checksum_hash_with_prefix(
            hash.as_ptr(),
            hash.len() as c_int,
            prefix.as_ptr(),
            prefix.len() as c_int,
            out.as_mut_ptr(),
            out.len() as c_int,
        )
    };

    if written <= 0 {
        return Err(Crypt0Error::Base58EncodingError);
    }

    c_buf_to_string(&out, written as usize)
}

fn c_buf_to_string(
    buf: &[u8],
    written: usize,
) -> Result<String, Crypt0Error> {
    let len = written.min(buf.len());

    let bytes: Vec<u8> = buf[..len]
        .iter()
        .copied()
        .map(|b| b as u8)
        .take_while(|b| *b != 0)
        .collect();

    String::from_utf8(bytes).map_err(|_| Crypt0Error::Base58EncodingError)
}