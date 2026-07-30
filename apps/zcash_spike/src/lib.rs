#![cfg_attr(feature = "zephyr", no_std)]

//#[cfg(feature = "console")]
// mod console;
mod signing_flow;

#[macro_use]
extern crate hito_core;

const SEED_SIZE_BYTES: usize = 64;

use hito_core::drivers::{ UsbSerial, Time, Transport };
use hito_core::{ 
    c0m, c0m::{ Command, PendingCommand }, //Result, Error
};

use signing_flow::{sign_pczt_payload};

struct ZcashSpike<T: Transport> {
    seed      : Option<[u8; SEED_SIZE_BYTES]>,
    pending   : Option<PendingCommand>,
    transport : T,
}

#[derive(Debug, PartialEq, Eq)]
enum Error {
    SeedNotSet,
    InvalidSeedLength,
    C0m(c0m::Error),
    Zcash(crypt0x::zcash::Error),
}

impl From<c0m::Error> for Error {
    fn from(e: c0m::Error) -> Self {
        Error::C0m(e)
    }
}
impl From<crypt0x::zcash::Error> for Error {
    fn from(e: crypt0x::zcash::Error) -> Self {
        Error::Zcash(e)
    }
}

impl <T:Transport> ZcashSpike<T> {
    pub fn new(transport: T) -> Self {
        Self {
            seed: None,
            pending: None,
            transport,
        }
    }

    // main loop - poll for commands, handle them, and send responses
    pub fn run(&mut self) {
        self.transport.init();

        loop {

            match self.tick() {
                Ok(()) => {},
                Err(e) => {
                    error!("Error in main loop: {:?}", e);
                    self.transport.send(b"err\n");
                    self.transport.clear_payload();
                }
            }

            Time::sleep_ms(1);

        }
    }

    fn tick(&mut self) -> Result<(), Error> {

        if self.pending.is_none() {
            self.pending = c0m::poll(&mut self.transport)?;
        }

        self.handle_pending()?;

        Ok(())
    }

    fn handle_seed(&mut self, pending: &PendingCommand) -> Result<(), Error> {

        // TODO parse seed and store it securely
        debug!("Received seed command");
        pending.text_hex_to_binary_in_place(&mut self.transport)?;

        // copy data into self.seed

        let command = pending.command(&self.transport)?;

        let seed = command.param(0)?;

        if seed.len() != SEED_SIZE_BYTES {
            return Err(Error::InvalidSeedLength);
        }

        let mut stored = [0u8; SEED_SIZE_BYTES];
        stored.copy_from_slice(seed);

        self.seed = Some(stored);

        debug!("Seed:\n{}", hexdump!(&stored));

        self.transport.send(b"ok\n");

        Ok(())
    }

    fn handle_pczt(&mut self, pending: &PendingCommand) -> Result<(), Error> {
        debug!("Received pczt command");
        pending.text_hex_to_binary_in_place(&mut self.transport)?;

        let command = pending.command(&self.transport)?;
        let pczt = command.param(0)?;

        if let Some(seed) = self.seed {
            debug!("Signing PCZT payload of length {} with seed {:?}", pczt.len(), seed);
            let signed = sign_pczt_payload(pczt, &seed)?;

            debug!("Signed PCZT payload, sending response");

            self.transport.send("pczt ".as_bytes());
            self.transport.send_hex(&signed.0);
            self.transport.send("\n".as_bytes());
            Ok(())

        } else {
            return Err(Error::SeedNotSet);
        }

    }

    // handle a pending command and send response(s) over transport
    fn handle_pending(&mut self) -> Result<(), Error> {

        if let Some(pending) = self.pending.take() {
            debug!("Received command: {:?}", pending.command_name_str());
            match pending.command_name_str() {
                Some("ping") => {
                    debug!("Received ping command, sending pong response");
                    self.transport.send(b"pong\n");
                },
                Some("seed") => {
                    self.handle_seed(&pending)?;
                },
                Some("pczt") => {
                    self.handle_pczt(&pending)?;
                },
                _ => {
                    return Err(c0m::Error::UnknownCommand.into());
                },
            }
            pending.complete(&mut self.transport);
        }
        Ok(())
    }

} // end of impl ZcashSpike

hito_main!(|| {

    info!("\n\t# Waiting for a command over USB serial:
        seed <seed_hex> 
        seed␟\\x01\\x0x40<seed_bin>
        pczt <pczt_hex>
        pczt␟\\x01<u16_BE:pczt_len><pczt_bin>"
    );

    ZcashSpike::new(UsbSerial::take().unwrap()).run();

});

