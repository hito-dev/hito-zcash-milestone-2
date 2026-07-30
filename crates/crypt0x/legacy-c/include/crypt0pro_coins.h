#ifndef __crypt0pro_coins_h_included__
#define __crypt0pro_coins_h_included__

#include <stdint.h>
#include <stdbool.h>

enum crypt0pro_coinList {
  bitcoin = 0,
  ethereum = 60,
  ton = 607,
  near = 397,
  litecoin = 2,
  tron = 195,
  dogecoin = 3,
  bitcoin_testnet = 1
};

const char * crypt0pro_coinName(uint32_t coinID);
bool crypt0pro_isCoinSupported(uint32_t coinID);

#endif
