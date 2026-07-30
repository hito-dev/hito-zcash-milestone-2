#include "crypt0pro_near_borsh.h"

#include "crypt0_byteorder.h"
#include <string.h>
#include <stdint.h>

int borsh_decode_uint64(const uint8_t * buf, int buflen, uint64_t * value) 
{
  if (buflen < 8) {
    return -1;
  }
  *value = crypt0_le64_to_cpu(*(uint64_t *)buf);
  return sizeof(uint64_t);
}

int borsh_decode_string(const uint8_t * buf, int buflen, char * value) {
  if (buflen < 4) {
    return -1;
  }
  uint32_t len = crypt0_le32_to_cpu(*(uint64_t *)buf);
  if (len > 64 || len == 0) {
    return -1;
  }
  if (len + 4 > buflen) {
    return -1;
  }
  memcpy(value, buf + 4, len);
  value[len] = '\0';
  return 4 + len;
}

int borsh_decode_pubkey(const uint8_t * buf, int buflen, near_pubkey_t * key) {
  if (buflen < 33) {
    return -1;
  }
  memcpy(key, buf, 33);
  return 33;
}

int borsh_decode_actions(const uint8_t * buf, int buflen, near_action_t * actions)
{
  if (buflen < 4) {
    return -1;
  }
  uint32_t count = crypt0_le32_to_cpu(*(uint64_t *)buf);
}
