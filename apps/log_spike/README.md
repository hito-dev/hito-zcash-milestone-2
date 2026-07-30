# An app to demonstrate on how to use hito_core and logging drivers in your app

## Usage

### Build and run on Zephyr

```bash
# build
west build -b <your-board-name> # e.g. west build -b nrf5340dk_nrf5340_cpuap

# build & flash
west flash --hex=build/zephyr/zephyr.hex

### Build and run on macOS or Linux

```bash
# build
cargo build

# run simulator
cargo run
```
