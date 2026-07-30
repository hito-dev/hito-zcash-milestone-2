#ifndef __crypt0_eth_h_included__
#define __crypt0_eth_h_included__
#ifdef __cplusplus
extern "C" {
#endif

#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>

#include "intc.h"

#define CRYPT0_ETH_ADDR_LEN 42
#define TOKEN_VALUE_MAX_LEN_BIG 7
#define TOKEN_VALUE_MAX_LEN 10

const char * ethCurrencySymbol(uint32_t chainId);
const char * ethNetworkName(uint32_t chainId);

typedef struct {
  struct intc_u256 amount;
  uint8_t address[20];
} erc20_transfer_data;

// convert non-compressed public key to ethereum address
int crypt0_eth_addr(const uint8_t * pubkey, size_t buflen, 
		uint8_t * out, size_t outlen);

int crypt0_eth_addr_from_private(const uint8_t * privkey, size_t keylen,
		uint8_t * out, size_t outlen);

const uint8_t * crypt0_eth_sig_hex();

// sign eth transaction
int crypt0_eth_sign_tx(uint32_t nonce, uint64_t gasPrice, uint64_t gas, 
	const char * to, size_t tolen, intc_u256 *value, int chainId,
	const uint8_t * data, size_t datalen,
	const uint8_t * key, size_t keylen, uint8_t * out, size_t outlen);

int crypt0_eth_sign_tx_cur(int chainId, const uint8_t * key, size_t keylen, 
													 uint8_t * out, size_t outlen);

bool crypt0_eth_tx_parse(const char * tx, size_t txlen);

bool crypt0_eth_hw_key(uint8_t * key, size_t key_len);

int crypt0_eth_sign_message(const uint8_t * msg, int msg_len, const uint8_t * key, size_t keylen);

int crypt0pro_erc20_parse(const uint8_t *data, int data_len, erc20_transfer_data *transfer_data);
int crypt0pro_usd_amount_set(intc_u256 *amount, uint32_t decimals, char *string, uint32_t string_len);

uint8_t         crypt0_eth_tx_type();
uint32_t        crypt0_eth_tx_nonce();
uint64_t        crypt0_eth_tx_gasPrice();
uint64_t        crypt0_eth_tx_gasTip();
uint32_t        crypt0_eth_tx_gas();
const uint8_t * crypt0_eth_tx_to();
uint32_t        crypt0_eth_tx_y();
uint32_t        crypt0_eth_tx_chainId();
intc_u256       crypt0_eth_tx_value();
const uint8_t * crypt0_eth_tx_r();
const uint8_t * crypt0_eth_tx_s();
const uint8_t * crypt0_eth_tx_data();
const uint32_t  crypt0_eth_tx_data_len();

const char * crypt0_eth_hw_addr();
const char * crypt0_eth_mnemonic();

#ifdef __cplusplus
}
#endif
#endif//__crypt0_eth_h_included__
