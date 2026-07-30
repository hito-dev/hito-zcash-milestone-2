fn main() {
    #[cfg(feature = "simulator")] 
    {
        println!("cargo:rerun-if-changed=src/src_c/");
        let mut build = cc::Build::new();
        
        // Add libcrypt0 source files
        build.file("src/src_c/crypt0.c")
             .file("src/src_c/crypt0_aes_ccm.c")
             .file("src/src_c/crypt0_bech32.c")
             .file("src/src_c/crypt0_bip32.c")
             .file("src/src_c/crypt0_bip39.c")
             .file("src/src_c/crypt0_bip39_english.c")
             .file("src/src_c/crypt0_crc.c")
             .file("src/src_c/crypt0_ed25519.c")
             .file("src/src_c/crypt0_hmac.c")
             .file("src/src_c/crypt0_hw_keys.c")
             .file("src/src_c/crypt0_key.c")
             .file("src/src_c/crypt0_log.c")
             .file("src/src_c/crypt0_pbkdf2.c")
             .file("src/src_c/crypt0_ripemd160.c")
             .file("src/src_c/crypt0_rlp.c")
             .file("src/src_c/crypt0_rng.c")
             .file("src/src_c/crypt0_secp256k1.c")
             .file("src/src_c/crypt0_sha.c")
             .file("lib/base58/base58.c")
             .file("lib/ripemd160/ripemd160_.c")
             .file("src/src_c/intc_impl.c");
             //.file("lib/secp256k1/src/secp256k1.c");
             //.file("src/src_c/SHA3IUF/sha3.c")
             //.file("src/src_c/crc16_ccitt/crc16_ccitt.c");

        // Add include directories
        build.include("include")
             .include("lib/secp256k1/src")
             .include("lib/secp256k1/include")
             .include("lib/ripemd160")
             .include("lib/SHA3IUF")
             .include("lib/base58")
             .include("lib/bech32")
             .include("lib/intc")
             .include("lib/crc16_ccitt");

        // Set compiler flags
        build
             .flag("-DCRYPT0_USE_OPENSSL");
             
        // Add OpenSSL include paths for macOS (common locations)
        #[cfg(target_os = "macos")]
        {
            // Try Homebrew OpenSSL first. Homebrew does not place keg-only
            // OpenSSL libraries on the default linker search path.
            let openssl_roots = [
                "/opt/homebrew/opt/openssl@3",
                "/opt/homebrew/opt/openssl",
                "/usr/local/opt/openssl@3",
                "/usr/local/opt/openssl",
                "/opt/homebrew",
                "/usr/local",
            ];

            for root in openssl_roots {
                let include_dir = std::path::Path::new(root).join("include");
                let openssl_include = include_dir.join("openssl");
                let lib_dir = std::path::Path::new(root).join("lib");

                if openssl_include.exists() && lib_dir.exists() {
                    build.include(&include_dir);
                    println!("cargo:rustc-link-search=native={}", lib_dir.display());
                    break;
                }
            }
        }

        build.compile("crypt0");

        println!("cargo:rustc-link-lib=static=crypt0");
        
        // Link OpenSSL for crypto functions on desktop
        #[cfg(target_os = "macos")]
        {
            println!("cargo:rustc-link-lib=dylib=crypto");
            println!("cargo:rustc-link-lib=dylib=ssl");
        }
        
        #[cfg(target_os = "linux")]
        {
            println!("cargo:rustc-link-lib=dylib=crypto");
            println!("cargo:rustc-link-lib=dylib=ssl");
        }
        
        #[cfg(target_os = "windows")]
        {
            println!("cargo:rustc-link-lib=dylib=libcrypto");
            println!("cargo:rustc-link-lib=dylib=libssl");
        }
    }
}
