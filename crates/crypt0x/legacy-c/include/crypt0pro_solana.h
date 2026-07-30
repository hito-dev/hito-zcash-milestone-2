#ifndef __crypt0pro_solana_h_included__
#define __crypt0pro_solana_h_included__

#define SOLANA_ADDR_LEN_BIN 32

#define MAX_ACCOUNTS 10
#define MAX_INSTRUCTIONS 10
#define SOLANA_MAX_TX 1232
#define KEYS_PER_INSTRUCTION 3

#include <stdint.h>
#include <stdbool.h>

typedef enum {
  CreateAccount,
  Assign,
  Transfer,
  CreateAccountWithSeed,
  AdvanceNonceAccount,
  WithdrawNonceAccount,
  InitializeNonceAccount,
  AuthorizeNonceAccount,
  Allocate,
  AllocateWithSeed,
  AssignWithSeed,
  TransferWithSeed,
  UpgradeNonceAccount
} SystemInstruction_t;

const char *SystemInstructionName(SystemInstruction_t instruction_id);
uint32_t SystemInstructionAccountsCount(uint32_t instruction_id);

typedef struct
{
  uint8_t program_id;
  const char * account_keys_base58[KEYS_PER_INSTRUCTION];
  const char * account_keys_names[KEYS_PER_INSTRUCTION];
  int signer_id;
  SystemInstruction_t instruction_type;
  union {
    struct {
      uint64_t lamports;
      uint64_t space;
      uint8_t owner[32];
    } CreateAccount;
    struct {
      uint8_t owner_account[32];
    } Assign;
    struct {
      uint64_t lamports;
    } Transfer;
    struct {
      uint8_t base[32];
      uint8_t seed[32];
      uint64_t lamports;
      uint64_t space;
      uint8_t owner[32];
    } CreateAccountWithSeed;
    struct
    {
      uint64_t value;
    } WithdrawNonceAccount;
    struct
    {
      uint8_t pubkey[32];
    } InitializeNonceAccount;
    struct
    {
      uint8_t pubkey[32];
    } AuthorizeNonceAccount;
    struct
    {
      uint64_t space;
    } Allocate;
    struct
    {
      uint8_t base[32];
      uint8_t seed[32];
      uint64_t space;
      uint8_t owner[32];
    } AllocateWithSeed;
    struct
    {
      uint8_t base[32];
      uint8_t seed[32];
      uint8_t owner[32];
    } AssignWithSeed;
    struct
    {
      uint64_t lamports;
      uint8_t from_seed[32];
      uint8_t from_owner[32];
    } TransferWithSeed;
  };
} SolanaInstruction;

int crypt0pro_solana_signer_id(SolanaInstruction * instruction, const char * pubkey_58, int pubkeys_count);

typedef struct
{
  uint8_t num_required_signatures;
  uint8_t num_readonly_signed;   // Number of read-only accounts that require signatures
  uint8_t num_readonly_unsigned; // Number of read-only accounts that do not require signatures
} SolanaHeader;

typedef struct
{
  SolanaHeader header;
  uint32_t message_offset;
  uint8_t num_pubkeys;
  const char pubkeys_base58[MAX_ACCOUNTS][64];
  uint8_t recent_blockhash[32];
  uint32_t instruction_data_len;
  SolanaInstruction instructions[MAX_INSTRUCTIONS];
  uint64_t balance_change;
  int SystemInstructionID;
} SolanaMessage;

int crypt0pro_solana_parse(const uint8_t *tx_data, uint32_t tx_size, SolanaMessage *message, SolanaHeader *header);
bool crypt0pro_solana_keypair_from_seed(const uint8_t * seed, uint8_t * pub, uint8_t * priv);

#endif //__crypt0pro_solana_h_included__
