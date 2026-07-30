#include <string.h>

#include "crypt0.h"
#include "crypt0_bip39.h"
#include "crypt0_bip32.h"

#include "crypt0pro_psbt_parse.h"
#include "crypt0pro_psbt.h"

#include <crypt0_log.h>
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-variable"
LOG_MODULE_REGISTER(test_psbt, LOG_LEVEL_DBG);
#pragma GCC diagnostic pop

//const char * call_data_hex = "70736274ff0100710200000001f7c0f2832d7ca70827bf2718eea5ec96ec565badd974309ab821c6f6cdb489bd0100000000fdffffff02e8030000000000001600149faf9149a9c91943e900a9917766ed9174acabb99c432f00000000001600146a44cf0f3eb64c0deb7cb889bc8a326e59efee27b4cb3d000001011f4c482f0000000000160014ddd5708df48be3bebcf26adb9ba2c8721865ef190100fd070202000000000103f6d10b990e44e9503d1e19fce266f19777a8535ceb30504d450332ad8980ea280100000000fdffffffa420ad720fc77b8c651716b04b6f9cfe14e32bf086eb49ab88281d44604f2e660100000000fdffffffd1179236bdbfeca9e99898ed16560568d867c1d64929157e20a0809f038c9ad30000000000fdffffff02e803000000000000160014e091b4735dcf900e1b6dcf62ba093647571425a24c482f0000000000160014ddd5708df48be3bebcf26adb9ba2c8721865ef190247304402207b53f6a25d4b29f6ace5150f3ce50409dd102603bd62f2e8fc817ec684e7eca202202e343e5078b794ea70bef199c2f69c9d0c63efe8de9350d6969dd22a69e2c5d301210286f65b68b41625ef6b09d08abc9dc6c4cfab2dac6785d2a85ae094c9fc9e0a370247304402205fbe74e0778494112d162b238a527837d3a312fe015e7f248616e6b84febbfe902200c4b2c1eaaf782bc7ec45364ea3269ae02e10505114ec829e914e3298ec052fb01210286f65b68b41625ef6b09d08abc9dc6c4cfab2dac6785d2a85ae094c9fc9e0a370248304502210088bd6055415405f57546497b958df8e5295109413bd6fdcf7507b27a72de7a0a022039bb59e2f7285153d8898a6890d46db7656c47af3613e4b88bf5fcebd099132501210286f65b68b41625ef6b09d08abc9dc6c4cfab2dac6785d2a85ae094c9fc9e0a37400a3d002206039997a4487964f1b10be88da19036941a27d0cd07133f9a329a660bf2cc26e322180f0a099254000080010000800000008001000000000000000022020366f90320f4cca13aeaa5532c9b96b23bb5e79b8cc9e26869f14097cb0b0deec0180f0a0992540000800100008000000080000000001400000000220203b1b1d5fd391a9282c94da9ebfa479b84abaf83f1e859e5d79797447c51cf3d86180f0a0992540000800100008000000080010000000100000000";
//const char * call_data_hex = "70736274ff01009a02000000027093239e564367d921b48c055dbe5e5b521959388aee57275088c83b0335253a0000000000fdfffffff7c0f2832d7ca70827bf2718eea5ec96ec565badd974309ab821c6f6cdb489bd0000000000fdffffff02bc020000000000001600147bda1d18b14963aa7100ac175ec96349d34ac9fee8030000000000001600146ba54a10452da09b6b9508b4721ac07a16ea12f5ec2d3e000001011fe8030000000000001600149faf9149a9c91943e900a9917766ed9174acabb90100df02000000000101f7c0f2832d7ca70827bf2718eea5ec96ec565badd974309ab821c6f6cdb489bd0100000000fdffffff02e8030000000000001600149faf9149a9c91943e900a9917766ed9174acabb99c432f00000000001600146a44cf0f3eb64c0deb7cb889bc8a326e59efee2702483045022100c1d1f26f931b00a04b52b182e3de8f3f9df4e1c39c5a10cf5e7ab6bd76db3f08022022aa42b39fe13730d54dd1e1badcfcfbf65f5929210da81d7f2d955f9421c76f0121039997a4487964f1b10be88da19036941a27d0cd07133f9a329a660bf2cc26e322b4cb3d0022060366f90320f4cca13aeaa5532c9b96b23bb5e79b8cc9e26869f14097cb0b0deec0180f0a099254000080010000800000008000000000140000000001011fe803000000000000160014e091b4735dcf900e1b6dcf62ba093647571425a20100fd070202000000000103f6d10b990e44e9503d1e19fce266f19777a8535ceb30504d450332ad8980ea280100000000fdffffffa420ad720fc77b8c651716b04b6f9cfe14e32bf086eb49ab88281d44604f2e660100000000fdffffffd1179236bdbfeca9e99898ed16560568d867c1d64929157e20a0809f038c9ad30000000000fdffffff02e803000000000000160014e091b4735dcf900e1b6dcf62ba093647571425a24c482f0000000000160014ddd5708df48be3bebcf26adb9ba2c8721865ef190247304402207b53f6a25d4b29f6ace5150f3ce50409dd102603bd62f2e8fc817ec684e7eca202202e343e5078b794ea70bef199c2f69c9d0c63efe8de9350d6969dd22a69e2c5d301210286f65b68b41625ef6b09d08abc9dc6c4cfab2dac6785d2a85ae094c9fc9e0a370247304402205fbe74e0778494112d162b238a527837d3a312fe015e7f248616e6b84febbfe902200c4b2c1eaaf782bc7ec45364ea3269ae02e10505114ec829e914e3298ec052fb01210286f65b68b41625ef6b09d08abc9dc6c4cfab2dac6785d2a85ae094c9fc9e0a370248304502210088bd6055415405f57546497b958df8e5295109413bd6fdcf7507b27a72de7a0a022039bb59e2f7285153d8898a6890d46db7656c47af3613e4b88bf5fcebd099132501210286f65b68b41625ef6b09d08abc9dc6c4cfab2dac6785d2a85ae094c9fc9e0a37400a3d0022060238c40038fb2aed1650dbc56cd5cea90a2dbcac79fbf65976993e3a3935f5b8f5180f0a0992540000800100008000000080000000000100000000220203d6f715237df869b0d043ea14ba32b09aca116edd67994144a615a6e6c32535b9180f0a099254000080010000800000008001000000020000000000";
//const char * call_data_hex = "70736274ff01009a02000000027093239e564367d921b48c055dbe5e5b521959388aee57275088c83b0335253a0000000000fdfffffff7c0f2832d7ca70827bf2718eea5ec96ec565badd974309ab821c6f6cdb489bd0000000000fdffffff02bc020000000000001600147bda1d18b14963aa7100ac175ec96349d34ac9fee8030000000000001600146ba54a10452da09b6b9508b4721ac07a16ea12f5ec2d3e000001011fe8030000000000001600149faf9149a9c91943e900a9917766ed9174acabb90100df02000000000101f7c0f2832d7ca70827bf2718eea5ec96ec565badd974309ab821c6f6cdb489bd0100000000fdffffff02e8030000000000001600149faf9149a9c91943e900a9917766ed9174acabb99c432f00000000001600146a44cf0f3eb64c0deb7cb889bc8a326e59efee2702483045022100c1d1f26f931b00a04b52b182e3de8f3f9df4e1c39c5a10cf5e7ab6bd76db3f08022022aa42b39fe13730d54dd1e1badcfcfbf65f5929210da81d7f2d955f9421c76f0121039997a4487964f1b10be88da19036941a27d0cd07133f9a329a660bf2cc26e322b4cb3d0022060366f90320f4cca13aeaa5532c9b96b23bb5e79b8cc9e26869f14097cb0b0deec0180f0a099254000080010000800000008000000000140000000001011fe803000000000000160014e091b4735dcf900e1b6dcf62ba093647571425a20100fd070202000000000103f6d10b990e44e9503d1e19fce266f19777a8535ceb30504d450332ad8980ea280100000000fdffffffa420ad720fc77b8c651716b04b6f9cfe14e32bf086eb49ab88281d44604f2e660100000000fdffffffd1179236bdbfeca9e99898ed16560568d867c1d64929157e20a0809f038c9ad30000000000fdffffff02e803000000000000160014e091b4735dcf900e1b6dcf62ba093647571425a24c482f0000000000160014ddd5708df48be3bebcf26adb9ba2c8721865ef190247304402207b53f6a25d4b29f6ace5150f3ce50409dd102603bd62f2e8fc817ec684e7eca202202e343e5078b794ea70bef199c2f69c9d0c63efe8de9350d6969dd22a69e2c5d301210286f65b68b41625ef6b09d08abc9dc6c4cfab2dac6785d2a85ae094c9fc9e0a370247304402205fbe74e0778494112d162b238a527837d3a312fe015e7f248616e6b84febbfe902200c4b2c1eaaf782bc7ec45364ea3269ae02e10505114ec829e914e3298ec052fb01210286f65b68b41625ef6b09d08abc9dc6c4cfab2dac6785d2a85ae094c9fc9e0a370248304502210088bd6055415405f57546497b958df8e5295109413bd6fdcf7507b27a72de7a0a022039bb59e2f7285153d8898a6890d46db7656c47af3613e4b88bf5fcebd099132501210286f65b68b41625ef6b09d08abc9dc6c4cfab2dac6785d2a85ae094c9fc9e0a37400a3d0022060238c40038fb2aed1650dbc56cd5cea90a2dbcac79fbf65976993e3a3935f5b8f5180f0a0992540000800100008000000080000000000100000000220203d6f715237df869b0d043ea14ba32b09aca116edd67994144a615a6e6c32535b9180f0a099254000080010000800000008001000000020000000000";
const char * call_data_hex = "70736274ff0100c30200000003f6d10b990e44e9503d1e19fce266f19777a8535ceb30504d450332ad8980ea280100000000fdffffffa420ad720fc77b8c651716b04b6f9cfe14e32bf086eb49ab88281d44604f2e660100000000fdffffffd1179236bdbfeca9e99898ed16560568d867c1d64929157e20a0809f038c9ad30000000000fdffffff02e803000000000000160014e091b4735dcf900e1b6dcf62ba093647571425a24c482f0000000000160014ddd5708df48be3bebcf26adb9ba2c8721865ef19400a3d000001011fa0860100000000001600143b8708c9a3444373947262ba2b68d241ff769b210100de0100000001d1179236bdbfeca9e99898ed16560568d867c1d64929157e20a0809f038c9ad3010000006a4730440220412a474bc790f34d86a450800e8b0112d199c40eafb7d52390b5bf5c4adec5230220226a824c582a4a0bfba5d03397ad8cff84fa6c96b5550a61202b37215610a92f0121020efd274a805545974adfdca5f2b27b7bcd43f77d9b08ea77b0ecaebc0665522effffffff029239be05000000001976a9144767edb6dbcd558db92dc7094ad29e88ff65af6b88aca0860100000000001600143b8708c9a3444373947262ba2b68d241ff769b210000000022060286f65b68b41625ef6b09d08abc9dc6c4cfab2dac6785d2a85ae094c9fc9e0a37180f0a099254000080010000800000008000000000000000000001011f80841e00000000001600143b8708c9a3444373947262ba2b68d241ff769b210100df0100000001f6d10b990e44e9503d1e19fce266f19777a8535ceb30504d450332ad8980ea28000000006b4830450221008e982501e3e8497aa34ce2bbb0c5c64404ce2a14f4ff7385eea67313f16887de02207d59946a44c95c216cd621a8555118ab06707b587e3b97daef9efcdf99c1803c012102fdd11ad6fc027293a0b5c3e1f0377089c069f1edf2002420483baee9aaada550ffffffff02b7139d05000000001976a914fa691a473a2960502d863d7482ede3a9db03e69688ac80841e00000000001600143b8708c9a3444373947262ba2b68d241ff769b210000000022060286f65b68b41625ef6b09d08abc9dc6c4cfab2dac6785d2a85ae094c9fc9e0a37180f0a099254000080010000800000008000000000000000000001011f40420f00000000001600143b8708c9a3444373947262ba2b68d241ff769b210100de010000000127f61409210c20a31d790c1c8f03af5136dfa67dc4090b543b9a7c184a72deaa000000006a47304402205bf37dd10f06b190ab1cd40a59de896f7c4060003ad58539c4e047b36c2390de02204030cd898f6a55508b73ccaf8a1353888756836face5a4c485df665daaee36af0121029f052de93b5b74756880836f6c4462669e3e47747aba5b592290e8861bea9b54ffffffff0240420f00000000001600143b8708c9a3444373947262ba2b68d241ff769b2156cec105000000001976a9144bf7aa2dc5c9289de4c9b9dbecd765321e9f80d788ac0000000022060286f65b68b41625ef6b09d08abc9dc6c4cfab2dac6785d2a85ae094c9fc9e0a37180f0a099254000080010000800000008000000000000000000022020238c40038fb2aed1650dbc56cd5cea90a2dbcac79fbf65976993e3a3935f5b8f5180f0a09925400008001000080000000800000000001000000002202039997a4487964f1b10be88da19036941a27d0cd07133f9a329a660bf2cc26e322180f0a0992540000800100008000000080010000000000000000";
const char * test_seed_text = "zero zero zero zero zero zero zero zero zero zero zero zoo";

void print_btc_transaction(const btc_transaction_t *tx) {

  LOG_DBG("BTC Transaction Version: %d", tx->version);

  LOG_DBG("Input Count: %d", tx->inputs_count);
  for (int i = 0; i < tx->inputs_count; i++) {
    LOG_DBG("Input %d:", i);
    LOG_HEXDUMP_DBG(tx->inputs[i].script_sig, 107, "  Script Sig");
    LOG_DBG("  Sequence: %u", tx->inputs[i].sequence);
    LOG_DBG("  Index: %u", tx->inputs[i].index);
  }

  LOG_DBG("Output Count: %d", tx->outputs_count);
  for (int i = 0; i < tx->outputs_count; i++) {
    LOG_DBG("Output %d:", i);
    LOG_DBG("  Value: %llu", tx->outputs[i].value);
    LOG_HEXDUMP_DBG(tx->outputs[i].script_pubkey, 22, "  Script PubKey");
    // LOG_DBG("  Script PubKey: %s", tx->outputs[i].script_pubkey);
  }

  LOG_DBG("Locktime: %d", tx->nLocktime);
}

void print_bip(const bip_path_data *bip) {
  LOG_DBG("Purpose: %u", bip->purpose - 0x80000000);
  LOG_DBG("Coin Type: %u", bip->coin_type - 0x80000000);
  LOG_DBG("Account: %u", bip->account - 0x80000000);
  LOG_DBG("Change: %u", bip->change);
  LOG_DBG("Address Index: %u", bip->address_index);
}

int create_priv_key(const uint8_t * m_seed, const bip_path_data * path, uint8_t * priv) {
  static uint8_t secret[CRYPT0_BIP32_SECRET_BYTES];
	crypt0_bip32_seed_to_secret(m_seed, secret);

	crypt0_bip32_derive_secret_index(secret, path->purpose);
	crypt0_bip32_derive_secret_index(secret, path->coin_type);
	crypt0_bip32_derive_secret_index(secret, path->account);
	crypt0_bip32_derive_secret_index(secret, path->change);
	crypt0_bip32_derive_secret_index(secret, path->address_index);

  memcpy(priv, secret, 32);

  return 0;
}

// bool test_psbt_parse()
// {
//   uint8_t call_data[36000];
//   int data_len = strlen(call_data_hex) / 2;
//   crypt0_hex2bin(call_data_hex, strlen(call_data_hex), call_data, data_len);
  
//   PSBT_t psbt;
//   memset(&psbt, 0, sizeof(PSBT_t));

//   parsed_psbt_t req;

//   if (crypt0pro_parse_psbt(call_data, data_len, &psbt, &req) == -1) {
//     LOG_ERR("Failed to parse PSBT_t");
//     return false;
//   } else {
//     LOG_DBG("PSBT_t parsed successfully!\n");
    
//     uint8_t test_seed[64];
//     bzero(test_seed, 64);

//     int res = crypt0_bip39_mnemonic_to_seed((const uint8_t *)test_seed_text, strlen(test_seed_text), test_seed, 64);
//     if (res != CRYPT0_OK) {
//       LOG_ERR("crypt0_bip39_mnemonic_to_seed failed: %d", res);
//       return false;
//     }

//     if (crypt0pro_parse_psbt_key_values(&psbt, &req, test_seed) == -1) {
//       LOG_ERR("Failed to parse PSBT key values");
//       return false;
//     }

//     print_btc_transaction(req.btc_tx);

//     crypt0pro_free_psbt(&psbt);

//     crypt0pro_parsed_psbt_free(&req);
//   }

//   return true;
// }

// bool test_psbt_sign() {
//   uint8_t call_data[36000];
//   int data_len = strlen(call_data_hex) / 2;
//   crypt0_hex2bin(call_data_hex, strlen(call_data_hex), call_data, data_len);
  
//   PSBT_t psbt;
//   memset(&psbt, 0, sizeof(PSBT_t));

//   parsed_psbt_t req;

//   if (crypt0pro_parse_psbt(call_data, data_len, &psbt, &req) == -1) {
//     LOG_ERR("Failed to parse PSBT_t");
//     return false;
//   } else {
//     LOG_DBG("PSBT_t parsed successfully!\n");
    
//     uint8_t test_seed[64];
//     bzero(test_seed, 64);

//     int res = crypt0_bip39_mnemonic_to_seed((const uint8_t *)test_seed_text, strlen(test_seed_text), test_seed, 64);
//     if (res != CRYPT0_OK) {
//       LOG_ERR("crypt0_bip39_mnemonic_to_seed failed: %d", res);
//       return false;
//     }

//     if (crypt0pro_parse_psbt_key_values(&psbt, &req, test_seed) == -1) {
//       LOG_ERR("Failed to parse PSBT key values");
//       return false;
//     }
//     for (int i = 0; i < req.btc_tx->inputs_count; i++) {
//       LOG_DBG("Signing input %d", i);
//       uint8_t priv[32];
//       create_priv_key(test_seed, &req.inputs[i].bip, priv);
//       if (crypt0pro_psbt_input_sign(&req, i, priv) != 0) {
//         LOG_ERR("Failed to sign PSBT");
//         return false;
//       }
//     }

//     crypt0pro_free_psbt(&psbt);

//     return true;
//   }
//   return true;
// }

// bool test_psbt_serialize() {
//   uint8_t call_data[36000];
//   int data_len = strlen(call_data_hex) / 2;
//   crypt0_hex2bin(call_data_hex, strlen(call_data_hex), call_data, data_len);
  
//   PSBT_t psbt;
//   memset(&psbt, 0, sizeof(PSBT_t));

//   parsed_psbt_t req;
//   if (crypt0pro_parse_psbt(call_data, data_len, &psbt, &req) == -1) {
//     LOG_ERR("Failed to parse PSBT_t");
//     return false;
//   } else {
//     LOG_DBG("PSBT_t parsed successfully!\n");
    
//     uint8_t test_seed[64];
//     bzero(test_seed, 64);

//     int res = crypt0_bip39_mnemonic_to_seed((const uint8_t *)test_seed_text, strlen(test_seed_text), test_seed, 64);
//     if (res != CRYPT0_OK) {
//       LOG_ERR("crypt0_bip39_mnemonic_to_seed failed: %d", res);
//       return false;
//     }

//     if (crypt0pro_parse_psbt_key_values(&psbt, &req, test_seed) == -1) {
//       LOG_ERR("Failed to parse PSBT key values");
//       return false;
//     }
//     crypt0pro_free_psbt(&psbt);

//     uint8_t * serialized_bytes = malloc(36000);
//     int serialized_len = crypt0pro_psbt_serialize(&req, &serialized_bytes);
//     if (serialized_len == -1) {
//       LOG_ERR("Failed to serialize PSBT");
//       return false;
//     }
//     char * serialized_hex = (char *)malloc(serialized_len * 2 + 1);
//     crypt0_bin2hex(serialized_bytes, serialized_len, serialized_hex, serialized_len * 2 + 1);
//     LOG_DBG("Serialized PSBT: %s", serialized_hex);
//     if (strcmp(serialized_hex, call_data_hex) != 0) {
//       LOG_ERR("Serialized PSBT does not match original PSBT");
//       return false;
//     }
//     free(serialized_hex);
//     free(serialized_bytes);
//   }
//   return true;
// }

bool test_psbt_deserialize_new() {
  uint8_t call_data[36000];
  int data_len = strlen(call_data_hex) / 2;
  crypt0_hex2bin(call_data_hex, strlen(call_data_hex), call_data, data_len);

  parsed_psbt_t req;

  uint8_t test_seed[64];
  bzero(test_seed, 64);

  int res = crypt0_bip39_mnemonic_to_seed((const uint8_t *)test_seed_text, strlen(test_seed_text), test_seed, 64);
  if (res != CRYPT0_OK) {
    LOG_ERR("crypt0_bip39_mnemonic_to_seed failed: %d", res);
    return false;
  }

  if (crypt0pro_psbt_deserialize(call_data, data_len, &req, test_seed) == -1) {
    LOG_ERR("Failed to deserialize PSBT");
    return false;
  } else {
    LOG_DBG("PSBT_t deserialized successfully!\n");
    print_btc_transaction(req.btc_tx);
    crypt0pro_parsed_psbt_free(&req);
  }
  return true;
}

bool test_psbt_deserialize_and_serialize_new() {
  uint8_t call_data[36000];
  int data_len = strlen(call_data_hex) / 2;
  crypt0_hex2bin(call_data_hex, strlen(call_data_hex), call_data, data_len);

  parsed_psbt_t req;

  uint8_t test_seed[64];
  bzero(test_seed, 64);

  int res = crypt0_bip39_mnemonic_to_seed((const uint8_t *)test_seed_text, strlen(test_seed_text), test_seed, 64);
  if (res != CRYPT0_OK) {
    LOG_ERR("crypt0_bip39_mnemonic_to_seed failed: %d", res);
    return false;
  }

  if (crypt0pro_psbt_deserialize(call_data, data_len, &req, test_seed) == -1) {
    LOG_ERR("Failed to deserialize PSBT");
    return false;
  } else {
    LOG_DBG("PSBT_t deserialized successfully!\n");
    //print_btc_transaction(req.btc_tx);
    uint8_t * serialized_bytes = malloc(36000);
    int serialized_len = crypt0pro_psbt_serialize(&req, &serialized_bytes);
    if (serialized_len == -1) {
      LOG_ERR("Failed to serialize PSBT");
      return false;
    }
    char * serialized_hex = (char *)malloc(serialized_len * 2 + 1);
    crypt0_bin2hex(serialized_bytes, serialized_len, serialized_hex, serialized_len * 2 + 1);
    LOG_DBG("Serialized PSBT: %s", serialized_hex);
    if (strcmp(serialized_hex, call_data_hex) != 0) {
      LOG_ERR("Serialized PSBT does not match original PSBT");
      return false;
    }
    crypt0pro_parsed_psbt_free(&req);
  }
  return true;
}

bool test_psbt_sign_and_serialize_new() {
  uint8_t call_data[36000];
  int data_len = strlen(call_data_hex) / 2;
  crypt0_hex2bin(call_data_hex, strlen(call_data_hex), call_data, data_len);

  parsed_psbt_t req;
  uint8_t test_seed[64];
  bzero(test_seed, 64);

  int res = crypt0_bip39_mnemonic_to_seed((const uint8_t *)test_seed_text, strlen(test_seed_text), test_seed, 64);
  if (res != CRYPT0_OK) {
    LOG_ERR("crypt0_bip39_mnemonic_to_seed failed: %d", res);
    return false;
  }

  if (crypt0pro_psbt_deserialize(call_data, data_len, &req, test_seed) == -1) {
    LOG_ERR("Failed to deserialize PSBT");
    return false;
  }
  for (int i = 0; i < req.btc_tx->inputs_count; i++) {
    LOG_DBG("Signing input %d", i);
    uint8_t priv[32];
    create_priv_key(test_seed, &req.inputs[i].bip, priv);
    char priv_hex[65];
    crypt0_bin2hex(priv, 32, priv_hex, 65);
    LOG_DBG("Private key: %s", priv_hex);
    if (crypt0pro_psbt_input_sign(&req, i, priv) != 0) {
      LOG_ERR("Failed to sign PSBT");
      return false;
    }
  }
  
  uint8_t * serialized_bytes = malloc(36000);
  int serialized_len = crypt0pro_psbt_finalize(&req, &serialized_bytes);
  if (serialized_len == -1) {
    LOG_ERR("Failed to serialize PSBT");
    return false;
  }
  char * serialized_hex = (char *)malloc(serialized_len * 2 + 1);
  crypt0_bin2hex(serialized_bytes, serialized_len, serialized_hex, serialized_len * 2 + 1);
  LOG_DBG("Serialized PSBT: %s", serialized_hex);
  free(serialized_hex);
  if (!extract_transaction_from_psbt(&req)) {
    LOG_ERR("Failed to extract transaction from PSBT");
    return false;
  }
  free(serialized_bytes);
  return true;
}

int main() {
  // if (!test_psbt_parse())
  //   return 1;
  // if (!test_psbt_sign())
  //   return 1;
  // if (!test_psbt_serialize())
  //   return 1;
  // if (!test_psbt_sign_and_serialize())
  //   return 1;
  // if (!test_psbt_deserialize_new())
  //   return 1;
  if (!test_psbt_deserialize_and_serialize_new())
    return 1;
  if (!test_psbt_sign_and_serialize_new())
    return 1;
  return 0;
}