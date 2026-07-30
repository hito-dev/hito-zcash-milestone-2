#include <string.h>

#include "crypt0.h"
#include "crypt0_bip39.h"
#include "crypt0_bip32.h"

#include "crypt0pro_near_borsh.h"
#include "crypt0pro_near.h"
#include "crypt0_ed25519.h"
#include "crypt0_sha.h"

#include <crypt0_log.h>
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-variable"
LOG_MODULE_REGISTER(test_near_sign, LOG_LEVEL_DBG);
#pragma GCC diagnostic pop
const char * test_seed_text = "zero zero zero zero zero zero zero zero zero zero zero zoo";


int create_near_priv_key(const uint8_t * m_seed, uint8_t * priv) {
  return crypt0_near_priv_from_seed(m_seed, priv) == true ? 0 : -1;
}

bool test_near_pubkey_matches_expected() {
  const char * expected_pubkey_hex = "ff518fa592dcdbde20989131bc5f38f4e4ebd81608d3def888419a9a3f47400b";
  const char * expected_privkey_hex = "cd777c62fe326effac8a7e917f8b89624be7182b8a58ce35348ef5475d384e4a";
  uint8_t expected_pubkey[32];
  crypt0_hex2bin(expected_pubkey_hex, strlen(expected_pubkey_hex), expected_pubkey, 32);
  uint8_t expected_privkey[32];
  crypt0_hex2bin(expected_privkey_hex, strlen(expected_privkey_hex), expected_privkey, 32);

  uint8_t test_seed[64];
  bzero(test_seed, 64);
  int res = crypt0_bip39_mnemonic_to_seed((const uint8_t *)test_seed_text, strlen(test_seed_text), test_seed, 64);
  if (res != CRYPT0_OK) {
    LOG_ERR("crypt0_bip39_mnemonic_to_seed failed: %d", res);
    return false;
  }

  LOG_HEXDUMP_DBG(test_seed, 64, "test_seed");

  uint8_t priv[32];
  if (create_near_priv_key(test_seed, priv) != 0) {
    LOG_ERR("Failed to create private key");
    return false;
  }

  // if (memcmp(priv, expected_privkey, 32) != 0) {
  //   char priv_hex[65];
  //   crypt0_bin2hex(priv, 32, priv_hex, 65);
  //   LOG_ERR("wrong private key:\n\texpected: [%s]\n\tgot: [%s]", expected_privkey_hex, priv_hex);
  //   return false;
  // }
  uint8_t pub[32];
  if (crypt0_ed25519_public_key(priv, 32, pub, 32) != CRYPT0_OK) {
    LOG_ERR("Failed to generate public key");
    return false;
  }

  if (memcmp(pub, expected_pubkey, 32) != 0) {
    char pub_hex[65];
    crypt0_bin2hex(pub, 32, pub_hex, 65);
    LOG_ERR("wrong public key:\n\texpected: [%s]\n\tgot: [%s]", expected_pubkey_hex, pub_hex);
    return false;
  }
  return true;
}

bool test_near_sign_create_account() {
  //const char * near_tx_hex = "400000006537653337316633633831353266613035356536626661643037653233656537386635383466616266393835393663666164333061316333313761393837346600e7e371f3c8152fa055e6bfad07e23ee78f584fabf98596cfad30a1c317a9874f05a768a29e900000100000006869746f746573742e746573746e65742a094849434e1117af66aec954e58d9483bee3e44863bafc0b45618b4510115a0100000003000000a1edccce1bc2d3000000000000";
  const char * near_tx_hex = "400000006537653337316633633831353266613035356536626661643037653233656537386635383466616266393835393663666164333061316333313761393837346600e7e371f3c8152fa055e6bfad07e23ee78f584fabf98596cfad30a1c317a9874f1fa768a29e900000100000006869746f746573742e746573746e6574fe355b4a87d078ee18a26fbc1f8cedec4e9d011fbccd897e9284f46da5be0e370100000000";
  const int txhex_len = strlen(near_tx_hex);
  uint8_t near_tx_bytes[36000];
  int data_len = strlen(near_tx_hex) / 2;
  crypt0_hex2bin(near_tx_hex, strlen(near_tx_hex), near_tx_bytes, data_len);

  uint8_t test_seed[64];
  bzero(test_seed, 64);

  int res = crypt0_bip39_mnemonic_to_seed((const uint8_t *)test_seed_text, strlen(test_seed_text), test_seed, 64);
  if (res != CRYPT0_OK) {
    LOG_ERR("crypt0_bip39_mnemonic_to_seed failed: %d", res);
    return false;
  }

  LOG_HEXDUMP_DBG(test_seed, 64, "test_seed");

  near_transaction_t * near_tx;
  near_tx = crypt0_near_tx_decode_hex(near_tx_hex, strlen(near_tx_hex));

  if (near_tx == NULL) {
    LOG_ERR("Failed to decode NEAR transaction");
    return false;
  } else if (near_tx->classic_actions.actions_count == 0) {
    LOG_ERR("NEAR transaction has no actions");
    return false;
  }

  // get transaction hash
  uint8_t tx_hash[32];
  uint8_t * bin = malloc(txhex_len / 2);
  crypt0_hex2bin(near_tx_hex, txhex_len, bin, txhex_len / 2);
  crypt0_sha256(bin, txhex_len / 2, tx_hash, 32);
  LOG_HEXDUMP_DBG(tx_hash, 32, "tx_hash");
  free(bin);

  // Sign 
  uint8_t priv[32];
  if (create_near_priv_key(test_seed, priv) != 0) {
    LOG_ERR("Failed to create private key");
    return false;
  }
  uint8_t pub[32];
  uint8_t sig[64];
  LOG_HEXDUMP_DBG(priv, 32, "priv");
  if (crypt0_ed25519_public_key(priv, 32, pub, 32) != CRYPT0_OK) {
    LOG_ERR("Failed to generate public key");
    return false;
  }
  LOG_HEXDUMP_DBG(pub, 32, "pub");
  if (crypt0_ed25519_sign(tx_hash, 32, priv, 32, pub, 32, sig, 64) != CRYPT0_OK) {
    LOG_ERR("Failed to sign transaction");
    return false;
  }
  LOG_HEXDUMP_DBG(sig, 64, "sig");
  return true;
}

int main() {
  // if (!test_psbt_parse())
  //   return 1;
  // if (!test_psbt_sign())
  //   return 1;
  // if (!test_psbt_serialize())
  //   return 1;
  // if (!test_psbt_sign_and_serialize())
  //   return 1;
  // if (!test_psbt_deserialize_new())
  //   return 1;
  // if (!test_near_pubkey_matches_expected())
  //   return 1;
  if (!test_near_sign_create_account())
    return 1;
  return 0;
}