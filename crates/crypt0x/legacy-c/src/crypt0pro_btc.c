#include <crypt0pro_btc.h>
#include <stddef.h>
#include <stdlib.h> 
#include <stdbool.h>

#include <crypt0.h>
#include <crypt0_byteorder.h>
#include "crypt0_ripemd160.h"
#include "crypt0_secp256k1.h"
#include "crypt0_sha.h"
#include "crypt0_bip32.h"

#include "crypt0_log.h"
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-variable"
LOG_MODULE_REGISTER(crypt0pro_btc, LOG_LEVEL_DBG);
#pragma GCC diagnostic pop

static btc_transaction_t * m_tx = NULL;
//static uint8_t * m_tx_serialized = NULL;
//

void crypt0_btc_transaction_deinit()
{
  if (m_tx != NULL) {
    if (m_tx->inputs != NULL) {
      free(m_tx->inputs);
    }
    if (m_tx->outputs != NULL) {
      free(m_tx->outputs);
    }
    if (m_tx->witness != NULL) {
      free(m_tx->witness);
    }
    if (m_tx->serialized != NULL) {
      free(m_tx->serialized);
    }
    free(m_tx);
    m_tx = NULL;
  }
}

bool crypt0_btc_transaction_init() 
{
  // clear transaction
  if (m_tx != NULL) {
    if (m_tx->inputs != NULL) {
      free(m_tx->inputs);
    }
    if (m_tx->outputs != NULL) {
      free(m_tx->outputs);
    }
    if (m_tx->witness != NULL) {
      free(m_tx->witness);
    }
    if (m_tx->serialized != NULL) {
      free(m_tx->serialized);
    }
    m_tx = NULL;
  }
  m_tx = (btc_transaction_t *)malloc(sizeof(btc_transaction_t));
  if (m_tx == NULL) {
    LOG_ERR("memory allocation error for transaction");
    return false;
  }
  memset(m_tx, 0, sizeof(btc_transaction_t));
  return true;
}

bool crypt0_btc_transaction_legacy_sign(const uint8_t input, const uint8_t * priv) 
{
  if (input > m_tx->inputs_count) {
    LOG_ERR("input %d is more than inputs_count %d", input, m_tx->inputs_count);
    return false;
  }

  uint8_t * buf = (uint8_t *)malloc(
      5                       /* version, inputs count */ +
      m_tx->inputs_count * 41 /* txhash, index, size, locktime */ + 
      26 /* pubkey */ +
      m_tx->outputs_size +
      8 /* locktime and sighash type */);
  uint8_t * p = buf;

  // transaction version
  *((uint32_t *)p) = crypt0_cpu_to_le32(m_tx->version);
  p += sizeof(uint32_t);
  *p++ = m_tx->inputs_count;

  for(int i = 0; i < m_tx->inputs_count; i++) {
    memcpy(p, m_tx->inputs[i].txhash, 32);
    p += 32;
    *((uint32_t *)p) = m_tx->inputs[i].index;
    p += sizeof(uint32_t);

    if (i == input) {
      *p++ = 0x19; *p++ = 0x76; *p++ = 0xa9; *p++ = 0x14; //*p++ = 0xb7;
      crypt0_secp256k1_public_key_compressed(priv, 32, p, 33);
      crypt0_sha256(p, 33, p, 32);
      crypt0_ripemd160(p, 32, p);
      p += 20;
      *p++ = 0x88; *p++ = 0xac;
      *((uint32_t *)p) = crypt0_cpu_to_le32(m_tx->inputs[i].sequence);
      p += sizeof(uint32_t);
    } else {
      *p++ = 0x00;
      *((uint32_t *)p) = crypt0_cpu_to_le32(m_tx->inputs[i].sequence);
      p += sizeof(uint32_t);
    }
  }
  *p++ = m_tx->outputs_count;
  memcpy(p, m_tx->outputs, m_tx->outputs_size);
  p += m_tx->outputs_size;

  *((uint32_t *)p) = m_tx->nLocktime;
  p += sizeof(uint32_t);
  *((uint32_t *)p) = crypt0_cpu_to_le32(0x01 /* SIGHASH_ALL */);
  p += sizeof(uint32_t);

  //LOG_HEXDUMP_DBG(buf, p - buf, "buf");

  crypt0_sha256(buf, p - buf, buf, 32);
  crypt0_sha256(buf, 32, buf, 32);
  //LOG_HEXDUMP_DBG(buf, 32, "sighash");

  uint8_t siglen = crypt0_secp256k1_sign(buf, 32, priv, 32, 
                       &m_tx->inputs[input].script_sig[1], 0x48);

  if (siglen != 0x46 && siglen != 0x47 && siglen != 0x48)
  {
    LOG_ERR("wrong signature len: 0x%x, 0x47[48] expected", siglen);
    return false;
  }
  m_tx->inputs[input].script_sig[1 + siglen++] = 0x01;
  m_tx->inputs[input].script_sig[0] = siglen++;

  // pubkey
  m_tx->inputs[input].script_sig[siglen++] = 0x21;
  crypt0_secp256k1_public_key_compressed(priv, 32, 
    &m_tx->inputs[input].script_sig[siglen], 33);
  siglen += 33;
  m_tx->inputs[input].script_len = siglen;
  //LOG_DBG("scriptSigLen: 0x%x", siglen);
  //LOG_HEXDUMP_DBG(m_tx->inputs[input].script_sig, siglen, "scriptSig");

  return true;
}

bool crypt0_btc_transaction_serialize() 
{
  uint8_t * p = m_tx->serialized;

  // version
  *((uint32_t *)p) = crypt0_cpu_to_le32(m_tx->version);
  p += sizeof(uint32_t);

  // segwit marker
  *p++ = 00; *p++ = 01; 

  // inputs
  *p++ = m_tx->inputs_count;
  for(int i = 0; i < m_tx->inputs_count; i++) {
    memcpy(p, m_tx->inputs[i].txhash, 0x20);
    p += 0x20; 
    *((uint32_t *)p) = crypt0_cpu_to_le32(m_tx->inputs[i].index);
    p += sizeof(uint32_t);

    //*p++ = 0x00;
    *p++ = m_tx->inputs[i].script_len;
    memcpy(p, m_tx->inputs[i].script_sig, m_tx->inputs[i].script_len);
    p += m_tx->inputs[i].script_len;
    
    *((uint32_t *)p) = crypt0_cpu_to_le32(m_tx->inputs[i].sequence);
    p += sizeof(uint32_t);
  }

  // outputs
  *p++ = m_tx->outputs_count;
  memcpy(p, m_tx->outputs, m_tx->outputs_size);
  p += m_tx->outputs_size;

  // witnesses
  // uint8_t * segwit = p;
  // for(int i = 0; i < m_tx->inputs_count; i++) {
  //   btc_transaction_witness_t * w = &m_tx->witness[i];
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
  //LOG_HEXDUMP_DBG(segwit, p - segwit, "segwit");
  /*
  */

  // locktime
  *((uint32_t *)p) = m_tx->nLocktime;
  p += sizeof(uint32_t);

  // output for debug purposes
  m_tx->serialized_len = p - m_tx->serialized;
  //LOG_HEXDUMP_DBG(m_tx->serialized, m_tx->serialized_len, "serialized");

  char * buf = (char *)malloc(m_tx->serialized_len * 2 + 1);
  crypt0_bin2hex(m_tx->serialized, m_tx->serialized_len, 
      buf, m_tx->serialized_len * 2 + 1);
  //LOG_DBG("serialized: \n%s", buf);
  free(buf);

  return true;
}

bool crypt0_btc_transaction_segwit_sign(const uint8_t input, const uint64_t value, const uint8_t * priv) 
{
  if (input > m_tx->inputs_count) {
    LOG_ERR("input %d is more than inputs_count %d", input, m_tx->inputs_count);
    return false;
  }
  btc_segwit_serialization_t s;

  // 1.  nVersion of the transaction (4-byte little endian)
  s.version = crypt0_cpu_to_le32(m_tx->version);

  // 2.  hashPrevouts (32-byte hash)
  // 3.  hashSequence (32-byte hash)
  uint8_t * prevouts = (uint8_t *)malloc((32 + 4) * m_tx->inputs_count);
  uint32_t * sequences = (uint32_t *)malloc(m_tx->inputs_count * sizeof(uint32_t));
  if (prevouts == NULL || sequences == NULL) {
    LOG_ERR("memory allocation error");
    return false;
  }
  for(int i = 0; i < m_tx->inputs_count; i++) {
    memcpy(&prevouts[i * 36], m_tx->inputs[i].txhash, 32);
    uint32_t * index = (uint32_t *)&prevouts[i * 36 + 32];
    *index = crypt0_cpu_to_le32(m_tx->inputs[i].index);
    sequences[i] = crypt0_cpu_to_le32(m_tx->inputs[i].sequence);
  }
  crypt0_sha256(prevouts, 36 * m_tx->inputs_count, s.hashPrevouts, 32);
  crypt0_sha256(s.hashPrevouts, 32, s.hashPrevouts, 32);
  crypt0_sha256(sequences, sizeof(uint32_t) * m_tx->inputs_count, 
      s.hashSequence, 32);
  crypt0_sha256(s.hashSequence, 32, s.hashSequence, 32);
  free(prevouts); free(sequences);
  //LOG_HEXDUMP_DBG(s.hashPrevouts, 32, "hashPrevouts");
  //LOG_HEXDUMP_DBG(s.hashSequence, 32, "hashSequence");

  // 4.  outpoint (32-byte hash + 4-byte little endian)
  memcpy(s.outpointHash, m_tx->inputs[input].txhash, 32);
  s.outpointIndex = crypt0_cpu_to_le32(m_tx->inputs[input].index);

  // 5.  scriptCode of the input (serialized as scripts inside CTxOuts)
  // TRICKY: use s.scriptCode as tempBuffer
  m_tx->witness[input].pubkey_len = 33;
  crypt0_secp256k1_public_key_compressed(priv, 32, 
      m_tx->witness[input].pubkey, m_tx->witness[input].pubkey_len);
  crypt0_sha256(m_tx->witness[input].pubkey, 33, s.scriptCode, 32);
  crypt0_ripemd160(s.scriptCode, 32, &s.scriptCode[4]);
  s.scriptCode[0] = 0x19; s.scriptCode[1] = 0x76;
  s.scriptCode[2] = 0xa9; s.scriptCode[3] = 0x14;
  s.scriptCode[24] = 0x88; s.scriptCode[25] = 0xac;
  //LOG_HEXDUMP_DBG(s.scriptCode, 26, "scriptCode");

  // 6.  value of the output spent by this input (8-byte little endian)
  s.outputValue = crypt0_cpu_to_le64(value);

  // 7.  nSequence of the input (4-byte little endian)
  s.nSequence = crypt0_cpu_to_le32(m_tx->inputs[input].sequence);

  // 8.  hashOutputs (32-byte hash)
  crypt0_sha256(m_tx->outputs, 
                m_tx->outputs_size, s.hashOutputs, 32);
  crypt0_sha256(s.hashOutputs, 32, s.hashOutputs, 32);
  //LOG_HEXDUMP_DBG((void *)s.hashOutputs, 32, "hashOutputs");

  // 9.  nLocktime of the transaction (4-byte little endian)
  s.nLocktime = m_tx->nLocktime;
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

  uint8_t siglen = crypt0_secp256k1_sign(sighash, 32, priv, 32, 
                                         m_tx->witness[input].sig, 0x49);

  if (siglen != 0x46 && siglen != 0x47 && siglen != 0x48 && siglen != 0x49)
  {
    LOG_ERR("wrong signature len: 0x%x, 0x47[48] expected", siglen);
    return false;
  }
  m_tx->witness[input].sig[siglen++] = 0x01;
  m_tx->witness[input].sig_len = siglen;
  //LOG_DBG("siglen: 0x%x", siglen);
  //LOG_HEXDUMP_DBG(m_tx->witness[input].sig, siglen, "sig");

  //LOG_HEXDUMP_DBG(m_tx->witness[input].pubkey, m_tx->witness[input].pubkey_len, "pub");

  m_tx->witness[input].items = 0x02;

  return false;
}

bool crypt0_btc_transaction_version_parse(const uint8_t * txbin, int txlen) 
{
  // check transaction version
  if (txlen < 5) {
    LOG_ERR("tx is too short: %d", txlen);
    return false;
  }
  m_tx->version = crypt0_le32_to_cpu(*((uint32_t *)txbin));
  if (m_tx->version != 0x02) {
    LOG_ERR("wrong tx version: %x, expected: 0x00000002 big endian", 
             m_tx->version);
    // return false;
  }
  //LOG_DBG("tx_version      : 0x%08x", m_tx->version);
  return true;
}


bool crypt0_btc_transaction_inputs_parse(const uint8_t * txbin, int txlen) 
{
  // check number of inputs
  m_tx->inputs_count = txbin[4];
  if (m_tx->inputs_count == 0) {
    LOG_ERR("wrong inputs count for transaction: %d, from 1 to 252 expected",
            m_tx->inputs_count);
    return false;
  }
  //LOG_DBG("tx_inputs_count : 0x%02x", m_tx->inputs_count);

  // allocate memory for serialized transaction, we need 110 * inputs_count
  m_tx->serialized_max = txlen + 110 * m_tx->inputs_count;
  m_tx->serialized = (uint8_t *)malloc(m_tx->serialized_max);
  m_tx->inputs = (btc_transaction_input_t *)
    malloc(sizeof(btc_transaction_input_t) * m_tx->inputs_count);
  m_tx->witness = (btc_transaction_witness_t *)
    malloc(sizeof(btc_transaction_witness_t) * m_tx->inputs_count);
  if (m_tx->serialized==NULL || m_tx->inputs==NULL || m_tx->witness==NULL) {
    LOG_ERR("memory allocation error");
    return false;
  }
  //LOG_DBG("tx->serialized_max: %d", m_tx->serialized_max);

  // setup inputs
  const uint8_t * p = &txbin[5];
  for(int i = 0; i < m_tx->inputs_count; i++) {
    btc_transaction_input_t * input = &m_tx->inputs[i];
    *input = *((btc_transaction_input_t *)p);

    if (input->script_len > 252) {
      LOG_ERR("input %d script len is more than 252: %d", i, input->script_len);
      return false;
    }

    input->index = crypt0_le32_to_cpu(input->index);

    p += 32 /* hash */ + 4 /* index */ + 1 /* siglen */;

    memcpy(input->script_sig, p, input->script_len);

    p += input->script_len;

    input->sequence = crypt0_le32_to_cpu(*((uint32_t *)p));

    p += 4; // sequence
    
    // check length
    if (p - txbin > txlen) {
      LOG_ERR("transaction error, input %d", i);
      return false;
    }

    //LOG_DBG("input %d; index: 0x%08x; scriptLen: 0x%02x; sequence: %u", i, input->index, input->script_len, input->sequence);
    //LOG_HEXDUMP_DBG(input->txhash, 32, "txhash");
    if (input->script_len > 0) {
      //LOG_HEXDUMP_DBG(input->script_sig, input->script_len, "scriptSig");
    }
  }

  m_tx->inputs_size = p - txbin - 4 /* version */ - 1 /* inputs len */;

  //LOG_DBG("inputs size: %d", m_tx->inputs_size);
  return true;  
}

bool crypt0_btc_transaction_outputs_parse(const uint8_t * txbin, int txlen) 
{

  // check number of inputs
  m_tx->outputs_count = txbin[4 + 1 /* version + count */ + m_tx->inputs_size];
  if (m_tx->outputs_count == 0) {
    LOG_ERR("wrong outputs count for transaction: %d, from 1 to 252 expected",
            m_tx->outputs_count);
    return false;
  }
  //LOG_DBG("tx_outputs_count : 0x%02x", m_tx->outputs_count);

  m_tx->outputs = (btc_transaction_output_t *)
    malloc(sizeof(btc_transaction_output_t) * m_tx->outputs_count);
  if (m_tx->outputs == NULL) {
    LOG_ERR("memory allocation error");
    return false;
  }

  // setup outputs
  const uint8_t * p = &txbin[6 + m_tx->inputs_size];
  for(int i = 0; i < m_tx->outputs_count; i++) {
    btc_transaction_output_t * output = &m_tx->outputs[i];
    //*output = *((btc_transaction_output_t *)p);
    memcpy(output, p, sizeof(btc_transaction_output_t));

    //output->value = crypt0_le64_to_cpu(output->value);

    //if (output->script_len > 252 || output->script_len == 0) {
    if (output->script_len != 0x16) {
      LOG_ERR("out %d script len is wrong: %d", i, output->script_len);
      return false;
    }

    p += 8 /* value */ + 1 /* script len */;

    //output->script_pubkey = p;

    p += output->script_len;

    // check length
    if (p - txbin > txlen) {
      LOG_ERR("transaction error, output %d", i);
      return false;
    }

    //LOG_DBG("n %d; value: %d; scriptLen: %d", i, (int)output->value, (int)output->script_len);
    if (output->script_len > 0) {
      //LOG_HEXDUMP_DBG(output->script_pubkey,output->script_len,"scriptPubKey");
    }
  }
  m_tx->outputs_size = p - txbin - 4 /* version */ - 1 /* inputs len */ - 
    m_tx->inputs_size - 1 /* outputs_len */;

  //LOG_DBG("outputs size: %d", m_tx->outputs_size);

  if (m_tx->inputs_size + m_tx->outputs_size + 
      10/* version,locktime,inputs len, outputs len */ != txlen) 
  {
    //LOG_DBG("wrong tx len: %d, expected: %d", txlen, m_tx->inputs_size + m_tx->outputs_size + 10);
    return false;
  }

  //m_tx->locktime = crypt0_le32_to_cpu(*((uint32_t *)p));
  m_tx->nLocktime = *((uint32_t *)p);
  //LOG_DBG("locktime: 0x%08x", crypt0_le32_to_cpu(m_tx->nLocktime));
  return true;
}

bool crypt0_btc_transaction_witness_parse(const uint8_t * txbin, int txlen) 
{
  return true;
}

const btc_transaction_t * crypt0_btc_transaction_parse(const uint8_t * txbin, int txlen) 
{
  // init transaction
  if (!crypt0_btc_transaction_init() ||
      !crypt0_btc_transaction_version_parse(txbin, txlen) ||
      !crypt0_btc_transaction_inputs_parse(txbin, txlen) ||
      !crypt0_btc_transaction_outputs_parse(txbin, txlen) ||
      !crypt0_btc_transaction_witness_parse(txbin, txlen))
  {
    return NULL;
  }

  LOG_DBG("Success");
  return m_tx;
}

// set transaction input for a specified transaction
bool crypt0_btc_transaction_script_sig_set(uint16_t input, const uint8_t * scriptsig) 
{
  return false;
}

bool crypt0pro_btc_pubkey_from_seed(const uint8_t * seed, bip_path_data * bip, uint8_t * pub_compressed, int publen)
{
  if (publen != 33) {
    LOG_ERR("wrong pubkey len: %d, expected 33", publen);
    return false;
  }

  uint8_t secret[CRYPT0_BIP32_SECRET_BYTES];
	crypt0_bip32_seed_to_secret(seed, secret);

  uint32_t hardened_offset = 0x80000000;

  if (bip->purpose & hardened_offset || 
      bip->coin_type & hardened_offset || 
      bip->account & hardened_offset)
  {
    hardened_offset = 0;
  }

	crypt0_bip32_derive_secret_index(secret, bip->purpose + hardened_offset);
	crypt0_bip32_derive_secret_index(secret, bip->coin_type + hardened_offset);
	crypt0_bip32_derive_secret_index(secret, bip->account + hardened_offset);
	crypt0_bip32_derive_secret_index(secret, bip->change);
	crypt0_bip32_derive_secret_index(secret, bip->address_index);

	//LOG_HEXDUMP_DBG(secret, sizeof(secret), "secret");
  memset(pub_compressed, 0, 33);
  if (crypt0_secp256k1_public_key_compressed(secret, 32, pub_compressed, 33) != CRYPT0_OK){
    return false;
  }

  return true;
}