
extern "C" 
{
#include <crypt0pro_near.h>

#include <crypt0_log.h>
LOG_MODULE_REGISTER(test_near_borsh_tx, LOG_LEVEL_DBG);
}

void error_exit(const char * function, const char * message) {
  fprintf(stderr, "..... Error in %s: %s\n", function, message);
  exit(1);
}

//-----------------------------------------------------------------------------
// Test Values
const char * txhex_transfer = "400000006537653337316633633831353266613035356536626661643037653233656537386635383466616266393835393663666164333061316333313761393837346600e7e371f3c8152fa055e6bfad07e23ee78f584fabf98596cfad30a1c317a9874f05a768a29e900000100000006869746f746573742e746573746e65742a094849434e1117af66aec954e58d9483bee3e44863bafc0b45618b4510115a0100000003000000a1edccce1bc2d3000000000000";

const char * transfer_signer_id = 
  "e7e371f3c8152fa055e6bfad07e23ee78f584fabf98596cfad30a1c317a9874f";
const char * transfer_pubkey_hex = 
  "e7e371f3c8152fa055e6bfad07e23ee78f584fabf98596cfad30a1c317a9874f";
const char * transfer_receiver_id = 
  "hitotest.testnet";
const char * transfer_blockhash_hex = 
  "2a094849434e1117af66aec954e58d9483bee3e44863bafc0b45618b4510115a";
const uint64_t transfer_nonce_expected = 159011004000005ULL;
const uint32_t transfer_actions_count = 1;
const uint8_t  transfer_action_type   = 3;
const char *   transfer_value_str     = "1,000,000,000,000,000,000,000,000";
//-----------------------------------------------------------------------------
// Test Transaction with Transfer Action

bool verify_action_count_and_type(near_actions_buf_t * actions, uint32_t wanted_count, uint8_t wanted_type) {
  // verify actions_count
  if (actions->actions_count != wanted_count) {
    LOG_ERR("wrong actions_count: %d, expected: %d", 
        actions->actions_count, wanted_count);
    return false;
  }

  // verify action type
  if (actions->actions[0].type != wanted_type) {
    LOG_ERR("wrong action_type: %d, expected: %d", 
        actions->actions[0].type, wanted_type);
    return false;
  }
  return true;
}

bool verify_pubkey(near_pubkey_t pubkey, const char expected_pubkey_hex[64], const char * type)
{
  uint8_t pubkey_expected[32];
  crypt0_hex2bin(expected_pubkey_hex, 64, pubkey_expected, 32);
  // verify pubkey
  if (memcmp(pubkey.data, pubkey_expected, 32) != 0) {
    LOG_HEXDUMP_DBG(pubkey.data, 32, "pubkey");
    LOG_ERR("wrong %s pubkey", type);
    LOG_HEXDUMP_DBG(pubkey_expected, 32, "pubkey expected");
    return false;
  }
  return true;
}

bool verify_string(char * str, const char * type, const char * expected_str)
{
  if (strcmp(str, expected_str) != 0) {
    LOG_ERR("wrong %s:\n\t[%s], expected:\n\t[%s]", type ,str, expected_str);
    return false;
  }
  return true;
}

bool verify_u64(uint64_t value, const char * type, uint64_t expected_value) {
  if (value != expected_value) {
    LOG_ERR("wrong %s: %llu, expected: %llu", type, value, expected_value);
    return false;
  }
  return true;
}

bool verify_u128(intc_u128 check_value, const char * type, const char * expected_value)
{
  intc_u128_string value = intc_u128_readable_int_str(check_value);
  if (strncmp(value.data, expected_value, value.size) != 0) {
    LOG_ERR("wrong %s:\n\t[%.*s], expected:\n\t[%s]", type, value.size, value.data, expected_value);
    return false;
  }
  return true;
}
bool test_near_borsh_transfer() 
{
  near_transaction_t * tx = 
    crypt0_near_tx_decode_hex(txhex_transfer, strlen(txhex_transfer));

  if (tx == NULL) {
    LOG_ERR("tx_decode returned null");
    return false;
  }


  if (!verify_string(tx->signer_id.c_str, "tranfer_signer_id", transfer_signer_id))
    return false;
  if (!verify_string(tx->receiver_id.c_str, "transfer_receiver_id", transfer_receiver_id))
    return false;


  if (!verify_pubkey(tx->pubkey, transfer_pubkey_hex, "transfer"))
    return false;



  // convert blockhash expected to bin
  uint8_t blockhash_expected[32];
  crypt0_hex2bin(transfer_blockhash_hex, 64, blockhash_expected, 32);

  // verify blockhash from transaction
  if (memcmp(tx->blockhash, blockhash_expected, 32) != 0) {
    LOG_HEXDUMP_DBG(tx->blockhash, 32, "blockhash");
    LOG_ERR("wrong blockhash");
    LOG_HEXDUMP_DBG(transfer_blockhash_hex, 32, "blockhash expected");
    return false;
  }

  if (!verify_action_count_and_type(&tx->classic_actions, transfer_actions_count, transfer_action_type))
    return false;

  if (!verify_u128(tx->classic_actions.actions->value, "transfer_value", transfer_value_str))
    return false;
  crypt0_near_transaction_destroy(tx);
  return true;
}

const char * txhex_create_account = "400000006537653337316633633831353266613035356536626661643037653233656537386635383466616266393835393663666164333061316333313761393837346600e7e371f3c8152fa055e6bfad07e23ee78f584fabf98596cfad30a1c317a9874f05a768a29e900000100000006869746f746573742e746573746e65742a094849434e1117af66aec954e58d9483bee3e44863bafc0b45618b4510115a0100000000";
const uint32_t create_account_actions_count = 1;
const uint8_t  create_account_action_type   = 0;

bool test_near_borsh_create_account()
{
  near_transaction_t * tx = 
    crypt0_near_tx_decode_hex(txhex_create_account, strlen(txhex_create_account));

  if (tx == NULL) {
    LOG_ERR("tx_decode returned null");
    return false;
  }
  if (!verify_action_count_and_type(&tx->classic_actions, create_account_actions_count, create_account_action_type))
    return false;
  crypt0_near_transaction_destroy(tx);
  return true;
}

const char * txhex_deploy_contract = "400000006537653337316633633831353266613035356536626661643037653233656537386635383466616266393835393663666164333061316333313761393837346600e7e371f3c8152fa055e6bfad07e23ee78f584fabf98596cfad30a1c317a9874f05a768a29e900000100000006869746f746573742e746573746e65742a094849434e1117af66aec954e58d9483bee3e44863bafc0b45618b4510115a010000000103000000010203";
const uint32_t deploy_contract_actions_count = 1;
const uint8_t  deploy_contract_action_type   = 1;
const char * contract_code                   = "010203";

bool test_near_borsh_deploy_contract()
{
  near_transaction_t * tx = 
    crypt0_near_tx_decode_hex(txhex_deploy_contract, strlen(txhex_deploy_contract));
  
  uint8_t contract_expected[3];
  crypt0_hex2bin(contract_code, 6, contract_expected, 3);

  if (tx == NULL) {
    LOG_ERR("tx_decode returned null");
    return false;
  }
  
  if (!verify_action_count_and_type(&tx->classic_actions, deploy_contract_actions_count, deploy_contract_action_type))
    return false;


  // verify contract value
  if (memcmp(tx->classic_actions.actions[0].deploy_contract.contract_code, contract_expected, tx->classic_actions.actions[0].deploy_contract.contract_code_size) != 0) {
    LOG_HEXDUMP_DBG(tx->classic_actions.actions[0].deploy_contract.contract_code, tx->classic_actions.actions[0].deploy_contract.contract_code_size, "wrong contract");
    LOG_HEXDUMP_DBG(contract_expected, sizeof(contract_expected), "contract expected");
    return false;
  }
  crypt0_near_transaction_destroy(tx);
  return true;
}

const char * txhex_function_call = "400000006537653337316633633831353266613035356536626661643037653233656537386635383466616266393835393663666164333061316333313761393837346600e7e371f3c8152fa055e6bfad07e23ee78f584fabf98596cfad30a1c317a9874f05a768a29e900000100000006869746f746573742e746573746e65742a094849434e1117af66aec954e58d9483bee3e44863bafc0b45618b4510115a0100000002030000007171710400000001010203e80300000000000040420f00000000000000000000000000";
const uint32_t function_call_actions_count = 1;
const uint8_t  function_call_action_type   = 2;
const char * expected_method_name            = "qqq";
const char * expected_args_str               = "01010203";
const uint64_t expected_gas_fc = 1000;
const char * expected_deposit_fc = "1,000,000";

bool test_near_borsh_function_call()
{
  near_transaction_t * tx = 
    crypt0_near_tx_decode_hex(txhex_function_call, strlen(txhex_function_call));
  uint8_t args_expected[4];
  crypt0_hex2bin(expected_args_str, 8, args_expected, 4);
  
  if (tx == NULL) {
    LOG_ERR("tx_decode returned null");
    return false;
  }
  
  // verify args
  if (memcmp(tx->classic_actions.actions[0].function_call.args, args_expected, tx->classic_actions.actions[0].function_call.args_len) != 0) {
    LOG_HEXDUMP_DBG(tx->classic_actions.actions[0].function_call.args, tx->classic_actions.actions[0].function_call.args_len, "wrong function call args");
    LOG_HEXDUMP_DBG(args_expected, sizeof(args_expected), "args expected");
    return false;
  }

  if (!verify_string(tx->classic_actions.actions[0].function_call.method_name.c_str, "function_call_method_name", expected_method_name))
    return false;

  if (!verify_u128(tx->classic_actions.actions->function_call.deposit, "function_call_deposit", expected_deposit_fc))
    return false;
  
  if (!verify_u64(tx->classic_actions.actions[0].function_call.gas, "function_call_gas", expected_gas_fc))
    return false;

  crypt0_near_transaction_destroy(tx);
  return true;
}

const char * txhex_stake   = "400000006537653337316633633831353266613035356536626661643037653233656537386635383466616266393835393663666164333061316333313761393837346600e7e371f3c8152fa055e6bfad07e23ee78f584fabf98596cfad30a1c317a9874f05a768a29e900000100000006869746f746573742e746573746e65742a094849434e1117af66aec954e58d9483bee3e44863bafc0b45618b4510115a010000000440420f00000000000000000000000000000f56a5f028dfc089ec7c39c1183b321b4d8f89ba5bec9e1762803cc2491f6ef8";
const char * stake_pubkey_hex = "0f56a5f028dfc089ec7c39c1183b321b4d8f89ba5bec9e1762803cc2491f6ef8";
const char * exp_stake = "1,000,000";

bool test_near_borsch_stake()
{
  near_transaction_t * tx = 
    crypt0_near_tx_decode_hex(txhex_stake, strlen(txhex_stake));
  if (tx == NULL) {
    LOG_ERR("error creating transaction");
    return false;
  }

  if (!verify_pubkey(tx->classic_actions.actions->stake.pubkey, stake_pubkey_hex, "stake"))
    return false;

  if (!verify_u128(tx->classic_actions.actions[0].stake.stake, "stake", exp_stake))
    return false;

  crypt0_near_transaction_destroy(tx);
  return true;
}

const char * txhex_add_key = "400000006537653337316633633831353266613035356536626661643037653233656537386635383466616266393835393663666164333061316333313761393837346600e7e371f3c8152fa055e6bfad07e23ee78f584fabf98596cfad30a1c317a9874f05a768a29e900000100000006869746f746573742e746573746e65742a094849434e1117af66aec954e58d9483bee3e44863bafc0b45618b4510115a0100000005000f56a5f028dfc089ec7c39c1183b321b4d8f89ba5bec9e1762803cc2491f6ef805000000000000000000030000007a7a7a0100000003000000777777";
const char * exp_add_key_pubkey_hex = "0f56a5f028dfc089ec7c39c1183b321b4d8f89ba5bec9e1762803cc2491f6ef8";
const uint64_t exp_add_key_nonce = 5;
const char * exp_add_key_allowance = 0;
const char * exp_add_key_receiver_id_hex = "7a7a7a";
const char * exp_add_key_method_names_str = "www";

bool test_near_borsch_add_key()
{
  near_transaction_t * tx = 
    crypt0_near_tx_decode_hex(txhex_add_key, strlen(txhex_add_key));
  if (tx == NULL) {
    LOG_ERR("error creating transaction");
    return false;
  }

  if (!verify_pubkey(tx->classic_actions.actions->add_key.pubkey, exp_add_key_pubkey_hex, "add_key"))
    return false;

  if (!verify_u64(tx->classic_actions.actions[0].add_key.nonce, "add_key_nnonce", exp_add_key_nonce))
    return false;

  // verify method_names
  if (memcmp(tx->classic_actions.actions[0].add_key.key_permission.function_call.method_names[0].c_str, exp_add_key_method_names_str, tx->classic_actions.actions[0].add_key.key_permission.function_call.method_names[0].len) != 0) {
  LOG_ERR("wrong method_name [%s], expected [%s]", tx->classic_actions.actions[0].add_key.key_permission.function_call.method_names[0].c_str,  exp_add_key_method_names_str);
  return false;
  }

  crypt0_near_transaction_destroy(tx);
  return true;
}

const char * txhex_delete_account = "400000006537653337316633633831353266613035356536626661643037653233656537386635383466616266393835393663666164333061316333313761393837346600e7e371f3c8152fa055e6bfad07e23ee78f584fabf98596cfad30a1c317a9874f05a768a29e900000100000006869746f746573742e746573746e65742a094849434e1117af66aec954e58d9483bee3e44863bafc0b45618b4510115a010000000703000000313233";
const char * exp_delete_account_str = "123";

bool test_near_borsch_delete_account() {
  near_transaction_t * tx = 
    crypt0_near_tx_decode_hex(txhex_delete_account, strlen(txhex_delete_account));
  if (tx == NULL) {
    LOG_ERR("error creating transaction");
    return false;
  }
  
  if (!verify_string(tx->classic_actions.actions->delete_account.c_str, "delete_account_name", exp_delete_account_str)){
    return false;
  }

  crypt0_near_transaction_destroy(tx);
  return true;
}

const char * txhex_delete_key = "400000006537653337316633633831353266613035356536626661643037653233656537386635383466616266393835393663666164333061316333313761393837346600e7e371f3c8152fa055e6bfad07e23ee78f584fabf98596cfad30a1c317a9874f05a768a29e900000100000006869746f746573742e746573746e65742a094849434e1117af66aec954e58d9483bee3e44863bafc0b45618b4510115a0100000006000f56a5f028dfc089ec7c39c1183b321b4d8f89ba5bec9e1762803cc2491f6ef8";
const char * exp_delete_key_hex = "0f56a5f028dfc089ec7c39c1183b321b4d8f89ba5bec9e1762803cc2491f6ef8";

bool test_near_borsch_delete_key() {
  near_transaction_t * tx = 
    crypt0_near_tx_decode_hex(txhex_delete_key, strlen(txhex_delete_key));
  if (tx == NULL) {
    LOG_ERR("error creating transaction");
    return false;
  }

  if (!verify_pubkey(tx->classic_actions.actions->delete_key, exp_delete_key_hex, "delete_key"))
    return false;
  
  crypt0_near_transaction_destroy(tx);
  return true;
}

const char * txhex_signed_delegate = "0f0000006472796f757369636b3339632e746700ea1d8b772a63b0e088c8ae06d02802d4438fe62b9a7457ec38f1f769285befc05cda9a52166600001700000073746f726167652e6865726577616c6c65742e6e6561720fa473fd26901df296be6adc4cc4df34d040efa2435224b6986910e630c2fef60100000008100000007468652d757365722e746573746e65741b00000068656c6c6f2e6e6561722d6578616d706c65732e746573746e657401000000020c0000007365745f6772656574696e67140000007b226772656574696e67223a2248656c6c6f227d00e057eb481b000000000000000000000000000000000000030978a6839000003d9e7b0900000000009a9c50746c412a272ffd926d436a53e639b7c37a9606f6dcad23788ba75eb71d0029620a2d33b1599fbef729fff311ba8ca88b095121084a4955fe7f3e36c13c32eb310d25985eac18c6dc7794635913bbfb504ce64d1c508c85518b9f3ef5a704";
const char * exp_sender_signed_delegate = "the-user.testnet";
const char * exp_receiver_signed_delegate = "hello.near-examples.testnet";
const uint64_t exp_nonce_signed_delegate = 158895108000003;
const uint64_t exp_block_height_signed_delegate = 159096381;
const char * exp_pubkey_hex_signed_delegate = "9a9c50746c412a272ffd926d436a53e639b7c37a9606f6dcad23788ba75eb71d";
const char * exp_signature_hex = "29620a2d33b1599fbef729fff311ba8ca88b095121084a4955fe7f3e36c13c32eb310d25985eac18c6dc7794635913bbfb504ce64d1c508c85518b9f3ef5a704";

bool test_near_borsh_signed_delegate()
{
  near_transaction_t * tx = crypt0_near_tx_decode_hex(txhex_signed_delegate, strlen(txhex_signed_delegate));
  if (tx == NULL) {
    LOG_ERR("error creating transaction");
    return false;
  }

  if (!verify_action_count_and_type(&tx->classic_actions, 1, 8))
    return false;

  if (!verify_string(tx->classic_actions.actions->signed_delegate.receiverid.c_str, "delegate_receiver_id", exp_receiver_signed_delegate))
    return false;
  if (!verify_string(tx->classic_actions.actions->signed_delegate.senderid.c_str, "delegate_sender_id", exp_sender_signed_delegate))
    return false;

  if (!verify_action_count_and_type(&tx->delegate_actions, transfer_actions_count, 2))
    return false;

  if (!verify_string(tx->delegate_actions.actions->function_call.method_name.c_str, "delegate_function_call_method_name", "set_greeting"))
    return false;

  if (!verify_u64(tx->delegate_actions.actions->function_call.gas, "delegate_function_call_gas", 30000000000000))
    return false;
  if (!verify_u128(tx->delegate_actions.actions->function_call.deposit, "delegate_function_call_deposit", "0"))
    return false;
  if (!verify_u64(tx->classic_actions.actions->signed_delegate.nonce, "signed_delegate_nonce", exp_nonce_signed_delegate))
    return false;
  if (!verify_u64(tx->classic_actions.actions->signed_delegate.block_height, "block_height", exp_block_height_signed_delegate))
    return false;
  if (!verify_pubkey(tx->classic_actions.actions->signed_delegate.pubkey, exp_pubkey_hex_signed_delegate, "signed_delegate_pubkey"))
    return false;

  // verify signature
  uint8_t signature_expected[64];
  crypt0_hex2bin(exp_signature_hex, 128, signature_expected, 64);
  if (memcmp(tx->classic_actions.actions->signed_delegate.signature.data, signature_expected, 32) != 0) {
    LOG_HEXDUMP_DBG(tx->classic_actions.actions->signed_delegate.signature.data, 64, "wrong signature");
    LOG_HEXDUMP_DBG(signature_expected, 64, "signature expected");
    return false;
  }
  crypt0_near_transaction_destroy(tx);
  return true;
}

const char * multi_action_tx_hex = "09000000746573742e6e656172000f56a5f028dfc089ec7c39c1183b321b4d8f89ba5bec9e1762803cc2491f6ef80100000000000000030000003132330fa473fd26901df296be6adc4cc4df34d040efa2435224b6986910e630c2fef60800000000010300000001020302030000007171710400000001010203e80300000000000040420f00000000000000000000000000037b0000000000000000000000000000000440420f00000000000000000000000000000f56a5f028dfc089ec7c39c1183b321b4d8f89ba5bec9e1762803cc2491f6ef805000f56a5f028dfc089ec7c39c1183b321b4d8f89ba5bec9e1762803cc2491f6ef805050000000000000000030000007a7a7a010000000300000077777706000f56a5f028dfc089ec7c39c1183b321b4d8f89ba5bec9e1762803cc2491f6ef80703000000313233";

int exp_action_count_multi = 8;

bool test_near_borsch_multiple_action_tx()
{
  near_transaction_t * tx = crypt0_near_tx_decode_hex(multi_action_tx_hex, strlen(multi_action_tx_hex));
  if (tx == NULL) {
    LOG_ERR("error creating transaction");
    return false;
  }
  if (tx->classic_actions.actions_count != exp_action_count_multi) {
    LOG_ERR("wrong actions_count: %d, expected: %d", 
        tx->classic_actions.actions_count, exp_action_count_multi);
    return false;
  }

  //verify create_account
  if (tx->classic_actions.actions[0].type != 0) {
    LOG_ERR("wrong action_type: %d, expected: %d", 
        tx->classic_actions.actions[0].type, 0);
    return false;
  }

  //verify deploy_contract
  if (tx->classic_actions.actions[1].type != 1) {
    LOG_ERR("wrong action_type [%d], expected: %d",tx->classic_actions.actions[1].type,  1);
    return false;
  }
  uint8_t contract_expected[3];
  crypt0_hex2bin(contract_code, 6, contract_expected, 3);
  if (memcmp(tx->classic_actions.actions[1].deploy_contract.contract_code, contract_expected, tx->classic_actions.actions[1].deploy_contract.contract_code_size) != 0) {
    LOG_HEXDUMP_DBG(tx->classic_actions.actions[1].deploy_contract.contract_code, tx->classic_actions.actions[1].deploy_contract.contract_code_size, "wrong contract");
    LOG_HEXDUMP_DBG(contract_expected, sizeof(contract_expected), "contract expected");
    return false;
  }

  //verify function_call
  if (tx->classic_actions.actions[2].type != 2) {
    LOG_ERR("wrong action_type [%d], expected: %d",tx->classic_actions.actions[2].type, 2);
    return false;
  }
  uint8_t args_expected[4];
  crypt0_hex2bin(expected_args_str, 8, args_expected, 4);
  if (memcmp(tx->classic_actions.actions[2].function_call.args, args_expected, tx->classic_actions.actions[2].function_call.args_len) != 0) {
    LOG_HEXDUMP_DBG(tx->classic_actions.actions[2].function_call.args, tx->classic_actions.actions[2].function_call.args_len, "wrong function call args");
    LOG_HEXDUMP_DBG(args_expected, sizeof(args_expected), "args expected");
    return false;
  }
  if (!verify_string(tx->classic_actions.actions[2].function_call.method_name.c_str, "function_call_method_name", expected_method_name))
    return false;
  if (!verify_u128(tx->classic_actions.actions[2].function_call.deposit, "function_call_deposit", expected_deposit_fc))
    return false;
  if (!verify_u64(tx->classic_actions.actions[2].function_call.gas, "function_call_gas", expected_gas_fc))
    return false;

  //verify transfer
  if (tx->classic_actions.actions[3].type != 3) {
    LOG_ERR("wrong action_type [%d], expected: %d",tx->classic_actions.actions[3].type, 3);
    return false;
  }
  if (!verify_u128(tx->classic_actions.actions[3].value, "transfer_value", "123"))
    return false;

  //verify stake
  if (tx->classic_actions.actions[4].type != 4) {
    LOG_ERR("wrong action_type [%d], expected: %d",tx->classic_actions.actions[4].type, 4);
    return false;
  }
  if (!verify_pubkey(tx->classic_actions.actions[4].stake.pubkey, stake_pubkey_hex, "stake"))
    return false;
  if (!verify_u128(tx->classic_actions.actions[4].stake.stake, "stake", exp_stake))
    return false;

  //verify add_key
  if (tx->classic_actions.actions[5].type != 5) {
    LOG_ERR("wrong action_type [%d], expected: %d",tx->classic_actions.actions[5].type, 5);
    return false;
  }
  if (!verify_pubkey(tx->classic_actions.actions[5].add_key.pubkey, exp_add_key_pubkey_hex, "add_key"))
    return false;
  if (!verify_u64(tx->classic_actions.actions[5].add_key.nonce, "add_key_nnonce", 1285))
    return false;

  if (memcmp(tx->classic_actions.actions[5].add_key.key_permission.function_call.method_names[0].c_str, exp_add_key_method_names_str, tx->classic_actions.actions[5].add_key.key_permission.function_call.method_names[0].len) != 0) {
    LOG_ERR("wrong method_name [%s], expected [%s]",tx->classic_actions.actions[5].add_key.key_permission.function_call.method_names[0].c_str, exp_add_key_method_names_str);
    return false;
  }

  //verify delete_key
  if (tx->classic_actions.actions[6].type != 6) {
    LOG_ERR("wrong action_type [%d], expected: %d",tx->classic_actions.actions[6].type, 6);
    return false;
  }
  if (!verify_pubkey(tx->classic_actions.actions[6].delete_key, exp_delete_key_hex, "delete_key"))
    return false;

  //verify delete_account
  if (tx->classic_actions.actions[7].type != 7) {
    LOG_ERR("wrong action_type [%d], expected: %d",tx->classic_actions.actions[7].type, 7);
    return false;
  }
  if (!verify_string(tx->classic_actions.actions[7].delete_account.c_str, "delete_account", exp_delete_account_str))
    return false;
    
  crypt0_near_transaction_destroy(tx);
  return true;
}

int main(int argc, char * argv[]) 
{
  if (!test_near_borsh_transfer()) {
    return 1;
  }
  if (!test_near_borsh_create_account()) {
    return 1;
  }
  if (!test_near_borsh_deploy_contract()) {
    return 1;
  }
  if (!test_near_borsh_function_call()) {
    return 1;
  }
  if (!test_near_borsch_stake()) {
    return 1;
  }
  if (!test_near_borsch_add_key()) {
    return 1;
  }
  if (!test_near_borsch_delete_key()) {
    return 1;
  }
  if (!test_near_borsch_delete_account()) {
    return 1;
  }
  if (!test_near_borsh_signed_delegate()) {
    return 1;
  }
  if (!test_near_borsch_multiple_action_tx()) {
    return 1;
  }
  return 0;
}
