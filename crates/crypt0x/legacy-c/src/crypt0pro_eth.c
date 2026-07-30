#include "crypt0pro_eth.h"
#include "crypt0pro_msg.h"

#include "crypt0.h"
#include "crypt0_sha.h"
#include "crypt0_rlp.h"
#include "crypt0_bip32.h"
#include "crypt0_bip39.h"
#include "crypt0_secp256k1.h"
#include "crypt0_byteorder.h"
#include "intc.h"

#include "crypt0_log.h"

#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-variable"
LOG_MODULE_REGISTER(crypt0pro_eth, LOG_LEVEL_DBG);
#pragma GCC diagnostic pop

#include <string.h>
#include <stdio.h>

#ifdef __ZEPHYR__
#include <hw_unique_key.h>
#include <drivers/flash.h>
#endif


static uint32_t m_crypt0_eth_tx_nonce;
static uint8_t  m_crypt0_eth_tx_type;
static uint64_t m_crypt0_eth_tx_gasPrice;
static uint64_t m_crypt0_eth_tx_gasTip;
static uint32_t m_crypt0_eth_tx_gas;
static uint8_t  m_crypt0_eth_tx_to[20];
static uint32_t m_crypt0_eth_tx_v;
static uint32_t m_crypt0_eth_tx_chainId;
static intc_u256 m_crypt0_eth_tx_value;
static uint8_t  m_crypt0_eth_tx_r[32];
static uint8_t  m_crypt0_eth_tx_s[32];
static const uint8_t * m_crypt0_eth_tx_data;
static uint32_t m_crypt0_eth_tx_data_len;

const char * kERC20_USDC = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48";
const char * kERC20_USDT = "0xdAC17F958D2ee523a2206206994597C13D831ec7";
const char * kERC20_HEX  = "0x2b591e99afE9f32eAA6214f7B7629768c40Eeb39";

int crypt0_eth_addr_from_private(const uint8_t * privkey, size_t keylen,
		uint8_t * out, size_t outlen)
{
	uint8_t pubkey[65];
	int ret = crypt0_secp256k1_public_key(privkey, keylen, pubkey, 65);
	if (ret < 0) {
    return ret;
	}
	return crypt0_eth_addr(pubkey, 65, out, outlen);
}

int crypt0_eth_addr(const uint8_t * pubkey, size_t keylen, 
		uint8_t * out, size_t outlen)
{
	if (keylen != CRYPT0_SECP256_PUBKEY_BYTES) {
		return CRYPT0_ERR_PUBKEY_LEN;
	}
	if (outlen != CRYPT0_ETH_ADDR_LEN) {
		return CRYPT0_ERR_OUTBUF_LEN;
	}

	uint8_t sha3[CRYPT0_SHA256_BYTES];
	crypt0_sha3_keccak(&pubkey[1], keylen - 1, sha3, CRYPT0_SHA256_BYTES);

	uint8_t sha3hex[(CRYPT0_ETH_ADDR_LEN - 1)];
	crypt0_bin2hex(&sha3[12], sizeof(sha3) - 12, (char*)sha3hex, sizeof(sha3hex));

	uint8_t sha3checksum[CRYPT0_SHA256_BYTES];
	crypt0_sha3_keccak(sha3hex, sizeof(sha3hex) - 1, sha3checksum, sizeof(sha3checksum));

	uint8_t sha3checksumhex[sizeof(sha3hex)];
	crypt0_bin2hex(sha3checksum, (sizeof(sha3checksumhex) - 1) / 2, (char*)sha3checksumhex, sizeof(sha3checksumhex));

	out[0] = '0';
	out[1] = 'x';
  	for(size_t i = 0; i < outlen - 2; i++) {
		out[i + 2] = sha3hex[i];
    if (sha3checksumhex[i] >= 0x38 && sha3hex[i] > 0x60) {
			out[i + 2] -= 0x20;
		}
	}

	return CRYPT0_OK;
}

//-----------------------------------------------------------------------------
int crypt0_eth_sign_tx_cur(int chainId, const uint8_t * key, size_t keylen, 
		uint8_t * out, size_t outlen)
{
	char to_hex[43];
	to_hex[0] = '0';
	to_hex[1] = '0';
	crypt0_bin2hex(m_crypt0_eth_tx_to, 20, &to_hex[2], 41);
	return crypt0_eth_sign_tx(
		m_crypt0_eth_tx_nonce, 
		m_crypt0_eth_tx_gasPrice,
		m_crypt0_eth_tx_gas,
		to_hex, 42,
		&m_crypt0_eth_tx_value,
		chainId, 
		m_crypt0_eth_tx_data,
		m_crypt0_eth_tx_data_len,
		key, keylen, out, outlen
	);
}

static uint8_t m_crypt0_eth_sig_hex[133];

const uint8_t * crypt0_eth_sig_hex() {
	return m_crypt0_eth_sig_hex;
}

int crypt0_eth_sign_message(const uint8_t * msg, int msg_len, 
	const uint8_t * key, size_t keylen)
{
	uint8_t sha3[CRYPT0_SHA256_BYTES];

	// unsigned char header[32];
	// header[0] = 0x19;
	// snprintf((char*)header, 32, "%cEthereum Signed Message:\n%d", 0x19, msg_len);

	// if (!crypt0_sha3_keccak2(header, strlen((char *)header), msg, msg_len, sha3, CRYPT0_SHA256_BYTES)) {
	// 	LOG_ERR("crypt0_sha3_keccak");
	// 	return CRYPT0_ERR_SHA3;
	// }

  if (!crypt0pro_TypedDataHash(msg, msg_len, sha3, CRYPT0_SHA256_BYTES)) {
    LOG_ERR("crypt0pro_TypedDataHash failed");
    return CRYPT0_ERR_SHA3;
  }

	uint8_t sig[65];
	memset(sig, 0, 65);

	int ret = crypt0_secp256k1_sign_recoverable(sha3, 32, key, 32, sig, 65);
	if (ret != CRYPT0_OK) {
		LOG_ERR("crypt0_secp256k1_sign_recoverable %d", ret);
		return ret;
	}

	memset(m_crypt0_eth_sig_hex, 0, sizeof(m_crypt0_eth_sig_hex));
	crypt0_bin2hex(sig, 64, (char *)m_crypt0_eth_sig_hex, 128);
	snprintf((char*)&m_crypt0_eth_sig_hex[128], 5, "%02X", sig[64]);

	return CRYPT0_OK;
}

//-----------------------------------------------------------------------------
int crypt0_eth_sign_tx(uint32_t nonce, uint64_t gasPrice, uint64_t gas, 
	const char * to, size_t tolen, intc_u256 *value, int chainId,
	const uint8_t * data, size_t datalen,
	const uint8_t * key, size_t keylen, uint8_t * out, size_t outlen)
{
	int ret;
	uint8_t to_bytes[20];
	crypt0_hex2bin(&to[2], 40, to_bytes, 20);

	LOG_DBG("datalen: %d", (int)datalen);
	LOG_DBG("chainId: %d", (int)chainId);
  intc_u256_string amount_str = intc_u256_str(*value, 10, 0, 0);
	LOG_DBG("value: %.*s", amount_str.size, amount_str.data);

	uint64_t gasTip = crypt0_eth_tx_gasTip();

	// serialize unsigned transaction
	if (crypt0_eth_tx_type() == 0x00) {
		ret = crypt0_rlp_encode_list(out, outlen, "dllbvbdbb", 
				nonce, gasPrice, gas, to_bytes, 20, value, data, (int)datalen, chainId, "", 0, "", 0);
	} else {
//		rlp([
// 0 chain_id,
// 1 nonce,
// 2 max_priority_fee_per_gas, gasTip
// 3 max_fee_per_gas, gasPrice
// 4 gas_limit,
// 5 destination,
// 6 amount,
// 7 data,
//8 access_list,
// 9 signature_y_parity,
// 10 signature_r,
// 11 signature_s]

		out[0] = 0x02;
		ret = crypt0_rlp_encode_list(&out[1], outlen - 1, "ddlllbvbt", 
			(uint32_t)chainId, nonce, gasTip, gasPrice, gas, to_bytes, 20, value, 
			data, (int)datalen, 0);
		if (ret > 0) {
			ret++;
		}
		LOG_HEXDUMP_DBG(out, ret, "-----tx serialized");
	}
	if (ret <= 0) {
		LOG_ERR("buf too small");
		return CRYPT0_ERR_OUTBUF_LEN;
	}

	// calculate sha3 hash of unsigned transaction
	uint8_t sha3[CRYPT0_SHA256_BYTES];
	if (!crypt0_sha3_keccak(out, ret, sha3, CRYPT0_SHA256_BYTES)) {
		LOG_ERR("crypt0_sha3_keccak");
		return CRYPT0_ERR_SHA3;
	}

	uint8_t sig[65];
	memset(sig, 0, 65);

	ret = crypt0_secp256k1_sign_recoverable(sha3, 32, key, 32, sig, 65);
	if (ret != CRYPT0_OK) {
		LOG_ERR("crypt0_secp256k1_sign_recoverable %d", ret);
		return ret;
	}

	// serialize signed transaction
	if (crypt0_eth_tx_type() == 0x00) {
		ret = crypt0_rlp_encode_list(out, outlen, "dllbvbdbb", 
				nonce, gasPrice, gas, to_bytes, 20, value, data, (int)datalen, (uint32_t)(35 + chainId * 2 + sig[64]), 
				&sig[0], 32, &sig[32], 32);
	} else {
		out[0] = 0x02;
		ret = crypt0_rlp_encode_list(&out[1], outlen - 1, "ddlllbvbtdbb", 
			(uint32_t)chainId, nonce, gasTip, gasPrice, gas, to_bytes, 20, value, 
			data, (int)datalen, 0, (uint32_t)(35 + chainId * 2 + sig[64]), 
				&sig[0], 32, &sig[32], 32);
		if (ret > 0) {
			ret++;
		}
	}
  LOG_HEXDUMP_DBG(sig, 65, "SIG");
	memset(m_crypt0_eth_sig_hex, 0, sizeof(m_crypt0_eth_sig_hex));
	crypt0_bin2hex(sig, 64, (char*)m_crypt0_eth_sig_hex, 128);
	snprintf((char *)&m_crypt0_eth_sig_hex[128], 5, "%02X", sig[64]);
  LOG_DBG("Sig string: [%s]", m_crypt0_eth_sig_hex);

	if (ret <= 0) {
		LOG_ERR("buf too small");
		return CRYPT0_ERR_OUTBUF_LEN;
	}

	return ret;
}

uint32_t        crypt0_eth_tx_nonce()    { return m_crypt0_eth_tx_nonce; };
uint64_t        crypt0_eth_tx_gasPrice() { return m_crypt0_eth_tx_gasPrice; };
uint64_t        crypt0_eth_tx_gasTip()   { return m_crypt0_eth_tx_gasTip; };
uint32_t        crypt0_eth_tx_gas()      { return m_crypt0_eth_tx_gas; };
const uint8_t * crypt0_eth_tx_to()       { 
	return m_crypt0_eth_tx_to; 
};
uint8_t         crypt0_eth_tx_type()     { return m_crypt0_eth_tx_type; };
uint32_t        crypt0_eth_tx_y()        { return m_crypt0_eth_tx_v; };
uint32_t        crypt0_eth_tx_chainId()  { return 
	m_crypt0_eth_tx_type == 0x02 ? m_crypt0_eth_tx_chainId : m_crypt0_eth_tx_v; 
};
intc_u256       crypt0_eth_tx_value()    { return m_crypt0_eth_tx_value; };
const uint8_t * crypt0_eth_tx_r()        { return m_crypt0_eth_tx_r; };
const uint8_t * crypt0_eth_tx_s()        { return m_crypt0_eth_tx_s; };

const uint8_t * crypt0_eth_tx_data()     { return m_crypt0_eth_tx_data; };
const uint32_t  crypt0_eth_tx_data_len() { return m_crypt0_eth_tx_data_len; };

int crypt0_eth_rlp_decode_handler(const uint8_t * value, size_t len, size_t index) 
{
	uint32_t uint32_val;
	uint64_t uint64_val;
  intc_u256 intc_u256_val;

  LOG_DBG("crypt0_rlp_decode_handler idx %d, len: %d", (int)index, (int)len);
	bool legacy = (crypt0_eth_tx_type() == 0x00);
	if ((legacy && index == 0) || (!legacy && index == 1)) { // ----------- nonce
		if (len > sizeof(uint32_t)) {
			LOG_ERR("nonce is too big: %d, max is 4 bytes", (int)len);
			return CRYPT0_ERR_FMT;
		}
		uint32_val = 0;
		memcpy(&uint32_val, value, len);
		uint32_val <<= (4 - len) * 8;
		uint32_val = crypt0_be32_to_cpu(uint32_val);
		m_crypt0_eth_tx_nonce = uint32_val;
	} else if ((legacy && index == 1) || (!legacy && index == 3)) { // - gasPrice
		if (len > sizeof(uint64_t)) {
			LOG_ERR("gasPrice is too big: %d, max is 8 bytes", (int)len);
			return CRYPT0_ERR_FMT;
		}
		uint64_val = 0;
		memcpy(&uint64_val, value, len);
		uint64_val <<= (8 - len) * 8;
		uint64_t uint64_val_res = crypt0_be64_to_cpu(uint64_val);
		m_crypt0_eth_tx_gasPrice = uint64_val_res;
	} else if ((legacy && index == 2) || (!legacy && index == 4)) { // ------ gas 
		if (len > sizeof(uint32_t)) {
			LOG_ERR("gas is too big: %d, max is 4 bytes", (int)len);
			return CRYPT0_ERR_FMT;
		}
		uint32_val = 0;
		memcpy(&uint32_val, value, len);
		uint32_val <<= (4 - len) * 8;
		uint32_val = crypt0_be32_to_cpu(uint32_val);
		m_crypt0_eth_tx_gas = uint32_val;
	} else if ((legacy && index == 3) || (!legacy && index == 5)) { // ------- to 
		if (len == 0) {
			memset(m_crypt0_eth_tx_to, '\0', 20);
		} else {
			if (len != 20) {
				LOG_ERR("wrong len for to_addr: %d, expected 20 bytes", (int)len);
				return CRYPT0_ERR_FMT;
			}
			memcpy(m_crypt0_eth_tx_to, value, len);
		}
	} else if ((legacy && index == 4) || (!legacy && index == 6)) { // ---- value 
		if (len > sizeof(intc_u256)) {
			LOG_ERR("value is too big: %d, max is 32 bytes", (int)len);
			return CRYPT0_ERR_FMT;
		}
		if (len != 0) {
			// memcpy(&uint64_val, value, len);
			// uint64_val <<= (8 - len) * 8;
			// uint64_val = crypt0_be64_to_cpu(uint64_val);

      char val_hex[len * 2 + 1];
      crypt0_bin2hex(value, len, val_hex, len * 2 + 1);
      LOG_DBG("val_hex = %s", val_hex);
      struct intc_u256_init_result amount = intc_u256_init_hex_cstring(val_hex, len * 2, 0);
      if (amount.success) {
        memcpy(&intc_u256_val, &amount.value, 32);
      } else {
        LOG_ERR("intc256 generation error");
        return -1;
      }
		} else {
			memset(&intc_u256_val, 0, 32);
		}
		//m_crypt0_eth_tx_value = uint64_val;
    //LOG_DBG("value\t: %llu", m_crypt0_eth_tx_value);

    m_crypt0_eth_tx_value = intc_u256_val;
    intc_u256_string string_amount = intc_u256_int_str(m_crypt0_eth_tx_value, 0, 0);
    LOG_DBG("%.*s", string_amount.size, string_amount.data);
	} else if ((legacy && index == 5) || (!legacy && index == 7)) { // ----- data 
		if (len > 16384) {
			LOG_ERR("data is too big: %d, max is 16384 bytes", (int)len);
			return CRYPT0_ERR_FMT;
		}
		m_crypt0_eth_tx_data_len = len;
		m_crypt0_eth_tx_data = value;
	} else if ((legacy && index == 6) || (!legacy && index == 9)) { // -------- v 
		if (len > sizeof(uint32_t)) {
			LOG_ERR("v is too big: %d, max is 4 bytes", (int)len);
			return CRYPT0_ERR_FMT;
		}
		uint32_val = 0;
		memcpy(&uint32_val, value, len);
		uint32_val <<= (4 - len) * 8;
		uint32_val = crypt0_be32_to_cpu(uint32_val);
		m_crypt0_eth_tx_v = uint32_val;
	} else if ((legacy && index == 7) || (!legacy && index == 10)) { // ------- r 
		if (len != 0 && len != 32) {
			LOG_ERR("r length is wrong: %d, should be 0 or 32 bytes", (int)len);
			return CRYPT0_ERR_FMT;
		}
		if (len == 32) {
			memcpy(m_crypt0_eth_tx_r, value, 32);
		} else {
			memset(m_crypt0_eth_tx_r, 0, 32);
		}
	} else if ((legacy && index == 8) || (!legacy && index == 11)) { // ------- s 
		if (len != 0 && len != 32) {
			LOG_ERR("s length is wrong: %d, should be 0 or 32 bytes", (int)len);
			return CRYPT0_ERR_FMT;
		}
		if (len == 32) {
			memcpy(m_crypt0_eth_tx_s, value, 32);
		} else {
			memset(m_crypt0_eth_tx_s, 0, 32);
		}
	} else if (!legacy && index == 2) { // ------------------------------- gasTip
		if (len > sizeof(uint64_t)) {
			LOG_ERR("gasTip is too big: %d, max is 8 bytes", (int)len);
			return CRYPT0_ERR_FMT;
		}
		uint64_val = 0;
		memcpy(&uint64_val, value, len);
		uint64_val <<= (8 - len) * 8;
		uint64_t uint64_val_res = crypt0_be64_to_cpu(uint64_val);
		m_crypt0_eth_tx_gasTip = uint64_val_res;
	} else if (!legacy && index == 0) { // ------------------------------ chainId 
		if (len > sizeof(uint32_t)) {
			LOG_ERR("chainId is too big: %d, max is 4 bytes", (int)len);
			return CRYPT0_ERR_FMT;
		}
		uint32_val = 0;
		memcpy(&uint32_val, value, len);
		uint32_val <<= (4 - len) * 8;
		uint32_val = crypt0_be32_to_cpu(uint32_val);
		m_crypt0_eth_tx_chainId = uint32_val;
	} else if (!legacy && index == 8) { // ------------------------------ access_list
	} else {
		LOG_ERR("unexpected item no: %zu, max is 9 items", index);
		return CRYPT0_ERR_FMT;
	}
	return CRYPT0_OK;
}

static uint8_t tx_bin[16384];

bool crypt0_eth_tx_parse(const char * tx, size_t txlen) 
{
//#ifdef __ZEPHYR__
	int ret;

	if (txlen > 16384 * 2) {
		LOG_ERR("tx is too big %zu", txlen);
	}

	crypt0_hex2bin(tx, txlen, tx_bin, 16384);
	txlen /= 2;

	if (tx_bin[0] == 0x02) {
		m_crypt0_eth_tx_type = 0x02;
		ret = crypt0_rlp_decode_list(&tx_bin[1], txlen - 1, 
			12 /* 12 parameters in eth v20 transaction */, &crypt0_eth_rlp_decode_handler);

		if (ret != 12) {
			LOG_ERR("crypt0_rlp_decode_list err: %d", ret);
			return false;
		} else {
			return true;
		}
	} else {
		m_crypt0_eth_tx_type = 0x00;
		ret = crypt0_rlp_decode_list(tx_bin, txlen, 
			9 /* 9 parameters in eth transaction */, &crypt0_eth_rlp_decode_handler);

		if (ret != 9) {
			LOG_ERR("crypt0_rlp_decode_list err: %d", ret);
			return false;
		} else {
			return true;
		}
	}
	return false;
}

uint64_t to_power(uint64_t number, int power)
{
  if (power == 0) {
    return 1;
  }
  uint64_t number_base = number;
  for (int i = 1; i < power; i++) {
    number = number * number_base;
  }
  return number;
}

int crypt0pro_usd_amount_set(intc_u256 *amount, uint32_t decimals, char *string, uint32_t string_len)
{
  //LOG_DBG("Decimals inside the function is %u", decimals);
  intc_u256_string string_amount = intc_u256_int_str(*amount, 0, 0);
  //LOG_DBG("amount inside the function %.*s, size is %d", string_amount.size, string_amount.data, string_amount.size);
  if (string_len < 20) 
  {
    LOG_ERR("String too small");
    return -1;
  }

  if (string_len > 100) 
  {
    LOG_ERR("String too big");
    return -1;
  }

  if (decimals == 0)
  {
    snprintf(string, string_len, "%.*s", string_amount.size, string_amount.data);
    return 0;
  }

  uint64_t dollar = to_power(10, decimals);
  //LOG_DBG("One dollar %llu, decimals is %u", dollar, decimals);
  intc_u256 dollars_amount = intc_u256_div_u64(*amount, dollar);
  uint64_t cent_amount = intc_u256_as_u64(intc_u256_mod_u64(*amount, dollar));
  intc_u256_string string_dollars_amount = intc_u256_int_str(dollars_amount, 0, 0);

  //LOG_DBG("Calculated the amounts, cents is %llu", cent_amount);

  int position = 0;
  int signs_to_write = decimals;
  int cents_accuracy = decimals;

  char string_cents_amount[decimals + 1];
  memset(string_cents_amount, '\0', decimals + 1);

  if (cent_amount) {
    while (cent_amount < to_power(10, signs_to_write - 1)) {
      string_cents_amount[position] = '0';
      position++;
      signs_to_write--;
      if (signs_to_write == 0)
        break;
    }
  } else {
    string_cents_amount[0] = '0';
    signs_to_write = 1;
    position++;
  }

  if (position + signs_to_write < decimals + 1) {
    snprintf(&string_cents_amount[position], signs_to_write + 1, "%llu", cent_amount);
  }
  else {
    LOG_ERR("Problem with counting");
    return -1;
  }

  if (signs_to_write > 1) {
    char null_str[signs_to_write - 1];
    memset(null_str, '0', signs_to_write - 1);
    for (int i = 1; i < signs_to_write; i++)
    {
      if (!strncmp(&string_cents_amount[position + i], null_str, signs_to_write - i) && (position + i > 1)) {
        cents_accuracy = position + i;
        break;
      }
      //LOG_DBG("String [%.*s], null_str [%.*s]",signs_to_write - i, &string_cents_amount[position + i],signs_to_write - i, null_str);
    }
  }


  if (string_dollars_amount.size + cents_accuracy > TOKEN_VALUE_MAX_LEN) {
    snprintf(string, string_len, "%.*s.%.*s", string_dollars_amount.size, string_dollars_amount.data, decimals, string_cents_amount);
  
    LOG_DBG("A lot of dollars. String %s", string);
    return 0;
  }

  snprintf(string, string_len, "%.*s.%.*s", string_dollars_amount.size, string_dollars_amount.data, cents_accuracy, string_cents_amount);
  
  //LOG_DBG("String %s, strlen %d", string, strlen(string));
  return 0;
}

int crypt0pro_erc20_parse(const uint8_t *data, int data_len, erc20_transfer_data *transfer_data) 
{
  int current_pos = 0;
  if (data_len != 68 || (data[0]!=0xa9 && data[1]!=0x05 && data[2]!=0x9c && data[3] != 0xbb)) {
    LOG_ERR("Wrong data");
    return -1;
  }
  current_pos +=4;

  for (; current_pos < 12 + 4; current_pos++) {
    if (data[current_pos] != '\0') {
      LOG_ERR("Address too long : %hhu", data[current_pos]);
      return -1;
    }
  }

  memcpy(transfer_data->address, &data[current_pos], 20);
  current_pos += 20;

  char amount_hex[65];
  crypt0_bin2hex(&data[current_pos], 32, amount_hex, 65);
  struct intc_u256_init_result amount = intc_u256_init_hex_cstring(amount_hex, 64, 0);
  if (amount.success) {
    memcpy(&transfer_data->amount, &amount.value, 32);
  } else {
    return -1;
  }
  current_pos += 32;

  if (current_pos != data_len)
  {
    LOG_ERR("Wrong data length");
    return -1;
  }
  return data_len;
}

// eof
