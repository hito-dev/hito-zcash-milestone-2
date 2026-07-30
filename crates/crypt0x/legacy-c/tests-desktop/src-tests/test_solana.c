#include "crypt0pro_solana.h"

#include "crypt0.h"
#include "crypt0_ed25519.h"
#include "crypt0pro_solana.h"
#include "crypt0_bip39.h"
#include "crypt0_bip32.h"
#include "crypt0_sha.h"

#include "crypt0_log.h"

#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-variable"
LOG_MODULE_REGISTER(solana_test, LOG_LEVEL_DBG);
#pragma GCC diagnostic pop

#include <stdio.h>
#include <stdint.h>
#include <stdbool.h>
#include <string.h>
#include <assert.h>
#include <stdlib.h>

#include <openssl/evp.h>
#include <openssl/rand.h>

const char * test_seed_text = "all all all all all all all all all all all all";
const char * tx_data = "010000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001000204efefdb0a73bc827a374f30e877dca720895775e8a8d322351fb4bf9cdc20c3e8f43c3089ebc591c931a1b7138da15c8b950e0db29e0d2f92507e9bd8c4eb7f9f00000000000000000000000000000000000000000000000000000000000000000306466fe5211732ffecadba72c39be7bc8ce5bbc5f7126b2c439b3a400000009f728bfc368dad7fa4bf32c5ade05d3439ad46034a643aa64e0497085b947c5f030300090380d1f0080000000003000502f4010000020200010c0200000000e1f50500000000";
const char expected_addr[] = "14CCvQzQzHCVgZM3j9soPnXuJXh1RmCfwLVUcdfbZVBS";

bool test_crypt0pro_solana_addr_from_seed() {
  uint8_t test_seed[64];
  uint8_t addr[32];
  uint8_t priv[32];
  bzero(test_seed, 64);
  int res = crypt0_bip39_mnemonic_to_seed((const uint8_t *)test_seed_text, strlen(test_seed_text), test_seed, 64);
  if (res != CRYPT0_OK)
  {
    LOG_ERR("crypt0_bip39_mnemonic_to_seed failed: %d", res);
    return false;
  }

  crypt0pro_solana_keypair_from_seed(test_seed, addr, priv);

  char addr_base58[65];
  crypt0_base58_encode(addr, 32, addr_base58, 65);
  if (strcmp(addr_base58, expected_addr) != 0) {
    LOG_ERR("wrong addr: expected %s, got %s", expected_addr, addr_base58);
    return false;
  }
  return true;
}

const char expected_pubkeys[][64] = {
  "H9ca27xrgMhJkCksnD3aZkvjiFE2fMuasFwyHNUNcYaj",
  "HSPiCGLmr3NNuu6i4LwJGJPa5vRtYQGfqN2BSnwiwCt6",
  "11111111111111111111111111111111",
  "ComputeBudget111111111111111111111111111111"
};

const char expected_blockhash_hex[] = "BjR8XQrWbdzS7MJUj1GiVsYR2sz8q1UZA9XgfzDVph9Q";

bool test_crypt0pro_solana_parse() 
{
    uint32_t tx_size = strlen(tx_data);
    uint8_t tx_bin[tx_size / 2];
    crypt0_hex2bin(tx_data, tx_size, tx_bin, tx_size / 2);

    SolanaMessage message = {0};
    SolanaHeader header = {0};

    int result = crypt0pro_solana_parse(tx_bin, tx_size / 2, &message, &header);
    if (result == -1) {
      LOG_ERR("crypt0pro_solana_parse failed");
      return false;
    }

    if (header.num_required_signatures != 1) {
      LOG_ERR("wrong num_required_signatures values, expected %d, got %d", 1, header.num_required_signatures);
      return false;
    }

    if (header.num_readonly_signed != 0) {
      LOG_ERR("wrong num_readonly_signed values, expected %d, got %d", 1, header.num_readonly_signed);
      return false;
    }

    if (header.num_readonly_unsigned != 2) {
      LOG_ERR("wrong num_readonly_unsigned values, expected %d, got %d", 0, header.num_readonly_unsigned);
      return false;
    }

    if (message.instructions[0].program_id != 3 ||
        message.instructions[1].program_id != 3) {
        LOG_ERR("wrong program_id");
        return false;
    }

    if (message.instructions[2].instruction_type != 2) {
        LOG_ERR("wrong instruction_type, expected %d, got %d", 2, message.instructions[2].instruction_type);
        return false;
    }

    if (message.instructions[2].Transfer.lamports != 100000000) {
        LOG_ERR("wrong lamports: expected %d, got %llu", 100000000, message.instructions[2].Transfer.lamports);
        return false;
    }

    for (int i = 0; i < message.num_pubkeys; i++) {
      if (strcmp(message.pubkeys_base58[i], expected_pubkeys[i]) != 0) {
        LOG_ERR("wrong pubkey58[%d]: expected %s, got %s",i, expected_pubkeys[i], message.pubkeys_base58[i]);
        return false;
      }
    }
    
    char blockhash_base58[64];
    crypt0_base58_encode(message.recent_blockhash, 32, blockhash_base58, 64);
    if (strcmp(blockhash_base58, expected_blockhash_hex) != 0) {
      LOG_ERR("wrong blockhash: expected %s, got %s", expected_blockhash_hex, blockhash_base58);
      return false;
    }

    // for (int i = 0; i < SystemInstructionAccountsCount(2); i++) {
    //   LOG_DBG("account %d: %s", i, message.instructions[2].account_keys_names[i]);
    // }

    if (message.balance_change != 100000000) {
      LOG_ERR("wrong balance_change: expected %d, got %llu", 100000000, message.balance_change);
      return false;
    }

    LOG_DBG("test_crypt0pro_solana_parse passed\n");
    return true;
}

const char * test_seed_text_sign = "zero zero zero zero zero zero zero zero zero zero zero zoo";

const char * tx_sign_data = "01000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000008001000204f43c3089ebc591c931a1b7138da15c8b950e0db29e0d2f92507e9bd8c4eb7f9fefefdb0a73bc827a374f30e877dca720895775e8a8d322351fb4bf9cdc20c3e800000000000000000000000000000000000000000000000000000000000000000306466fe5211732ffecadba72c39be7bc8ce5bbc5f7126b2c439b3a40000000e56a85e278596576080c27db41dd8475948020e88540bd6a1800ca2c7ad77c37030300090380d1f0080000000003000502f4010000020200010c0200000080A8F4050000000000";

const char * expected_addr_sign = "HSPiCGLmr3NNuu6i4LwJGJPa5vRtYQGfqN2BSnwiwCt6";
const char * expected_priv = "fd593fc62e98d66964c9ef9e45d449e74ad2e2cebd900f0c904b2fef8095f84a";

const char * expected_signature_hex = "67ec47b6fb882e0488c8a6ed432e2e04076f583d904c8779a79357e34fe11cb3cbee63db7435e7cc5640fba7a8405eee5a0a10ae5fdd9490190a039394f51e01";

//0167ec47b6fb882e0488c8a6ed432e2e04076f583d904c8779a79357e34fe11cb3cbee63db7435e7cc5640fba7a8405eee5a0a10ae5fdd9490190a039394f51e0101000204f43c3089ebc591c931a1b7138da15c8b950e0db29e0d2f92507e9bd8c4eb7f9fefefdb0a73bc827a374f30e877dca720895775e8a8d322351fb4bf9cdc20c3e800000000000000000000000000000000000000000000000000000000000000000306466fe5211732ffecadba72c39be7bc8ce5bbc5f7126b2c439b3a40000000e56a85e278596576080c27db41dd8475948020e88540bd6a1800ca2c7ad77c37030300090380d1f0080000000003000502f4010000020200010c0200000080A8F40500000000


bool test_crypt0pro_solana_sign()
{
  uint8_t test_seed[64];
  uint8_t addr[32];
  uint8_t priv[32];
  uint8_t tx_signed[SOLANA_MAX_TX];
  memset(tx_signed, 0x57, SOLANA_MAX_TX);
  bzero(test_seed, 64);

  int res = crypt0_bip39_mnemonic_to_seed((const uint8_t *)test_seed_text_sign, strlen(test_seed_text_sign), test_seed, 64);
  if (res != CRYPT0_OK)
  {
    LOG_ERR("crypt0_bip39_mnemonic_to_seed failed: %d", res);
    return false;
  }

  if (crypt0pro_solana_keypair_from_seed(test_seed, addr, priv) == false) {
    LOG_ERR("crypt0pro_solana_keypair_from_seed failed");
    return false;
  }

  // LOG_HEXDUMP_DBG(addr, 32, "addr");
  // LOG_HEXDUMP_DBG(priv, 32, "priv");


  uint32_t tx_size = strlen(tx_sign_data);
  uint8_t tx_bin[tx_size / 2];
  crypt0_hex2bin(tx_sign_data, tx_size, tx_bin, tx_size / 2);

  SolanaMessage message = {0};
  SolanaHeader header = {0};
  if (crypt0pro_solana_parse(tx_bin, tx_size / 2, &message, &header) == -1) {
    LOG_ERR("crypt0pro_solana_parse failed");
    return false;
  }

  uint8_t sig[64];

  int tx_bin_size = crypt0pro_solana_parse(tx_bin, tx_size / 2, &message, &header);
  int offset = message.message_offset;

  uint8_t *tx_bin_ptr = &tx_bin[offset];
  LOG_DBG("tx_bin_size: %d", tx_bin_size);
  LOG_HEXDUMP_DBG(tx_bin_ptr, tx_bin_size, "tx_bin");

  if (crypt0_ed25519_sign(tx_bin_ptr, tx_bin_size, priv, 32, addr, 32, sig, 64) == -1) {
    LOG_ERR("crypt0_ed25519_sign failed");
    return false;
  }

  tx_signed[0] = tx_bin[0];
  memcpy(&tx_signed[1], sig, 64);
  int tx_offset = offset;
  if (tx_bin[offset - 1] == 0x80) {
    tx_offset--;
  }
  memcpy(&tx_signed[tx_offset], &tx_bin[offset], tx_bin_size);

  LOG_HEXDUMP_DBG(tx_signed, tx_bin_size + tx_offset, "tx_signed");

  char sig_hex[129];
  crypt0_bin2hex(sig, 64, sig_hex, 128);
  sig_hex[128] = 0;

  if (strcmp(sig_hex, expected_signature_hex) != 0) {
    LOG_ERR("wrong signature: expected %s, got %s", expected_signature_hex, sig_hex);
    return false;
  }

  LOG_DBG("test_crypt0pro_solana_sign passed\n");
  return true;
}

bool test_crypt0pro_solana_parse_edge_cases() 
{
  // Test with empty transaction data
  uint8_t empty_tx_bin[1] = {0};
  SolanaMessage empty_message = {0};
  SolanaHeader empty_header = {0};
  int empty_result = crypt0pro_solana_parse(empty_tx_bin, 0, &empty_message, &empty_header);
  if (empty_result != -1) {
    LOG_ERR("Expected crypt0pro_solana_parse to fail with empty transaction data");
    return false;
  }

  // Test with large transaction data
  uint8_t large_tx_bin[10000]; // Adjust the size as needed
  memset(large_tx_bin, 0xFF, sizeof(large_tx_bin));
  SolanaMessage large_message = {0};
  SolanaHeader large_header = {0};
  int large_result = crypt0pro_solana_parse(large_tx_bin, sizeof(large_tx_bin), &large_message, &large_header);
  if (large_result != -1) {
    LOG_ERR("Expected crypt0pro_solana_parse to fail with large transaction data");
    return false;
  }

  LOG_DBG("test_crypt0pro_solana_parse_edge_cases passed\n");
  return true;
}


int main() {
    if (test_crypt0pro_solana_addr_from_seed()) {
        LOG_DBG("test_crypt0pro_solana_addr_from_seed passed\n");
    } else {
        LOG_DBG("test_crypt0pro_solana_addr_from_seed failed\n");
        return 1;
    }
    
    if (test_crypt0pro_solana_parse()) {
        LOG_DBG("test_crypt0pro_solana_parse passed\n");
    } else {
        LOG_DBG("test_crypt0pro_solana_parse failed\n");
        return 1;
    }

    if (test_crypt0pro_solana_sign()) {
        LOG_DBG("test_crypt0pro_solana_sign passed\n");
    } else {
        LOG_DBG("test_crypt0pro_solana_sign failed\n");
        return 1;
    }

    if (test_crypt0pro_solana_parse_edge_cases()) {
      LOG_DBG("test_crypt0pro_solana_parse_edge_cases passed\n");
    } else {
      LOG_DBG("test_crypt0pro_solana_parse_edge_cases failed\n");
      return 1;
    }

    return 0;
}