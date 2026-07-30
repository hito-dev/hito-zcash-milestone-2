#ifndef _crypt0pro_psbt_h_included_
#define _crypt0pro_psbt_h_included_
#ifdef __cplusplus
extern "C" {
#endif

#include "crypt0pro_psbt_parse.h"
#define MAX_TX_SIZE 10000

int crypt0pro_psbt_input_segwit_sign(parsed_psbt_t * req,const uint8_t input_index, const uint8_t * priv);
int crypt0pro_psbt_input_legacy_sign(parsed_psbt_t * req,const uint8_t input_index, const uint8_t * priv);
int crypt0pro_psbt_input_sign(parsed_psbt_t * req, const uint8_t input_index, const uint8_t * priv);
int extract_transaction_from_psbt(parsed_psbt_t *psbt);
#ifdef __cplusplus
}
#endif
#endif // _crypt0pro_psbt_h_included_