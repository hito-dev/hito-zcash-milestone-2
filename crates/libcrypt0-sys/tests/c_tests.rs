#[cfg(test)]
use std::sync::Once;
use c_test_wrapper::{CTestConfig, define_ctest};

static BUILD_ONCE: Once = Once::new();

static CONFIG: CTestConfig = CTestConfig {
    build_dir: "tests-desktop",
    cmake_arg: ".",
    verbose: cfg!(feature = "c_test_verbose")
};

define_ctest!(BUILD_ONCE, CONFIG, test_aes_ccm, "Test-AES-CCM");
define_ctest!(BUILD_ONCE, CONFIG, test_key_hashing, "Test-Key-Hashing");
define_ctest!(BUILD_ONCE, CONFIG, test_extended_pubkey, "Test-Extended-Pubkey");
define_ctest!(BUILD_ONCE, CONFIG, test_segwit_addr, "Test-Segwit-Addr");