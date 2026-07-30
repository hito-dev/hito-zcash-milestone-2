## How to run C tests with Cargo

Use these commands from the repository root:

```bash
# List available legacy C tests
cargo test -p libcrypt0-sys -- --list

# Run all legacy C tests
cargo test -p libcrypt0-sys

# Run a specific libcrypt0-sys test by name:
cargo test -p libcrypt0-sys <test-name>

# If you want to run tests in verbose mode, pass --features=c_test_verbose
cargo test -p libcrypt0-sys --features=c_test_verbose
```