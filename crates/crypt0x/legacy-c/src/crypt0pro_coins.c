#include "crypt0pro_eth.h"
#include "crypt0_bip32.h"
#include "crypt0pro_coins.h"

#include <string.h>
#include <stdio.h>
#include <stdint.h>

#include "crypt0_log.h"
LOG_MODULE_REGISTER(coins, LOG_LEVEL_DBG);

static char m_coinName[32];

const char * crypt0pro_coinName(uint32_t coinID) {
  if (coinID & CRYPT0_BIP32_INDEX_HARDENED) {
    coinID -= CRYPT0_BIP32_INDEX_HARDENED;
  } else {
    LOG_DBG("Coin not hardened: %u", coinID);
    return NULL;
  }

  enum crypt0pro_coinList listed_coin = coinID;

	switch(listed_coin) {
    case bitcoin:
      return "BITCOIN";
    case ethereum:
      return "ETHEREUM";
    case ton:
      return "TON";
    case near:
      return "NEAR";
    case litecoin:
      return "LITECOIN";
    case tron:
      return "TRON";
    case dogecoin:
      return "DOGECOIN";
    case bitcoin_testnet:
      return "BITCOIN TESTNET";
    default:
      snprintf(m_coinName, 32, "Coin ID: %u\'", listed_coin);
      return m_coinName;
  }
}

bool crypt0pro_isCoinSupported(uint32_t coinID) {
  if (coinID & CRYPT0_BIP32_INDEX_HARDENED) {
    coinID -= CRYPT0_BIP32_INDEX_HARDENED;
  } else {
    return false;
  }

  //enum crypt0pro_coinList listed_coin = coinID;

	switch(coinID) {
    case bitcoin:
      return true;
    case ethereum:
      return true;
    case ton:
      return false;
    case near:
      return false;
    case litecoin:
      return true;
    case tron:
      return false;
    case dogecoin:
      return true;
    case bitcoin_testnet:
      return true;
    default:
      return false;
  }
}
