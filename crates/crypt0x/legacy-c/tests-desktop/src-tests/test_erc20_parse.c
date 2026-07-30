#include <string.h>
#include <stddef.h>
#include <stdint.h>

#include <crypt0.h>
#include <crypt0pro_eth.h>

#include <crypt0_log.h>
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-variable"
LOG_MODULE_REGISTER(test_erc20_parse, LOG_LEVEL_DBG);
#pragma GCC diagnostic pop

char teststr[] = "a9059cbb000000000000000000000000393fe51feda66dd3af346518fb9ca4ef81c909490000000000000000000000000000000000000000000000000000000008fdb043";
uint32_t exp_amount = 150843459;
char exp_address[] = "393fe51feda66dd3af346518fb9ca4ef81c90949";

bool test__erc20_parse_works()
{
  erc20_transfer_data tranfer_data;
  uint8_t test[68];
  crypt0_hex2bin(teststr, 136, test, 68);
  if (crypt0pro_erc20_parse(test, 68, &tranfer_data) == -1)
    return false;

  intc_u32 amount = intc_u256_as_u32(tranfer_data.amount);
  if (amount != exp_amount) {
    LOG_ERR("Wrong amount. Expcted %d, got %d", exp_amount, amount);
    return false;
  }

  char address[41];
  crypt0_bin2hex(tranfer_data.address, 20, address, 40);
  if (strncmp(address, exp_address, strlen(exp_address))) {
    LOG_ERR("Wrong address. Address expected %s, address got %s", exp_address, address);
    return false;
  }
  return true;
}

int main() {
  if (!test__erc20_parse_works())
    return 1;
  
  return 0;
}