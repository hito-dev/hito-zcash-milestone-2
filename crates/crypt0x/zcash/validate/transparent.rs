use super::verify_seed_fingerprint;
use crate::keys::derivation::TransparentAddressPath;
use crate::keys::transparent::derive_spending_key;
use crate::pczt::TransparentInput;
use crate::validate::Validate;
use crate::Error;
use crate::Result;

impl Validate for TransparentInput {
    fn validate(&self, seed: &[u8], expected_coin_type: u32) -> Result<()> {
        validate_transparent_input(self, seed, expected_coin_type)
    }
}

fn validate_p2pkh_script_pubkey(script_pubkey: &[u8], public_key: &[u8]) -> Result<()> {
    // P2PKH script size:
    // OP_DUP OP_HASH160 PUSH20 <20 bytes> OP_EQUALVERIFY OP_CHECKSIG
    if script_pubkey.len() != 25 {
        return Err(Error::InvalidTransparentBundle);
    }

    if script_pubkey[0] != 0x76 {
        return Err(Error::InvalidTransparentBundle); // OP_DUP
    }

    if script_pubkey[1] != 0xa9 {
        return Err(Error::InvalidTransparentBundle); // OP_HASH160
    }

    if script_pubkey[2] != 0x14 {
        return Err(Error::InvalidTransparentBundle); // push 20 bytes
    }

    if script_pubkey[23] != 0x88 {
        return Err(Error::InvalidTransparentBundle); // OP_EQUALVERIFY
    }

    if script_pubkey[24] != 0xac {
        return Err(Error::InvalidTransparentBundle); // OP_CHECKSIG
    }

    let expected_pubkey_hash = &script_pubkey[3..23];

    let pubkey_hash = libcrypt0_sys::sha::hash160(public_key);

    if pubkey_hash.as_slice() != expected_pubkey_hash {
        return Err(Error::InvalidTransparentBundle);
    }

    Ok(())
}

fn validate_transparent_input(
    input: &TransparentInput,
    seed: &[u8],
    expected_coin_type: u32,
) -> Result<()> {
    if input.bip32_derivation.is_empty() {
        return Err(Error::InvalidTransparentBundle);
    }
    let (expected_pubkey_bytes, zip32_derivation) = match input.bip32_derivation.iter().next() {
        Some(v) => v,
        None => return Err(Error::InvalidTransparentBundle),
    };

    let path = TransparentAddressPath::from_metadata(zip32_derivation, expected_coin_type)?;
    let spending_key = match derive_spending_key(seed, path) {
        Ok(key) => key,
        Err(_) => return Err(Error::InvalidTransparentBundle),
    };

    verify_seed_fingerprint(zip32_derivation, seed)?;

    let derived_pubkey = match spending_key.public_key() {
        Ok(pk) => pk,
        Err(_) => return Err(Error::InvalidTransparentOwnership),
    };

    if &derived_pubkey != expected_pubkey_bytes {
        return Err(Error::InvalidTransparentOwnership);
    }

    validate_p2pkh_script_pubkey(&input.script_pubkey, &derived_pubkey)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PUBLIC_KEY: [u8; 33] = [
        0x02, 0x79, 0xbe, 0x66, 0x7e, 0xf9, 0xdc, 0xbb, 0xac, 0x55, 0xa0, 0x62, 0x95, 0xce, 0x87,
        0x0b, 0x07, 0x02, 0x9b, 0xfc, 0xdb, 0x2d, 0xce, 0x28, 0xd9, 0x59, 0xf2, 0x81, 0x5b, 0x16,
        0xf8, 0x17, 0x98,
    ];

    fn p2pkh_script_pubkey(public_key: &[u8]) -> [u8; 25] {
        let pubkey_hash = libcrypt0_sys::sha::hash160(public_key);
        let mut script_pubkey = [0u8; 25];

        script_pubkey[0] = 0x76; // OP_DUP
        script_pubkey[1] = 0xa9; // OP_HASH160
        script_pubkey[2] = 0x14; // PUSH20
        script_pubkey[3..23].copy_from_slice(pubkey_hash.as_slice());
        script_pubkey[23] = 0x88; // OP_EQUALVERIFY
        script_pubkey[24] = 0xac; // OP_CHECKSIG

        script_pubkey
    }

    #[test]
    fn accepts_valid_p2pkh_script_pubkey() {
        let script_pubkey = p2pkh_script_pubkey(&PUBLIC_KEY);

        assert!(validate_p2pkh_script_pubkey(&script_pubkey, &PUBLIC_KEY).is_ok());
    }

    #[test]
    fn rejects_script_with_invalid_length() {
        let script_pubkey = p2pkh_script_pubkey(&PUBLIC_KEY);

        for invalid_script in [
            &script_pubkey[..24],
            &[script_pubkey.as_slice(), &[0x00]].concat(),
        ] {
            assert!(matches!(
                validate_p2pkh_script_pubkey(invalid_script, &PUBLIC_KEY),
                Err(Error::InvalidTransparentBundle)
            ));
        }
    }

    #[test]
    fn rejects_invalid_p2pkh_opcodes() {
        let valid_script = p2pkh_script_pubkey(&PUBLIC_KEY);

        for (position, replacement) in [
            (0, 0x00),  // OP_DUP
            (1, 0x00),  // OP_HASH160
            (2, 0x15),  // Incorrect push size
            (23, 0x00), // OP_EQUALVERIFY
            (24, 0x00), // OP_CHECKSIG
        ] {
            let mut script_pubkey = valid_script;
            script_pubkey[position] = replacement;

            assert!(
                matches!(
                    validate_p2pkh_script_pubkey(&script_pubkey, &PUBLIC_KEY),
                    Err(Error::InvalidTransparentBundle)
                ),
                "script with invalid byte at position {position} was accepted"
            );
        }
    }

    #[test]
    fn rejects_script_with_wrong_pubkey_hash() {
        let mut script_pubkey = p2pkh_script_pubkey(&PUBLIC_KEY);
        script_pubkey[3] ^= 0x01;

        assert!(matches!(
            validate_p2pkh_script_pubkey(&script_pubkey, &PUBLIC_KEY),
            Err(Error::InvalidTransparentBundle)
        ));
    }

    #[test]
    fn rejects_script_for_different_public_key() {
        let script_pubkey = p2pkh_script_pubkey(&PUBLIC_KEY);

        let mut different_public_key = PUBLIC_KEY;
        different_public_key[32] ^= 0x01;

        assert!(matches!(
            validate_p2pkh_script_pubkey(&script_pubkey, &different_public_key),
            Err(Error::InvalidTransparentBundle)
        ));
    }
}
