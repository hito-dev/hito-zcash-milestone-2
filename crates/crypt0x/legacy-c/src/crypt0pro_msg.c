#include "crypt0pro_msg.h"

#include "jsmn.h"
#include "intc.h"

#include <stdlib.h>

#include "crypt0_log.h"
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-variable"
LOG_MODULE_REGISTER(crypt0pro_msg, LOG_LEVEL_DBG);
#pragma GCC diagnostic pop

#define MAX_VALUE_LEN 100
#define TOKENS 100

static int jsoneq(const char *json, jsmntok_t *tok, const char *s) {
  if (tok->type == JSMN_STRING && (int)strlen(s) == tok->end - tok->start &&
      strncmp(json + tok->start, s, tok->end - tok->start) == 0) {
    return 0;
  }
  return -1;
}

bool read_keyValue_str(const char *json_str, jsmntok_t *t, const char *key, char *value_out, int value_len)
{
  const char *str_value;
  int value_size;
  //LOG_DBG("key \"%s\":\"%.*s\"", key, t[1].end - t[1].start, json_str + t[1].start);
  if (jsoneq(json_str, t, key) == 0) {
    str_value = json_str + t[1].start;
    value_size = t[1].end - t[1].start;
    
    if (value_len < value_size + 1) {
      LOG_ERR("value_len is too small");
      return false;
    }
    
    strncpy(value_out, str_value, value_size);
    value_out[value_size] = '\0';
    return true;
  }

  LOG_ERR("key %s not found", key);
  return false;
}

void append_zeros(char *s, int size) {
  if (size + 1 < strlen(s)) {
    LOG_ERR("size is too small");
    return;
  }
  for (int i = size; i >= 0; i--) {
    s[i + 1] = s[i];
  }
  s[0] = '0';
}

bool intc_u256_string_to_32_le_bytes(const char *input_decimal, uint32_t inputlen, uint8_t output[32]) {
  struct intc_u256_init_result result;
  if (strlen(input_decimal) > inputlen) {
    LOG_ERR("input_decimal is not null-terminated");
    return false;
  }
  if (input_decimal[0] == '0' && input_decimal[1] == 'x') {
    result = intc_u256_init_hex_cstring(&input_decimal[2], inputlen - 2, 0);
    //LOG_DBG("hex, input_decimal %.*s", inputlen - 2, &input_decimal[2]);
  } else {
    result = intc_u256_init_cstring(input_decimal, inputlen, 0);
  }
  intc_u256_string hex_string;
  if (result.success == true) {
    hex_string = intc_u256_hex_str(result.value, 0, 0);
  } else {
    LOG_ERR("intc_u256 conversion failed, input: %s", input_decimal);
    return false;
  }

  char * input = hex_string.data;

  //LOG_DBG("hex_string %s, strlen %d", input, strlen(input));
  if (strlen(input) % 2 != 0) {
    append_zeros(input, inputlen);
  }

  uint32_t len = strlen(input);
  if (strncmp(input, "0", len) == 0) {
    return true;
  }
  //LOG_DBG("hex_string %s, strlen %d", input, strlen(input));
  memset(output, 0, 32);
  uint64_t value = 0;
  for (int i = 0; i < len / 16; i++) {
    if (!crypt0_hex2bin(&input[i * 16], 16, (uint8_t *)&value, 8)) {
      return false;
    }
    memcpy(&output[32 - 8 * (i + 1)], &value, 8);
  }
  if (len % 16 != 0) {
    if (!crypt0_hex2bin(&input[len - len % 16], len % 16, (uint8_t *)&value, (len % 16) / 2)) {
      return false;
    }
    memcpy(&output[32 - len / 2], &value, (len % 16) / 2);
  }
  return true;
}

bool read_keyValue_uint256(const char *json_str, jsmntok_t *t, const char *key, uint8_t *value, int value_len)
{
  if (value_len != 32) {
    return false;
  }
  int value_size = value_len * 2 + 1;
  char str_value[value_size];
  //LOG_DBG("key \"%s\":\"%.*s\"", key, t[1].end - t[1].start, json_str + t[1].start);
  if (!read_keyValue_str(json_str, t, key, str_value, value_size)) {
    LOG_ERR("read_keyValue_str failed");
    return false;
  }
  return intc_u256_string_to_32_le_bytes(str_value, strlen(str_value), value);
}

bool sort_structures_in_alphabetic_order(typedMessage_t *typedMessage) {
  DataType_t *primary_type = &typedMessage->primary_struct.type;

  for (int i = 0; i < typedMessage->types_count; i++) {
    if (strncmp(typedMessage->types[i].name, primary_type->name, 50) == 0) {
      DataType_t temp = typedMessage->types[i];
      typedMessage->types[i] = typedMessage->types[typedMessage->types_count - 1];
      typedMessage->types[typedMessage->types_count - 1] = temp;
    }
    if (strncmp(typedMessage->types[i].name, "EIP712Domain", 12) == 0) {
      DataType_t temp = typedMessage->types[i];
      typedMessage->types[i] = typedMessage->types[typedMessage->types_count - 2];
      typedMessage->types[typedMessage->types_count - 2] = temp;
    }
  }

  for (int i = 0; i < typedMessage->types_count - 2; i++) {
    for (int j = i + 1; j < typedMessage->types_count - 2; j++) {
      if (typedMessage->types[i].name[0] > typedMessage->types[j].name[0]) {
        DataType_t temp = typedMessage->types[i];
        typedMessage->types[i] = typedMessage->types[j];
        typedMessage->types[j] = temp;
      }
    }
  }
  return true;
}

bool encodeType(DataType_t *data_type)
{
  char * output = data_type->typeEncoded;
  int out_size = ENCODED_TYPE_LEN;
  
  strncpy(output, data_type->name, 50);
  strncat(output, "(", out_size - strlen(output) - 1);

  for (int i = 0; i < data_type->members_count; i++) {
    strncat(output, data_type->members[i].type, out_size - strlen(output) - 1);
    strncat(output, " ", out_size - strlen(output) - 1);
    strncat(output, data_type->members[i].name, out_size - strlen(output) - 1);
    if (i < data_type->members_count - 1) {
      strncat(output, ",", out_size - strlen(output) - 1);
    }
  }

  strncat(output, ")", out_size - strlen(output) - 1);
  
  //LOG_DBG("output %s", output);

  return true;
}

bool is_converted_to_32_bytes(const char *type_name) {
  return strncmp(type_name, "uint", 4) == 0 || strncmp(type_name, "bytes32", 7) == 0;
}

int parseType(const char * input_str, jsmntok_t *type_object_token, DataType_t * data_type) {
  int ret_count = 2;
  
  if (type_object_token->end - type_object_token->start + 3 > 50) {
    LOG_ERR("type name is too long %.*s", type_object_token->end - type_object_token->start, input_str + type_object_token->start);
    return -1;
  }

  strncpy(data_type->name, input_str + type_object_token->start, type_object_token->end - type_object_token->start);
  data_type->name[type_object_token->end - type_object_token->start] = '\0';
  // LOG_DBG("Output %s", output);
  // strncpy(output, TypeName, out_size - 1);

  const char *ptr = strchr(input_str, '[');
  if (!ptr) {
    LOG_ERR("type is not an array");
    return -1;
  }
  ptr++;

  //LOG_DBG("token size %d, token %.*s", type_object_token[1].size, type_object_token[1].end - type_object_token[1].start, input_str + type_object_token[1].start);

  if (type_object_token[1].type == JSMN_ARRAY) {
    data_type->members = malloc(type_object_token[1].size * sizeof(typeDescriptor_t));
    if (data_type == NULL) {
      LOG_ERR("malloc failed");
      return -1;
    }
    data_type->members_count = type_object_token[1].size;
    data_type->structure_members_count = 0;
    
    char name[50] = {0}, type[50] = {0};
    
    for (int j = 0; j < type_object_token[1].size; j++) {
      jsmntok_t *t = &type_object_token[2 + j * 5];
      // LOG_DBG("token %.*s", t[0].end - t[0].start, input_str + t[0].start);
      if (!read_keyValue_str(input_str, &t[1], "name", name, 50)) {
        return -1;
      }
      if (!read_keyValue_str(input_str, &t[3], "type", type, 50)) {
        return -1;
      }

      strncpy(data_type->members[j].name, name, 50);
      strncpy(data_type->members[j].type, type, 50);
      
      if (is_converted_to_32_bytes(type)) {
        data_type->members[j].type_enum = BYTES32;
      } else if (strncmp(type, "bool", 4) == 0) {
        data_type->members[j].type_enum = BOOL;
      } else if (strncmp(type, "address", 7) == 0) {
        data_type->members[j].type_enum = ADDRESS;
      } else if (strncmp(type, "bytes", 5) == 0) {
        data_type->members[j].type_enum = BYTES;
      } else if (strncmp(type, "string", 6) == 0) {
        data_type->members[j].type_enum = STRING;
      } else if (strncmp(type, "array", 5) == 0) {
        data_type->members[j].type_enum = ARRAY;
      } else if (t->type == JSMN_OBJECT)  {
        data_type->members[j].type_enum = STRUCTURE;
        data_type->structure_members_count++;
      } else {
        LOG_ERR("unknown type %s", type);
        return -1;
      }

      ret_count += 5;
    }

    if (!encodeType(data_type)) {
      return -1;
    }
  } else {
    LOG_ERR("type is not an array: %.*s", type_object_token[1].end - type_object_token[1].start, input_str + type_object_token[1].start);
    return -1;
  }

  //LOG_DBG("output %s", output);

  return ret_count;
}

bool parse_typesStruct(const char * input_str, jsmntok_t *types_token, typedMessage_t *typedMessage)
{
  if (types_token->type != JSMN_OBJECT) {
    LOG_ERR("types is not an object, but %d, %.*s", types_token->type, types_token->end - types_token->start, input_str + types_token->start);
    return false;
  }
  
  typedMessage->types_count = types_token->size;
  typedMessage->types = malloc(typedMessage->types_count * sizeof(DataType_t));
  if (typedMessage->types == NULL) {
    LOG_ERR("malloc failed");
    return false;
  }

  int tokens_read = 0;
  int ret;

  for (int i = 0; i < typedMessage->types_count; i++) {
    jsmntok_t *type_object_token = &types_token[1 + tokens_read];
    ret = parseType(input_str, type_object_token, &typedMessage->types[i]);
    if (ret == -1) {
      return false;
    } else {
      tokens_read += ret;
    }

  }
  
  return true;
}

bool encodedPrimaryType(typedMessage_t * msg)
{
  DataType_t * primary_type = &msg->primary_struct.type;

  sort_structures_in_alphabetic_order(msg);

  for (int i = 0; i < msg->types_count; i++) {
    if (strncmp(msg->types[i].name, primary_type->name, 50) == 0 
        || strncmp(msg->types[i].name, "EIP712Domain", 12) == 0) {
      continue;
    }
    strncat(primary_type->typeEncoded, msg->types[i].typeEncoded, ENCODED_TYPE_LEN - strlen(primary_type->typeEncoded) - 1);
  }

  return true;
}

bool encodeAddress(const char * json_str, jsmntok_t *t, const char * typeDescriptor_name, uint8_t * out, uint32_t outlen)
{
  char s[50];
  if (!read_keyValue_str(json_str, t, typeDescriptor_name, s, 50)) {
    return false;
  }
  uint32_t s_len = strlen(s);
  if (outlen != 32 || (s_len != ADDRESS_LEN_HEX - 1 && s_len != ADDRESS_LEN_HEX - 3)) {
    return false;
  }
  memset(out, 0, 32);
  if (s_len == ADDRESS_LEN_HEX - 1) {
    if (s[0] != '0' || s[1] != 'x') {
      return false;
    }
    
    return crypt0_hex2bin(&s[2], s_len - 2, &out[12], 20);
  }

  return crypt0_hex2bin(s, s_len, &out[12], 20);
}

bool encodeBoolean(const char *json_str, jsmntok_t *t, const char *typeDescriptor_name, uint8_t *out, uint32_t outlen)
{
  if (outlen != 32) {
    return false;
  }

  char boolean_str[6];
  if (!read_keyValue_str(json_str, t, typeDescriptor_name, boolean_str, 6)) {
    return false;
  }

  memset(out, 0, 32);
  if (strncmp(boolean_str, "true", 4) == 0) {
    out[31] = 1;
  } else if (strncmp(boolean_str, "false", 5) == 0) {
    out[31] = 0;
  } else {
    LOG_ERR("Unknown boolean value: %s", boolean_str);
    return false;
  }

  return true;
}

bool encodeBytes(const char *json_str, jsmntok_t *t, const char *typeDescriptor_name, uint8_t *out, uint32_t outlen)
{
  int data_len = t[1].end - t[1].start;
  if (data_len % 2 != 0 || data_len > 2 * MAX_VALUE_LEN) {
    LOG_ERR("data_len is not even");
    return false;
  }

  uint8_t *data_bin = malloc((data_len / 2) * sizeof(uint8_t));
  if (data_bin == NULL) {
    LOG_ERR("malloc failed");
    return false;
  }

  int start_offset = 0;
  if (json_str[t[1].start] == '0' && json_str[t[1].start + 1] == 'x') {
    start_offset = 2;
    data_len -= 2;
  }

  crypt0_hex2bin(json_str + t[1].start + start_offset, data_len, data_bin, data_len / 2);
  //LOG_DBG("data %.*s", data_len, json_str + t[1].start);

  if (!crypt0_sha3_keccak(data_bin, data_len / 2, out, outlen)) {
    LOG_ERR("crypt0_sha3_keccak failed");
    free(data_bin);
    return false;
  }

  free(data_bin);
  return true;
}

bool encodeString(const char * json_str, jsmntok_t *t, const char * typeDescriptor_name, uint8_t * out, uint32_t outlen)
{
  if (outlen != 32) {
    return false;
  }
  char s[50];
  if (!read_keyValue_str(json_str, t, typeDescriptor_name, s, 50)) {
    LOG_ERR("read_keyValue_str failed: %s", typeDescriptor_name);
    return false;
  }
  return crypt0_sha3_keccak((uint8_t *)s, strlen(s), out, 32);
}

bool encodeStruct(TypedDataStruct_t * typedStruct, uint8_t * outhash, uint32_t outlen) {
  if (outlen != 32) {
    return false;
  }

  uint32_t out_size = typedStruct->type.members_count * 32 + SHA3_HASHLEN;
  uint8_t out [out_size];
  memset(out, 0, out_size);

  if (!crypt0_sha3_keccak((uint8_t *)typedStruct->type.typeEncoded, strlen(typedStruct->type.typeEncoded), out, SHA3_HASHLEN)) {
    return false;
  }

  for (int i = 0; i < typedStruct->type.members_count; i++) {
    memcpy(&out[(i + 1) * 32], typedStruct->data[i].value, 32);
  }

  //LOG_HEXDUMP_DBG(out, out_size, "encodeStruct");
  
  return crypt0_sha3_keccak(out, out_size, outhash, 32);
}

bool parse_StructData(const char *json_str, jsmntok_t *t, TypedDataStruct_t *typedStruct, typedMessage_t *typedMessage) { //TODO: change to parent struct instead of typedMessage
  int tokens_read = 1;
  TypedDataStruct_t subStruct = {0};

  if (typedStruct->type.members_count != t->size) {
    LOG_ERR("typedStruct->type.members_count %d, t->size %d", typedStruct->type.members_count, t->size);
    return false;
  }

  if (typedStruct == NULL) {
    LOG_ERR("typedStruct is NULL");
    return false;
  }

  // for (int i = 0; i < typedMessage->types_count; i++) {
  //   for (int j = 0; j < typedMessage->types[i].members_count; j++) {
  //     LOG_DBG("name %s, type %s", typedMessage->types[i].members[j].name, typedMessage->types[i].members[j].type);
  //   }
  // }

  //LOG_DBG("typedStruct->type.name %s", typedStruct->type.name);

  for (int i = 0; i < typedStruct->type.members_count; i++) {
      //LOG_DBG("encoding token %d/%d: [%.*s]", i, typedStruct->type.members_count, t[tokens_read].end - t[tokens_read].start, json_str + t[tokens_read].start);
      switch (typedStruct->type.members[i].type_enum) {
      case BOOL:
        if (!encodeBoolean(json_str, &t[tokens_read], typedStruct->type.members[i].name, typedStruct->data[i].value, 32)) {
          return false;
        }
        tokens_read += 2;
        break;
      case ADDRESS:
        if (!encodeAddress(json_str, &t[tokens_read], typedStruct->type.members[i].name, typedStruct->data[i].value, 32)) {
          return false;
        }
        tokens_read += 2;
        break;
      case BYTES32:
        if (!read_keyValue_uint256(json_str, &t[tokens_read], typedStruct->type.members[i].name, typedStruct->data[i].value, 32)) {
          return false;
        }
        tokens_read += 2;
        break;
      case BYTES:
        if (!encodeBytes(json_str, &t[tokens_read], typedStruct->type.members[i].name, typedStruct->data[i].value, 32)) {
          return false;
        }
        tokens_read += 2;
        break;
      case STRING:
        if (!encodeString(json_str, &t[tokens_read], typedStruct->type.members[i].name, typedStruct->data[i].value, 32)) {
          return false;
        }
        tokens_read += 2;
        break;
      case STRUCTURE:
        //subStruct.type = typedMessage->primary_struct.type.members[structs_read];
        subStruct.data = NULL;
        for (int b = 0; b < typedMessage->types_count; b++) {
          if (strncmp(typedMessage->types[b].name, typedStruct->type.members[i].type, 50) == 0) {
            subStruct.type = typedMessage->types[b];
            subStruct.data = malloc(subStruct.type.members_count * sizeof(DataType_t));
            break;
          }
        }

        if (subStruct.data == NULL) {
          LOG_ERR("subStruct.data is NULL");
          return false;
        }

        if (!parse_StructData(json_str, &t[tokens_read + 1], &subStruct, typedMessage)) {
          free(subStruct.data);
          return false;
        }

        if (!encodeStruct(&subStruct, typedStruct->data[i].value, 32)) {
          free(subStruct.data);
          return false;
        } 
        //structs_read++;
        tokens_read += subStruct.type.members_count * 2 + 2;

        free(subStruct.data);
        subStruct.data = NULL;
        break;
      default:
        LOG_ERR("Unknown type: %d:%s", typedStruct->type.members[i].type_enum, typedStruct->type.members[i].type);
        return false;
      }
    }
    
  return true;
}


bool crypt0pro_parse_json_typed_message(const uint8_t *s_bin, uint32_t s_len, typedMessage_t *typedMessage) {
  jsmn_parser p;

  jsmn_init(&p);
  jsmntok_t t[TOKENS];

  const char *s = (const char *)s_bin;

  int r = jsmn_parse(&p, s, s_len, t, TOKENS);

  //LOG_DBG("s %.*s", s_len, s);

  if (r < 0) {
    //LOG_DBG("s %s", s);
    LOG_ERR("Failed to parse JSON: %d, stopped at %c", r, s[p.pos]);
    return false;
  }

  int i;
  for (i = 1; i < r; i++) {
    if (jsoneq(s, &t[i], "primaryType") == 0) {
      for (int j = 0; j < typedMessage->types_count; j++) {
        if (strncmp(typedMessage->types[j].name, s + t[i + 1].start, t[i + 1].end - t[i + 1].start) == 0) {
          typedMessage->primary_struct.type = typedMessage->types[j];
          if (!encodedPrimaryType(typedMessage)) {
            return false;
          }

          typedMessage->primary_struct.data = malloc(typedMessage->primary_struct.type.members_count * sizeof(msg_data_t));
          break;
        }
      }
    } else if (jsoneq(s, &t[i], "message") == 0) {
      //LOG_DBG("message: %.*s", t[i + 1].end - t[i + 1].start, s + t[i + 1].start);
      if (!parse_StructData(s, &t[i + 1], &typedMessage->primary_struct, typedMessage)) {
        return false;
      }
    } else if (jsoneq(s, &t[i], "domain") == 0) {
      for (int j = 0; j < typedMessage->types_count; j++) {
        if (strncmp(typedMessage->types[j].name, "EIP712Domain", 12) == 0) {
          typedMessage->domain.type = typedMessage->types[j];
          typedMessage->domain.data = malloc(typedMessage->domain.type.members_count * sizeof(msg_data_t));
          break;
        }
      }

      if (typedMessage->domain.data == NULL) {
        LOG_ERR("domain not found");
        return false;
      }

      if (!parse_StructData(s, &t[i + 1], &typedMessage->domain, typedMessage)) {
        return false;
      }

      // LOG_DBG("- domain: %.*s", t[i + 1].end - t[i + 1].start, s + t[i + 1].start);
    } else if (jsoneq(s, &t[i], "types") == 0) {
      if (!parse_typesStruct(s, &t[i + 1], typedMessage)) {
        return false;
      }
      
    }
  }
  return true;
}

void crypt0pro_cleanup_typedMessage(typedMessage_t *typedMessage) {
  for (int i = 0; i < typedMessage->types_count; i++) {
    free(typedMessage->types[i].members);
  }
  free(typedMessage->types);
  free(typedMessage->primary_struct.data);
  free(typedMessage->domain.data);
}

bool crypt0pro_TypedDataHash(const uint8_t * data, uint32_t datalen, uint8_t * out, uint32_t outlen)
{
  uint8_t TypedData[TYPED_DATA_LEN];

  bool ret = false;

  typedMessage_t msg = {0};
  ret = crypt0pro_parse_json_typed_message(data, datalen, &msg);

  if (ret == true) {
    TypedData[0] = 0x19;
    TypedData[1] = 0x01;

    if (!encodeStruct(&msg.domain, &TypedData[2], SHA3_HASHLEN) || !encodeStruct(&msg.primary_struct, &TypedData[2 + SHA3_HASHLEN], SHA3_HASHLEN)) {
      ret = false;
    } else {
      ret = crypt0_sha3_keccak(TypedData, TYPED_DATA_LEN, out, outlen);
    }

    // LOG_HEXDUMP_DBG(domainSeparator, SHA3_HASHLEN, "domainSeparator");

    // LOG_HEXDUMP_DBG(messageHash, SHA3_HASHLEN, "messageHash");
    // LOG_HEXDUMP_DBG(TypedData, TYPED_DATA_LEN, "TypedData");
  }

  crypt0pro_cleanup_typedMessage(&msg);
  return ret;
}