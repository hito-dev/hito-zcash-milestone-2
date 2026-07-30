#!/usr/bin/env python3
import secrets
import hashlib
from bip32 import BIP32
import bip39
#import ethereum.utils as eth_utils
from mnemonic.mnemonic import Mnemonic
from bip44.utils import get_eth_addr


num_iterations = 1000
mnemo = Mnemonic('english')

# print header
#print("entropy,mnemonic,seed,eth_address")
print("const char * bip44_test_data[][4] = {");

total_generated = 0
#for entropy_bits in [128, 160, 192, 224, 256]:
for entropy_bits in [128, 192, 256]:
    for i in range(num_iterations):
        # Generate entropy
        entropy = secrets.token_bytes(int(entropy_bits / 8))

        # Generate mnemonic from entropy
        mnemonic = mnemo.to_mnemonic(entropy)

        # Generate seed from mnemonic
        seed = mnemo.to_seed(mnemonic)

        # Derive Ethereum address from seed
        root = BIP32.from_seed(seed)
        path = "m/44'/60'/0'/0/0"
        privkey = root.get_privkey_from_path(path).hex()
        pubkey  = root.get_pubkey_from_path(path).hex()
        address=get_eth_addr(pubkey)

        # Print results
        #if i == num_iterations - 1: 
            #separator = '};'
        #else:
        separator = ','

        print('\t{' + f'"{entropy.hex()}",\n\t "{mnemonic}",\n\t "{seed.hex()}",\n\t "{address}"' + '}' + separator)
        total_generated = total_generated + 1

print("\n};\n");
print(f"int bip44_test_data_len = {total_generated};");
