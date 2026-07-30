use c_test_wrapper::{define_ctest, CTestConfig};
#[cfg(test)]
use std::sync::Once;

static BUILD_ONCE: Once = Once::new();

static CONFIG: CTestConfig = CTestConfig {
    build_dir: "legacy-c/tests-desktop/src-tests",
    cmake_arg: "..",
    verbose: cfg!(feature = "c_test_verbose"),
};

define_ctest!(BUILD_ONCE, CONFIG, test_eth_txparse, "Test-Eth-TxParse");
define_ctest!(BUILD_ONCE, CONFIG, test_erc20, "Test-ERC20");
define_ctest!(BUILD_ONCE, CONFIG, test_psbt, "Test-PSBT");
define_ctest!(BUILD_ONCE, CONFIG, test_usd, "Test-USD");
define_ctest!(BUILD_ONCE, CONFIG, test_btc, "Test-Btc");
define_ctest!(BUILD_ONCE, CONFIG, test_mnemonic, "Test-Mnemonic");
define_ctest!(
    BUILD_ONCE,
    CONFIG,
    test_near_addresses,
    "Test-Near-Addresses"
);
define_ctest!(BUILD_ONCE, CONFIG, test_near_borsh, "Test-Near-Borsh");
define_ctest!(BUILD_ONCE, CONFIG, test_sol, "Test-SOL");
define_ctest!(BUILD_ONCE, CONFIG, test_json, "Test-JSON");
define_ctest!(BUILD_ONCE, CONFIG, test_near_sign, "Test-Near-Sign");
