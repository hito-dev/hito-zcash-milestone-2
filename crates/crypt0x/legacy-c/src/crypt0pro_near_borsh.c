#include "crypt0pro_near_borsh.h"

#include "crypt0_byteorder.h"
#include <string.h>
#include <stdint.h>
#include <stdlib.h>
#define INTC_IMPLEMENTATION
#include <intc.h>

#include "crypt0_log.h"

#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-variable"
LOG_MODULE_REGISTER(crypt0pro_near_borsh, LOG_LEVEL_DBG);
#pragma GCC diagnostic pop

// return number of bytes decoded, -1 on error
int borsh_decode_uint64(const uint8_t * buf, int buflen, uint64_t * value) {
  if (buflen < 8) {
    LOG_ERR("error decoding uint64");
    return -1;
  }
  uint64_t tmp; 
  memcpy(&tmp, buf, 8);
  *value = crypt0_le64_to_cpu(tmp);
  return sizeof(uint64_t);
}

void crypt0_le128_to_cpu(const uint8_t * buf, int buflen, intc_u128 * value) {
  if (buflen < 16) 
  {
    LOG_ERR("error decoding le128");
    return;
  }

  uint64_t tmp;
  memcpy(&tmp, buf, 8);
  uint64_t first  = crypt0_le64_to_cpu(tmp);
  memcpy(&tmp, buf + 8, 8);
  uint64_t second = crypt0_le64_to_cpu(tmp);

  *value = INTC_U128(first, second);
}

int borsh_decode_uint128(const uint8_t * buf, int buflen, intc_u128 * value) {
  if (buflen < 16) {
    LOG_ERR("error decoding uint128");
    return -1;
  }
  crypt0_le128_to_cpu(buf, buflen, value);
  return 16;
}

// return number of bytes decoded, -1 on error
int borsh_decode_string(const uint8_t * buf, int buflen, near_string_t * str) {
  if (buflen < 4) {
    LOG_ERR("no string");
    return -1;
  }
  uint32_t len = crypt0_le32_to_cpu(*(uint32_t *)buf);
  if (len > NEAR_MAX_STRING || len == 0) {
    LOG_ERR("String too long or 0: %d", len);
    return -1;
  }
  if (buflen < len + 4) {
    LOG_ERR("Buffer too short for given len");
    return -1;
  }
  str->len = len;
  memcpy(str->c_str, buf + 4, str->len);
  str->c_str[str->len] = '\0';
  return 4 + str->len;
}

// return number of bytes decoded, -1 on error
int borsh_decode_pubkey(const uint8_t * buf, int buflen, near_pubkey_t * key) {
  if (buflen < 33) {
    return -1;
  }
  key->type = buf[0];
  memcpy(key->data, buf + 1, 32);
  return 33;
}

// return number of bytes decoded, -1 on error
int borsh_decode_signature(const uint8_t * buf, int buflen, near_signature_t * key) {
  if (buflen < 65) {
    return -1;
  }
  key->type = buf[0];
  memcpy(key->data, buf + 1, 64);
  return 65;
}

// return number of bytes decoded, -1 on error
int borsh_decode_array(const uint8_t * buf, int buflen, uint8_t **array) {
  if (buflen < 4) {
    return -1;
  }
  int len = crypt0_le32_to_cpu(*(uint32_t *)buf);
  if (buflen < len + 4) {
    return -1;
  }
  if (!(*array = malloc(sizeof(uint8_t)*len))) {
    return -1;
  }
  for (int i = 0; i < len; i++)
  {
    (*array)[i] = buf[i + 4];
  }
  return len + 4;
}

// return number of bytes decoded, -1 on error
int borsh_decode_string_array(const uint8_t * buf, int buflen, near_string_t **array) {
  if (buflen < 4) {
    return -1;
  }
  int len = crypt0_le32_to_cpu(*(uint32_t *)buf);
  if (buflen < len + 4) {
    return -1;
  }
  if (!(*array = malloc(sizeof(near_string_t)*len))) {
    return -1;
  }
  int ret = 4;
  for (int i = 0; i < len; i++)
  {
    ret += borsh_decode_string(&buf[ret], buflen - ret, array[i]);
  }
  return ret;
}

// return number of bytes decoded, -1 on error
int borsh_decode_option(const uint8_t * buf, int buflen, intc_u128 *option) {
  if (buflen < 1) {
    return -1;
  }
  if (!buf[0]) {
    return 1;
  }
  if (buf[0]!= 1) {
    return -1;
  }

  if (buflen < 16) {
    return -1;
  }
  borsh_decode_uint128(buf + 1, buflen - 1, option);
  return 17;
}

// return number of bytes decoded and allocate memory for actions
int borsh_decode_action(const uint8_t * buf, int buflen, near_action_t * action, near_transaction_t * tx) {
  int ret = -1;
  int ret_tmp = -1;

  if (buflen < 1) {
    return -1;
  }
  action->type = buf[0];
  switch(action->type) {
    case NEAR_CREATE_ACCOUNT:
      ret = 0;
      break;
    case NEAR_DEPLOY_CONTRACT:
      ret = borsh_decode_array(buf + 1, buflen - 1, &action->deploy_contract.contract_code);
      if (ret == -1)
        return -1;
      action->deploy_contract.contract_code_size = ret - 4;
      break;
    case NEAR_FUNCTION_CALL:
      ret = borsh_decode_string(buf + 1, buflen - 1, &action->function_call.method_name);
      if (ret == -1)
        return -1;
      ret_tmp = borsh_decode_array(buf + 1 + ret, buflen - 1 - ret, &action->function_call.args);
      if (ret_tmp == -1)
        return -1; else 
        {
          action->function_call.args_len = ret_tmp - 4;
          ret += ret_tmp;
        }
      ret_tmp = borsh_decode_uint64(buf + 1 + ret, buflen - 1 - ret, &action->function_call.gas);
      if (ret_tmp == -1)
        return -1; else 
        ret += ret_tmp;
      ret_tmp = borsh_decode_uint128(buf + 1 + ret, buflen - 1 - ret, &action->function_call.deposit);
      if (ret_tmp == -1)
        return -1; else 
        ret += ret_tmp;
      break;
    case NEAR_TRANSFER:
      ret = borsh_decode_uint128(buf + 1, buflen - 1, &action->value); 
      if (ret == -1)
        return -1;
      break;
    case NEAR_STAKE:
      ret = borsh_decode_uint128(buf + 1, buflen - 1, &action->stake.stake);
      if (ret == -1)
        return -1;
      ret_tmp = borsh_decode_pubkey(buf + 17, buflen - 17, &action->stake.pubkey);
      if (ret_tmp == -1)
        return -1; else 
        ret += ret_tmp;
      break;
    case NEAR_ADD_KEY:
      ret = borsh_decode_pubkey(buf + 1, buflen - 1, &action->add_key.pubkey);
      if (ret == -1)
        return -1;
      ret_tmp = borsh_decode_uint64(buf + 1 + ret, buflen - 1 - ret, &action->add_key.nonce);
      if (ret_tmp == -1)
        return -1; else 
        ret += ret_tmp;
      ret += 1;
      if (buflen <= 1 + ret) 
      {
        return -1;
      }
      action->add_key.key_permission.access_key = buf[1 + ret];
      switch (action->add_key.key_permission.access_key) 
      {
        case FUNCTION_CALL_PERMISSION:
          ret_tmp= borsh_decode_option(buf + 1 + ret, buflen - 1 - ret, &action->add_key.key_permission.function_call.allowance);
          if (ret_tmp == -1)
            return -1; else 
            ret += ret_tmp;
          ret_tmp = borsh_decode_string(buf + 1 + ret, buflen - 1 - ret, &action->add_key.key_permission.function_call.receiver_id);
          if (ret_tmp == -1)
            return -1; else 
            ret += ret_tmp;
          ret_tmp = borsh_decode_string_array(buf + 1 + ret, buflen - 1 - ret, &action->add_key.key_permission.function_call.method_names);
          if (ret_tmp == -1)
            return -1; else 
            ret += ret_tmp;
          break;
        case FULL_ACCESS_PERMISSION:
          action->add_key.key_permission.full_access = 1;
          break;
        default:
          break;
      }
      break;
    case NEAR_DELETE_KEY:
      ret = borsh_decode_pubkey(buf + 1, buflen - 1, &action->delete_key);
      break;
    case NEAR_DELETE_ACCOUNT:
      ret = borsh_decode_string(buf + 1, buflen - 1, &action->delete_account);
      break;
    case NEAR_SIGNED_DELEGATE:
      //TODO: bad error recognition
      ret = borsh_decode_string(buf + 1, buflen - 1, &action->signed_delegate.senderid);
      if (ret == -1)
        return -1;
      ret_tmp = borsh_decode_string(buf + 1 + ret, buflen - 1 - ret, &action->signed_delegate.receiverid);
      if (ret_tmp == -1)
        return -1; else 
        ret += ret_tmp;
      ret_tmp = borsh_decode_actions(buf + 1 + ret, buflen - 1 - ret, &tx->delegate_actions, tx);
      if (ret_tmp == -1)
        return -1; else 
        ret += ret_tmp;
      ret_tmp = borsh_decode_uint64(buf + 1 + ret, buflen - 1 - ret, &action->signed_delegate.nonce);
      if (ret_tmp == -1)
        return -1; else 
        ret += ret_tmp;
      ret_tmp = borsh_decode_uint64(buf + 1 + ret, buflen - 1 - ret, &action->signed_delegate.block_height);
      if (ret_tmp == -1)
        return -1; else 
        ret += ret_tmp;
      ret_tmp = borsh_decode_pubkey(buf + 1 + ret, buflen - 1 - ret, &action->signed_delegate.pubkey);
      if (ret_tmp == -1)
        return -1; else 
        ret += ret_tmp;
      ret_tmp = borsh_decode_signature(buf + 1 + ret, buflen - 1 - ret, &action->signed_delegate.signature);
      if (ret_tmp == -1)
        return -1; else 
        ret += ret_tmp;
      break;
    default:
      break;
  }
  return ret;
}

// return number of bytes decoded and allocate memory for actions
int borsh_decode_actions(const uint8_t * buf, int buflen, 
                         near_actions_buf_t * actions, near_transaction_t * tx) {
  if (buflen < 4) {
    LOG_ERR("expected actions");
    return -1;
  }
  actions->actions_count = crypt0_le32_to_cpu(*(uint32_t *)buf);
  actions->actions = malloc(sizeof(near_action_t) * actions->actions_count);

  if (actions == NULL) {
    LOG_ERR("memory allocation error");
    return -1;
  }
  int ret = 4, ret_tmp = 0;
  for(int i = 0; i < actions->actions_count; i++) {
    ret_tmp = borsh_decode_action(buf + ret, buflen - ret, &actions->actions[i], tx);
    if (ret_tmp == -1)
      {
        LOG_ERR("error decoding action #%d", i);
        return -1;
      } else 
      ret += ret_tmp + 1;
  }
  return ret;
}

