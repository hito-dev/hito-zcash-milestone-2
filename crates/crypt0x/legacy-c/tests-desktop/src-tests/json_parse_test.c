#include "crypt0_sha.h"
#include "crypt0.h"
#include "crypt0_bip39.h"
#include "crypt0_bip32.h"
#include "crypt0_secp256k1.h"

#include "crypt0pro_msg.h"
#include "crypt0pro_eth.h"

#include "crypt0_log.h"
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-variable"
LOG_MODULE_REGISTER(json_parse_test, LOG_LEVEL_DBG);
#pragma GCC diagnostic pop

const char * test_str = "7b227479706573223a7b22506572736f6e223a5b7b226e616d65223a226e616d65222c2274797065223a22737472696e67227d2c7b226e616d65223a2277616c6c6574222c2274797065223a2261646472657373227d5d2c224d61696c223a5b7b226e616d65223a2266726f6d222c2274797065223a22506572736f6e227d2c7b226e616d65223a22746f222c2274797065223a22506572736f6e227d2c7b226e616d65223a22636f6e74656e7473222c2274797065223a22737472696e67227d5d2c22454950373132446f6d61696e223a5b7b226e616d65223a226e616d65222c2274797065223a22737472696e67227d2c7b226e616d65223a2276657273696f6e222c2274797065223a22737472696e67227d2c7b226e616d65223a22636861696e4964222c2274797065223a2275696e74323536227d2c7b226e616d65223a22766572696679696e67436f6e7472616374222c2274797065223a2261646472657373227d5d7d2c22646f6d61696e223a7b226e616d65223a224574686572204d61696c222c2276657273696f6e223a2231222c22636861696e4964223a22307831222c22766572696679696e67436f6e7472616374223a22307863636363636363636363636363636363636363636363636363636363636363636363636363636363227d2c227072696d61727954797065223a224d61696c222c226d657373616765223a7b2266726f6d223a7b226e616d65223a22436f77222c2277616c6c6574223a22307863643261336439663933386531336364393437656330356162633766653733346466386464383236227d2c22746f223a7b226e616d65223a22426f62222c2277616c6c6574223a22307862626262626262626262626262626262626262626262626262626262626262626262626262626262227d2c22636f6e74656e7473223a2248656c6c6f2c20426f6221227d7d";

const char * mail_type = "Mail(Person from,Person to,string contents)Person(string name,address wallet)";

const char * person_type = "Person(string name,address wallet)";

const char * exp_message_hash = "c52c0ee5d84264471806290a3f2c4cecfc5490626bf912d01f240d7a274b371e";

const char * exp_domain_name = "Ether Mail";
const char * exp_domain_version = "1";
//const intc_u256 exp_domain_chainId = INTC_U64_TO_U256(1);
const char * exp_domain_verifyingContract = "0xcccccccccccccccccccccccccccccccccccccccc";

const char * exp_typedDataHash_hex = "be609aee343fb3c4b28e1df9e632fca64fcfaede20f02e86244efddf30957bd2";

// const char * exp_domain_encode_hex = "8b73c3c69bb8fe3d512ecc4cf759cc79239f7b179b0ffacaa9a75d522b39400fc70ef06638535b4881fafcac8287e210e3769ff1a8e91f1b95d6246e61e4d3c6c89efdaa54c0f20c7adf612882df0950f5a951637e0307cdcb4c672f298b8bc60000000000000000000000000000000000000000000000000000000000000001000000000000000000000000cccccccccccccccccccccccccccccccccccccccc";

const char * exp_sig = "9e56e0ed1201d35e9d7c5c55c83fa69f09b77812c6382ff2820f67a11d7d9b6a08d7e6cad4792bf2c2cb9136cf41020b9800e292283f7d61dd105ec8de773f5f01";

const char * test_mnemonic = "zero zero zero zero zero zero zero zero zero zero zero zoo";

bool eth_priv(uint8_t secret[64])
{
  uint8_t seed[64];
  int ret = crypt0_bip39_mnemonic_to_seed((const uint8_t *)test_mnemonic, strlen(test_mnemonic), seed, 64);
  if (ret != 0) {
    LOG_DBG("crypt0_bip39_mnemonic_to_seed failed");
    return false;
  }

  crypt0_bip32_seed_to_secret(seed, secret);

  crypt0_bip32_derive_secret_index(secret, 44 + 0x80000000);
	crypt0_bip32_derive_secret_index(secret, 60 + 0x80000000);
	crypt0_bip32_derive_secret_index(secret, 0 + 0x80000000);
	crypt0_bip32_derive_secret_index(secret, 0);
	crypt0_bip32_derive_secret_index(secret, 0);

  char m_eth_addr[43];
  memset(m_eth_addr, 0, 43);
  crypt0_eth_addr_from_private(secret, 32, (uint8_t *)m_eth_addr, 42);

  //LOG_DBG("m_eth_addr: %s", m_eth_addr);
  return true;
}

void print_struct(typedMessage_t *typedMessage) 
{
  for (int i = 0; i < typedMessage->domain.type.members_count; i++) {
    LOG_DBG("domain member %d: %s", i, typedMessage->domain.type.members[i].name);
    LOG_DBG("domain member %d type: %s", i, typedMessage->domain.type.members[i].type);
  }

  for (int i = 0; i < typedMessage->types_count; i++) {
    LOG_DBG("type %d: %s", i, typedMessage->types[i].name);
    LOG_DBG("typeEncoded %d: %s", i, typedMessage->types[i].typeEncoded);
    LOG_DBG("members_count %d: %d", i, typedMessage->types[i].members_count);
    for (int j = 0; j < typedMessage->types[i].members_count; j++) {
      LOG_DBG("\tmember %d: %s", j, typedMessage->types[i].members[j].name);
      LOG_DBG("\tmember %d type: %s", j, typedMessage->types[i].members[j].type);
    }
  }

  LOG_DBG("primary_struct type: %s", typedMessage->primary_struct.type.name);
  LOG_DBG("primary_struct typeEncoded: %s", typedMessage->primary_struct.type.typeEncoded);
  LOG_DBG("primary_struct members_count: %d", typedMessage->primary_struct.type.members_count);

  for (int i = 0; i < typedMessage->primary_struct.type.members_count; i++) {
    LOG_DBG("primary_struct member %d: %s", i, typedMessage->primary_struct.type.members[i].name);
    LOG_DBG("primary_struct member %d type: %s", i, typedMessage->primary_struct.type.members[i].type);
  }
}

void free_struct(typedMessage_t *typedMessage) 
{
  for (int i = 0; i < typedMessage->types_count; i++) {
    free(typedMessage->types[i].members);
  }
  free(typedMessage->types);
  free(typedMessage->primary_struct.data);
  free(typedMessage->domain.data);
}

bool test__sign_mail() 
{
  uint8_t test_str_bin[strlen(test_str) / 2];
  crypt0_hex2bin(test_str, strlen(test_str), test_str_bin, strlen(test_str) / 2);

  //typedMessage_t typedMessage;
  // if (!crypt0pro_parse_json_typed_message(test_str_bin, strlen(test_str) / 2, &typedMessage)) {
  //   LOG_DBG("parse_json failed");
  //   return false;
  // }

  // LOG_DBG("domain name: %s", typedMessage.domain.name);
  // LOG_DBG("domain version: %s", typedMessage.domain.version);
  // LOG_DBG("domain verifyingContract: %s", typedMessage.domain.verifyingContract);
  // LOG_DBG("mail.from.name: %s", typedMessage.crypt0pro_msg.mail.from.name);
  // LOG_DBG("mail.from.wallet: %s", typedMessage.crypt0pro_msg.mail.from.wallet);
  // LOG_DBG("mail.to.name: %s", typedMessage.crypt0pro_msg.mail.to.name);
  // LOG_DBG("mail.to.wallet: %s", typedMessage.crypt0pro_msg.mail.to.wallet);
  // LOG_DBG("mail.contents: %s", typedMessage.crypt0pro_msg.mail.contents);

  uint8_t outhash[32];
  memset(outhash, 0, 32);

  if (!crypt0pro_TypedDataHash(test_str_bin, strlen(test_str) / 2, outhash, 32)) {
    LOG_DBG("crypt0pro_TypedDataHash failed");
    return false;
  }

  // if (!encodeStruct(&typedMessage.primary_struct, outhash, SHA3_HASHLEN)) {
  //   return false;
  // }

  uint8_t exp_outhash[32];
  crypt0_hex2bin(exp_typedDataHash_hex, strlen(exp_typedDataHash_hex), exp_outhash, 32);

  if (memcmp(outhash, exp_outhash, 32) != 0) {
    LOG_DBG("hashes do not match");
    LOG_HEXDUMP_DBG(outhash, 32, "outhash");
    LOG_HEXDUMP_DBG(exp_outhash, 32, "exp_outhash");
    return false;
  }

  // if (strncmp(typedMessage.domain.name, exp_domain_name, strlen(exp_domain_name)) != 0) {
  //   LOG_DBG("domain name does not match, got: %s, exp: %s", typedMessage.domain.name, exp_domain_name);
  //   return false;
  // }

  // if (strncmp(typedMessage.domain.version, exp_domain_version, strlen(exp_domain_version)) != 0) {
  //   LOG_DBG("domain version does not match");
  //   return false;
  // }

  // if (intc_u256_eq(typedMessage.domain.chainId, exp_domain_chainId) != true) {
  //   LOG_DBG("domain chainId does not match, got: %s, exp: %s", intc_u256_str(typedMessage.domain.chainId, 10, 0, 0).data, intc_u256_str(exp_domain_chainId, 10, 0, 0).data);
  //   return false;
  // }

  // if (strncmp(typedMessage.domain.verifyingContract, exp_domain_verifyingContract, strlen(exp_domain_verifyingContract)) != 0) {
  //   LOG_DBG("domain verifyingContract does not match");
  //   return false;
  // }

  // if (!crypt0pro_TypedDataHash(test_str_bin, strlen(test_str) / 2, outhash, 32)) {
  //   LOG_DBG("crypt0pro_TypedDataHash failed");
  //   return false;
  // }

  // uint8_t exp_domain_encode[SHA3_HASHLEN * 4 + 32];
  // crypt0_hex2bin(exp_domain_encode_hex, strlen(exp_domain_encode_hex), exp_domain_encode, SHA3_HASHLEN * 4 + 32);
  // LOG_HEXDUMP_DBG(exp_domain_encode, SHA3_HASHLEN * 4 + 32, "exp_domain_encode");

  // uint8_t exp_typedDataHash[32];
  // crypt0_hex2bin(exp_typedDataHash_hex, strlen(exp_typedDataHash_hex), exp_typedDataHash, 32);

  // if (memcmp(outhash, exp_typedDataHash, 32) != 0) {
  //   LOG_DBG("typedDataHashes do not match");
  //   LOG_HEXDUMP_DBG(outhash, 32, "outhash");
  //   LOG_HEXDUMP_DBG(exp_typedDataHash, 32, "exp_typedDataHash");
  //   return false;
  // }


  uint8_t seed[64];
  int ret = crypt0_bip39_mnemonic_to_seed((const uint8_t *)test_mnemonic, strlen(test_mnemonic), seed, 64);
  if (ret != 0) {
    LOG_DBG("crypt0_bip39_mnemonic_to_seed failed");
    return false;
  }

  uint8_t secret[CRYPT0_BIP32_SECRET_BYTES];
  if (!eth_priv(secret)) {
    LOG_DBG("eth_priv failed");
    return false;
  }

  //LOG_HEXDUMP_DBG(secret, 32, "secret");
  uint8_t sig[65];
  ret = crypt0_secp256k1_sign_recoverable(outhash, 32, secret, 32, sig, 65);
	if (ret != CRYPT0_OK) {
		LOG_ERR("crypt0_secp256k1_sign_recoverable %d", ret);
		return ret;
	}

  char sig_hex[133];
  memset(sig_hex, 0, 133);
  crypt0_bin2hex(sig, 64, sig_hex, 128);
  snprintf(&sig_hex[128], 5, "%02X", sig[64]);

  if (strncmp(sig_hex, exp_sig, strlen(exp_sig)) != 0) {
    LOG_DBG("sigs do not match: exp: %s, got: %s", exp_sig, sig_hex);
    return false;
  }

  return true;
}

const char * test_str_permit_single = "7b227479706573223a7b225065726d697453696e676c65223a5b7b226e616d65223a2264657461696c73222c2274797065223a225065726d697444657461696c73227d2c7b226e616d65223a227370656e646572222c2274797065223a2261646472657373227d2c7b226e616d65223a22736967446561646c696e65222c2274797065223a2275696e74323536227d5d2c225065726d697444657461696c73223a5b7b226e616d65223a22746f6b656e222c2274797065223a2261646472657373227d2c7b226e616d65223a22616d6f756e74222c2274797065223a2275696e74313630227d2c7b226e616d65223a2265787069726174696f6e222c2274797065223a2275696e743438227d2c7b226e616d65223a226e6f6e6365222c2274797065223a2275696e743438227d5d2c22454950373132446f6d61696e223a5b7b226e616d65223a226e616d65222c2274797065223a22737472696e67227d2c7b226e616d65223a22636861696e4964222c2274797065223a2275696e74323536227d2c7b226e616d65223a22766572696679696e67436f6e7472616374222c2274797065223a2261646472657373227d5d7d2c22646f6d61696e223a7b226e616d65223a225065726d697432222c22636861696e4964223a22313337222c22766572696679696e67436f6e7472616374223a22307830303030303030303030323264343733303330663131366464656539663662343361633738626133227d2c227072696d61727954797065223a225065726d697453696e676c65222c226d657373616765223a7b2264657461696c73223a7b22746f6b656e223a22307863323133326430356433316339313461383763363631316331303734386165623034623538653866222c22616d6f756e74223a2231343631353031363337333330393032393138323033363834383332373136323833303139363535393332353432393735222c2265787069726174696f6e223a2231373434333933363937222c226e6f6e6365223a2230227d2c227370656e646572223a22307831303935363932613632333764383363366137326633663565666564623961363730633439323233222c22736967446561646c696e65223a2231373431383033343937227d7d";

const char * PermitSingle_type = "PermitSingle(PermitDetails details,address spender,uint256 sigDeadline)PermitDetails(address token,uint160 amount,uint48 expiration,uint48 nonce)";

const char * PermitDetalis_type = "PermitDetails(address token,uint160 amount,uint48 expiration,uint48 nonce)";

const char * exp_domain_name_permit = "Ether Mail";
//const intc_u256 exp_domain_chainId_permit = INTC_U64_TO_U256(137);
const char * exp_domain_verifyingContract_permit = "000000000022d473030f116ddee9f6b43ac78ba3";

const char * exp_typedDataHash_permit_hex = "4c4c5b284e50c46fa91a043cc5fa5fe5f8d5658c5d6e79763eb37c1307d42631";

const char * exp_domain_permit_encode_hex = "8cad95687ba82c2ce50e74f7b754645e5117c3a5bec8151c0726d5857980a8669ac997416e8ff9d2ff6bebeb7149f65cdae5e32e2b90440b566bb3044041d36a0000000000000000000000000000000000000000000000000000000000000089000000000000000000000000000000000022d473030f116ddee9f6b43ac78ba3";

const char * exp_encoded_permit_details = "65626cad6cb96493bf6f5ebea28756c966f023ab9e8a83a7101849d5573b3678000000000000000000000000c2132d05d31c914a87c6611c10748aeb04b58e8f000000000000000000000000ffffffffffffffffffffffffffffffffffffffff0000000000000000000000000000000000000000000000000000000067f955e10000000000000000000000000000000000000000000000000000000000000000";

const char * exp_encoded_permit = "f3841cd1ff0085026a6327b620b67997ce40f282c88a8e905a7a5626e310f3d042b7789700d25afccf53de92e1c1cbaf1d65f3ef741b321b35622dde0098f87d0000000000000000000000001095692a6237d83c6a72f3f5efedb9a670c492230000000000000000000000000000000000000000000000000000000067d1cfe9";

const char * exp_sig_permit = "0a6715345a48f56b63b7f3e617fe68fc1fd9e9d199e7596b5d1e3701177782593f95ed4906f736b847a2d4574363cd8e87d1830b13200a7b16df00b807eeb64600";

bool test__sign_permit()
{
  uint8_t permit_single_bin[strlen(test_str_permit_single) / 2];
  crypt0_hex2bin(test_str_permit_single, strlen(test_str_permit_single), permit_single_bin, strlen(test_str_permit_single) / 2);

  //typedMessage_t typedMessage;
  // if (!crypt0pro_parse_json_typed_message(permit_single_bin, strlen(test_str_permit_single) / 2, &typedMessage)) {
  //   LOG_DBG("parse_json failed");
  //   return false;
  // }

  // print_struct(&typedMessage);
  // free_struct(&typedMessage);

  // uint8_t typehash[32];
  // crypt0_sha3_keccak((uint8_t * )mail_type, strlen(mail_type), typehash, SHA3_HASHLEN);
  // char mail_type_hex[65];
  // crypt0_bin2hex(typehash, SHA3_HASHLEN, mail_type_hex, 65);
  // // LOG_DBG("mail_type_hex: %s", mail_type_hex);

  // // crypt0_sha3_keccak((uint8_t * )person_type, strlen(person_type), typehash, SHA3_HASHLEN);
  // // char person_type_hex[65];
  // // crypt0_bin2hex(typehash, SHA3_HASHLEN, person_type_hex, 65);
  // // LOG_DBG("person_type_hex: %s", person_type_hex);

  // // LOG_DBG("domain name: %s", typedMessage.domain.name);
  // // LOG_DBG("domain verifyingContract: %s", typedMessage.domain.verifyingContract);
  // // LOG_DBG("permit.details.token: %s", typedMessage.crypt0pro_msg.permitSingle.details.token);
  // // LOG_HEXDUMP_DBG(typedMessage.crypt0pro_msg.permitSingle.details.amount, 32, "permit.details.amount");
  // // LOG_HEXDUMP_DBG(typedMessage.crypt0pro_msg.permitSingle.details.expiration_bin, 32, "permit.details.expiration_bin");
  // // LOG_HEXDUMP_DBG(typedMessage.crypt0pro_msg.permitSingle.details.nonce_bin, 32, "permit.details.nonce_bin");
  // // LOG_DBG("permit.spender: %s", typedMessage.crypt0pro_msg.permitSingle.spender);
  // // LOG_HEXDUMP_DBG(typedMessage.crypt0pro_msg.permitSingle.sigDeadline_bin, 32, "permit.sigDeadline_bin");

  // if (!crypt0pro_encodePermitSingle(&typedMessage.crypt0pro_msg.permitSingle, outhash, 32)) {
  //   LOG_DBG("crypt0pro_TypedDataHash failed");
  //   return false;
  // }

  //uint8_t typehash[32];
  // crypt0_sha3_keccak((uint8_t * )PermitSingle_type, strlen(PermitSingle_type), typehash, SHA3_HASHLEN);
  // char PermitSingle_typehash_hex[65];
  // crypt0_bin2hex(typehash, SHA3_HASHLEN, PermitSingle_typehash_hex, 65);
  // LOG_DBG("PermitSingle_typehash_hex: %s", PermitSingle_typehash_hex);

  // crypt0_sha3_keccak((uint8_t * )PermitDetalis_type, strlen(PermitDetalis_type), typehash, SHA3_HASHLEN);
  // char PermitDetalis_typehash_hex[65];
  // crypt0_bin2hex(typehash, SHA3_HASHLEN, PermitDetalis_typehash_hex, 65);
  // LOG_DBG("PermitDetalis_typehash_hex: %s", PermitDetalis_typehash_hex);

  uint8_t outhash[32];
  if (!crypt0pro_TypedDataHash(permit_single_bin, strlen(test_str_permit_single) / 2, outhash, 32)) {
    LOG_DBG("crypt0pro_TypedDataHash failed");
    return false;
  }

  // uint8_t exp_encoded_permit_bin[strlen(exp_encoded_permit) / 2];
  // crypt0_hex2bin(exp_encoded_permit, strlen(exp_encoded_permit), exp_encoded_permit_bin, strlen(exp_encoded_permit) / 2);

  // LOG_HEXDUMP_DBG(exp_encoded_permit_bin, strlen(exp_encoded_permit) / 2, "exp_encoded_permit_bin");

  // uint8_t exp_encoded_permit_details_bin[strlen(exp_encoded_permit_details) / 2];
  // crypt0_hex2bin(exp_encoded_permit_details, strlen(exp_encoded_permit_details), exp_encoded_permit_details_bin, strlen(exp_encoded_permit_details) / 2);

  // LOG_HEXDUMP_DBG(exp_encoded_permit_details_bin, strlen(exp_encoded_permit_details) / 2, "exp_encoded_permit_details_bin");

  // uint8_t exp_domain_encode[SHA3_HASHLEN * 3 + 32];
  // crypt0_hex2bin(exp_domain_permit_encode_hex, strlen(exp_domain_permit_encode_hex), exp_domain_encode, SHA3_HASHLEN * 3 + 32);
  // LOG_HEXDUMP_DBG(exp_domain_encode, SHA3_HASHLEN * 3 + 32, "exp_domain_encode");

  uint8_t exp_outhash[32];
  crypt0_hex2bin(exp_typedDataHash_permit_hex, strlen(exp_typedDataHash_permit_hex), exp_outhash, 32);

  if (memcmp(outhash, exp_outhash, 32) != 0) {
    LOG_DBG("hashes do not match");
    LOG_HEXDUMP_DBG(outhash, 32, "outhash");
    LOG_HEXDUMP_DBG(exp_outhash, 32, "exp_outhash");
    return false;
  }
  
  // uint8_t secret[CRYPT0_BIP32_SECRET_BYTES];
  // if (!eth_priv(secret)) {
  //   LOG_DBG("eth_priv failed");
  //   return false;
  // }

  // uint8_t sig[65];

  // int ret = crypt0_secp256k1_sign_recoverable(outhash, 32, secret, 32, sig, 65);
  // if (ret != CRYPT0_OK) {
  //   LOG_ERR("crypt0_secp256k1_sign_recoverable %d", ret);
  //   return false;
  // }

  // char sig_hex[133];
  // memset(sig_hex, 0, 133);
  // crypt0_bin2hex(sig, 64, sig_hex, 128);
  // snprintf(&sig_hex[128], 5, "%02X", sig[64]);

  // if (strncmp(sig_hex, exp_sig_permit, strlen(exp_sig_permit)) != 0) {
  //   LOG_DBG("sigs do not match: exp: %s, got: %s", exp_sig_permit, sig_hex);
  //   return false;
  // }

  return true;
}

const char * test_str_msg3 = "7b227479706573223a7b225065726d697453696e676c65223a5b7b226e616d65223a2264657461696c73222c2274797065223a225065726d697444657461696c73227d2c7b226e616d65223a227370656e646572222c2274797065223a2261646472657373227d2c7b226e616d65223a22736967446561646c696e65222c2274797065223a2275696e74323536227d5d2c225065726d697444657461696c73223a5b7b226e616d65223a22746f6b656e222c2274797065223a2261646472657373227d2c7b226e616d65223a22616d6f756e74222c2274797065223a2275696e74313630227d2c7b226e616d65223a2265787069726174696f6e222c2274797065223a2275696e743438227d2c7b226e616d65223a226e6f6e6365222c2274797065223a2275696e743438227d5d2c22454950373132446f6d61696e223a5b7b226e616d65223a226e616d65222c2274797065223a22737472696e67227d2c7b226e616d65223a22636861696e4964222c2274797065223a2275696e74323536227d2c7b226e616d65223a22766572696679696e67436f6e7472616374222c2274797065223a2261646472657373227d5d7d2c22646f6d61696e223a7b226e616d65223a225065726d697432222c22636861696e4964223a22313337222c22766572696679696e67436f6e7472616374223a22307830303030303030303030323264343733303330663131366464656539663662343361633738626133227d2c227072696d61727954797065223a225065726d697453696e676c65222c226d657373616765223a7b2264657461696c73223a7b22746f6b656e223a22307863323133326430356433316339313461383763363631316331303734386165623034623538653866222c22616d6f756e74223a2231343631353031363337333330393032393138323033363834383332373136323833303139363535393332353432393735222c2265787069726174696f6e223a2231373434333933363937222c226e6f6e6365223a2230227d2c227370656e646572223a22307831303935363932613632333764383363366137326633663565666564623961363730633439323233222c22736967446561646c696e65223a2231373431383033343937227d7d";

const char * msg3_hash = "4c4c5b284e50c46fa91a043cc5fa5fe5f8d5658c5d6e79763eb37c1307d42631";

bool test__sign_msg3()
{
  uint8_t msg3_bin[strlen(test_str_msg3) / 2];
  crypt0_hex2bin(test_str_msg3, strlen(test_str_msg3), msg3_bin, strlen(test_str_msg3) / 2);

  //typedMessage_t typedMessage;

  // if (!crypt0pro_parse_json_typed_message(msg3_bin, strlen(test_str_msg3) / 2, &typedMessage)) {
  //   LOG_DBG("parse_json failed");
  //   return false;
  // }

  // print_struct(&typedMessage);

  uint8_t outhash[32];
  if (!crypt0pro_TypedDataHash(msg3_bin, strlen(test_str_msg3) / 2, outhash, 32)) {
    LOG_DBG("crypt0pro_TypedDataHash failed");
    return false;
  }

  uint8_t exp_outhash[32];
  crypt0_hex2bin(msg3_hash, strlen(msg3_hash), exp_outhash, 32);

  if (memcmp(outhash, exp_outhash, 32) != 0) {
    LOG_DBG("hashes do not match");
    LOG_HEXDUMP_DBG(outhash, 32, "outhash");
    LOG_HEXDUMP_DBG(exp_outhash, 32, "exp_outhash");
    return false;
  }

  return true;
}

const char * test_str_msg4 = "7b227479706573223a7b22536166655478223a5b7b226e616d65223a22746f222c2274797065223a2261646472657373227d2c7b226e616d65223a2276616c7565222c2274797065223a2275696e74323536227d2c7b226e616d65223a2264617461222c2274797065223a226279746573227d2c7b226e616d65223a226f7065726174696f6e222c2274797065223a2275696e7438227d2c7b226e616d65223a22736166655478476173222c2274797065223a2275696e74323536227d2c7b226e616d65223a2262617365476173222c2274797065223a2275696e74323536227d2c7b226e616d65223a226761735072696365222c2274797065223a2275696e74323536227d2c7b226e616d65223a22676173546f6b656e222c2274797065223a2261646472657373227d2c7b226e616d65223a22726566756e645265636569766572222c2274797065223a2261646472657373227d2c7b226e616d65223a226e6f6e6365222c2274797065223a2275696e74323536227d5d2c22454950373132446f6d61696e223a5b7b226e616d65223a22636861696e4964222c2274797065223a2275696e74323536227d2c7b226e616d65223a22766572696679696e67436f6e7472616374222c2274797065223a2261646472657373227d5d7d2c22646f6d61696e223a7b22636861696e4964223a2230783839222c22766572696679696e67436f6e7472616374223a22307838383161353830323965336237336262323665316134336465636436313837643434616538323236227d2c227072696d61727954797065223a22536166655478222c226d657373616765223a7b22746f223a22307863323133326430356433316339313461383763363631316331303734386165623034623538653866222c2276616c7565223a2230222c2264617461223a22307861393035396362623030303030303030303030303030303030303030303030306665656431343661613566323062633939316139393461316163326665306262373564663262623030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303138366130222c226f7065726174696f6e223a2230222c22736166655478476173223a2230222c2262617365476173223a2230222c226761735072696365223a2230222c22676173546f6b656e223a22307830303030303030303030303030303030303030303030303030303030303030303030303030303030222c22726566756e645265636569766572223a22307830303030303030303030303030303030303030303030303030303030303030303030303030303030222c226e6f6e6365223a2231227d7d";

const char * msg4_encodeData = "bb8310d486368db6bd6f849402fdd73ad53d316b5a4b2644ad6efe0f941286d8000000000000000000000000c2132d05d31c914a87c6611c10748aeb04b58e8f000000000000000000000000000000000000000000000000000000000000000053419f6672a35ca378439f5a21a154ea4b6d67bdb3e43c30d734fbcd99f69b680000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001";

const char * msg4_exp_msg_hash_hex = "1549cc5414e3b8699aedb0583283e9dc9edb046848b235b5118759f1b24e3b02";
const char * msg4_exp_data_hash_hex = "37a310b77c68602185018d485dadcb2c89fe34a6b0bf156f93031db1e99e466e";

bool test__sign_msg4()
{
  uint8_t msg4bin[strlen(test_str_msg4) / 2];
  crypt0_hex2bin(test_str_msg4, strlen(test_str_msg4), msg4bin, strlen(test_str_msg4) / 2);

  //typedMessage_t typedMessage;
  // if (!crypt0pro_parse_json_typed_message(msg4bin, strlen(test_str_msg4) / 2, &typedMessage)) {
  //   LOG_DBG("parse_json failed");
  //   return false;
  // }

  // print_struct(&typedMessage);

  uint8_t outhash[32];
  if (!crypt0pro_TypedDataHash(msg4bin, strlen(test_str_msg4) / 2, outhash, 32)) {
    LOG_DBG("crypt0pro_TypedDataHash failed");
    return false;
  }

  // uint8_t exp_encodedData[strlen(msg4_encodeData) / 2];
  // crypt0_hex2bin(msg4_encodeData, strlen(msg4_encodeData), exp_encodedData, strlen(msg4_encodeData) / 2);
  // LOG_HEXDUMP_DBG(exp_encodedData, strlen(msg4_encodeData) / 2, "exp_encodedData");

  uint8_t exp_outhash[32];
  // crypt0_hex2bin(msg4_exp_msg_hash_hex, strlen(msg4_exp_msg_hash_hex), exp_outhash, 32);
  // LOG_HEXDUMP_DBG(exp_outhash, 32, "exp_msg_outhash");
  crypt0_hex2bin(msg4_exp_data_hash_hex, strlen(msg4_exp_data_hash_hex), exp_outhash, 32);

  if (memcmp(outhash, exp_outhash, 32) != 0) {
    LOG_DBG("hashes do not match");
    LOG_HEXDUMP_DBG(outhash, 32, "outhash");
    LOG_HEXDUMP_DBG(exp_outhash, 32, "exp_outhash");
    return false;
  }

  return true;
}

const char * test_wrong_input = "1231231231";
const char * test_wrong_domain = "7B227479706573223A7B225065726D697453696E676C65223A5B7B226E616D65223A2264657461696C73222C2274797065223A225065726D697444657461696C73227D2C7B226E616D65223A227370656E646572222C2274797065223A2261646472657373227D2C7B226E616D65223A22736967446561646C696E65222C2274797065223A2275696E74323536227D5D2C225065726D697444657461696C73223A5B7B226E616D65223A22746F6B656E222C2274797065223A2261646472657373227D2C7B226E616D65223A22616D6F756E74222C2274797065223A2275696E74313630227D2C7B226E616D65223A2265787069726174696F6E222C2274797065223A2275696E743438227D2C7B226E616D65223A226E6F6E6365222C2274797065223A2275696E743438227D5D2C22454950373133446F6D61696E223A5B7B226E616D65223A226E616D65222C2274797065223A22737472696E67227D2C7B226E616D65223A22636861696E4964222C2274797065223A2275696E74323536227D2C7B226E616D65223A22766572696679696E67436F6E7472616374222C2274797065223A2261646472657373227D5D7D2C22646F6D61696E223A7B226E616D65223A225065726D697432222C22636861696E4964223A22313337222C22766572696679696E67436F6E7472616374223A22307830303030303030303030323264343733303330663131366464656539663662343361633738626133227D2C227072696D61727954797065223A225065726D697453696E676C65222C226D657373616765223A7B2264657461696C73223A7B22746F6B656E223A22307863323133326430356433316339313461383763363631316331303734386165623034623538653866222C22616D6F756E74223A2231343631353031363337333330393032393138323033363834383332373136323833303139363535393332353432393735222C2265787069726174696F6E223A2231373434333933363937222C226E6F6E6365223A2230227D2C227370656E646572223A22307831303935363932613632333764383363366137326633663565666564623961363730633439323233222C22736967446561646C696E65223A2231373431383033343937227D7D";
const char * test_wrong_subtype = "7B227479706573223A7B22506572736F6E223A5B7B226E616D65223A226E616D65222C2274797065223A22737472696E67227D2C7B226E616D65223A2277616C6C6574222C2274797065223A2261646472657373227D5D2C224D61696C223A5B7B226E616D65223A2266726F6D222C2274797065223A22506572736F6E227D2C7B226E616D65223A22746F222C2274797065223A22506572736F6E227D2C7B226E616D65223A22636F6E74656E7473222C2274797065223A22737472696E67227D5D2C22454950373132446F6D61696E223A5B7B226E616D65223A226E616D65222C2274797065223A22737472696E67227D2C7B226E616D65223A2276657273696F6E222C2274797065223A22737472696E67227D2C7B226E616D65223A22636861696E4964222C2274797065223A2275696E74323536227D2C7B226E616D65223A22766572696679696E67436F6E7472616374222C2274797065223A2261646472657373227D5D7D2C22646F6D61696E223A7B226E616D65223A224574686572204D61696C222C2276657273696F6E223A2231222C22636861696E4964223A22307831222C22766572696679696E67436F6E7472616374223A22307863636363636363636363636363636363636363636363636363636363636363636363636363636363227D2C227072696D61727954797065223A224D61696C222C226D657373616765223A7B2266726F6D223A7B226E616D65223A22436F77222C2277616C6C6574223A22307863643261336439663933386531336364393437656330356162633766653733346466386464383236227D2C22746F223A7B226E616D65223A22426F62222C2277616C6C6574223A22307862626262626262626262626262626262626262626262626262626262626262626262626262626262227D2C22636F6E74656E746573223A2248656C6C6F2C20426F6221227D7D";

bool test__memory_allocation()
{
  uint8_t test_wrong_input_bin[strlen(test_wrong_input) / 2];
  crypt0_hex2bin(test_wrong_input, strlen(test_wrong_input), test_wrong_input_bin, strlen(test_wrong_input) / 2);

  if (crypt0pro_TypedDataHash(test_wrong_input_bin, strlen(test_wrong_input) / 2, NULL, 32)) {
    LOG_DBG("crypt0pro_TypedDataHash should have failed");
    return false;
  }

  uint8_t test_wrong_domain_bin[strlen(test_wrong_domain) / 2];
  crypt0_hex2bin(test_wrong_domain, strlen(test_wrong_domain), test_wrong_domain_bin, strlen(test_wrong_domain) / 2);

  if (crypt0pro_TypedDataHash(test_wrong_domain_bin, strlen(test_wrong_domain) / 2, NULL, 32)) {
    LOG_DBG("crypt0pro_TypedDataHash should have failed");
    return false;
  }

  uint8_t test_wrong_subtype_bin[strlen(test_wrong_subtype) / 2];
  crypt0_hex2bin(test_wrong_subtype, strlen(test_wrong_subtype), test_wrong_subtype_bin, strlen(test_wrong_subtype) / 2);

  if (crypt0pro_TypedDataHash(test_wrong_subtype_bin, strlen(test_wrong_subtype) / 2, NULL, 32)) {
    LOG_DBG("crypt0pro_TypedDataHash should have failed");
    return false;
  }

  return true;
}

int main() 
{
  if (test__sign_mail() == false) {
    LOG_DBG("test__sign_mail failed");
    return 1;
  } else {
    LOG_DBG("test__sign_mail passed");
  }

  if (test__sign_permit() == false) {
    LOG_DBG("test__sign_permit failed");
    return 1;
  } else {
    LOG_DBG("test__sign_permit passed");
  }

  if (test__sign_msg3() == false) {
    LOG_DBG("test__sign_msg3 failed");
    return 1;
  } else {
    LOG_DBG("test__sign_msg3 passed");
  }

  if (test__sign_msg4() == false) {
    LOG_DBG("test__sign_msg4 failed");
    return 1;
  } else {
    LOG_DBG("test__sign_msg4 passed");
  }

  if (test__memory_allocation() == false) {
    LOG_DBG("test__memory_allocation failed");
    return 1;
  } else {
    LOG_DBG("test__memory_allocation passed");
  }
}