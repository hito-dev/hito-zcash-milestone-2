# zcash_spike

`zcash_spike` is a Zcash PCZT offline-signing spike for Hito firmware. The same crate builds in two modes:

- `simulator` mode, enabled by default, builds a desktop console app.
- `zephyr` mode builds the embedded firmware library that is linked into the Zephyr app.

The console app is useful for local signing tests with PCZT fixture files. The embedded app runs the Zephyr/UI path on the target device.

## Prerequisites

- Rust and Cargo installed.
- For embedded builds, a working Nordic/Zephyr SDK installation and `west`.
- Run commands from the repository root unless a step says to change directory.

The bundled Zephyr environment helper is `crates/hito_core/build_env.zsh`. It currently points at Nordic NCS `v1.9.1` and sets the default board to `nrf5340dk_nrf5340_cpuapp`.

## Run On An Embedded Target

Prepare the Zephyr/Nordic environment:

```bash
source crates/hito_core/build_env.zsh
```

Build the firmware from the app directory:

```bash
cd apps/zcash_spike
west build -p auto
```

To build for an explicit board, pass `-b`:

```bash
west build -p auto -b nrf5340dk_nrf5340_cpuapp
```

Flash the built image:

```bash
west flash --hex=build/zephyr/zephyr.hex
```

On the embedded target, Cargo is invoked by Zephyr/CMake through `crates/hito_core/hito_core.cmake` with `--no-default-features --features zephyr,...`. That selects the embedded UI code path in `src/ui.rs` instead of the desktop console in `src/console.rs`.

## Run In Console Mode

Console mode is the default Cargo build for this crate:

```bash
cargo build -p zcash_spike
```

Print the top-level help:

```bash
cargo run -p zcash_spike -- --help
```

### Run A Built-In Demo

The demo command signs one of the built-in unsigned PCZT fixtures:

```bash
cargo run -p zcash_spike -- demo transparent-to-orchard
cargo run -p zcash_spike -- demo sapling-to-orchard
cargo run -p zcash_spike -- demo orchard-to-orchard
```

By default, demo mode uses a zero-filled 64-byte seed. To write the signed PCZT bytes to a file:

```bash
cargo run -p zcash_spike -- demo transparent-to-orchard \
  --output transparent_to_orchard_signed.pczt
```

To provide an explicit seed, pass a 64-byte seed as a 128-character hex string:

```bash
SEED_HEX=00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

cargo run -p zcash_spike -- demo transparent-to-orchard \
  --seed-hex "$SEED_HEX" \
  --output transparent_to_orchard_signed.pczt
```

### Sign A PCZT File

Use `sign` when you already have an unsigned PCZT file:

```bash
SEED_HEX=00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

cargo run -p zcash_spike -- sign \
  --input crates/crypt0x/zcash/pczt/test-data/transparent_to_orchard_unsigned.pczt \
  --output transparent_to_orchard_signed.pczt \
  --seed-hex "$SEED_HEX"
```

The command prints a signing report with transparent, Sapling, Orchard, and total signature counts. If signing succeeds but produces no signatures, the app reports a warning and does not write an output file.

## Useful CLI Reference

```bash
cargo run -p zcash_spike -- demo --help
cargo run -p zcash_spike -- sign --help
```

Console commands are only available with the `simulator` feature. Embedded builds disable default features and enable `zephyr`, so `clap`, `anyhow`, and filesystem-based console signing are not included in firmware.
