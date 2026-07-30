#ifndef __crypt0_borsh_h_included__
#define __crypt0_borsh_h_included__
#ifdef __cplusplus
extern "C" {
#endif

#include <crypt0pro_near.h>

#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>

// parse uint64_t value, returns size of buffer or EXIT_FAILURE if error
int borsh_decode_uint64(const uint8_t * buf, int buflen, uint64_t * value);

// parse 128 bit value, returns size of buffer or EXIT_FAILURE
int borsh_decode_uint128(const uint8_t * buf, int buflen, intc_u128 * value);

// parse string value, returns size of string or EXIT_FAILURE if error
int borsh_decode_string(const uint8_t * buf, int buflen, near_string_t * str);

// parse public key, returns size of string or EXIT_FAILURE if error
int borsh_decode_pubkey(const uint8_t * buf, int buflen, near_pubkey_t * pub);

// parse near actions array, returns size of string or EXIT_FAILURE if error
int borsh_decode_actions(const uint8_t * buf, int buflen, near_actions_buf_t * actions, near_transaction_t * tx);

// parse a near action, returns size of string or EXIT_FAILURE if error
int borsh_decode_action(const uint8_t * buf, int buflen, near_action_t * action, near_transaction_t * tx);

// parse signature string, returns size of string or EXIT_FAILURE if error
int borsh_decode_signature(const uint8_t * buf, int buflen, near_signature_t * key);

// parse uint8_t array, returns size of string or EXIT_FAILURE if error
int borsh_decode_array(const uint8_t * buf, int buflen, uint8_t **array);

// parse array of strings, returns size of string or EXIT_FAILURE if error
int borsh_decode_string_array(const uint8_t * buf, int buflen, near_string_t **array);

// parse near option, returns size of string or EXIT_FAILURE if error
int borsh_decode_option(const uint8_t * buf, int buflen, intc_u128 *option);

#ifdef __cplusplus
}
#endif
#endif//__crypt0_borsh_h_included__
