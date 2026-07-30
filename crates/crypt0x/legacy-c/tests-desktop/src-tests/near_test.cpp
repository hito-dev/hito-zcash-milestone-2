extern "C" 
{
#include <crypt0.h>
#include <crypt0_bip39.h>
#include <crypt0_bip32.h>
#include <crypt0_ed25519.h>
#include <crypt0pro_eth.h>
#include <crypt0pro_near.h>

#include <crypt0_log.h>
LOG_MODULE_REGISTER(mnemonic_test, LOG_LEVEL_DBG);
}

#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <iostream>
#include <sstream>
#include <vector>
#include <string>

#include "bip44_test_data_near.c"

extern const char * crypt0_bip39_english[];

using namespace std;

std::vector<std::string> splitString(const std::string& str) {
    std::vector<std::string> substrings;
    std::istringstream iss(str);
    std::string token;

    while (std::getline(iss, token, ' ')) {
        substrings.push_back(token);
    }

    return substrings;
}

int mnemonic_to_int_array(const string & mnemonic, uint16_t * mnemonic_int)
{
  uint16_t * p = mnemonic_int;
  vector<string> words = splitString(mnemonic);
  for(const auto & word: words) {
    int word_no;
    for(word_no = 0; word_no < 2048; word_no++) {
      if (word == crypt0_bip39_english[word_no]) {
        *p++ = word_no;
        break;
      }
    }
    if (word_no == 2048) {
      cerr << "Word [" << word << "not found" << endl;
      exit(1);
    }
  }
  return p - mnemonic_int;
}


// Test AES CCM Encryption and Decryption
bool near_test() 
{
  for(int i = 0; i < near_test_data_len; i++) {
    const char * entropy_hex           = near_test_data[i][0];
    const char * mnemonic_expected     = near_test_data[i][1];
    const char * seed_hex_expected     = near_test_data[i][2];

    int entropy_hex_len = strlen(entropy_hex);
    int entropy_bin_len = entropy_hex_len / 2;

    // cout 
    //   << entropy_hex << "," 
    //   << entropy_bin_len * 8 << "bit," 
    //   << mnemonic_expected << "," 
    //   << seed_hex_expected << "," 
    //   << endl;
    LOG_DBG("entropy_hex: %s, entropy_bin_len: %d, mnemonic_expected: %s, seed_hex_expected: %s",
            entropy_hex, entropy_bin_len * 8, mnemonic_expected, seed_hex_expected);

    // convert entropy to binary
    uint8_t entropy_bin[32];
    if (!crypt0_hex2bin(entropy_hex, entropy_hex_len, entropy_bin, entropy_bin_len)) {
      LOG_ERR("crypt0_hex2bin failed");
      return false;
    }


    // convert binary entropy to mnemonic
    char mnemonic[1024];
    bzero(mnemonic, 1024);
    int mnemonic_len = 
      crypt0_bip39_entropy_to_mnemonic_en(entropy_bin, entropy_bin_len, 
                                          (uint8_t *)mnemonic, 1024);
    if (strcmp(mnemonic_expected, mnemonic) != 0) {
      LOG_ERR("wrong mnemonic:\n\t%s\n\t%s",
          mnemonic, mnemonic_expected);
      return false;
    }

    uint16_t mnemonic_int[24];
    uint8_t entropy_check[32];
    bzero(entropy_check, 32);
    char entropy_check_hex[65];
    bzero(entropy_check_hex, sizeof(entropy_check_hex));
    memset(mnemonic_int, 0, sizeof(mnemonic_int));

    int mnemonic_words = mnemonic_to_int_array(mnemonic, mnemonic_int);

    crypt0_bip39_mnemonic_to_entropy(mnemonic_int, mnemonic_words,
        entropy_check, entropy_bin_len);

    if (memcmp(entropy_check, entropy_bin, entropy_bin_len) != 0) {
      crypt0_bin2hex(entropy_check, entropy_bin_len, 
          entropy_check_hex, entropy_bin_len * 2);
      LOG_ERR("wrong mnemonic to entropy:\n\t[%s], expected:\n\t[%s]", 
          entropy_check_hex, entropy_hex);
      return false;
    }

    // generated seed from entropy
    uint8_t seed[64];
    bzero(seed, 64);
    int res = crypt0_bip39_mnemonic_to_seed((const uint8_t *)mnemonic, mnemonic_len, seed, 64);
    if (res != CRYPT0_OK) {
      LOG_ERR("crypt0_bip39_mnemonic_to_seed failed: %d", res);
      return false;
    }

    // convert to hex and check it
    char seed_hex[129];
    bzero(seed_hex, 129);
    crypt0_bin2hex(seed, 64, seed_hex, 129);
    if (strncmp(seed_hex_expected, seed_hex, 128) != 0) {
      LOG_ERR("wrong seed:\n\t[%s]\n\t[%s]", seed_hex, seed_hex_expected);
      return false;
    }

    // convert seed to eth address
    uint8_t secret[64];
    if (!crypt0_near_priv_from_seed(seed, secret)) {
      LOG_ERR("crypt0_near_priv_from_seed failed");
      return false;
    }
    char secret_hex[129];

    uint8_t pubkey[32];
    int ret = crypt0_ed25519_public_key(secret, 32, pubkey, 32);

    char pubkey_hex[65];
    crypt0_bin2hex(secret, 32, secret_hex, 65);
    crypt0_bin2hex(pubkey, 32, pubkey_hex, 65);

    if (strcmp(pubkey_hex, near_test_data[i][3]) != 0) {
      LOG_ERR("wrong pubkey:\n\texpected: [%s]\n\tgot: [%s]", near_test_data[i][3], pubkey_hex);
      return false;
    }
    LOG_DBG("passed");
  }

  return true;
}

int main(void) {
  if (near_test()) {
    LOG_DBG("near_test passed");
    return 0;
  } else {
    LOG_DBG("near_test failed");
    return 1;
  }
}

