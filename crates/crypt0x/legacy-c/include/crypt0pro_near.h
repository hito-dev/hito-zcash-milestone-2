#ifndef __crypt0_near_h_included__
#define __crypt0_near_h_included__
#ifdef __cplusplus
extern "C" {
#endif

#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>
#include <crypt0.h>

typedef enum {
  NEAR_CREATE_ACCOUNT  = 0, // no data
  NEAR_DEPLOY_CONTRACT = 1,
  NEAR_FUNCTION_CALL   = 2,
  NEAR_TRANSFER        = 3,
  NEAR_STAKE           = 4,
  NEAR_ADD_KEY         = 5,
  NEAR_DELETE_KEY      = 6,
  NEAR_DELETE_ACCOUNT  = 7,
  NEAR_SIGNED_DELEGATE = 8
} near_action_type_t;

typedef enum {
  FUNCTION_CALL_PERMISSION = 0,
  FULL_ACCESS_PERMISSION   = 1
} near_access_key_permission;

typedef struct {
  uint8_t   type;    // always zero
  uint8_t   data[32];
} near_pubkey_t;

typedef struct {
  uint8_t   type;    // always zero
  uint8_t   data[64];
} near_signature_t;

#define NEAR_MAX_STRING 64

typedef struct {
  uint8_t   len;    
  char      c_str[NEAR_MAX_STRING + 1];
} near_string_t;

typedef struct {
  near_action_type_t type; 
  union {
    struct {
      uint8_t *contract_code;
      uint32_t contract_code_size;
    } deploy_contract;
    struct {
      near_string_t method_name;
      uint32_t args_len;
      uint8_t  *args;
      uint64_t gas;
      intc_u128 deposit;
    } function_call;
    intc_u128 value;
    struct {
      intc_u128 stake;
      near_pubkey_t pubkey;
    } stake;
    struct {
      near_pubkey_t pubkey;
      uint64_t nonce;
      struct {
        near_access_key_permission access_key;
        struct {
        intc_u128 allowance;
        near_string_t receiver_id;
        near_string_t *method_names;
        } function_call;
        int full_access;
      } key_permission;
    } add_key;
    near_pubkey_t delete_key;
    near_string_t delete_account;
    struct {
      near_string_t senderid;
      near_string_t receiverid;
      uint64_t nonce;
      uint64_t block_height;
      near_pubkey_t pubkey;
      near_signature_t signature;
    } signed_delegate;
  };
} near_action_t;

typedef struct {
  near_action_t *actions;
  uint32_t actions_count;
} near_actions_buf_t;

typedef struct {
  near_string_t signer_id;
  near_pubkey_t pubkey;
  uint64_t nonce;
  near_string_t receiver_id;
  uint8_t  blockhash[32];
  near_actions_buf_t classic_actions;
  near_actions_buf_t delegate_actions;
} near_transaction_t;

// create new near transaction
near_transaction_t * crypt0_near_transaction_new();

// destroy near transaction
void crypt0_near_transaction_destroy(near_transaction_t * tx);

// deserialize near transaction, return NULL on error
near_transaction_t * crypt0_near_tx_decode(const uint8_t * buf, int buflen);

// decode transaction from hex to bin format
near_transaction_t * crypt0_near_tx_decode_hex(const char * hex, int hexlen);

// derive near public key from private key
bool crypt0_near_pubkey_from_private(const uint8_t * priv, uint8_t * pub);

bool crypt0_near_addr_from_private(const uint8_t * priv, char * addr);

bool crypt0_near_addr_from_seed(const uint8_t * seed, char * addr);

// convert seed 64 bytes to secret 64 bytes
bool crypt0_near_seed_to_secret(const uint8_t * seed, uint8_t * secret);

// derive seed to private key near m/44'/397'/0'
bool crypt0_near_priv_from_seed(const uint8_t * seed, uint8_t * priv);

// sign near transaction
bool crypt0_near_tx_hex_sign(const char * tx_hex, const uint8_t * priv, uint8_t * sig);

#ifdef __cplusplus
}
#endif
#endif//__crypt0_near_h_included__
