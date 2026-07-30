#[cfg(feature = "simulator")]

extern crate std;

use std::{
    fs,
    path::PathBuf,
};

use alloc::string::String;
use alloc::format;
use anyhow::{anyhow, Context, Result};
use clap::{Parser, Subcommand};

use crate::signing_flow::{self, sign_pczt_payload};

#[derive(Debug, Parser)]
#[command(name = "zcash_spike")]
#[command(about = "Console Zcash PCZT offline signing demo")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Sign an unsigned PCZT file and write signed PCZT bytes.
    Sign {
        /// Input unsigned PCZT file.
        #[arg(short, long)]
        input: PathBuf,

        /// Output signed PCZT file.
        #[arg(short, long)]
        output: PathBuf,

        /// 64-byte seed as hex string.
        #[arg(long)]
        seed_hex: String,
    },

    /// Run built-in fixture demo.
    Demo {
        /// Demo fixture name.
        #[arg(value_enum)]
        fixture: DemoFixture,

        /// 64-byte seed as hex string. If omitted, zero seed is used.
        #[arg(long)]
        seed_hex: Option<String>,

        /// Optional output file for signed PCZT.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, clap::ValueEnum)]
enum DemoFixture {
    TransparentToOrchard,
    SaplingToOrchard,
    OrchardToOrchard,
}




pub fn run() {

    use hito_core::drivers::UsbSerial;
    
    UsbSerial::init();

    info!("\n\t# Waiting for a command over USB serial:
        seed.set <seed_hex> 
        seed.set␟\\x01\\x0x40<seed_bin>
        pczt.sign <pczt_hex>
        pczt.sign␟\\x01<u16_BE:pczt_len><pczt_hex>"
    );

    loop {
        if UsbSerial::has_line() {
            if let Some(line) = UsbSerial::get_line() {
                debug!("Received line: {}", line);
                // TODO parse line as command and execute
                // For now, just echo back the line
                let _ret = UsbSerial::send(line.as_bytes());
                debug!("Echoed back line: {}", line);
            }
        }

        debug!("Waiting for command...");
        hito_core::drivers::Time::sleep_ms(1000);
    }

    /*
    let cli = Cli::parse();

    match cli.command {
        Command::Sign {
            input,
            output,
            seed_hex,
        } => {
            let seed = parse_seed_hex(&seed_hex);

            if let Err(err) = &seed {
                error!("Error: invalid seed_hex: {err:?}");
                return;
            }

            let seed = seed.unwrap();
            let payload = fs::read(&input)
                .with_context(|| format!("failed to read input file: {}", input.display()));

            if let Err(err) = &payload {
                error!("failed to read input file: {err:?}");
                return;
            }

            let payload = payload.unwrap();
            let res = sign_pczt_payload(&payload, &seed);

            if let Err(err) = &res {
                error!("PCZT signing failed: {err:?}");
                backtrace!("PCZT signing failed backtrace:");
                return;
            }

            let (signed_bytes, report) = res.unwrap();

            if report.total_signatures() == 0 {
                warn!("Warning: signing succeeded, but signed PCZT contains no signatures");
                return;
            }

            if let Err(err) = fs::write(&output, signed_bytes)
                .with_context(|| format!("failed to write output file: {}", output.display())) {
                error!("failed to write output file: {err:?}");
                return;
            }

            print_report(&report);
            ok!("Signed PCZT written to {}", output.display());
        }

        Command::Demo {
            fixture,
            seed_hex,
            output,
        } => {
            let seed = match seed_hex {
                Some(seed_hex) => parse_seed_hex(&seed_hex)
                    .map_err(|err| anyhow!("invalid seed_hex: {err:?}"))
                    .unwrap(),
                None => [0u8; 64],
            };

            let payload = match fixture {
                DemoFixture::TransparentToOrchard => {
                    include_bytes!("../../../crates/crypt0x/zcash/pczt/test-data/transparent_to_orchard_unsigned.pczt").as_slice()
                }
                DemoFixture::SaplingToOrchard => {
                    include_bytes!("../../../crates/crypt0x/zcash/pczt/test-data/sapling_to_orchard_unsigned.pczt").as_slice()
                }
                DemoFixture::OrchardToOrchard => {
                    include_bytes!("../../../crates/crypt0x/zcash/pczt/test-data/orchard_to_orchard_unsigned.pczt").as_slice()
                }
            };

            let res = sign_pczt_payload(payload, &seed)
                .map_err(|err| anyhow!("PCZT signing failed: {err:?}"));

            if let Err(err) = &res {
                error!("PCZT signing failed: {err:?}");
                backtrace!("PCZT signing failed backtrace:");
                return;
            }

            let (signed_bytes, report) = res.unwrap();

            if report.total_signatures() == 0 {
                warn!("Warning: signing succeeded, but signed PCZT contains no signatures");
                return;
            }

            print_report(&report);

            if let Some(output) = output {
                if let Err(err) = fs::write(&output, signed_bytes)
                    .with_context(|| format!("failed to write output file: {}", output.display())) {
                    error!("failed to write output file: {err:?}");
                    return;
                }

                ok!("Signed PCZT written to {}", output.display());
            } else {
                ok!("Signed PCZT size: {} bytes", signed_bytes.len());
            }
        }
    }
*/
}

fn parse_seed_hex(seed_hex: &str) -> Result<[u8; 64]> {
    let bytes = libcrypt0_sys::hex::decode(seed_hex.trim());

    if let Err(err) = &bytes {
        return Err(anyhow!("failed to decode seed_hex: {err:?}"));
    }

    let bytes = bytes.unwrap();

    if bytes.len() != 64 {
        return Err(anyhow!(
            "seed_hex must decode to exactly 64 bytes, got {} bytes",
            bytes.len()
        ));
    }

    let mut seed = [0u8; 64];
    seed.copy_from_slice(&bytes);

    Ok(seed)
}

fn print_report(report: &signing_flow::SigningReport) {
    ok!("PCZT signing succeeded");
    ok!("Transparent signatures: {}", report.transparent_signatures);
    ok!("Sapling signatures: {}", report.sapling_signatures);
    ok!("Orchard signatures: {}", report.orchard_signatures);
    ok!("Total signatures: {}", report.total_signatures());
}
