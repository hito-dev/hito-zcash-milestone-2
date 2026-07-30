//! Zcash transaction parsing and signing support.

#![no_std]

extern crate alloc;

pub mod classify;
pub mod encoding;
pub mod error;
pub mod keys;
pub mod pczt;
pub mod primitives;
pub mod signer;
pub mod spec;
pub mod validate;
pub mod zip32;

pub use error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZcashNetwork {
    Mainnet,
    Testnet,
}

pub mod zcash {
    pub use crate::{
        encoding, error, keys, pczt, primitives, signer, spec, zip32, Error, Result,
    };
}
