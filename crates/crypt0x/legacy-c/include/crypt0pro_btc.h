#ifndef __crypt0pro_btc_h_included__
#define __crypt0pro_btc_h_included__
#ifdef __cplusplus
extern "C" {
#endif

#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>

#include "crypt0_bip39.h"
// #include "crypt0pro_psbt_parse.h"

typedef struct __attribute__((__packed__)) {
  uint8_t   txhash[0x20];     // 32 bytes
  uint32_t  index;      // 4 bytes
  uint8_t   script_len; // 1 byte
  uint8_t   script_sig[0x49 + 0x22 /* push + len + sig + len + pubkey */];
  uint32_t  sequence;           // 4 bytes
} btc_transaction_input_t;

typedef struct __attribute__((__packed__)) {
  uint64_t  value; // little endian
  uint8_t   script_len;
  //uint8_t   pubkey_len; // 0x21
  //uint8_t * script_sig;
  //const uint8_t * script_pubkey;
  uint8_t script_pubkey[0x16];
} btc_transaction_output_t;

typedef struct __attribute__((__packed__)) {
  uint8_t items;       // always 2
  uint8_t sig_len;     // 0x47 or 0x48
  uint8_t sig[0x49];
  uint8_t pubkey_len;  // always 0x21
  uint8_t pubkey[0x21];
} btc_transaction_witness_t;

typedef struct __attribute__((__packed__)) {
  uint32_t version;          // 1.  nVersion of the transaction little endian)
  uint8_t  hashPrevouts[32]; // 2.  hashPrevouts (32-byte hash)
  uint8_t  hashSequence[32]; // 3.  hashSequence (32-byte hash)
  uint8_t  outpointHash[32]; // 4.  outpoint 32-byte hash 
  uint32_t outpointIndex;    // 4.  outpoint index (4-byte little endian)
  uint8_t  scriptCode[26];   // 5.  scriptCode of the input 
  uint64_t outputValue;      // 6.  value of the output spent by this input, le
  uint32_t nSequence;        // 7.  nSequence of the input (4-byte le)
  uint8_t  hashOutputs[32];  // 8.  hashOutputs (32-byte hash)
  uint32_t nLocktime;        // 9.  nLocktime of the transaction (4-byte le)
  uint32_t sighashType;      // 10. sighash type of the signature (4-byte le)
} btc_segwit_serialization_t;

typedef struct {
  //const uint8_t * src;
  uint32_t version;
  uint8_t  inputs_count;
  uint32_t inputs_size;
  btc_transaction_input_t   * inputs;
  uint8_t  outputs_count;
  uint32_t outputs_size;
  btc_transaction_output_t  * outputs;

  // same as inputs count
  uint32_t witnesses_size;
  btc_transaction_witness_t * witness;

  uint8_t * serialized;
  uint32_t  serialized_len;
  uint32_t  serialized_max;
  //uint16_t inputs_size;
  //uint64_t send_total;
  //uint64_t fees_total;
  uint32_t nLocktime; // little endian
} btc_transaction_t;

typedef struct {
  uint32_t input_number;
  char *tx_hex_raw;
  uint32_t tx_hex_raw_len;
  const btc_transaction_t * btc_tx;
  bip_path_data signing_path;
  uint64_t value;
  // psbt_input_t * inputs;
  // uint32_t num_inputs;
  bip_path_data *output_paths;
} btc_sign_request_t;


const btc_transaction_t * crypt0_btc_transaction_parse(const uint8_t * txbin, int txlen);

bool crypt0_btc_transaction_segwit_sign(const uint8_t input, const uint64_t value, const uint8_t * priv);
bool crypt0_btc_transaction_legacy_sign(const uint8_t input, const uint8_t * priv);
// int crypt0_psbt_transaction_sign(const parsed_psbt_t * req);
void crypt0_btc_transaction_deinit();
bool crypt0pro_btc_pubkey_from_seed(const uint8_t * seed, bip_path_data * bip, uint8_t * pub_compressed, int publen);

#ifdef __cplusplus
}
#endif
#endif//__crypt0pro_btc_h_included__
