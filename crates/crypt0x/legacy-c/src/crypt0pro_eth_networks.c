#include "crypt0pro_eth.h"

#include <string.h>
#include <stdio.h>
#include <stdint.h>

static char m_networkName[32];

const char * ethNetworkName(uint32_t chainId) {
	switch(chainId) {
		case 1: 
			return "Ethereum Mainnet";
		case 11155111:
			return "Sepolia Testnet";
		case 5:
			return "Goerli Testnet";
		case 420:
			return "Optimism Goerli Testnet";
		case 10:
			return "Optimism Mainnet";
		case 137:
			return "Polygon Mainnet";
    case 56:
      return "BNB Mainnet";
		case 80001:
			return "Mumbai Testnet";
		case 100:
			return "Gnosis";
		case 10200:
			return "Gnosis Chiado Testnet";
		case 42161:
			return "Arbitrum One Mainnet";
		case 421613:
			return "Arbitrum Goerli Testnet";
		default:
			snprintf(m_networkName, 32, "Chain %d", chainId);
			return m_networkName;
	}
}

const char * ethCurrencySymbol(uint32_t chainId) {
	switch(chainId) {
		case 1: 
			return "ETH";
		case 11155111:
			return "ETH";
		case 5:
		case 10:
			return "ETH";
		case 137:
			return "POL";
		case 80001:
			return "POL";
		case 100:
			return "XDAI";
		case 10200:
			return "XDAI";
		case 421613:
			return "AGOR";
		default:
			return "ETH";
	}
}

// eof
