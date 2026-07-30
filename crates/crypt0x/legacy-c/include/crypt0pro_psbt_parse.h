#ifndef __crypt0pro_psbt_parse_h_included__
#define __crypt0pro_psbt_parse_h_included__

#include <stdint.h>
#include "crypt0pro_btc.h"

#define KEYTYPE_NOT_SUPPORTED 0x02

// Global key-value types
#define PSBT_GLOBAL_UNSIGNED_TX 0x00
#define PSBT_GLOBAL_XPUB 0x01
#define PSBT_GLOBAL_TX_VERSION 0x02
#define PSBT_GLOBAL_FALLBACK_LOCKTIME 0x03
#define PSBT_GLOBAL_INPUT_COUNT 0x04
#define PSBT_GLOBAL_OUTPUT_COUNT 0x05

// #define PSBT_GLOBAL_TX_MODIFIABLE 0x06
// #define PSBT_GLOBAL_VERSION 0xFB
// #define PSBT_GLOBAL_PROPRIETARY 0xFC

// Per-input key-value types
#define PSBT_IN_BIP32_DERIVATION 0x06
#define PSBT_IN_FINAL_SCRIPTSIG 0x07
#define PSBT_IN_FINAL_SCRIPTWITNESS 0x08
#define PSBT_IN_SEQUENCE 0x10
#define PSBT_IN_SHA256 0x0b
#define PSBT_IN_OUTPUT_INDEX 0x0f

#define PSBT_IN_NON_WITNESS_UTXO 0x00
#define PSBT_IN_WITNESS_UTXO 0x01
#define PSBT_IN_PARTIAL_SIG 0x02
//#define PSBT_IN_SIGHASH_TYPE 0x03
//#define PSBT_IN_REDEEM_SCRIPT 0x04
//#define PSBT_IN_WITNESS_SCRIPT 0x05
//#define PSBT_IN_FINAL_SCRIPTWITNESS 0x08

// Per-output key-value types
#define PSBT_OUT_AMOUNT 0x03
#define PSBT_OUT_SCRIPT 0x04
#define PSBT_OUT_BIP32_DERIVATION 0x02

typedef struct {
  uint8_t type;
  uint8_t *key_data; // May be NULL
  uint32_t key_data_len;

  uint8_t *value_data;
  uint32_t value_data_len;
} PSBT_KeyValue;

typedef struct {
  PSBT_KeyValue *keyvalues;
  uint32_t num_keyvalues;
} PSBT_Map;

typedef struct {
  PSBT_Map global_map;
  PSBT_Map *inputs; // Array of input maps
  uint32_t num_inputs;

  PSBT_Map *outputs; // Array of output maps
  uint32_t num_outputs;
} PSBT_t;

// // OLD VERSION (not used)
// typedef struct {
//   uint8_t   txhash[0x20];     // 32 bytes
//   uint32_t  index;      // 4 bytes
//   uint8_t   script_len; // 1 byte
//   uint8_t   script_sig[0x49 + 0x22 /* push + len + sig + len + pubkey */];
//   // uint32_t  sequence;           // 4 bytes
//   // uint32_t  purpose;
//   // uint32_t  coin_type;
//   // uint32_t  account;
//   // bip_path_data signing_path;
// } psbt_input_t;

typedef struct {
  uint8_t exists; // 0 if not exists else 1
  uint8_t items;       // always 2
  // uint8_t sig_len;     // 0x47 or 0x48
  // uint8_t sig[0x49];
  uint8_t pubkey_len;  // always 0x21
  uint8_t pubkey[0x21];
  uint64_t amount;      // 8 bytes
  uint8_t final_witness_sig[0xFD];
  uint32_t final_witness_sig_len;
  uint8_t is_signed; // 1 if signed else 0
} psbt_witness_t;

typedef struct {
  uint8_t txid[0x20];           // Transaction ID of the UTXO
  uint32_t index;              // Output index
  uint8_t script_len;          // Length of scriptPubKey
  uint8_t script_sig[0xFD];        // ScriptSig
  uint32_t sequence;          // Sequence number
} psbt_non_witness_vin;

typedef struct {
  uint64_t amount;            // Amount in satoshis
  uint32_t script_pubkey_len;    // Length of scriptPubKey (should be 22 for P2WPKH or 25 for P2PKH)
  uint8_t script_pubkey[0x1A];   // P2PKH or P2WPKH scriptPubKey
} psbt_non_witness_vout;

typedef struct {
  uint8_t exists; // 0 if not exists else 1
  uint32_t version;
  uint8_t vin_count;
  psbt_non_witness_vin * vin;
  uint8_t vout_count;
  psbt_non_witness_vout * vout;
  uint8_t tx_hash[0x20];  // SHA256(SHA256(tx))
  uint32_t locktime;
  uint8_t final_script_sig[0xFD];
  uint32_t final_script_sig_len;
  uint8_t is_signed; // 1 if signed else 0
  btc_transaction_witness_t * btc_witness;
  uint32_t serialized_len;
  uint8_t serialized[0x252];
} psbt_non_witness_t;

typedef struct {
  psbt_non_witness_t non_witness; // UTXO information
  psbt_witness_t witness;         // Witness stack
  uint8_t sighash_type;        // Sighash type (default SIGHASH_ALL)
  // uint32_t partial_sig_len;    // Length of partial signature (0x47 or 0x48)
  // uint8_t partial_sig[0x49];   // Partial signature
  bip_path_data bip;
  uint8_t       has_bip;
  uint8_t bip_pubkey[0x21];
  uint32_t bip_pubkey_len;
  uint8_t bip_fingerprint[0x04];
} psbt_input_t;

typedef struct {
  uint64_t        value; // little endian
  uint32_t        script_len;
  uint8_t         script_pubkey[0x16];
  uint8_t         has_bip;
  bip_path_data   bip;
  uint8_t         bip_pubkey[0x21];
  uint32_t        bip_pubkey_len;
  uint8_t         bip_fingerprint[0x04];
} psbt_output_t;

typedef struct {
  uint32_t version;
  uint32_t nLocktime; // little endian

  uint8_t  inputs_count;
  uint32_t inputs_size;
  psbt_input_t   * inputs;

  btc_transaction_t * btc_tx;

  uint8_t  outputs_count;
  uint32_t outputs_size;
  psbt_output_t  * outputs;

  // uint8_t * serialized[0x100];
  // uint32_t  serialized_len;

} parsed_psbt_t;

// int crypt0pro_parse_psbt(const uint8_t *buf, uint32_t buf_len, PSBT_t *psbt, parsed_psbt_t * req);
void crypt0pro_free_psbt(PSBT_t *psbt);
void crypt0pro_parsed_psbt_free(parsed_psbt_t * req);
int parse_non_witness_utxo(uint8_t *raw_tx, uint32_t tx_len, psbt_non_witness_t * out);
// int crypt0pro_parse_psbt_key_values(PSBT_t * psbt, parsed_psbt_t * req, const uint8_t * seed);
int crypt0pro_bip_from_keyvalue(PSBT_KeyValue * KeyValue, bip_path_data * bip);
int crypt0pro_psbt_serialize(parsed_psbt_t *req, uint8_t **raw_out);
int crypt0pro_psbt_deserialize(const uint8_t *buf, uint32_t buf_len, parsed_psbt_t *req, const uint8_t * seed);
int crypt0pro_psbt_finalize(parsed_psbt_t *req, uint8_t **raw_out);
uint32_t crypt0pro_psbt_write_compact_size(uint8_t *buf, uint32_t *offset, uint64_t value);

// int crypt0pro_psbt_serialize(parsed_psbt_t *req, uint8_t ** raw_out);
// int crypt0pro_psbt_transaction_serialize(const parsed_psbt_t *req, uint8_t ** raw_out);
// int crypt0pro_psbt_input_serialize(parsed_psbt_t * req, uint32_t input_index, uint8_t ** raw_out);
// int crypt0pro_psbt_output_serialize(parsed_psbt_t * req, uint32_t output_index, uint8_t ** raw_out);

#endif