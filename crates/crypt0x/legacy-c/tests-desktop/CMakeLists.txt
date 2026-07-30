cmake_minimum_required(VERSION 3.12)

project(libcrypt0pro-desktop)

# dogshit for enable output in testing
if (CMAKE_CONFIGURATION_TYPES)
    add_custom_target(check_pro COMMAND ${CMAKE_CTEST_COMMAND}
        --force-new-ctest-process --output-on-failure
        --build-config "$<CONFIGURATION>")
else()
    add_custom_target(check_pro COMMAND ${CMAKE_CTEST_COMMAND}
        --force-new-ctest-process --output-on-failure)
endif()

# Set the output directory for the built executable and libraries
set(CMAKE_RUNTIME_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/build)
set(CMAKE_LIBRARY_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/build)
set(CMAKE_ARCHIVE_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/build)

# # Enable AddressSanitizer
set(CMAKE_CXX_FLAGS "${CMAKE_CXX_FLAGS} -fsanitize=address -g -O1")
set(CMAKE_EXE_LINKER_FLAGS "${CMAKE_EXE_LINKER_FLAGS} -fsanitize=address")

set(CMAKE_CXX_STANDARD 14)

set(CMAKE_C_FLAGS "${CMAKE_C_FLAGS} -Wall -Werror -Wno-unused-function -fsanitize=address -g -O1")

# Enable compile_commands.json generation
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

# Set the OpenSSL search path
set(OPENSSL_ROOT_DIR /opt/homebrew/opt/openssl)

# Find OpenSSL package
find_package(OpenSSL REQUIRED)


include_directories( 
    src
    include
    lib/libcrypt0/include
    lib/libcrypt0/lib/secp256k1/include
    lib/libcrypt0/lib/secp256k1/src
    lib/libcrypt0/lib/SHA3IUF
    lib/libcrypt0/lib/ripemd160
    lib/libcrypt0/lib/bech32
    lib/libcrypt0/lib/intc
    lib/jsmn
)

# Set source files
set(SOURCES
    src/crypt0pro_eth.c
    src/crypt0pro_near.c
    src/crypt0pro_solana.c
    src/crypt0pro_near_borsh.c
    src/crypt0pro_psbt_parse.c
    src/crypt0pro_btc.c
    src/crypt0pro_psbt.c
    src/crypt0pro_msg.c
    lib/libcrypt0/src/src_c/crypt0_bip39.c
    lib/libcrypt0/src/src_c/crypt0_bip39_english.c
)


add_definitions(-DENABLE_MODULE_RECOVERY)# -DSTATIC_IN_RELEASE=static)
add_definitions(-DINTC_NO_CPP_FEATURES)

# Set header files
set(HEADERS
    include/crypt0pro_eth.h
    include/crypt0pro_near_borsh.h
    include/crypt0pro_near.h
    include/crypt0pro_solana.h
)

# Create a static library from source files
add_library(crypt0pro STATIC ${SOURCES} ${HEADERS})

add_subdirectory(lib/libcrypt0/tests-desktop)

# Link the library with OpenSSL
target_link_libraries(crypt0pro OpenSSL::SSL)
target_link_libraries(crypt0pro crypt0)

# Set the executable target and link it with the library
add_executable(test-btc src-tests/btc_test.cpp)
target_link_libraries(test-btc crypt0pro)

add_executable(test-usd_amount src-tests/test_usd_amount.c)
target_link_libraries(test-usd_amount crypt0pro)

add_executable(test-erc20 src-tests/test_erc20_parse.c)
target_link_libraries(test-erc20 crypt0pro)

add_executable(test-near src-tests/near_test.cpp)
target_link_libraries(test-near crypt0pro)

add_executable(test-eth-tx-parse src-tests/test_eth_parse.cpp)
target_link_libraries(test-eth-tx-parse crypt0pro)

add_executable(test-near-borsh src-tests/test_near_borsh.cpp)
target_link_libraries(test-near-borsh crypt0pro)

add_executable(test-mnemonic src-tests/mnemonic_test.cpp)
target_link_libraries(test-mnemonic crypt0pro)

# Add a test for the library
add_test(NAME Test-Eth-TxParse COMMAND test-eth-tx-parse)
add_test(NAME Test-ERC20 COMMAND test-erc20)
add_test(NAME Test-USD COMMAND test-usd_amount)
add_test(NAME Test-Btc COMMAND test-btc)
add_test(NAME Test-Mnemonic COMMAND test-mnemonic)
add_test(NAME Test-Near-Addresses COMMAND test-near)
add_test(NAME Test-Near-Borsh COMMAND test-near-borsh)

add_executable(test-psbt src-tests/psbt_test.c)
target_link_libraries(test-psbt crypt0pro)
add_test(NAME Test-PSBT COMMAND test-psbt)

add_executable(test-solana src-tests/test_solana.c)
target_link_libraries(test-solana crypt0pro)
add_test(NAME Test-SOL COMMAND test-solana)

add_executable(test-json src-tests/json_parse_test.c)
target_link_libraries(test-json crypt0pro)
add_test(NAME Test-JSON COMMAND test-json)

add_executable(test-near-sign src-tests/test_near_sign.c)
target_link_libraries(test-near-sign crypt0pro)
add_test(NAME Test-Near-Sign COMMAND test-near-sign)

enable_testing()

enable_testing()