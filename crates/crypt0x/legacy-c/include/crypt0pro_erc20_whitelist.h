#ifndef __crypt0pro_erc20_whitelist_h_included__
#define __crypt0pro_erc20_whitelist_h_included__
#ifdef __cplusplus
extern "C" {
#endif

#include <stdio.h>
#include <stdint.h>
#include <string.h>

#define MAX_TOKEN_NAME_LEN 50
#define MAX_NETWORK_NAME_LEN 50
#define CONTRACT_ADDRESS_LEN 41

typedef struct {
    const char name[MAX_TOKEN_NAME_LEN];
    const char network[MAX_NETWORK_NAME_LEN];
    const char address[CONTRACT_ADDRESS_LEN];
    int decimals;
} ERC20_Token;

#define NUM_TOKENS 20

#define ETH_MAINNET_ID 1
#define ETH_SEPOLIA_ID 11155111
#define POLYGON_MAINNET_ID 137
#define POLYGON_TESTNET_ID 80002
#define BASE_MAINNET_ID 8453
#define BASE_TESTNET_ID 84532

#define USDT_ADDRESS_ETH_MAINNET "dac17f958d2ee523a2206206994597c13d831ec7"
#define USDC_ADDRESS_ETH_MAINNET "a0b86991c6218b36c1d19d4a2e9eb0ce3606eb48"
#define USDC_ADDRESS_ETH_SEPOLIA "1c7d4b196cb0c7b01d743fbc6116a902379c7238"
#define USDC_ADDRESS_GNOSIS "ddafbb505ad214d7b80b1f830fccc89b60fb7a83"
#define USDT_ADDRESS_GNOSIS "4ecaba5870353805a9f068101a40e0f32ed605c6"
#define USDC_ADDRESS_POLYGON_MAINNET "3c499c542cef5e3811e1192ce70d8cc03d5c3359"
#define USDT_ADDRESS_POLYGON_MAINNET "c2132d05d31c914a87c6611c10748aeb04b58e8f"
#define USDC_ADDRESS_POLYGON_TESTNET "fcf7129a8a69a2bd7f2f300efc352342d6c1638b"
#define USDC_ADDRESS_BASE_MAINNET "833589fcd6edb6e08f4c7c32d4f71b54bda02913"
#define USDC_ADDRESS_BASE_TESTNET "036cbd53842c5426634e7929541ec2318f3dcf7e"
#define USDC_ADDRESS_BNB_MAINNET "8ac76a51cc950d9822d68b83fe1ad97b32cd580d"
#define USDT_ADDRESS_BNB_MAINNET "55d398326f99059ff775485246999027b3197955"
#define EURC_ADDRESS_ETH_MAINNET "1abaea1f7c830bd89acc67ec4af516284b1bc33c"
#define EURCE_ADDRESS_GNOSIS "54e4cb2a4fa0ee46e3d9a98d13bea119666e09f6"
#define EURC_ADDRESS_BASE_MAINNET "60a3e35cc302bfa44cb288bc5a4f316fdb1adb42"

const ERC20_Token tokenList[] = {
  {
    .name = "USDT",
    .network = "Polygon Mainnet",
    .address = USDC_ADDRESS_POLYGON_MAINNET,
    .decimals = 6
  },
  {
    .name = "USDC",
    .network = "Polygon Testnet",
    .address = USDC_ADDRESS_POLYGON_TESTNET,
    .decimals = 6
  },
  {
    .name = "USDС",
    .network = "Sepolia Testnet",
    .address = USDC_ADDRESS_ETH_SEPOLIA,
    .decimals = 6
  },
  {
    .name = "USDC",
    .network = "Base Mainnet",
    .address = USDC_ADDRESS_BASE_MAINNET,
    .decimals = 6
  },
  {
    .name = "USDC",
    .network = "Base Testnet",
    .address = USDC_ADDRESS_BASE_TESTNET,
    .decimals = 6
  },
  {
    .name = "USDC",
    .network = "ETH Mainnet",
    .address = USDC_ADDRESS_ETH_MAINNET,
    .decimals = 6
  },
  {
    .name = "USDC",
    .network = "Gnosis",
    .address = USDC_ADDRESS_GNOSIS,
    .decimals = 6
  },
  {
    .name = "USDT",
    .network = "Gnosis",
    .address = USDT_ADDRESS_GNOSIS,
    .decimals = 6
  },
  {
    .name = "USDT",
    .network = "ETH Mainnet",
    .address = USDT_ADDRESS_ETH_MAINNET,
    .decimals = 6
  },
  {
    .name = "USDT",
    .network = "Polygon Mainnet",
    .address = USDT_ADDRESS_POLYGON_MAINNET,
    .decimals = 6
  },
  {
    .name = "USDC",
    .network = "BNB Smart Chain Mainnet",
    .address = USDC_ADDRESS_BNB_MAINNET,
    .decimals = 18
  },
  {
    .name = "USDT",
    .network = "BNB Smart Chain Mainnet",
    .address = USDT_ADDRESS_BNB_MAINNET,
    .decimals = 18
  },
  {
    .name = "EURC",
    .network = "ETH Mainnet",
    .address = EURC_ADDRESS_ETH_MAINNET,
    .decimals = 6
  },
  {
    .name = "EURC.e",
    .network = "Gnosis",
    .address = EURCE_ADDRESS_GNOSIS,
    .decimals = 6
  },
  {
    .name = "EURC",
    .network = "Base",
    .address = EURC_ADDRESS_BASE_MAINNET,
    .decimals = 6
  }
};

#ifdef __cplusplus
}
#endif
#endif//__crypt0pro_erc20_whitelist_h_included__