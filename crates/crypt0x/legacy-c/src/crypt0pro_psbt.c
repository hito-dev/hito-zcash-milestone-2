#include "crypt0pro_psbt.h"
#include "crypt0pro_btc.h"

#include <crypt0.h>
#include <crypt0_byteorder.h>
#include "crypt0_ripemd160.h"
#include "crypt0_secp256k1.h"
#include "crypt0_sha.h"
#include "crypt0_bip32.h"

#include <stdlib.h>

#include "crypt0_log.h"
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-variable"
LOG_MODULE_REGISTER(crypt0pro_psbt, LOG_LEVEL_DBG);
#pragma GCC diagnostic pop

// static parsed_psbt_t * req = NULL;

int crypt0pro_psbt_input_segwit_sign(parsed_psbt_t * req, const uint8_t input_index, const uint8_t * priv) 
{
  if (input_index > req->inputs_count) {
    LOG_ERR("input %d is more than inputs_count %d", input_index, req->inputs_count);
    return -1;
  }
  // uint32_t output_index = req->inputs[input_index].non_witness.vin[input_index].index;
  uint64_t value = req->inputs[input_index].witness.amount;
  btc_segwit_serialization_t s;

  // 1.  nVersion of the transaction (4-byte little endian)
  s.version = crypt0_cpu_to_le32(req->btc_tx->version);

  //LOG_DBG("Version: %d", s.version);

  // 2.  hashPrevouts (32-byte hash)
  // 3.  hashSequence (32-byte hash)
  uint8_t * prevouts = (uint8_t *)malloc((32 + 4) * req->inputs_count);
  uint32_t * sequences = (uint32_t *)malloc(req->inputs_count * sizeof(uint32_t));
  if (prevouts == NULL || sequences == NULL) {
    LOG_ERR("memory allocation error");
    return -1;
  }

  for(int i = 0; i < req->inputs_count; i++) {
    //LOG_DBG("Input %d", i);
    uint8_t txhash[32];
    memcpy(txhash, req->btc_tx->inputs[i].txhash, 32);
    // for (int j = 0; j < 16; j++) {
    //   uint8_t temp = txhash[j];
    //   txhash[j] = txhash[31 - j];
    //   txhash[31 - j] = temp;
    // }
    //LOG_HEXDUMP_DBG(txhash, 32, "txhash");
    // if (req->inputs[i].non_witness.exists == 0) {
    //   LOG_ERR("non_witness does not exist");
    //   continue;
    // }
    memcpy(&prevouts[i * 36], txhash, 32);
    uint32_t *index_ptr = (uint32_t *)&prevouts[i * 36 + 32];
    *index_ptr = crypt0_cpu_to_le32(req->btc_tx->inputs[i].index);

    sequences[i] = crypt0_cpu_to_le32(req->btc_tx->inputs[i].sequence);
  }
  crypt0_sha256(prevouts, 36 * req->inputs_count, s.hashPrevouts, 32);
  crypt0_sha256(s.hashPrevouts, 32, s.hashPrevouts, 32);
  crypt0_sha256(sequences, sizeof(uint32_t) * req->inputs_count, 
      s.hashSequence, 32);
  crypt0_sha256(s.hashSequence, 32, s.hashSequence, 32);
  free(prevouts); free(sequences);
  //LOG_HEXDUMP_DBG(s.hashPrevouts, 32, "hashPrevouts");
  //LOG_HEXDUMP_DBG(s.hashSequence, 32, "hashSequence");

  // 4.  outpoint (32-byte hash + 4-byte little endian)
  memcpy(s.outpointHash, req->btc_tx->inputs[input_index].txhash, 32);
  s.outpointIndex = crypt0_cpu_to_le32(req->btc_tx->inputs[input_index].index);
  //LOG_HEXDUMP_DBG(s.outpointHash, 32, "outpointHash");

  // 5.  scriptCode of the input (serialized as scripts inside CTxOuts)
  // TRICKY: use s.scriptCode as tempBuffer
  uint8_t pubkey[33];
  uint32_t pubkey_len = 33;
  crypt0_secp256k1_public_key_compressed(priv, 32, 
      pubkey, pubkey_len);
  crypt0_sha256(pubkey, 33, s.scriptCode, 32);
  crypt0_ripemd160(s.scriptCode, 32, &s.scriptCode[4]);
  s.scriptCode[0] = 0x19; s.scriptCode[1] = 0x76;
  s.scriptCode[2] = 0xa9; s.scriptCode[3] = 0x14;
  s.scriptCode[24] = 0x88; s.scriptCode[25] = 0xac;
  // s.scriptCode[0] = 0x00; // OP_0
  // s.scriptCode[1] = 0x14; // 20 bytes
  //LOG_HEXDUMP_DBG(s.scriptCode, 22, "scriptCode");

  // 6.  value of the output spent by this input (8-byte little endian)
  s.outputValue = crypt0_cpu_to_le64(value);

  // 7.  nSequence of the input (4-byte little endian)
  s.nSequence = crypt0_cpu_to_le32(req->btc_tx->inputs[input_index].sequence);

  // 8.  hashOutputs (32-byte hash)
  //LOG_HEXDUMP_DBG(req->btc_tx->outputs, req->btc_tx->outputs_size, "outputs");
  //LOG_DBG("outputs_size: %d", req->btc_tx->outputs_size);
  crypt0_sha256(req->btc_tx->outputs, 
                req->btc_tx->outputs_size, s.hashOutputs, 32);
  crypt0_sha256(s.hashOutputs, 32, s.hashOutputs, 32);
  //LOG_HEXDUMP_DBG((void *)s.hashOutputs, 32, "hashOutputs");

  // 9.  nLocktime of the transaction (4-byte little endian)
  s.nLocktime = req->btc_tx->nLocktime;
  //LOG_DBG("nLocktime: %d", s.nLocktime);
  // 10. sighash type of the signature (4-byte little endian)
  s.sighashType = crypt0_cpu_to_le32(0x01);

  //LOG_HEXDUMP_DBG(&s, sizeof(s), "serialization");

  char hex[sizeof(s) * 2 + 1];
  crypt0_bin2hex((const uint8_t *)&s, sizeof(s), hex, sizeof(hex));
  //LOG_DBG("serialization: %s", hex);


  uint8_t sighash[32];
  crypt0_sha256(&s, sizeof(btc_segwit_serialization_t), sighash, 32);
  crypt0_sha256(sighash, 32, sighash, 32);
  //LOG_HEXDUMP_DBG(sighash, 32, "sighash");

  uint8_t signature[0x49];
  uint8_t siglen = crypt0_secp256k1_sign(sighash, 32, priv, 32, 
                                         signature, 0x49);

  if (siglen != 0x46 && siglen != 0x47 && siglen != 0x48 && siglen != 0x49)
  {
    LOG_ERR("wrong signature len: 0x%x, 0x47[48] expected", siglen);
    return -1;
  }
  signature[siglen++] = 0x01;
  //LOG_DBG("siglen: 0x%x", siglen);
  //LOG_HEXDUMP_DBG(signature, siglen, "sig");
  //LOG_HEXDUMP_DBG(pubkey, pubkey_len, "pub");

  uint32_t final_sig_len = siglen + pubkey_len;

  req->inputs[input_index].witness.final_witness_sig[0] = 2;  // Number of stack items
  ++final_sig_len;

  req->inputs[input_index].witness.final_witness_sig[1] = siglen;
  ++final_sig_len;

  memcpy(&req->inputs[input_index].witness.final_witness_sig[2], signature, siglen);

  req->inputs[input_index].witness.final_witness_sig[2 + siglen] = 33;
  ++final_sig_len;

  memcpy(&req->inputs[input_index].witness.final_witness_sig[3 + siglen], pubkey, 33);

  // memcpy(req->inputs[input_index].witness.final_witness_sig + siglen,
  //        req->inputs[input_index].witness.pubkey, 
  //        req->inputs[input_index].witness.pubkey_len);

  req->inputs[input_index].witness.final_witness_sig_len = final_sig_len;

  //LOG_HEXDUMP_DBG(req->inputs[input_index].witness.final_witness_sig, req->inputs[input_index].witness.final_witness_sig_len, "final_sig");
  req->inputs[input_index].witness.items = 0x02;
  req->inputs[input_index].witness.is_signed = 1;

  return 0;
}

int crypt0pro_psbt_input_legacy_sign(parsed_psbt_t * req, const uint8_t input_index, const uint8_t * priv) 
{
  if (input_index >= req->inputs_count) {  // Fix bounds check
    LOG_ERR("input %d is out of range (total inputs: %d)", input_index, req->inputs_count);
    return -1;
  }

  psbt_non_witness_t * non_witness = &req->inputs[input_index].non_witness;

  size_t buf_size = 
      4 +  // version
      1 +  // input count
      req->inputs_count * sizeof(psbt_non_witness_vin) +  // inputs (txid + index + scriptSig + sequence)
      1 +  // output count
      req->outputs_count * sizeof(psbt_non_witness_vout) + 
      4 +  // locktime
      4;   // sighash type

  uint8_t * buf = (uint8_t *)malloc(buf_size);
  if (!buf) {
    LOG_ERR("malloc failed");
    return -1;
  }
  
  uint8_t * p = buf;

  // Serialize version
  *((uint32_t *)p) = crypt0_cpu_to_le32(req->btc_tx->version);
  p += sizeof(uint32_t);

  // Inputs count
  *p++ = req->inputs_count;

  // Serialize inputs
  for (int i = 0; i < non_witness->vin_count; i++) {
    uint8_t txhash[32];
    memcpy(txhash, req->btc_tx->inputs[i].txhash, 32);
    memcpy(p, txhash, 32);
    p += 32;
    *((uint32_t *)p) = crypt0_cpu_to_le32(req->inputs[i].non_witness.vin[0].index);
    p += sizeof(uint32_t);

    if (i == input_index) {
      *p++ = 0x16; // ScriptSig length
      // *p++ = 0x76; // OP_DUP
      // *p++ = 0xa9; // OP_HASH160
      *p++ = 0x00;
      *p++ = 0x14; // Push 20 bytes

      uint8_t pubkey[33];
      crypt0_secp256k1_public_key_compressed(priv, 32, pubkey, 33);
      
      uint8_t hash160[32];
      crypt0_sha256(pubkey, 33, hash160, 32);
      crypt0_ripemd160(hash160, 32, hash160);

      memcpy(p, hash160, 20);
      p += 20;

      // *p++ = 0x88; // OP_EQUALVERIFY
      // *p++ = 0xac; // OP_CHECKSIG
    } else {
      *p++ = 0x00; // Empty scriptSig for other inputs
    }

    *((uint32_t *)p) = crypt0_cpu_to_le32(req->inputs[i].non_witness.vin[0].sequence);
    p += sizeof(uint32_t);
  }

  // Serialize outputs
  *p++ = req->outputs_count;
  memcpy(p, req->btc_tx->outputs, req->btc_tx->outputs_size);
  p += req->btc_tx->outputs_size;

  // Locktime
  *((uint32_t *)p) = crypt0_cpu_to_le32(req->btc_tx->nLocktime);
  p += sizeof(uint32_t);

  // SIGHASH_ALL
  *((uint32_t *)p) = crypt0_cpu_to_le32(0x01);
  p += sizeof(uint32_t);

  // Hash twice (legacy signing process)
  LOG_HEXDUMP_DBG(buf, p - buf, "buf before hash");
  char hex[buf_size * 2 + 1];
  crypt0_bin2hex(buf, p - buf, hex, sizeof(hex));
  //LOG_DBG("buf hex: %s", hex);
  crypt0_sha256(buf, p - buf, buf, 32);
  crypt0_sha256(buf, 32, buf, 32);
  //LOG_HEXDUMP_DBG(buf, 32, "sighash");

  // Create signature
  uint8_t * sig = &req->inputs[input_index].non_witness.final_script_sig[1];
  uint8_t siglen = crypt0_secp256k1_sign(buf, 32, priv, 32, sig, 0x48);

  if (siglen < 0x46 || siglen > 0x48) {
    LOG_ERR("Invalid signature length: 0x%x (expected 0x46-0x48)", siglen);
    free(buf);
    return -1;
  }

  //LOG_HEXDUMP_DBG(sig, siglen, "Legacy signature");

  // Append SIGHASH_ALL (0x01)
  sig[siglen++] = 0x01;

  // Set scriptSig length
  req->inputs[input_index].non_witness.final_script_sig[0] = siglen;
  
  // Append compressed public key
  req->inputs[input_index].non_witness.final_script_sig[siglen++] = 0x01;
  req->inputs[input_index].non_witness.final_script_sig[siglen++] = 0x21;
  crypt0_secp256k1_public_key_compressed(priv, 32, 
    &req->inputs[input_index].non_witness.final_script_sig[siglen], 33);
  siglen += 33;

  req->inputs[input_index].non_witness.final_script_sig_len = siglen;
  req->inputs[input_index].non_witness.is_signed = 1;

  //LOG_DBG("scriptSigLen: 0x%x", siglen);
  //LOG_HEXDUMP_DBG(req->inputs[input_index].non_witness.final_script_sig, siglen, "scriptSig");

  free(buf);

  return 0;
}


int crypt0pro_psbt_input_sign(parsed_psbt_t * req, const uint8_t input_index, const uint8_t * priv) 
{
  if (req->inputs[input_index].witness.exists > 0) {
    if (crypt0pro_psbt_input_segwit_sign(req, input_index, priv) != 0) {
      LOG_ERR("failed to sign segwit input %d", input_index);
      return -1;
    }
  } else if (req->inputs[input_index].non_witness.exists > 0) {
    if (crypt0pro_psbt_input_legacy_sign(req, input_index, priv) != 0) {
      LOG_ERR("failed to sign legacy input %d", input_index);
      return -1;
    }
  }
  return CRYPT0_OK;
}

int extract_transaction_from_psbt(parsed_psbt_t *psbt) {
  // btc_transaction_t *m_tx = psbt->btc_tx;
  // btc_transaction_t * m_tx = (btc_transaction_t *)malloc(sizeof(btc_transaction_t));
  // if (m_tx == NULL) {
  //   LOG_ERR("memory allocation error");
  //   return -1;
  // }
  // uint8_t * p = m_tx->serialized;

  uint8_t tx_buf[1024];
  uint8_t * p = tx_buf;

  // version
  //LOG_DBG("psbt->btc_tx->version: %d", psbt->btc_tx->version);
  *((uint32_t *)p) = crypt0_cpu_to_le32(psbt->btc_tx->version);
  p += sizeof(uint32_t);

  // segwit marker
  *p++ = 00; *p++ = 01; 

  // inputs
  *p++ = psbt->inputs_count;
  for(int i = 0; i < psbt->inputs_count; i++) {
    memcpy(p, psbt->btc_tx->inputs[i].txhash, 0x20);
    p += 0x20; 
    *((uint32_t *)p) = crypt0_cpu_to_le32(psbt->btc_tx->inputs[i].index);
    //LOG_DBG("index: 0x%08x", crypt0_le32_to_cpu(psbt->btc_tx->inputs[i].index));
    p += sizeof(uint32_t);

    if (psbt->inputs[i].non_witness.exists != 0) {
      if (psbt->inputs[i].non_witness.is_signed > 0) {
        *p++ = psbt->inputs[i].non_witness.final_script_sig_len;
        memcpy(p, psbt->inputs[i].non_witness.final_script_sig, psbt->inputs[i].non_witness.final_script_sig_len);
        p += psbt->inputs[i].non_witness.final_script_sig_len;
      } else {
        *p++ = 0x00; // empty script sig for segwit inputs
      }
    }
    
    *((uint32_t *)p) = crypt0_cpu_to_le32(psbt->btc_tx->inputs[i].sequence);
    p += sizeof(uint32_t);
  }

  // outputs
  *p++ = psbt->outputs_count;
  for (int i = 0; i < psbt->outputs_count; i++) {
    // Add output value (in satoshis)
    *((uint64_t *)p) = crypt0_cpu_to_le64(psbt->btc_tx->outputs[i].value);
    p += sizeof(uint64_t);

    // Add output script (scriptPubKey)
    uint32_t script_len = (uint32_t)psbt->btc_tx->outputs[i].script_len;
    *p++ = script_len;
    memcpy(p, psbt->btc_tx->outputs[i].script_pubkey, script_len);
    p += script_len;
}

for (int i = 0; i < psbt->inputs_count; i++) {
    if (psbt->inputs[i].witness.exists == 0)
      continue;
    // Add finalized scriptSig or scriptWitness
    if (psbt->inputs[i].witness.is_signed > 0) {
      //LOG_DBG("Adding witness for input %d", i);
      // *p++ = psbt->inputs[i].witness.final_witness_sig_len;
      memcpy(p, psbt->inputs[i].witness.final_witness_sig, psbt->inputs[i].witness.final_witness_sig_len);
      p += psbt->inputs[i].witness.final_witness_sig_len;
    }
  // } else if (psbt->inputs[i].non_witness.is_signed > 0) {
  //     // *p++ = psbt->inputs[i].non_witness.final_script_sig_len;
  //     memcpy(p, psbt->inputs[i].non_witness.final_script_sig, psbt->inputs[i].non_witness.final_script_sig_len);
  //     p += psbt->inputs[i].non_witness.final_script_sig_len;
  // }
}
  // // witnesses
  // uint8_t * segwit = p;
  // for(int i = 0; i < psbt->inputs_count; i++) {
  //   btc_transaction_witness_t * w = &psbt->btc_tx->witness[i];
  //   *p++ = w->items;
  //   if (w->items > 0) {
  //     *p++ = w->sig_len;
  //     memcpy(p, w->sig, w->sig_len);
  //     p += w->sig_len;
  //     *p++ = w->pubkey_len;
  //     memcpy(p, w->pubkey, w->pubkey_len);
  //     p += w->pubkey_len;
  //   }
  // }
  // //LOG_HEXDUMP_DBG(segwit, p - segwit, "segwit");
  /*
  */

  // locktime
  *((uint32_t *)p) = psbt->btc_tx->nLocktime;
  p += sizeof(uint32_t);
  //LOG_DBG("locktime: 0x%08x", crypt0_le32_to_cpu(psbt->btc_tx->nLocktime));

  // // output for debug purposes
  uint32_t serialized_len = p - tx_buf;
  //LOG_HEXDUMP_DBG(tx_buf, serialized_len, "serialized");

  char * buf = (char *)malloc(serialized_len * 2 + 1);
  crypt0_bin2hex(tx_buf, serialized_len, 
      buf, serialized_len * 2 + 1);
  //LOG_DBG("serialized: \n%s", buf);
  free(buf);

  return true;
}