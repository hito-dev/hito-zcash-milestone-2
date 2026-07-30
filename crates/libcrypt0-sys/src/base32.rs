use alloc::{string::String, vec::Vec};
use base32::{Alphabet};

use crate::Crypt0Error;

pub fn encode(data: &[u8], padding: bool) -> String {
    base32::encode(Alphabet::Rfc4648 { padding }, data)
}

pub fn decode(encoded: &str, padding: bool) -> Result<Vec<u8>, Crypt0Error> {
    base32::decode(Alphabet::Rfc4648 { padding }, encoded).ok_or(Crypt0Error::Base32DecodingError)
}