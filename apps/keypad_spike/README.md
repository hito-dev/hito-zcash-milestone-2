A sample project on how to use hito_slint and hito_core to build 
cross-platform app with Rust embedded and Slint - zephyr and mac os - linux support needed

# Usage

## Build and run on Zephyr

```bash
# build
west build

# build & flash
west build -b <your-board-name> # e.g. west build -b nrf5340dk_nrf5340_cpuap

## Build and run on macOS or Linux

```bash
# build
cargo build

# run simulator
cargo run
```


