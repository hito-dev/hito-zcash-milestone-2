#include <crypt0_log.h>

#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-variable"
LOG_MODULE_REGISTER(test_usd_amount, LOG_LEVEL_DBG);
#pragma GCC diagnostic pop

#include <crypt0pro_eth.h>
#include "intc.h"

const char * tx = "02f8738189819785071eb8d22c85071eb8d27f82c27e943c499c542cef5e3811e1192ce70d8cc03d5c335980b844a9059cbb000000000000000000000000feed146aa5f20bc991a994a1ac2fe0bb75df2bb0f000000000000000000000000000000000000000000000000000000000004e20c0808080";
int tx_len = 236;

bool test__esd_amount_works()
{
  if (!crypt0_eth_tx_parse(tx, tx_len)) {
    return false;
  }

  LOG_DBG("size of unsigned long long: %lu", sizeof(unsigned long long));
  LOG_DBG("size of uint64_t: %lu", sizeof(uint64_t));

  int data_len = crypt0_eth_tx_data_len();
  const uint8_t * data = crypt0_eth_tx_data();

  erc20_transfer_data transfer_details;
  if (crypt0pro_erc20_parse(data, data_len, &transfer_details) == -1) {
    return false;
  }
  
  char amount_txt[40];
  crypt0pro_usd_amount_set(&transfer_details.amount, 6, amount_txt, 40);
  LOG_DBG("String %s", amount_txt);
  
  return true;
}

int main()
{
  if (!test__esd_amount_works()) {
    return 1;
  }

  return 0;
}