#include "crypt0_sha.h"
#include "crypt0.h"
#include "intc.h"

#define TYPED_DATA_LEN SHA3_HASHLEN * 2 + 2
#define SHA3_HASHLEN 32
#define SHA3_HASHLEN_HEX 64

// #define MAIL_TYPEHASH "a0cedeb2dc280ba39b857546d74f5549c3a1d7bdc2dd96bf881f76108e23dac2"
// #define PERSON_TYPEHASH "b9d8c78acf9b987311de6c7b45bb6a9c8e1bf361fa7fd3467a2163f994c79500"
// #define PERMITSINGLE_TYPEHASH "f3841cd1ff0085026a6327b620b67997ce40f282c88a8e905a7a5626e310f3d0"
// #define PERMITDETAILS_TYPEHASH "65626cad6cb96493bf6f5ebea28756c966f023ab9e8a83a7101849d5573b3678"
// #define SAFETX_TYPEHASH "bb8310d486368db6bd6f849402fdd73ad53d316b5a4b2644ad6efe0f941286d8"

#define ADDRESS_LEN_HEX 43
#define ADDRESS_LEN_BIN 20

// typedef struct {
//   char name[50];
//   char wallet[ADDRESS_LEN_HEX];
// } person_t;

// typedef struct {
//   person_t from;
//   person_t to;
//   char contents[100];
// } mail_t;

// typedef struct {
//   char to[ADDRESS_LEN_HEX]; //address
//   uint8_t value_bin[32]; //uint256
//   uint8_t data_hash[32]; //keccak
//   uint8_t operation[32]; //uint8
//   uint8_t safeTxGas_bin[32]; //uint256
//   uint8_t baseGas_bin[32]; //uint256
//   uint8_t gasPrice_bin[32]; //uint256
//   char gasToken[ADDRESS_LEN_HEX]; //address
//   char refundReceiver[ADDRESS_LEN_HEX]; //address
//   uint8_t nonce_bin[32]; //uint256
// } SafeTx_t;

// typedef struct {
//   struct {
//     char token[ADDRESS_LEN_HEX]; //address
//     uint8_t amount[32];
//     uint8_t expiration_bin[32];
//     uint8_t nonce_bin[32];
//   } details;
//   char spender[ADDRESS_LEN_HEX];
//   uint8_t sigDeadline_bin[32];
// } PermitSingle_t;

#define NAME_IS_SET 1 << 0
#define VERSION_IS_SET 1 << 1
#define CHAINID_IS_SET 1 << 2
#define VERIFYINGCONTRACT_IS_SET 1 << 3
#define SALT_IS_SET 1 << 4

typedef enum {
  BOOL = -1,
  ADDRESS = -2,
  BYTES32 = -3,
  BYTES = -4,
  STRING = -5,
  ARRAY = -6,
  STRUCTURE = -7
} data_types_enum;

typedef struct {
  data_types_enum type_enum;
  char type[50];
  char name[50];
} typeDescriptor_t;

typedef struct {
  uint8_t value[32];
} msg_data_t;

#define ENCODED_TYPE_LEN 200
typedef struct {
  char name[50];
  typeDescriptor_t * members;
  uint32_t members_count;
  uint32_t structure_members_count;
  char typeEncoded[ENCODED_TYPE_LEN];
} DataType_t;

typedef struct {
  DataType_t type;
  msg_data_t * data;
} TypedDataStruct_t;

typedef struct {
  TypedDataStruct_t domain;

  DataType_t * types;
  uint32_t types_count;

  TypedDataStruct_t primary_struct;
} typedMessage_t;

bool crypt0pro_TypedDataHash(const uint8_t * data, uint32_t datalen, uint8_t * out, uint32_t outlen);

bool crypt0pro_parse_json_typed_message(const uint8_t *s, uint32_t s_len, typedMessage_t *typedMessage);
bool encodeStruct(TypedDataStruct_t * typedStruct, uint8_t * outhash, uint32_t outlen);