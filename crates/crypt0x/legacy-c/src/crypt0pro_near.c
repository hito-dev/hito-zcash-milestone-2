#include "crypt0pro_near.h"
#include "crypt0pro_near_borsh.h"

#include "crypt0.h"
#include "crypt0_bip32.h"
#include "crypt0_ed25519.h"
#include "crypt0_sha.h"

#include <string.h>
#include <stdlib.h>

#include "crypt0_log.h"

#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-variable"
LOG_MODULE_REGISTER(crypt0pro_near, LOG_LEVEL_DBG);
#pragma GCC diagnostic pop

void crypt0_near_transaction_destroy(near_transaction_t * tx) {
  if (tx->classic_actions.actions != NULL) 
  {
    for(int i = 0; i < tx->classic_actions.actions_count; i++) 
    {
      if (tx->classic_actions.actions[i].type == NEAR_DEPLOY_CONTRACT){
        free(tx->classic_actions.actions[i].deploy_contract.contract_code);
      }
      if (tx->classic_actions.actions[i].type == NEAR_FUNCTION_CALL){
        free(tx->classic_actions.actions[i].function_call.args);
      }
      if (tx->classic_actions.actions[i].type == NEAR_ADD_KEY){
        free(tx->classic_actions.actions[i].add_key.key_permission.function_call.method_names);
      }
    }
    free(tx->classic_actions.actions);
    tx->classic_actions.actions = NULL;
  }
  if (tx->delegate_actions.actions != NULL) 
  {
    for(int i = 0; i < tx->delegate_actions.actions_count; i++) 
    {
      if (tx->delegate_actions.actions[i].type == NEAR_DEPLOY_CONTRACT){
        free(tx->delegate_actions.actions[i].deploy_contract.contract_code);
      }
      if (tx->delegate_actions.actions[i].type == NEAR_FUNCTION_CALL){
        free(tx->delegate_actions.actions[i].function_call.args);
      }
      if (tx->delegate_actions.actions[i].type == NEAR_ADD_KEY){
        free(tx->delegate_actions.actions[i].add_key.key_permission.function_call.method_names);
      }
    }
    free(tx->delegate_actions.actions);
    tx->delegate_actions.actions = NULL;
  }
  free(tx);
};

near_transaction_t * crypt0_near_tx_decode(const uint8_t * buf, int buflen) 
{
  const uint8_t * cur = buf;
  const uint8_t * end = buf + buflen;

  int ret;

  near_transaction_t * tx = malloc(sizeof(near_transaction_t));
  if (tx == NULL) {
    LOG_ERR("memory allocation error");
    return NULL;
  }

  tx->classic_actions.actions = NULL;
  tx->delegate_actions.actions = NULL;

  ret = borsh_decode_string(cur, end - cur, &tx->signer_id);
  if (ret == -1) {
    LOG_ERR("error decoding signer");
    free(tx);
    return NULL;
  }
  cur += ret;

  ret = borsh_decode_pubkey(cur, end - cur, &tx->pubkey);
  if (ret == -1) {
    LOG_ERR("error decoding pubkey");
    free(tx);
    return NULL;
  }
  cur += ret;

  ret = borsh_decode_uint64(cur, end - cur, &tx->nonce);
  if (ret == -1) {
    LOG_ERR("error decoding nonce");
    free(tx);
    return NULL;
  }
  cur += ret;

  ret = borsh_decode_string(cur, end - cur, &tx->receiver_id);
  if (ret == -1) {
    LOG_ERR("error decoding receiver");
    free(tx);
    return NULL;
  }
  cur += ret;

  if (end - cur < 32) {
    LOG_ERR("error decoding blockhash");
    free(tx);
    return NULL;
  }
  memcpy(tx->blockhash, cur, 32);
  cur += 32 /* blockhash size */;

  ret = borsh_decode_actions(cur, end - cur, &tx->classic_actions , tx);
  if (ret == -1) {
    LOG_ERR("error decoding actions");
    free(tx);
    return NULL;
  }
  cur += ret;

  /*if (cur != end) {
    free(tx);
    LOG_DBG("tx_create did not reach end. memory left = %ld", end - cur);
    return NULL;
  }
  */
  return tx;
}

near_transaction_t * crypt0_near_tx_decode_hex(const char * hex, 
                                                             int hexlen) 
{
  uint8_t * bin = malloc(sizeof(uint8_t)*(hexlen / 2));
  if (bin == NULL) {
    LOG_DBG("Error allocating memory");
    return NULL;
  }
  crypt0_hex2bin(hex, hexlen, bin, hexlen / 2);

  near_transaction_t * tx = crypt0_near_tx_decode(bin, hexlen / 2);
  free(bin);

  return tx;
}

bool crypt0_near_pubkey_from_private(const uint8_t * priv, uint8_t * pub) 
{
  return crypt0_ed25519_public_key(priv, 32, pub, 32) == 0;
}

// convert private key to near address base58, address should be 64 bytes 
bool crypt0_near_addr_from_private(const uint8_t * priv, char * addr) 
{
  uint8_t pub[32];
  if (!crypt0_near_pubkey_from_private(priv, pub)) {
    LOG_ERR("crypt0_near_pubkey_from_private failed");
    return false;
  }

  memset(addr, 0x00, 64);
  if (crypt0_base58_encode(pub, 32, addr, 64) < 0) {
    LOG_ERR("crypt0_base58_encode failed");
    return false;
  }

  uint8_t addr2[65];
  addr2[64] = 0;
  crypt0_bin2hex(pub, 32, (char *)addr2, 65);

  LOG_DBG("addr2: %s", addr2);

  return true;
}

// convert seed to near address base58, address should be 64 bytes 
bool crypt0_near_addr_from_seed(const uint8_t * seed, char * addr) 
{
  uint8_t priv[32];

  if (!crypt0_near_priv_from_seed(seed, priv)) {
    LOG_ERR("crypt0_near_priv_from_seed failed");
    return false;
  }

  return crypt0_near_addr_from_private(priv, addr);
}

// convert seed 64 bytes to secret 64 bytes
bool crypt0_near_seed_to_secret(const uint8_t * seed, uint8_t * secret) 
{
  crypt0_bip32_seed_to_secret_custom(seed, secret, "ed25519 seed");
  return true;
}

// derive seed to private key near m/44'/397'/0'
bool crypt0_near_priv_from_seed(const uint8_t * seed, uint8_t * priv) 
{
  uint8_t secret[64];
  crypt0_near_seed_to_secret(seed, secret);

	crypt0_bip32_derive_secret_index_near(secret, 44 + 0x80000000);
	crypt0_bip32_derive_secret_index_near(secret, 397 + 0x80000000);
	crypt0_bip32_derive_secret_index_near(secret, 0 + 0x80000000);

  memcpy(priv, secret, 32);
  return true;
}

bool crypt0_near_tx_hex_sign(const char * tx_hex, const uint8_t * priv, uint8_t * sig) 
{
  // obtain tx bytes
  uint8_t tx_bytes[strlen(tx_hex) / 2 + 1];
  crypt0_hex2bin(tx_hex, strlen(tx_hex), tx_bytes, strlen(tx_hex) / 2 + 1);

  // obtain public key
  near_transaction_t * tx = 
    crypt0_near_tx_decode_hex(tx_hex, strlen(tx_hex));
  const uint8_t * pubkey = tx->pubkey.data;
  
  // obtain tx hash
  uint8_t tx_unsigned_hash[32];
  memset(tx_unsigned_hash, 0x00, 32);
  if (!crypt0_sha256(tx_bytes, strlen(tx_hex) / 2, tx_unsigned_hash, 32)) {
    return false;
  }

  LOG_HEXDUMP_DBG(tx_unsigned_hash, 32, "tx_hash");

  return crypt0_ed25519_sign(tx_unsigned_hash, 32, priv, 32, pubkey, 32, sig, 64) == 0;
}

