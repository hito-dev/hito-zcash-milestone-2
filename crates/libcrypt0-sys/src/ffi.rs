use core::ffi::{c_int};

#[repr(C)]
pub struct Secp256k1EcdsaSignature {
    pub data: [u8; 64],
}

pub const CRYPT0_BIP39_MNEMONIC_ENGLISH_MAXWORDS: usize = 2048;

extern "C" {
  // pub fn crypt0_bech32_encode(data: *const u8, datalen: c_int, buf: *mut c_char, buflen: c_int) -> c_int;
  // pub fn crypt0_bip39_entropy_to_seed_en(
  //   entropy: *const u8,
  //   entropy_len: u16,
  //   seed: *mut u8,
  //   seed_len: u16
  // ) -> c_int;
  // pub fn crypt0_crc16_ccitt(data: *const u8, len: usize) -> u16;
  // pub fn crypt0_base58_encode(
  //   data: *const u8,
  //   datalen: c_int,
  //   buf: *mut u8,
  //   buflen: c_int
  // ) -> c_int;
  pub fn crypt0_base58_checksum_hash_with_prefix(
    data: *const u8,
    datalen: c_int,
    prefix: *const u8,
    prefixlen: c_int,
    buf: *mut u8,
    buflen: c_int
  ) -> c_int;
  pub fn ripemd160(
    msg: *const u8,
    msg_len: usize,
    hash: *mut u8
  );
  pub fn crypt0_secp256k1_public_key_compressed(
    privkey: *const u8,
    privlen: usize,
    pubkey: *mut u8,
    publen: usize
  ) -> c_int;
  pub fn crypt0_bip32_derive_secret_index(
    secret: *mut u8,
    index: u32,
  ) -> i32;
  pub fn crypt0_bip32_seed_to_secret(
    seed: *const u8,
    secret: *mut u8
  ) -> i32;
  pub fn crypt0_secp256k1_public_key(
    privkey: *const u8,
    privlen: usize,
    pubkey: *mut u8,
    publen: usize
  ) -> i32;
  pub fn crypt0_secp256k1_sign(
    hash: *const u8,
    hashlen: usize,
    privkey: *const u8,
    privlen: usize,
    sig: *mut u8,
    siglen: usize
  ) -> i32;
  #[cfg(feature = "simulator")]
  pub fn crypt0_secp256k1_verify_signature_der(
    sig: *const u8,
    siglen: usize,
    hash: *const u8,
    hashlen: usize,
    pubkey: *const u8,
    pubkeylen: usize,
  ) -> i32;
  // pub fn crypt0_sha3_keccak(
  //   data: *const u8,
  //   data_len: usize,
  //   out: *mut u8,
  //   outlen: usize
  // ) -> c_int;
  // pub fn crypt0_pbkdf2_hmac_sha256(
  //   steps: u32,
  //   salt: *const u8,
  //   salt_len: u32,
  //   pass: *const u8,
  //   pass_len: c_int,
  //   key: *mut u8,
  //   key_len: u32
  // ) -> c_int;
  pub fn crypt0_rng(data: *mut u8, datalen: usize) -> bool;
  // pub fn crypt0_decrypt_aes_ccm(
  //   encrypted: *const u8,
  //   encrypted_len: usize,
  //   key: *const u8,
  //   key_len: usize,
  //   nonce: *const u8,
  //   nonce_len: usize,
  //   auth_data: *const u8,
  //   auth_data_len: usize,
  //   tag: *const u8,
  //   tag_len: usize,
  //   decrypted: *mut u8
  // ) -> c_int;
  // pub fn crypt0_ed25519_public_key(
  //   privkey: *const u8,
  //   privlen: usize,
  //   pubkey: *mut u8,
  //   publen: usize
  // ) -> c_int;
  // pub fn crypt0_hmac_sha512(
  //   key: *const u8,
  //   key_len: u16,
  //   msg: *const u8,
  //   msg_len: u16,
  //   digest: *mut u8
  // ) -> c_int;
  // pub fn crypt0_bip39_entropy_to_mnemonic_en(
  //   entropy: *const u8,
  //   entropy_len: u8,
  //   mnemonic: *mut u8,
  //   mnemonic_len: usize
  // ) -> c_int;
  pub fn crypt0_sha256(
    data: *const u8,
    data_len: usize,
    out: *mut u8,
    outlen: usize
  ) -> bool;
  // pub fn crypt0_ed25519_sign(
  //   message: *const u8,
  //   messagelen: usize,
  //   privkey: *const u8,
  //   privlen: usize,
  //   pubkey: *const u8,
  //   publen: usize,
  //   sig: *mut u8,
  //   siglen: usize
  // ) -> c_int;
  #[cfg(feature = "zephyr")]
  pub fn hito_sys_rand32_get() -> u32;
  // pub fn crypt0_bip39_mnemonic_to_entropy(
  //   mnemonic: *const u16,
  //   mnemonic_len: u16,
  //   entropy: *mut u8,
  //   entropy_len: u16
  // ) -> bool;
  // pub static crypt0_bip39_english: [*const c_char; CRYPT0_BIP39_MNEMONIC_ENGLISH_MAXWORDS];
}
