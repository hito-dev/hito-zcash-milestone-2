#!/usr/bin/env python3
import secrets
from mnemonic.mnemonic import Mnemonic
from bip_utils import Bip32Slip10Ed25519

num_iterations = 1000
mnemo = Mnemonic("english")

total_generated = 0

# for entropy_bits in [128, 160, 192, 224, 256]:
with open("bip44_test_data_near.c", "w") as f:
  f.write('const char * near_test_data[][4] = {\n')
  for entropy_bits in [128, 192, 256]:
      for _ in range(num_iterations):
          # Generate entropy
          entropy = secrets.token_bytes(entropy_bits // 8)
          # entropy = bytes.fromhex("ffbff7feffdffbff7feffdffbff7feff")

          # Generate mnemonic from entropy
          mnemonic = mnemo.to_mnemonic(entropy)
          #mnemonic = "zero zero zero zero zero zero zero zero zero zero zero zoo"

          # Generate seed from mnemonic
          seed = mnemo.to_seed(mnemonic)

          # Derive NEAR key from SLIP-0010 Ed25519 path m/44'/397'/0'
          root = Bip32Slip10Ed25519.FromSeed(seed)
          node = root.DerivePath("m/44'/397'/0'")

          privkey = node.PrivateKey().Raw().ToBytes().hex()
          pubkey = node.PublicKey().RawCompressed().ToBytes()[1:].hex()

          # NEAR implicit account ID = hex(public_key_bytes)
          # For Ed25519, public key is 32 bytes
          near_address = pubkey

          f.write(
              '\t{'
              + f'"{entropy.hex()}",\n\t '
                f'"{mnemonic}",\n\t '
                f'"{seed.hex()}",\n\t '
                f'"{near_address}"'
              + '},\n'
          )

          total_generated += 1

  f.write("\n};\n")
  f.write(f"int near_test_data_len = {total_generated};\n")