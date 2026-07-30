#include "crypt0.h"
#include "crypt0_ed25519.h"
#include "crypt0_byteorder.h"
#include "crypt0_sha.h"
#include "crypt0_bip32.h"

#include "crypt0pro_solana.h"
#include "crypt0pro_near_borsh.h"
#include "crypt0_log.h"

#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-variable"
LOG_MODULE_REGISTER(crypt0pro_solana, LOG_LEVEL_DBG);
#pragma GCC diagnostic pop

const char SYSTEM_PGROGRAM_ID[] = "11111111111111111111111111111111";

const char *const SystemInstructionAccounts[][3] = {
    {"Funding account", "New account", NULL},
    {"Assigned account", NULL, NULL},
    {"Funding account", "To account", NULL},
    {"Funding account", "Created account", "Base account"},
    {"Nonce account", "Nonce authority", NULL},
    {"Nonce account", "To account", "Nonce authority"},
    {"Write account", NULL, NULL},
    {"Nonce account", "Nonce authority", NULL},
    {"New account", NULL, NULL},
    {"Allocated account", "Base account", NULL},
    {"Allocated account", "Base account", NULL},
    {"Assigned account", "Base account", NULL},
    {"Funding account", "Base account", "To account"}};

const uint32_t SystemInstructionAccountsLengths[] = {
    2, 1, 2, 3, 2, 3, 1, 2, 1, 2, 2, 2, 3};

uint32_t SystemInstructionAccountsCount(uint32_t instruction_id) {
  return SystemInstructionAccountsLengths[instruction_id];
}

const char *SystemInstructionName(SystemInstruction_t instruction_id) {
  switch (instruction_id) {
  case CreateAccount:
    return "Create Account";
  
  case Assign:
    return "Assign";
  
  case Transfer:
    return "Transfer";
  
  case CreateAccountWithSeed:
    return "Create Account With Seed";
  
  case AdvanceNonceAccount:
    return "Advance Nonce Account";
  
  case WithdrawNonceAccount:
    return "Withdraw From Nonce Account";
  
  case InitializeNonceAccount:
    return "Initialize Nonce Account";
  
  case AuthorizeNonceAccount:
    return "Authorize Nonce Account";
  
  case Allocate:
    return "Allocate";
  
  case AllocateWithSeed:
    return "Allocate With Seed";
  
  case AssignWithSeed:
    return "Assign With Seed";
  
  case TransferWithSeed:
    return "Transfer With Seed";
  
  default:
    return "Unknown Instruction";
  }
}

// return number of bytes decoded, -1 on error
int borsh_decode_pubkey_bin(const uint8_t * buf, int buflen, uint8_t * key) {
  if (buflen < 32) {
    return -1;
  }
  memcpy(key, buf, 32);
  return 32;
}

int le_to_uint32(const uint8_t *data, int data_len, uint32_t *value) {
  if (data_len < 4) {
    return -1;
  }
  *value = (uint32_t)data[0] | ((uint32_t)data[1] << 8) |
           ((uint32_t)data[2] << 16) | ((uint32_t)data[3] << 24);
  return 4;
}

int crypt0pro_solana_array_decode(const uint8_t *buf, int buflen, uint8_t *array) {
  if (buflen < 4) {
    return -1;
  }
  int current_pos = 0;
  uint8_t array_len = buf[0];
  if (array_len == 0 || array_len > 31)
  {
    return -1;
  }
  current_pos += 2;
  memcpy(array, &buf[current_pos], array_len);
  current_pos += array_len;

  return current_pos;
}

int crypt0pro_solana_signer_id(SolanaInstruction * instruction, const char *pubkey_58, int pubkeys_count) {
  if (instruction->instruction_type <= CreateAccountWithSeed) {
    if (strncmp(instruction->account_keys_base58[0], pubkey_58, 64) == 0) {
      return 0;
    }
  } else if (instruction->instruction_type > CreateAccountWithSeed && instruction->instruction_type < TransferWithSeed) {
    for (int i = 0; i < pubkeys_count; i++) {
      if (strncmp(instruction->account_keys_base58[pubkeys_count - 1], pubkey_58, 64) == 0) {
        return pubkeys_count - 1;
      }
    }
  }

  return -1;
}

int crypt0pro_solana_parse(const uint8_t *tx_data, uint32_t tx_size, SolanaMessage *message, SolanaHeader *header) {
  if (tx_size < 3 || tx_size > SOLANA_MAX_TX) {
    return -1;
  }

  LOG_HEXDUMP_DBG(tx_data, tx_size, "tx_data");

  message->SystemInstructionID = -1;
  message->balance_change = 0;

  int signatures_count = tx_data[0];

  if (signatures_count != 1) {
    LOG_ERR("Invalid signatures count, expected 1, got %d", signatures_count);
    return -1;
  }

  for (int i = 1; i < signatures_count * 64 + 1; i++) {
    if (tx_data[i] != 0x00) {
      LOG_ERR("Invalid signature");
      return -1;
    }
  }

  uint32_t current_pos = signatures_count * 64 + 1;
  if (tx_data[current_pos] == 0x80) {
    LOG_DBG("Detected recent blockhash");
    current_pos++;
    LOG_DBG("tx_data[current_pos]: %d", tx_data[current_pos]);
  }

  message->message_offset = current_pos;

  header->num_required_signatures = tx_data[current_pos++];
  header->num_readonly_signed = tx_data[current_pos++];
  header->num_readonly_unsigned = tx_data[current_pos++];
  
  LOG_DBG("num_required_signatures: %d, num_readonly_signed: %d, num_readonly_unsigned: %d", header->num_required_signatures, header->num_readonly_signed, header->num_readonly_unsigned);

  message->num_pubkeys = tx_data[current_pos++];

  if (tx_size < 3 + message->num_pubkeys * 32) {
    LOG_ERR("Invalid address count, not enough buffer");
    return -1;
  }

  LOG_DBG("num_pubkeys: %d", message->num_pubkeys);

  for (int i = 0; i < message->num_pubkeys; i++) {
    char pubkey_base58[64];
    int publen = crypt0_base58_encode(&tx_data[current_pos], 32, pubkey_base58, 64);
    strncpy((char *)message->pubkeys_base58[i], pubkey_base58, 64);
    if (publen == -1) {
      return -1;
    }

    LOG_DBG("pubkey[%d]: %s", i, message->pubkeys_base58[i]);
    
    current_pos += 32;
  }

  if (tx_size < current_pos + 32) {
    LOG_ERR("Invalid recent blockhash, not enough buffer");
    return -1;
  }

  memcpy(message->recent_blockhash, &tx_data[current_pos], 32);
  current_pos += 32;

  LOG_HEXDUMP_DBG(message->recent_blockhash, 32, "recent_blockhash");

  uint32_t instructions_size = tx_data[current_pos++];
  if (instructions_size == 0) {
    LOG_ERR("Invalid instructions size");
    return -1;
  }
  
  LOG_DBG("Instructions size: %d", instructions_size);
  LOG_HEXDUMP_DBG(&tx_data[current_pos], tx_size - current_pos, "instruction data");

  int instructions_offset = current_pos;

  SolanaInstruction instructions[instructions_size];

  if (tx_size < current_pos + instructions_size) {
    LOG_ERR("Invalid instructions size, not enough buffer");
    return -1;
  }

  if (instructions_size > MAX_INSTRUCTIONS) {
    LOG_ERR("Invalid instructions size, too many instructions");
    return -1;
  }

  for (int i = 0; i < instructions_size; i++) {
    LOG_DBG("Instruction %d", i);

    instructions[i].program_id = tx_data[current_pos++];
    LOG_DBG("Program ID: %d", instructions[i].program_id);
    uint8_t account_keys_count = tx_data[current_pos++];

    if (tx_size < current_pos + account_keys_count) {
      LOG_ERR("Invalid account keys count, not enough buffer");
      return -1;
    }

    for (int j = 0; j < account_keys_count; j++) {
      instructions[i].account_keys_base58[j] = message->pubkeys_base58[tx_data[current_pos++]];
    }

    uint8_t data_len = tx_data[current_pos++];
    
    LOG_HEXDUMP_DBG(&tx_data[current_pos], data_len, "instructions data");
    LOG_DBG("Data length: %d", data_len);
    
    if (data_len == 0) {
      LOG_ERR("Invalid data length, expected at least 1. Got %d", data_len);
      return -1;
    }
    if (tx_size < current_pos + data_len) {
      LOG_ERR("Invalid data length, not enough buffer");
      return -1;
    }

    int ret = -1;

    LOG_HEXDUMP_DBG(&tx_data[current_pos], tx_size - current_pos, "tx_data");

    if (strncmp(message->pubkeys_base58[instructions[i].program_id], SYSTEM_PGROGRAM_ID, 64) == 0) {
      LOG_DBG("System program");
      if (tx_size < current_pos + data_len) {
        LOG_ERR("Invalid data length, not enough buffer: %d, needed %d", tx_size - current_pos, data_len);
        return -1;
      }

      message->SystemInstructionID = i;
      
      uint32_t instruction_type = 0;
      LOG_DBG("Instruction type: %d", instruction_type);
      ret = le_to_uint32(&tx_data[current_pos], tx_size - current_pos, &instruction_type);
      instructions[i].instruction_type = (SystemInstruction_t)instruction_type;
      LOG_DBG("Instruction type: %d", instructions[i].instruction_type);
      if (ret == -1) {
        return -1;
      }
      current_pos += 4;
      for (int j = 0; j < SystemInstructionAccountsCount(instructions[i].instruction_type); j++) {
        instructions[i].account_keys_names[j] = SystemInstructionAccounts[instructions[i].instruction_type][j];
      }
      LOG_DBG("Instruction type: %d", instructions[i].instruction_type);
      switch (instructions[i].instruction_type) {
      case CreateAccount:
        ret = borsh_decode_uint64(&tx_data[current_pos], tx_size - current_pos, &(instructions[i].CreateAccount.lamports));
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;
        message->balance_change = instructions[i].CreateAccount.lamports;

        ret = borsh_decode_uint64(&tx_data[current_pos], tx_size - current_pos, &(instructions[i].CreateAccount.space));
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;

        ret = borsh_decode_pubkey_bin(&tx_data[current_pos], tx_size - current_pos, instructions[i].CreateAccount.owner);
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;
        break;

      case Assign:
        ret = borsh_decode_pubkey_bin(&tx_data[current_pos], tx_size - current_pos, instructions[i].Assign.owner_account);
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;
        break;

      case Transfer:
        ret = borsh_decode_uint64(&tx_data[current_pos], tx_size - current_pos, &(instructions[i].Transfer.lamports));
        if (ret == -1) {
          LOG_ERR("Error decoding lamports");
          return -1;
        }
        current_pos += ret;
        LOG_DBG("lamports: %llu", instructions[i].Transfer.lamports);
        message->balance_change = instructions[i].Transfer.lamports;
        break;

      case CreateAccountWithSeed:
        ret = borsh_decode_pubkey_bin(&tx_data[current_pos], tx_size - current_pos, instructions[i].CreateAccountWithSeed.base);
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;

        if (tx_size < current_pos + 32) {
          return -1;
        }
        memcpy(instructions[i].CreateAccountWithSeed.seed, &tx_data[current_pos], 32);
        current_pos += 32;

        ret = borsh_decode_uint64(&tx_data[current_pos], tx_size - current_pos, &(instructions[i].CreateAccountWithSeed.lamports));
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;
        message->balance_change = instructions[i].CreateAccountWithSeed.lamports;

        ret = borsh_decode_uint64(&tx_data[current_pos], tx_size - current_pos, &(instructions[i].CreateAccountWithSeed.space));
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;

        ret = borsh_decode_pubkey_bin(&tx_data[current_pos], tx_size - current_pos, instructions[i].CreateAccountWithSeed.owner);
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;
        break;

      case WithdrawNonceAccount:
        ret = borsh_decode_uint64(&tx_data[current_pos], tx_size - current_pos, &(instructions[i].WithdrawNonceAccount.value));
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;
        message->balance_change = instructions[i].WithdrawNonceAccount.value;
        break;

      case InitializeNonceAccount:
        ret = borsh_decode_pubkey_bin(&tx_data[current_pos], tx_size - current_pos, instructions[i].InitializeNonceAccount.pubkey);
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;
        break;

      case AuthorizeNonceAccount:
        ret = borsh_decode_pubkey_bin(&tx_data[current_pos], tx_size - current_pos, instructions[i].AuthorizeNonceAccount.pubkey);
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;
        break;

      case Allocate:
        ret = borsh_decode_uint64(&tx_data[current_pos], tx_size - current_pos, &(instructions[i].Allocate.space));
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;
        break;

      case AllocateWithSeed:
        ret = borsh_decode_pubkey_bin(&tx_data[current_pos], tx_size - current_pos, instructions[i].AllocateWithSeed.base);
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;

        if (tx_size < current_pos + 32) {
          return -1;
        }
        memcpy(instructions[i].CreateAccountWithSeed.seed, &tx_data[current_pos], 32);
        current_pos += 32;

        ret = borsh_decode_uint64(&tx_data[current_pos], tx_size - current_pos, &(instructions[i].AllocateWithSeed.space));
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;

        ret = borsh_decode_pubkey_bin(&tx_data[current_pos], tx_size - current_pos, instructions[i].AllocateWithSeed.owner);
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;
        break;

      case AssignWithSeed:
        ret = borsh_decode_pubkey_bin(&tx_data[current_pos], tx_size - current_pos, instructions[i].AssignWithSeed.base);
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;

        if (tx_size < current_pos + 32) {
          return -1;
        }
        memcpy(instructions[i].CreateAccountWithSeed.seed, &tx_data[current_pos], 32);
        current_pos += 32;

        ret = borsh_decode_pubkey_bin(&tx_data[current_pos], tx_size - current_pos, instructions[i].AssignWithSeed.owner);
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;
        break;

      case TransferWithSeed:
        ret = borsh_decode_uint64(&tx_data[current_pos], tx_size - current_pos, &(instructions[i].TransferWithSeed.lamports));
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;
        message->balance_change = instructions[i].TransferWithSeed.lamports;

        if (tx_size < current_pos + 32) {
          return -1;
        }
        memcpy(instructions[i].CreateAccountWithSeed.seed, &tx_data[current_pos], 32);
        current_pos += 32;

        ret = borsh_decode_pubkey_bin(&tx_data[current_pos], tx_size - current_pos, instructions[i].TransferWithSeed.from_owner);
        if (ret == -1) {
          return -1;
        }
        current_pos += ret;
        break;

      default:
        current_pos += data_len;
        break;
      }
    } else {
      current_pos += data_len;
    }
  }
  memcpy(message->instructions, instructions, instructions_size * sizeof(SolanaInstruction));

  if (current_pos != tx_size - 1 && current_pos != tx_size) {
    LOG_ERR("Invalid tx size, expected %d or %d, got %d", tx_size, tx_size - 1, current_pos);
    return -1;
  }

  message->instruction_data_len = current_pos - instructions_offset;

  return current_pos - message->message_offset;
}

bool crypt0pro_solana_keypair_from_seed(const uint8_t * seed, uint8_t * pub, uint8_t * priv)
{
  uint8_t solana_secret[CRYPT0_BIP32_SECRET_BYTES];
  memset(solana_secret, 0, 64);
  crypt0_bip32_seed_to_secret_custom(seed, solana_secret, "ed25519 seed");
  
  crypt0_ed25519_derive_secret_index(solana_secret, 44 + 0x80000000);
	crypt0_ed25519_derive_secret_index(solana_secret, 501 + 0x80000000);
	crypt0_ed25519_derive_secret_index(solana_secret, 0 + 0x80000000);
  crypt0_ed25519_derive_secret_index(solana_secret, 0 + 0x80000000);

  memcpy(priv, solana_secret, 32);

  if (crypt0_ed25519_public_key(priv, 32, pub, 32) == -1)
  {
    LOG_ERR("ed25519 error");
    return false;
  }

  char addr[65];
  crypt0_base58_encode(pub, 32, addr, 65);
  LOG_DBG("solana addr: %s", addr);

  return true;
}

bool crypt0pro_solana_addr_from_secret(const uint8_t * secret, uint8_t * addr)
{
  if (crypt0_ed25519_public_key(secret, 32, addr, 32) == -1)
  {
    LOG_ERR("ed25519 error");
    return false;
  }

  char addr2[65];

  crypt0_base58_encode(addr, 32, addr2, 65);
  LOG_DBG("solana addr: %s", addr2);

  return true;
}