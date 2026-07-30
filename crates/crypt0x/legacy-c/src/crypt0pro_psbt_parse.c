#include <stdlib.h>
#include <string.h>

#include "crypt0pro_psbt_parse.h"
#include "crypt0pro_btc.h"
#include "crypt0.h"
#include "crypt0_bip32.h"
#include "crypt0_byteorder.h"
#include "crypt0_sha.h"

#include "crypt0_log.h"
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-variable"
LOG_MODULE_REGISTER(crypt0pro_psbt_parse, LOG_LEVEL_DBG);
#pragma GCC diagnostic pop

#define PSBT_UINT64_MAX 0xFFFFFFFFFFFFFFFFULL
/**
 * Reads a CompactSize unsigned integer from the buffer.
 */
uint64_t crypt0pro_psbt_read_compact_size(const uint8_t *buf, uint32_t *offset, uint32_t buf_len) {
    LOG_HEXDUMP_DBG(&buf[0], buf_len - *offset, "buf");
    if (*offset >= buf_len) {
        // Error: buffer too small
        return PSBT_UINT64_MAX;
    }

    uint8_t first = buf[*offset];
    LOG_HEXDUMP_DBG(&first, 1, "first byte");
    (*offset)++;

    if (first < 0xFD) {
        return first;
    } else if (first == 0xFD) {
        if (*offset + 2 > buf_len) {
            return PSBT_UINT64_MAX;
        }
        uint16_t val = buf[*offset] | (buf[*offset + 1] << 8);
        (*offset) += 2;
        return val;
    } else if (first == 0xFE) {
        if (*offset + 4 > buf_len) {
            return PSBT_UINT64_MAX;
        }
        uint32_t val = buf[*offset] | (buf[*offset + 1] << 8) |
                       (buf[*offset + 2] << 16) | (buf[*offset + 3] << 24);
        (*offset) += 4;
        return val;
    } else if (first == 0xFF) {
        if (*offset + 8 > buf_len) {
            return PSBT_UINT64_MAX;
        }
        uint64_t val = (uint64_t)buf[*offset] | ((uint64_t)buf[*offset + 1] << 8) |
                       ((uint64_t)buf[*offset + 2] << 16) | ((uint64_t)buf[*offset + 3] << 24) |
                       ((uint64_t)buf[*offset + 4] << 32) | ((uint64_t)buf[*offset + 5] << 40) |
                       ((uint64_t)buf[*offset + 6] << 48) | ((uint64_t)buf[*offset + 7] << 56);
        (*offset) += 8;
        return val;
    }
    return PSBT_UINT64_MAX; // Should not reach here
}

uint32_t crypt0pro_psbt_write_compact_size(uint8_t *buf, uint32_t *offset, uint64_t value) {
  if (value < 0xFD) {
      buf[*offset] = (uint8_t)value;
      (*offset) += 1;
      return 1;
  } else if (value <= 0xFFFF) {
      buf[*offset] = 0xFD;
      buf[*offset + 1] = (uint8_t)(value & 0xFF);
      buf[*offset + 2] = (uint8_t)((value >> 8) & 0xFF);
      (*offset) += 3;
      return 3;
  } else if (value <= 0xFFFFFFFFULL) {
      buf[*offset] = 0xFE;
      buf[*offset + 1] = (uint8_t)(value & 0xFF);
      buf[*offset + 2] = (uint8_t)((value >> 8) & 0xFF);
      buf[*offset + 3] = (uint8_t)((value >> 16) & 0xFF);
      buf[*offset + 4] = (uint8_t)((value >> 24) & 0xFF);
      (*offset) += 5;
      return 5;
  } else {
      buf[*offset] = 0xFF;
      buf[*offset + 1] = (uint8_t)(value & 0xFF);
      buf[*offset + 2] = (uint8_t)((value >> 8) & 0xFF);
      buf[*offset + 3] = (uint8_t)((value >> 16) & 0xFF);
      buf[*offset + 4] = (uint8_t)((value >> 24) & 0xFF);
      buf[*offset + 5] = (uint8_t)((value >> 32) & 0xFF);
      buf[*offset + 6] = (uint8_t)((value >> 40) & 0xFF);
      buf[*offset + 7] = (uint8_t)((value >> 48) & 0xFF);
      buf[*offset + 8] = (uint8_t)((value >> 56) & 0xFF);
      (*offset) += 9;
      return 9;
  }
}

/**
 * Reads a key-value pair from the buffer.
 */
int crypt0pro_psbt_read_key_value_pair(const uint8_t *buf, uint32_t *offset, uint32_t buf_len, PSBT_KeyValue *kv) {
    // Read key length
    uint64_t key_len = crypt0pro_psbt_read_compact_size(buf, offset, buf_len);
    //LOG_DBG("key_len: %llu", key_len);
    if (key_len == PSBT_UINT64_MAX) {
        LOG_ERR("Error reading key length");
        return -1; // Error reading key length
    }

    if (key_len == 0) {
        // Empty key indicates end of map
        return 1; // Signal end of map
    }

    if (*offset + key_len > buf_len) {
        LOG_ERR("key_len: %llu, offset: %d, buf_len: %d", key_len, *offset, buf_len);
        return -1; // Error: key data exceeds buffer
    }

    // Read key data
    kv->type = buf[*offset]; // First byte is key type
    //LOG_DBG("key type: %d", kv->type);
    (*offset)++;
    uint32_t key_data_len = key_len - 1;
    if (key_data_len > 0) {
        kv->key_data = (uint8_t *)malloc(key_data_len * sizeof(uint8_t *));
        if (!kv->key_data) return -1; // Memory allocation error
        memcpy(kv->key_data, buf + *offset, key_data_len);
        kv->key_data_len = key_data_len;
    } else {
        kv->key_data = NULL;
        kv->key_data_len = 0;
    }
    (*offset) += key_data_len;

    // Read value length
    uint64_t value_len = crypt0pro_psbt_read_compact_size(buf, offset, buf_len);
    //LOG_DBG("value_len: %llu", value_len);
    if (value_len == PSBT_UINT64_MAX) {
        if (kv->key_data) free(kv->key_data);
        return -1; // Error reading value length
    }

    if (*offset + value_len > buf_len) {
        if (kv->key_data) free(kv->key_data);
        LOG_ERR("value_len: %llu, offset: %d, buf_len: %d", value_len, *offset, buf_len);
        return -1; // Error: value data exceeds buffer
    }

    // Read value data
    kv->value_data = (uint8_t *)malloc(value_len * sizeof(uint8_t *));
    if (!kv->value_data) {
        if (kv->key_data) free(kv->key_data);
        return -1; // Memory allocation error
    }
    // //LOG_DBG("value_len: %llu, offset: %d, buf_len: %d", value_len, *offset, buf_len);
    // //LOG_DBG("buf + offset: %p", buf + *offset);
    // return -1;
    memcpy(kv->value_data, buf + *offset, value_len);
    kv->value_data_len = value_len;
    (*offset) += value_len;

    

    return 0; // Successfully read key-value pair
}

/**
 * Frees the allocated memory in the PSBT_t structure.
 */
void crypt0pro_free_psbt(PSBT_t *psbt) {
    // Free global map
    for (uint32_t i = 0; i < psbt->global_map.num_keyvalues; i++) {
        if (psbt->global_map.keyvalues[i].key_data) free(psbt->global_map.keyvalues[i].key_data);
        if (psbt->global_map.keyvalues[i].value_data) free(psbt->global_map.keyvalues[i].value_data);
    }
    free(psbt->global_map.keyvalues);

    // Free input maps
    for (uint32_t i = 0; i < psbt->num_inputs; i++) {
        PSBT_Map *map = &psbt->inputs[i];
        for (uint32_t j = 0; j < map->num_keyvalues; j++) {
            if (map->keyvalues[j].key_data) free(map->keyvalues[j].key_data);
            if (map->keyvalues[j].value_data) free(map->keyvalues[j].value_data);
        }
        free(map->keyvalues);
    }
    free(psbt->inputs);

    // Free output maps
    for (uint32_t i = 0; i < psbt->num_outputs; i++) {
        PSBT_Map *map = &psbt->outputs[i];
        for (uint32_t j = 0; j < map->num_keyvalues; j++) {
            if (map->keyvalues[j].key_data) free(map->keyvalues[j].key_data);
            if (map->keyvalues[j].value_data) free(map->keyvalues[j].value_data);
        }
        free(map->keyvalues);
    }
    free(psbt->outputs);
}

bool crypt0pro_same_xpub(uint8_t * derivation_path, uint32_t path_len, uint8_t * pub, uint32_t pub_len, const uint8_t * seed)
{
  if (path_len < 4 + 4*4) {
    LOG_ERR("Not enough path members");
    return -1;
  }

  ////LOG_HEXDUMP_DBG(derivation_path, path_len, "Derivation path");


  bip_path_data bip = {0};

  // crypt0pro_bip_from_keyvalue(derivation_path, &bip);

  int position = 4;
  bip.purpose = (derivation_path[position + 3] << 24) | (derivation_path[position + 2] << 16) | (derivation_path[position + 1] << 8) | (derivation_path[position]);

  position += 4;
  bip.coin_type = (derivation_path[position + 3] << 24) | (derivation_path[position + 2] << 16) | (derivation_path[position + 1] << 8) | (derivation_path[position]);

  position += 4;
  bip.account = (derivation_path[position + 3] << 24) | (derivation_path[position + 2] << 16) | (derivation_path[position + 1] << 8) | (derivation_path[position]);

  position += 4;
  bip.change = (derivation_path[position + 3] << 24) | (derivation_path[position + 2] << 16) | (derivation_path[position + 1] << 8) | (derivation_path[position]);

  position += 4;
  bip.address_index = (derivation_path[position + 3] << 24) | (derivation_path[position + 2] << 16) | (derivation_path[position + 1] << 8) | (derivation_path[position]);

  uint8_t wallet_pub[ACCOUNT_PKEY_LEN];
  
  //LOG_DBG("BIP standard: %u", bip.purpose - CRYPT0_BIP32_INDEX_HARDENED);
  //LOG_DBG("Coin: %u", bip.coin_type - CRYPT0_BIP32_INDEX_HARDENED);
  //LOG_DBG("Account: %u", bip.account - CRYPT0_BIP32_INDEX_HARDENED);
  //LOG_DBG("Change: %u", bip.change);
  //LOG_DBG("Index: %u", bip.address_index);

  if (pub_len == 33) {
    if (!crypt0pro_btc_pubkey_from_seed(seed, &bip, wallet_pub, 33)) {
      LOG_ERR("xpub generation error");
      return false;
    }
  } else if (pub_len == ACCOUNT_PKEY_LEN) {
    if (crypt0_bip32_seed_to_account_pubkey(seed, wallet_pub, bip.purpose, bip.coin_type, bip.account) == -1) {
      LOG_ERR("xpub generation error");
      return false;
    }
    //LOG_HEXDUMP_DBG(derivation_path, path_len, "Derivation path");
    if (memcmp(&wallet_pub[5], derivation_path, 4) != 0) {
      LOG_ERR("Fingerprints are not equal");
      //LOG_HEXDUMP_DBG(&wallet_pub[5], 4, "Wallet xpub fingerprint");
      //LOG_HEXDUMP_DBG(derivation_path, 4, "received xpub fingerprint");
      return false;
    }
  } else {
    LOG_ERR("Wrong xpub length");
    return false;
  }

  if (memcmp(wallet_pub, pub, pub_len) != 0) {
      LOG_ERR("pubs are not equal");
      //LOG_HEXDUMP_DBG(wallet_pub, pub_len, "Wallet pub");
      //LOG_HEXDUMP_DBG(pub, pub_len, "Received pub");
      return false;
    } else {
      return true;
    }
  return false;
}

int crypt0pro_bip_from_keyvalue(PSBT_KeyValue * KeyValue, bip_path_data * bip) {
  if (KeyValue->value_data_len < 4 + 4*4) {
    LOG_ERR("Not enough path members");
    return -1;
  }
  int position = 4;
  bip->purpose = (KeyValue->value_data[position + 3] << 24) | (KeyValue->value_data[position + 2] << 16) | (KeyValue->value_data[position + 1] << 8) | (KeyValue->value_data[position]);

  position += 4;
  bip->coin_type = (KeyValue->value_data[position + 3] << 24) | (KeyValue->value_data[position + 2] << 16) | (KeyValue->value_data[position + 1] << 8) | (KeyValue->value_data[position]);

  position += 4;
  bip->account = (KeyValue->value_data[position + 3] << 24) | (KeyValue->value_data[position + 2] << 16) | (KeyValue->value_data[position + 1] << 8) | (KeyValue->value_data[position]);

  position += 4;
  bip->change = (KeyValue->value_data[position + 3] << 24) | (KeyValue->value_data[position + 2] << 16) | (KeyValue->value_data[position + 1] << 8) | (KeyValue->value_data[position]);

  position += 4;
  bip->address_index = (KeyValue->value_data[position + 3] << 24) | (KeyValue->value_data[position + 2] << 16) | (KeyValue->value_data[position + 1] << 8) | (KeyValue->value_data[position]);

  return 0;
}

void crypt0_non_witness_free(psbt_non_witness_t * non_witness) {
  if (non_witness->vin) {
    free(non_witness->vin);
  }
  if (non_witness->vout) {
    free(non_witness->vout);
  }
}

void crypt0pro_parsed_psbt_free(parsed_psbt_t * req) {
  if (req->inputs) {
    for (int i = 0; i < req->inputs_count; i++) {
      crypt0_non_witness_free(&req->inputs[i].non_witness);
    }
    free(req->inputs);
  }
  if (req->outputs) {
    free(req->outputs);
  }
}

int parse_non_witness_vin(uint8_t *raw_tx, uint32_t tx_len, psbt_non_witness_vin * vin, uint8_t segwit_marker) {
  int ret = 0;
  memcpy(&vin->txid, raw_tx, 32);
  for (int i = 0; i < 16; i++) {  // Reverse txid
    uint8_t temp = vin->txid[i];
    vin->txid[i] = vin->txid[31 - i];
    vin->txid[31 - i] = temp;
  }
  //LOG_HEXDUMP_DBG(vin->txid, 32, "Txid");
  ret += 32;
  uint32_t prevout_index = crypt0_le32_to_cpu(*(uint32_t *)&raw_tx[ret]);
  // Previous output index (4 bytes, little-endian)
  memcpy(&vin->index, &prevout_index, 4);
  // uint32_t prevout_index = crypt0_le32_to_cpu(out->index);
  ret += 4;
  //LOG_DBG("Prevout index: %d", prevout_index);  
  if (segwit_marker > 0) {
    ret++; // Skip segwit flag
  } else {
    vin->script_len = raw_tx[ret++];
    //LOG_DBG("Script length: %d", vin->script_len);
    memcpy(vin->script_sig, &raw_tx[ret], vin->script_len);
    //LOG_HEXDUMP_DBG(vin->script_sig, vin->script_len, "ScriptSig");
    ret += vin->script_len;
  }
  vin->sequence = crypt0_le32_to_cpu(*(uint32_t *)&raw_tx[ret]); // TODO: check if works
  //LOG_DBG("Sequence: %u", vin->sequence);
  ret += 4;
  return ret;
}

int parse_non_witness_vout(uint8_t *raw_tx, uint32_t tx_len, psbt_non_witness_vout * vout) {
  int ret = 0;

  uint64_t amount;
  memcpy(&amount, raw_tx, 8);  // Amount (8 bytes)
  vout->amount = crypt0_le64_to_cpu(amount);
  ret += 8;

  vout->script_pubkey_len = raw_tx[ret++];
  memcpy(vout->script_pubkey, &raw_tx[ret], vout->script_pubkey_len);
  ret += vout->script_pubkey_len;
  return ret;
}

int parse_non_witness_btc_witness(uint8_t *raw_tx, uint32_t tx_len, btc_transaction_witness_t * btc_witness) {
  int ret = 0;
  btc_transaction_witness_t * w = btc_witness;
  w->items = raw_tx[ret++];
  w->sig_len = raw_tx[ret++];
  memcpy(w->sig, &raw_tx[ret], w->sig_len);
  ret += w->sig_len;
  w->pubkey_len = raw_tx[ret++];
  memcpy(w->pubkey, &raw_tx[ret], w->pubkey_len);
  ret += w->pubkey_len;
  return ret;
}

int parse_non_witness_utxo(uint8_t *raw_tx, uint32_t tx_len, psbt_non_witness_t * non_witness) {
  uint8_t segwit_marker = 0;
  if (tx_len < 10) return -1; // Sanity check
  non_witness->version = crypt0_le32_to_cpu(*(uint32_t *)&raw_tx[0]); // Version (4 bytes, little-endian)
  //LOG_DBG("Version: %d", non_witness->version);

  //LOG_HEXDUMP_DBG(raw_tx, tx_len, "Raw tx");

  uint32_t offset = 4; // Skip version 4 bytes
  if ((raw_tx[offset] == 0x00) && (raw_tx[offset + 1] == 0x01)) {
    segwit_marker = 1;
    offset += 2;
  } else if (raw_tx[offset] == 0x00) {
    LOG_ERR("Non-witness transaction has 0 inputs");
    return -1;
  }
  non_witness->vin_count = raw_tx[offset];
  //LOG_DBG("Input count: %d", non_witness->vin_count);
  offset += 1; // Skip input count
  if (non_witness->vin_count == 0) return -1;

  //LOG_DBG("Input count: %d", non_witness->vin_count);
  
  non_witness->vin = (psbt_non_witness_vin *)malloc(non_witness->vin_count * sizeof(psbt_non_witness_vin));
  if (!non_witness->vin) {
    return -1; // Memory allocation error
  }
  for (int i = 0; i < non_witness->vin_count; i++) {
    psbt_non_witness_vin * vin = &non_witness->vin[i];
    //LOG_DBG("Parsing vin %d", i);
    int ret = parse_non_witness_vin(&raw_tx[offset], tx_len - offset, vin, segwit_marker);
    if (ret == 0) {
      LOG_ERR("Error parsing non-witness vin");
      crypt0_non_witness_free(non_witness);
      return -1;
    }
    offset += ret;
  }

  // Output count (VarInt) - Assume 1-byte (simplify)
  uint8_t vout_count = raw_tx[offset++];
  if (vout_count == 0) return -1;

  //LOG_DBG("Output count: %d", vout_count);

  non_witness->vout = (psbt_non_witness_vout *)malloc(vout_count * sizeof(psbt_non_witness_vout));
  if (!non_witness->vout) {
    return -1; // Memory allocation error
  }
  non_witness->vout_count = crypt0_le32_to_cpu(vout_count);
  for (int i = 0; i < non_witness->vout_count; i++) {
    psbt_non_witness_vout * vout = &non_witness->vout[i];
    //LOG_DBG("Parsing vout %d", i);
    int ret = parse_non_witness_vout(&raw_tx[offset], tx_len - offset, vout);
    if (ret == 0) {
      LOG_ERR("Error parsing non-witness vout");
      crypt0_non_witness_free(non_witness);
      return -1;
    }
    offset += ret;
  }

  if (segwit_marker > 0) {
    non_witness->btc_witness = (btc_transaction_witness_t *)malloc(sizeof(btc_transaction_witness_t) * non_witness->vin_count);
    if (!non_witness->btc_witness) {
      return -1; // Memory allocation error
    }
    for (int i = 0; i < non_witness->vin_count; ++i) {
      int ret = parse_non_witness_btc_witness(&raw_tx[offset], tx_len - offset, &non_witness->btc_witness[i]);
      if (ret == 0) {
        LOG_ERR("Error parsing non-witness witness");
        crypt0_non_witness_free(non_witness);
        return -1;
      }
      offset += ret;
    }
  }
  non_witness->locktime = crypt0_le32_to_cpu(*(uint32_t *)&raw_tx[offset]);
  //LOG_DBG("Locktime: %d", non_witness->locktime);
  // offset += 4;
  if (!crypt0_sha256(&raw_tx[0], tx_len, non_witness->tx_hash, 32)) {
    LOG_ERR("Error hashing non-witness transaction");
    crypt0_non_witness_free(non_witness);
    return -1;
  }
  if (!crypt0_sha256(non_witness->tx_hash, 32, non_witness->tx_hash, 32)) {
    LOG_ERR("Error hashing non-witness transaction");
    crypt0_non_witness_free(non_witness);
    return -1;
  }
  for (int i = 0; i < 16; i++) {  // Reverse txhash
    uint8_t temp = non_witness->tx_hash[i];
    non_witness->tx_hash[i] = non_witness->tx_hash[31 - i];
    non_witness->tx_hash[31 - i] = temp;
  }
  memcpy(non_witness->serialized, raw_tx, tx_len);
  non_witness->serialized_len = tx_len;

  // output for debugging
  char tx_hex[tx_len * 2 + 1];
  crypt0_bin2hex(non_witness->serialized, non_witness->serialized_len, tx_hex, sizeof(tx_hex));
  //LOG_DBG("Non-witness tx: %s", tx_hex);
  //LOG_DBG("Non-witness tx len: %d", non_witness->serialized_len);
  // //LOG_HEXDUMP_DBG(non_witness->serialized, non_witness->serialized_len, "Serialized");
  return CRYPT0_OK;
}

int crypt0pro_psbt_deserialize_global_map(const uint8_t *buf, uint32_t buf_len, parsed_psbt_t *req) {
  uint32_t ret = 0;
  while (ret < buf_len || buf[ret] != 0x00) {
    if (buf[ret] == 0x00) {
      ++ret;
      break;
    }
    PSBT_KeyValue * KeyValue;
    KeyValue = (PSBT_KeyValue *)malloc(sizeof(PSBT_KeyValue));
    if (KeyValue == NULL) {
      LOG_ERR("Memory allocation error");
      return -1;
    }
    if (crypt0pro_psbt_read_key_value_pair(buf, &ret, buf_len, KeyValue) != 0) {
      LOG_ERR("Error deserializing key-value pair");
      free(KeyValue->key_data);
      free(KeyValue->value_data);
      free(KeyValue);
      return -1;
    }
    switch(KeyValue->type) {
      case PSBT_GLOBAL_UNSIGNED_TX:
        req->btc_tx = (btc_transaction_t *)crypt0_btc_transaction_parse(KeyValue->value_data, KeyValue->value_data_len);
        if (req->btc_tx == NULL) {
          LOG_ERR("Error parsing transaction");
          free(KeyValue->key_data);
          free(KeyValue->value_data);
          free(KeyValue);
          return -1;
        }
        req->btc_tx->serialized_len = KeyValue->value_data_len;
        req->btc_tx->serialized = (uint8_t *)malloc(req->btc_tx->serialized_len);
        if (req->btc_tx->serialized == NULL) {
          LOG_ERR("Memory allocation error");
          free(KeyValue->key_data);
          free(KeyValue->value_data);
          free(KeyValue);
          return -1;
        }
        memcpy(req->btc_tx->serialized, KeyValue->value_data, req->btc_tx->serialized_len);
        req->inputs_count = req->btc_tx->inputs_count;
        req->inputs = (psbt_input_t *)malloc(req->inputs_count * sizeof(psbt_input_t));
        if (req->inputs == NULL) {
          LOG_ERR("Memory allocation error");
          free(KeyValue->key_data);
          free(KeyValue->value_data);
          free(KeyValue);
          return -1;
        }
        req->outputs_count = req->btc_tx->outputs_count;
        req->outputs = (psbt_output_t *)malloc(req->outputs_count * sizeof(psbt_output_t));
        if (req->outputs == NULL) {
          LOG_ERR("Memory allocation error");
          free(KeyValue->key_data);
          free(KeyValue->value_data);
          free(KeyValue);
          return -1;
        }
        req->version = req->btc_tx->version;
        req->nLocktime = req->btc_tx->nLocktime;
        LOG_HEXDUMP_DBG(&buf[ret], buf_len - ret, "Buffer after global map");
        break;

      case PSBT_GLOBAL_XPUB:
        // Handle xpub
        break;

      default:
        LOG_ERR("Unknown key type: %d", KeyValue->type);
        break;
    }
  }
  return ret;
}

int crypt0pro_psbt_deserialize_input(const uint8_t *buf, uint32_t *offset, uint32_t buf_len, psbt_input_t *input, const uint8_t * seed) {
  LOG_HEXDUMP_DBG(buf, buf_len - *offset, "Buffer (inputs)");
  uint32_t ret = 0;
  input->witness.exists = 0;
  input->non_witness.exists = 0;
  input->has_bip = 0;
  uint64_t value;
  if (buf == NULL || offset == NULL || input == NULL) {
    return -1; // Invalid input
  }
  while (ret < buf_len || buf[*offset] != 0x00) {
    if (buf[*offset] == 0x00) {
      ++(*offset);
      break;
    }
    LOG_DBG("Parsing input key-value pair");
    PSBT_KeyValue * KeyValue = (PSBT_KeyValue *)malloc(sizeof(PSBT_KeyValue));
    if (KeyValue == NULL) {
      LOG_ERR("Memory allocation error");
      return -1;
    }
    if (crypt0pro_psbt_read_key_value_pair(buf, offset, buf_len, KeyValue) != 0) {
      LOG_ERR("Error deserializing key-value pair");
      free(KeyValue->key_data);
      free(KeyValue->value_data);
      free(KeyValue);
      return -1;
    }
    switch (KeyValue->type)
    {
    case PSBT_IN_NON_WITNESS_UTXO:
      if (parse_non_witness_utxo(KeyValue->value_data, KeyValue->value_data_len, &input->non_witness) != 0) {
        LOG_ERR("Error parsing non-witness transaction");
        return -1;
      }
      input->non_witness.exists = 1;
      input->non_witness.is_signed = 0;
      break;

    case PSBT_IN_WITNESS_UTXO:
      memcpy(&value, KeyValue->value_data, 8);
      input->witness.amount = crypt0_le64_to_cpu(value);

      input->witness.pubkey_len = KeyValue->value_data[8];
      memcpy(input->witness.pubkey, &KeyValue->value_data[9], KeyValue->value_data_len);

      input->witness.exists = 1;
      input->witness.is_signed = 0;

      break;

    case PSBT_IN_BIP32_DERIVATION:
      if (KeyValue->value_data_len < 4 + 4*4) {
        LOG_ERR("Not enough path members");
        return -1;
      }
    
      bip_path_data bip = {0};

      if (crypt0pro_bip_from_keyvalue(KeyValue, &bip) == -1) {
        LOG_ERR("Error parsing bip32 derivation");
        return -1;
      }

      memcpy(&input->bip, &bip, sizeof(bip_path_data));

      memcpy(&input->bip_pubkey, KeyValue->key_data, KeyValue->key_data_len);
      input->bip_pubkey_len = KeyValue->key_data_len;

      memcpy(&input->bip_fingerprint, KeyValue->value_data, 4);
 
      if (!crypt0pro_same_xpub(KeyValue->value_data, KeyValue->value_data_len, KeyValue->key_data, KeyValue->key_data_len, seed))
      { 
        LOG_ERR("Wrong input xpub");
        return -1;
      }
      input->has_bip = 1;
      break;

    default:
      LOG_ERR("This key type is not supported yet");
      return KEYTYPE_NOT_SUPPORTED;
    }
  }
  return ret;
}

int crypt0pro_psbt_deserialize_output(const uint8_t *buf, uint32_t *offset, uint32_t buf_len, psbt_output_t *output, const uint8_t * seed) {
  uint32_t ret = 0;
  if (buf == NULL || offset == NULL || output == NULL) {
    return -1; // Invalid input
  }
  while (ret < buf_len || buf[*offset] != 0x00) {
    if (buf[*offset] == 0x00) {
      ++(*offset);
      break;
    }
    LOG_DBG("Parsing output key-value pair");
    PSBT_KeyValue * KeyValue;
    KeyValue = (PSBT_KeyValue *)malloc(sizeof(PSBT_KeyValue));
    if (KeyValue == NULL) {
      LOG_ERR("Memory allocation error");
      return -1;
    }
    if (crypt0pro_psbt_read_key_value_pair(buf, offset, buf_len, KeyValue) != 0) {
      LOG_ERR("Error deserializing key-value pair");
      free(KeyValue->key_data);
      free(KeyValue->value_data);
      free(KeyValue);
      return -1;
    }
    switch (KeyValue->type)
    {
    case PSBT_OUT_AMOUNT:
      if (KeyValue->value_data_len > 8) {
        LOG_ERR("Wrong amount data len");
        return -1;
      }

      output->value = crypt0_le64_to_cpu(KeyValue->value_data);
      break;
    
    case PSBT_OUT_SCRIPT:
      if (KeyValue->value_data_len > 1) {
        LOG_ERR("Too long script");
        return -1;
      }
      output->script_len = KeyValue->value_data_len;
      memcpy(output->script_pubkey, KeyValue->value_data, output->script_len);
      break;
    
    case PSBT_OUT_BIP32_DERIVATION:
    LOG_DBG("PSBT_OUT_BIP32_DERIVATION branch. Output Key type: %d", KeyValue->type);
      if (KeyValue->value_data_len < 4 + 4*4) {
        LOG_ERR("Not enough path members");
        return -1;
      }
    
      bip_path_data bip = {0};

      if (crypt0pro_bip_from_keyvalue(KeyValue, &bip) == -1) {
        LOG_ERR("Error parsing bip32 derivation");
        return -1;
      }

      memcpy(&output->bip, &bip, sizeof(bip_path_data));

      LOG_HEXDUMP_DBG(&output->bip, sizeof(bip_path_data), "Output path");

      if (crypt0pro_same_xpub(KeyValue->value_data, KeyValue->value_data_len, KeyValue->key_data, KeyValue->key_data_len, seed)) {
        LOG_DBG("Same xpub");
      }

      memcpy(&output->bip_pubkey, KeyValue->key_data, KeyValue->key_data_len);
      output->bip_pubkey_len = KeyValue->key_data_len;

      LOG_HEXDUMP_DBG(output->bip_pubkey, output->bip_pubkey_len, "BIP pubkey");

      memcpy(&output->bip_fingerprint, KeyValue->value_data, 4);

      LOG_HEXDUMP_DBG(&output->bip_fingerprint, 4, "BIP fingerprint");

      output->has_bip = 1;
      break;
    default:
      LOG_DBG("Default branch. Output Key type: %d", KeyValue->type);
      break;
    }
  }
  return ret;
}

int crypt0pro_psbt_deserialize(const uint8_t *buf, uint32_t buf_len, parsed_psbt_t *req, const uint8_t * seed) {
  uint32_t offset = 0;
  if (buf == NULL || req == NULL) {
    return -1; // Invalid input
  }
  // Skip magic bytes
  if (buf_len < 5 || memcmp(buf, "psbt\xFF", 5) != 0) {
    LOG_ERR("Invalid PSBT magic bytes");
    return -1;
  }
  offset += 5;

  // Parse global map
  int ret = crypt0pro_psbt_deserialize_global_map(&buf[offset], buf_len, req);
  if (ret == 0) {
    LOG_ERR("Error parsing global map");
    return -1;
  }
  offset += ret;

  // Parse inputs
  for (int i = 0; i < req->inputs_count; ++i) {
    psbt_input_t *input = &req->inputs[i];
    ret = crypt0pro_psbt_deserialize_input(buf, &offset, buf_len, input, seed);
    if (ret != 0) {
      return -1;
    }
    offset += ret;
  }

  // Parse outputs
  LOG_DBG("Parsed %d inputs", req->inputs_count);
  for (int i = 0; i < req->outputs_count; ++i) {
    psbt_output_t *output = &req->outputs[i];
    LOG_DBG("Parsing output %d", i);
    ret = crypt0pro_psbt_deserialize_output(buf, &offset, buf_len, output, seed);
    if (ret != 0) {
      return -1;
    }
    offset += ret;
  }
  return 0;
}

int crypt0pro_psbt_serialize(parsed_psbt_t *req, uint8_t **raw_out) {
  if (!req || !raw_out) {
      return -1;  // Invalid input
  }

  uint32_t buffer_size = 2048;  // Estimate, adjust as needed
  uint8_t *buffer = malloc(buffer_size * sizeof(uint8_t *));
  if (!buffer) {
      return -1; // Memory allocation failure
  }
  uint32_t offset = 0;

  // Serialize magic bytes and separator
  memcpy(buffer + offset, "psbt\xFF", 5);
  offset += 5;

  // Serialize global fields (e.g., unsigned transaction)
  buffer[offset++] = 0x01;
  buffer[offset++] = PSBT_GLOBAL_UNSIGNED_TX;
  uint32_t tx_size = req->btc_tx->serialized_len;
  buffer[offset++] = tx_size;
  //LOG_DBG("Tx size: %d", tx_size);
  memcpy(buffer + offset, req->btc_tx->serialized, tx_size);
  offset += tx_size;
  buffer[offset++] = 0x00; // Separator
  // //LOG_HEXDUMP_DBG(buffer, offset, "Buffer");
  // return -1;
  
  // //LOG_HEXDUMP_DBG(buffer, offset, "Buffer");

  // Serialize inputs
  for (uint32_t i = 0; i < req->inputs_count; i++) {
      psbt_input_t *input = &req->inputs[i];
      // case PSBT_IN_WITNESS_UTXO
      if (input->witness.exists > 0) {
          buffer[offset++] = 0x01;
          buffer[offset++] = PSBT_IN_WITNESS_UTXO;
          //LOG_HEXDUMP_DBG(&input->witness.amount, sizeof(input->witness.amount), "Witness amount");
          //LOG_DBG("Input %d witness amount: %llu", i, req->inputs[i].witness.amount);
          crypt0pro_psbt_write_compact_size(buffer, &offset,  (uint64_t)sizeof(input->witness.amount) + 1 + input->witness.pubkey_len);
          // buffer[offset++] = sizeof(input->witness.amount) + 1 + input->witness.pubkey_len;
          ////LOG_DBG("sizeof(input->witness.amount): %lu", sizeof(input->witness.amount));
          //LOG_DBG("input->witness.pubkey_len: %d", input->witness.pubkey_len);
          //LOG_DBG("Length of witness utxo: 0x%x", buffer[offset]);
          //LOG_HEXDUMP_DBG(buffer, offset, "Buffer");
          //return -1;
          memcpy(buffer + offset, &input->witness.amount, sizeof(input->witness.amount));
          offset += sizeof(input->witness.amount);
          buffer[offset++] = input->witness.pubkey_len;
          memcpy(buffer + offset, input->witness.pubkey, input->witness.pubkey_len);
          offset += input->witness.pubkey_len;
      }
      // case PSBT_IN_NON_WITNESS_UTXO
      if (input->non_witness.exists > 0) {
          buffer[offset++] = 0x01;
          buffer[offset++] = PSBT_IN_NON_WITNESS_UTXO;
          LOG_DBG("Non witness size: 0x%x", input->non_witness.serialized_len);
          crypt0pro_psbt_write_compact_size(buffer, &offset, (uint64_t)input->non_witness.serialized_len);
          memcpy(buffer + offset, input->non_witness.serialized, input->non_witness.serialized_len);
          offset += input->non_witness.serialized_len;
      }
      // case PSBT_IN_FINAL_SCRIPTSIG
      if (input->non_witness.is_signed > 0) {
          buffer[offset++] = 0x01;
          buffer[offset++] = PSBT_IN_FINAL_SCRIPTSIG;
          buffer[offset++] = input->non_witness.final_script_sig_len;
          memcpy(buffer + offset, input->non_witness.final_script_sig, input->non_witness.final_script_sig_len);
          offset += input->non_witness.final_script_sig_len;
      }
      // case PSBT_IN_FINAL_SCRIPTWITNESS
      if (input->witness.is_signed > 0) {
          buffer[offset++] = 0x01;
          buffer[offset++] = PSBT_IN_FINAL_SCRIPTWITNESS;
          buffer[offset++] = input->witness.final_witness_sig_len;
          memcpy(buffer + offset, input->witness.final_witness_sig, input->witness.final_witness_sig_len);
          offset += input->witness.final_witness_sig_len;
      }
      // case PSBT_IN_BIP32_DERIVATION
      buffer[offset++] = input->bip_pubkey_len + 1;
      buffer[offset++] = PSBT_IN_BIP32_DERIVATION;
      memcpy(buffer + offset, &input->bip_pubkey, input->bip_pubkey_len);
      offset += input->bip_pubkey_len;
      uint32_t derivation_size = sizeof(input->bip);
      buffer[offset++] = derivation_size + sizeof(input->bip_fingerprint);
      memcpy(buffer + offset, &input->bip_fingerprint, 4);
      offset += 4;
      memcpy(buffer + offset, &input->bip, derivation_size);
      offset += derivation_size;
      buffer[offset++] = 0x00; // Separator
  }

  //LOG_HEXDUMP_DBG(buffer, offset, "Buffer");

  // Serialize outputs
  for (uint32_t i = 0; i < req->outputs_count; i++) {
      psbt_output_t *output = &req->outputs[i];
      if (output->has_bip == 0) {
        buffer[offset++] = 0x00;
        continue;
      }
      buffer[offset++] = output->bip_pubkey_len + 1; // Length of the key (0x21) + keytype
      buffer[offset++] = PSBT_OUT_BIP32_DERIVATION;
      memcpy(buffer + offset, &output->bip_pubkey, output->bip_pubkey_len);
      offset += output->bip_pubkey_len;
      uint32_t derivation_size = sizeof(output->bip);
      buffer[offset++] = derivation_size + sizeof(output->bip_fingerprint);
      memcpy(buffer + offset, &output->bip_fingerprint, 4);
      offset += 4;
      memcpy(buffer + offset, &output->bip, derivation_size);
      offset += derivation_size;
      buffer[offset++] = 0x00; // Separator
  }

  //LOG_HEXDUMP_DBG(buffer, offset, "Buffer");

  // Allocate and copy the serialized data to the output
  *raw_out = malloc(offset);
  if (!*raw_out) {
      free(buffer);
      return -1;
  }
  memcpy(*raw_out, buffer, offset);
  free(buffer);
  return offset; // Return the number of bytes serialized
}

int crypt0pro_psbt_finalize(parsed_psbt_t *req, uint8_t **raw_out) {
  if (!req || !raw_out) {
      return -1;  // Invalid input
  }

  uint32_t buffer_size = 2048;  // Estimate, adjust as needed
  uint8_t *buffer = malloc(buffer_size * sizeof(uint8_t *));
  if (!buffer) {
      return -1; // Memory allocation failure
  }
  uint32_t offset = 0;

  // Serialize magic bytes and separator
  memcpy(buffer + offset, "psbt\xFF", 5);
  offset += 5;

  // Serialize global fields (e.g., unsigned transaction)
  buffer[offset++] = 0x01;
  buffer[offset++] = PSBT_GLOBAL_UNSIGNED_TX;
  uint32_t tx_size = req->btc_tx->serialized_len;
  buffer[offset++] = tx_size;
  //LOG_DBG("Tx size: %d", tx_size);
  memcpy(buffer + offset, req->btc_tx->serialized, tx_size);
  offset += tx_size;
  buffer[offset++] = 0x00; // Separator
  
  // //LOG_HEXDUMP_DBG(buffer, offset, "Buffer");

  // Serialize inputs
  for (uint32_t i = 0; i < req->inputs_count; i++) {
    psbt_input_t *input = &req->inputs[i];
    // case PSBT_IN_WITNESS_UTXO
    if (input->witness.exists > 0) {
        buffer[offset++] = 0x01;
        buffer[offset++] = PSBT_IN_WITNESS_UTXO;
        //LOG_HEXDUMP_DBG(&input->witness.amount, sizeof(input->witness.amount), "Witness amount");
        //LOG_DBG("Input %d witness amount: %llu", i, req->inputs[i].witness.amount);
        crypt0pro_psbt_write_compact_size(buffer, &offset,  (uint64_t)sizeof(input->witness.amount) + 1 + input->witness.pubkey_len);
        // buffer[offset++] = sizeof(input->witness.amount) + 1 + input->witness.pubkey_len;
        ////LOG_DBG("sizeof(input->witness.amount): %lu", sizeof(input->witness.amount));
        //LOG_DBG("input->witness.pubkey_len: %d", input->witness.pubkey_len);
        //LOG_DBG("Length of witness utxo: 0x%x", buffer[offset]);
        //LOG_HEXDUMP_DBG(buffer, offset, "Buffer");
        //return -1;
        memcpy(buffer + offset, &input->witness.amount, sizeof(input->witness.amount));
        offset += sizeof(input->witness.amount);
        buffer[offset++] = input->witness.pubkey_len;
        memcpy(buffer + offset, input->witness.pubkey, input->witness.pubkey_len);
        offset += input->witness.pubkey_len;
    }
    // case PSBT_IN_NON_WITNESS_UTXO
    if (input->non_witness.exists > 0) {
        buffer[offset++] = 0x01;
        buffer[offset++] = PSBT_IN_NON_WITNESS_UTXO;
        LOG_DBG("Non witness size: 0x%x", input->non_witness.serialized_len);
        crypt0pro_psbt_write_compact_size(buffer, &offset, (uint64_t)input->non_witness.serialized_len);
        memcpy(buffer + offset, input->non_witness.serialized, input->non_witness.serialized_len);
        offset += input->non_witness.serialized_len;
    }
    // case PSBT_IN_FINAL_SCRIPTSIG
    if (input->non_witness.is_signed > 0) {
        buffer[offset++] = 0x01;
        buffer[offset++] = PSBT_IN_FINAL_SCRIPTSIG;
        buffer[offset++] = input->non_witness.final_script_sig_len;
        memcpy(buffer + offset, input->non_witness.final_script_sig, input->non_witness.final_script_sig_len);
        offset += input->non_witness.final_script_sig_len;
    }
    // case PSBT_IN_FINAL_SCRIPTWITNESS
    if (input->witness.is_signed > 0) {
        buffer[offset++] = 0x01;
        buffer[offset++] = PSBT_IN_FINAL_SCRIPTWITNESS;
        buffer[offset++] = input->witness.final_witness_sig_len;
        memcpy(buffer + offset, input->witness.final_witness_sig, input->witness.final_witness_sig_len);
        offset += input->witness.final_witness_sig_len;
    }
    buffer[offset++] = 0x00; // Separator
}

  // //LOG_HEXDUMP_DBG(buffer, offset, "Buffer");

  // Serialize outputs
  for (uint32_t i = 0; i < req->outputs_count; i++) {
      psbt_output_t *output = &req->outputs[i];
      //LOG_DBG("Output %d has bip: %d", i, output->has_bip);
      if (output->has_bip == 0) {
        buffer[offset++] = 0x00;
        continue;
      }
      buffer[offset++] = output->bip_pubkey_len + 1; // Length of the key (0x21) + keytype
      buffer[offset++] = PSBT_OUT_BIP32_DERIVATION;
      memcpy(buffer + offset, &output->bip_pubkey, output->bip_pubkey_len);
      offset += output->bip_pubkey_len;

      uint32_t derivation_size = sizeof(output->bip);
      buffer[offset++] = derivation_size + sizeof(output->bip_fingerprint);
      memcpy(buffer + offset, &output->bip_fingerprint, 4);
      offset += 4;

      memcpy(buffer + offset, &output->bip, derivation_size);
      offset += derivation_size;

      buffer[offset++] = 0x00; // Separator
  }

  // //LOG_HEXDUMP_DBG(buffer, offset, "Buffer");

  // Allocate and copy the serialized data to the output
  *raw_out = malloc(offset);
  if (!*raw_out) {
      free(buffer);
      return -1;
  }
  memcpy(*raw_out, buffer, offset);
  free(buffer);
  return offset; // Return the number of bytes serialized
}