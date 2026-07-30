## How to run C tests with Cargo

Use these commands from the repository root:

```bash
# List available legacy C tests
cargo test -p crypt0x -- --list

# Run all legacy C tests
cargo test -p crypt0x

# Run a specific crypt0x test by name:
cargo test -p crypt0x <test-name>

# If you want to run tests in verbose mode, pass --features=c_test_verbose
cargo test -p crypt0x --features=c_test_verbose
```