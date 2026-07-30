#include <string.h>
#include <stddef.h>
#include <stdint.h>

#include <crypt0.h>
#include <crypt0pro_eth.h>

#include <iostream>

#include <crypt0_log.h>
LOG_MODULE_REGISTER(test_eth_parse, LOG_LEVEL_DBG);

using namespace std;

#include "test_eth_tx_data.cpp"

bool test_eth_parse_erc20transfer() 
{
  if (!crypt0_eth_tx_parse(eth_tx_erc20transfer, strlen(eth_tx_erc20transfer))) {
    LOG_ERR("crypt0_eth_tx_parse for contract creation failed");
    return false;
  }

  const uint8_t * to = crypt0_eth_tx_to();

  if (memcmp(to, eth_tx_erc20transfer_to, sizeof(eth_tx_erc20transfer_to)) != 0) {
    LOG_ERR("wrong 'to' address");
    return false;
  }

  uint32_t nonce = crypt0_eth_tx_nonce();
  if (nonce != eth_tx_erc20transfer_nonce) {
    LOG_ERR("wrong nonce: %d, expected: %d", nonce, (int)eth_tx_erc20transfer_nonce);
    return false;
  }

  uint64_t gasPrice = crypt0_eth_tx_gasPrice();
  if (gasPrice != eth_tx_erc20transfer_gasPrice) {
    LOG_ERR("wrong gasPrice: %llu, expected: %llu", gasPrice, eth_tx_erc20transfer_gasPrice);
    return false;
  }

  uint32_t gasLimit = crypt0_eth_tx_gas();
  if (gasLimit != eth_tx_erc20transfer_gasLimit) {
    LOG_ERR("wrong gasLimit: %u, expected: %u", gasLimit, eth_tx_erc20transfer_gasLimit);
    return false;
  }

  intc_u256 value_256 = crypt0_eth_tx_value();
  uint64_t value = intc_u256_as_u64(value_256);
  if (value != eth_tx_erc20transfer_value) {
    LOG_ERR("wrong value: %llu, expected: %llu", value, eth_tx_erc20transfer_value);
    return false;
  }

  uint32_t chainId = crypt0_eth_tx_chainId();
  if (chainId != eth_tx_erc20transfer_chainId) {
    LOG_ERR("wrong value: %u, expected: %u", chainId, eth_tx_erc20transfer_chainId);
    return false;
  }

  uint32_t data_len = crypt0_eth_tx_data_len();
  if (data_len != strlen(eth_tx_erc20transfer_data) / 2) {
    LOG_ERR("wrong data_len: %d, expected: %d", 
        data_len, (int)strlen(eth_tx_erc20transfer_data) / 2);
    return false;
  }

  const uint8_t * data = crypt0_eth_tx_data();
  uint8_t data_bin[16384];
  crypt0_hex2bin(eth_tx_erc20transfer_data, strlen(eth_tx_erc20transfer_data), data_bin, 16384);

  if (memcmp(data, data_bin, data_len) != 0) {
    LOG_ERR("wrong tx data");
    return false;
  }

  return true;
}

bool test_eth_parse_send_v20() 
{
  if (!crypt0_eth_tx_parse(eth_tx_send_v20, strlen(eth_tx_send_v20))) {
    LOG_ERR("crypt0_eth_tx_parse for send_v20 failed");
    return false;
  }

  if (crypt0_eth_tx_type() != 0x02) {
    LOG_ERR("wrong transaction type %x, expected 0x02", crypt0_eth_tx_type());
    return false;
  }

  if (crypt0_eth_tx_y() != eth_tx_send_y_v20) {
    LOG_ERR("wrong transaction y %x, expected %x", crypt0_eth_tx_y(), eth_tx_send_y_v20);
    return false;
  }

  const uint8_t * to = crypt0_eth_tx_to();

  if (memcmp(to, eth_tx_send_to_v20, sizeof(eth_tx_send_to_v20)) != 0) {
    LOG_ERR("wrong 'to' address");
    return false;
  }

  uint32_t nonce = crypt0_eth_tx_nonce();
  if (nonce != eth_tx_send_nonce_v20) {
    LOG_ERR("wrong nonce: %d, expected: %d", nonce, (int)eth_tx_send_nonce_v20);
    return false;
  }

  uint64_t gasPrice = crypt0_eth_tx_gasPrice();
  if (gasPrice != eth_tx_send_gasPrice_v20) {
    LOG_ERR("wrong gasPrice: %llu, expected: %llu", gasPrice, eth_tx_send_gasPrice_v20);
    return false;
  }

  uint32_t gasLimit = crypt0_eth_tx_gas();
  if (gasLimit != eth_tx_send_gasLimit_v20) {
    LOG_ERR("wrong gasLimit: %u, expected: %u", gasLimit, eth_tx_send_gasLimit_v20);
    return false;
  }

  intc_u256 value_256 = crypt0_eth_tx_value();
  uint64_t value = intc_u256_as_u64(value_256);
  if (value != eth_tx_send_value_v20) {
    LOG_ERR("wrong value: %llu, expected: %llu", value, eth_tx_send_value_v20);
    return false;
  }

  uint32_t chainId = crypt0_eth_tx_chainId();
  if (chainId != eth_tx_send_chainId_v20) {
    LOG_ERR("wrong value: %u, expected: %u", chainId, eth_tx_send_chainId_v20);
    return false;
  }

  uint32_t data_len = crypt0_eth_tx_data_len();
  if (data_len != strlen(eth_tx_send_data_v20) / 2) {
    LOG_ERR("wrong data_len: %d, expected: %d", 
        data_len, (int)strlen(eth_tx_send_data_v20) / 2);
    return false;
  }

  const uint8_t * data = crypt0_eth_tx_data();
  uint8_t data_bin[16384];
  crypt0_hex2bin(eth_tx_send_data_v20, strlen(eth_tx_send_data_v20), data_bin, 16384);

  if (memcmp(data, data_bin, data_len) != 0) {
    LOG_ERR("wrong tx data");
    return false;
  }

  uint8_t key[32];
  uint8_t out[16384];
  int len = crypt0_eth_sign_tx_cur(1, key, 32, out, 16384);
  LOG_DBG("len %d", len);

  return true;
}

bool test_eth_parse_send_v20_uniswap() 
{
  if (!crypt0_eth_tx_parse(eth_tx_send_v20_uniswap, strlen(eth_tx_send_v20_uniswap))) {
    LOG_ERR("crypt0_eth_tx_parse for send_v20_uniswap failed");
    return false;
  }

  if (crypt0_eth_tx_type() != 0x02) {
    LOG_ERR("wrong transaction type %x, expected 0x02", crypt0_eth_tx_type());
    return false;
  }

  if (crypt0_eth_tx_y() != eth_tx_send_y_v20_uniswap) {
    LOG_ERR("wrong transaction y %x, expected %x", crypt0_eth_tx_y(), eth_tx_send_y_v20_uniswap);
    return false;
  }

  const uint8_t * to = crypt0_eth_tx_to();

  if (memcmp(to, eth_tx_send_to_v20_uniswap, sizeof(eth_tx_send_to_v20_uniswap)) != 0) {
    LOG_ERR("wrong 'to' address");
    return false;
  }

  uint32_t nonce = crypt0_eth_tx_nonce();
  if (nonce != eth_tx_send_nonce_v20_uniswap) {
    LOG_ERR("wrong nonce: %d, expected: %d", nonce, (int)eth_tx_send_nonce_v20_uniswap);
    return false;
  }

  uint64_t gasPrice = crypt0_eth_tx_gasPrice();
  if (gasPrice != eth_tx_send_gasPrice_v20_uniswap) {
    LOG_ERR("wrong gasPrice: %llu, expected: %llu", gasPrice, eth_tx_send_gasPrice_v20_uniswap);
    return false;
  }

  uint32_t gasLimit = crypt0_eth_tx_gas();
  if (gasLimit != eth_tx_send_gasLimit_v20_uniswap) {
    LOG_ERR("wrong gasLimit: %u, expected: %u", gasLimit, eth_tx_send_gasLimit_v20_uniswap);
    return false;
  }

  intc_u256 value_256 = crypt0_eth_tx_value();
  uint64_t value = intc_u256_as_u64(value_256);
  if (value != eth_tx_send_value_v20_uniswap) {
    LOG_ERR("wrong value: %llu, expected: %llu", value, eth_tx_send_value_v20_uniswap);
    return false;
  }

  uint32_t chainId = crypt0_eth_tx_chainId();
  if (chainId != eth_tx_send_chainId_v20_uniswap) {
    LOG_ERR("wrong value: %u, expected: %u", chainId, eth_tx_send_chainId_v20_uniswap);
    return false;
  }

  uint32_t data_len = crypt0_eth_tx_data_len();
  if (data_len != strlen(eth_tx_send_data_v20_uniswap) / 2) {
    LOG_ERR("wrong data_len: %d, expected: %d", 
        data_len, (int)strlen(eth_tx_send_data_v20_uniswap) / 2);
    return false;
  }

  const uint8_t * data = crypt0_eth_tx_data();
  uint8_t data_bin[16384];
  crypt0_hex2bin(eth_tx_send_data_v20_uniswap, strlen(eth_tx_send_data_v20_uniswap), data_bin, 16384);

  if (memcmp(data, data_bin, data_len) != 0) {
    LOG_ERR("wrong tx data");
    return false;
  }

  return true;
}

bool test_eth_parse_send() 
{
  if (!crypt0_eth_tx_parse(eth_tx_send, strlen(eth_tx_send))) {
    LOG_ERR("crypt0_eth_tx_parse for contract creation failed");
    return false;
  }

  const uint8_t * to = crypt0_eth_tx_to();

  if (memcmp(to, eth_tx_send_to, sizeof(eth_tx_send_to)) != 0) {
    LOG_ERR("wrong 'to' address");
    return false;
  }

  uint32_t nonce = crypt0_eth_tx_nonce();
  if (nonce != eth_tx_send_nonce) {
    LOG_ERR("wrong nonce: %d, expected: %d", nonce, (int)eth_tx_send_nonce);
    return false;
  }

  uint64_t gasPrice = crypt0_eth_tx_gasPrice();
  if (gasPrice != eth_tx_send_gasPrice) {
    LOG_ERR("wrong gasPrice: %llu, expected: %llu", gasPrice, eth_tx_send_gasPrice);
    return false;
  }

  uint32_t gasLimit = crypt0_eth_tx_gas();
  if (gasLimit != eth_tx_send_gasLimit) {
    LOG_ERR("wrong gasLimit: %u, expected: %u", gasLimit, eth_tx_send_gasLimit);
    return false;
  }

  intc_u256 value_256 = crypt0_eth_tx_value();
  uint64_t value = intc_u256_as_u64(value_256);
  if (value != eth_tx_send_value) {
    LOG_ERR("wrong value: %llu, expected: %llu", value, eth_tx_send_value);
    return false;
  }

  uint32_t chainId = crypt0_eth_tx_chainId();
  if (chainId != eth_tx_send_chainId) {
    LOG_ERR("wrong value: %u, expected: %u", chainId, eth_tx_send_chainId);
    return false;
  }

  uint32_t data_len = crypt0_eth_tx_data_len();
  if (data_len != strlen(eth_tx_send_data) / 2) {
    LOG_ERR("wrong data_len: %d, expected: %d", 
        data_len, (int)strlen(eth_tx_send_data) / 2);
    return false;
  }

  const uint8_t * data = crypt0_eth_tx_data();
  uint8_t data_bin[16384];
  crypt0_hex2bin(eth_tx_send_data, strlen(eth_tx_send_data), data_bin, 16384);

  if (memcmp(data, data_bin, data_len) != 0) {
    LOG_ERR("wrong tx data");
    return false;
  }

  return true;
}

bool test_eth_parse_create_contract() 
{
  if (!crypt0_eth_tx_parse(eth_tx_create_contract, strlen(eth_tx_create_contract))) {
    LOG_ERR("crypt0_eth_tx_parse for contract creation failed");
    return false;
  }

  const uint8_t * to = crypt0_eth_tx_to();

  if (memcmp(to, eth_tx_create_contract_to, sizeof(eth_tx_create_contract_to)) != 0) {
    LOG_ERR("wrong 'to' address");
    return false;
  }

  uint32_t nonce = crypt0_eth_tx_nonce();
  if (nonce != eth_tx_create_contract_nonce) {
    LOG_ERR("wrong nonce: %d, expected: %d", nonce, (int)eth_tx_create_contract_nonce);
    return false;
  }

  uint64_t gasPrice = crypt0_eth_tx_gasPrice();
  if (gasPrice != eth_tx_create_contract_gasPrice) {
    LOG_ERR("wrong gasPrice: %llu, expected: %llu", gasPrice, eth_tx_create_contract_gasPrice);
    return false;
  }

  uint32_t gasLimit = crypt0_eth_tx_gas();
  if (gasLimit != eth_tx_create_contract_gasLimit) {
    LOG_ERR("wrong gasLimit: %u, expected: %u", gasLimit, eth_tx_create_contract_gasLimit);
    return false;
  }

  intc_u256 value_256 = crypt0_eth_tx_value();
  uint64_t value = intc_u256_as_u64(value_256);
  if (value != eth_tx_create_contract_value) {
    LOG_ERR("wrong value: %llu, expected: %llu", value, eth_tx_create_contract_value);
    return false;
  }

  uint32_t chainId = crypt0_eth_tx_chainId();
  if (chainId != eth_tx_create_contract_chainId) {
    LOG_ERR("wrong value: %u, expected: %u", chainId, eth_tx_create_contract_chainId);
    return false;
  }

  uint32_t data_len = crypt0_eth_tx_data_len();
  if (data_len != strlen(eth_tx_create_contract_data) / 2) {
    LOG_ERR("wrong data_len: %d, expected: %d", 
        data_len, (int)strlen(eth_tx_create_contract_data) / 2);
    return false;
  }

  const uint8_t * data = crypt0_eth_tx_data();
  uint8_t data_bin[16384];
  crypt0_hex2bin(eth_tx_create_contract_data, strlen(eth_tx_create_contract_data), data_bin, 16384);

  if (memcmp(data, data_bin, data_len) != 0) {
    LOG_ERR("wrong tx data");
    return false;
  }

  return true;
}

int main(void) 
{

  if (!test_eth_parse_create_contract()) {
    return 1;
  }

  if (!test_eth_parse_send()) {
    return 1;
  }

  if (!test_eth_parse_erc20transfer()) {
    return 1;
  }

  if (!test_eth_parse_send_v20()) {
    return 1;
  }

  if (!test_eth_parse_send_v20_uniswap()) {
    return 1;
  }

  return 0;
}


