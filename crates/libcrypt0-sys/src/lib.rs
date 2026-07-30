// For now this is a dummy for running tests using `cargo test` in this crate
#![no_std]
#[allow(dead_code)]
mod ffi;
extern crate alloc;
pub(crate) const CRYPT0_OK: i32 = 0;
#[derive(Clone, Debug, Copy, Eq, PartialEq)]
pub enum Crypt0Error {
    InvalidSeed,
    DerivationError,
    AddressEncodeError,
    CryptoError,
    Base64DecodingError,
    Base64EncodingError,
    Base58EncodingError,
    Base58DecodingError,
    Base32DecodingError,
    Base32EncodingError,
}

impl core::fmt::Display for Crypt0Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Crypt0Error::InvalidSeed => f.write_str("Invalid Seed"),
            Crypt0Error::DerivationError => f.write_str("Derivation Error"),
            Crypt0Error::AddressEncodeError => f.write_str("Address Encode Error"),
            Crypt0Error::CryptoError => f.write_str("Crypto Error"),
            Crypt0Error::Base64DecodingError => f.write_str("Base64 Decoding Error"),
            Crypt0Error::Base64EncodingError => f.write_str("Base64 Encoding Error"),
            Crypt0Error::Base58EncodingError => f.write_str("Base58 Encoding Error"),
            Crypt0Error::Base58DecodingError => f.write_str("Base58 Decoding Error"),
            Crypt0Error::Base32DecodingError => f.write_str("Base32 Decoding Error"),
            Crypt0Error::Base32EncodingError => f.write_str("Base32 Encoding Error"),
        }
    }
}


pub mod bip32;
pub mod hex;
pub mod secp256k1;
pub mod sha;
pub mod blake2b;
pub mod base64;
pub mod rng;
pub mod base58;
pub mod blake2s;
pub mod base32;