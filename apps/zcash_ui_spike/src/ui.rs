#![cfg_attr(
    debug_assertions,
    allow(
        dead_code,
        unused_imports,
        unused_variables,
        unused_mut,
        unreachable_code,
    )
)]

use alloc::string::ToString;
use crypt0x::zcash::{keys::{AccountFullViewingKeys, AccountId, BorrowedSeed, UnifiedFullViewingKey, derivation::{ZCASH_MAINNET_COIN_TYPE, ZCASH_TESTNET_COIN_TYPE}}, signer::Signer};
const DEFAULT_SEED: &'static str = "38b6a363e88b28138cc71f0145ab429c251baa8cd8fa6d80bcfb39c35076f1766e24dfc01ce0e22e8dfec185ad7a67ce748cd6551ad1b738619b8859808bbf88";

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum ZCashUISpikeError {
    SeedNotSet,
    PcztNotSet,
    InvalidSeedLength,
    InvalidAccountIndex,
    InvalidCoinType,
    C0m(c0m::Error),
    Zcash(crypt0x::zcash::Error),
}

impl From<c0m::Error> for ZCashUISpikeError {
    fn from(e: c0m::Error) -> Self {
        ZCashUISpikeError::C0m(e)
    }
}

impl From<crypt0x::zcash::Error> for ZCashUISpikeError {
    fn from(e: crypt0x::zcash::Error) -> Self {
        ZCashUISpikeError::Zcash(e)
    }
}

// impl core::fmt::Display for ZCashUISpikeError {
//     fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
//         match self {
//             ZCashUISpikeError::SeedNotSet => write!(f, "Seed Not Set"),
//             ZCashUISpikeError::InvalidSeedLength => write!(f, "Invalid Seed Length"),
//             ZCashUISpikeError::InvalidAccountIndex => write!(f, "Invalid Account Index"),
//             ZCashUISpikeError::InvalidCoinType => write!(f, "Invalid Coin Type"),
//             ZCashUISpikeError::PcztNotSet => write!(f, "PCZT Not Set"),
//             ZCashUISpikeError::C0m(e) => write!(f, "{}", e),
//             ZCashUISpikeError::Zcash(e) => write!(f, "{:?}", e),
//         }
//     }
// }

hito_slint::include_modules!();
use hito_core::{c0m::{self, PendingCommand}, drivers::{Time, Transport, UsbSerial}};

extern crate libcrypt0_sys;
extern crate hito_ui;

use crypt0x::zcash::{ZcashNetwork, classify::Pool, pczt::{self, Pczt}, signer::vault::VaultDummy};
use hito_core::{drivers::{Bluetooth, Display}, error, info, ok};
use hito_ui::{NavButtonKind, texts_mut};
use slint::SharedString;
use core::cell::RefCell;
use alloc::rc::Rc;

use alloc::{format, string::String, vec, vec::Vec};

use crate::{qr::qr::QR, summary::{self, PoolSet, TransactionSummary, TransactionSummaryError, format_pool_set}};

const SEED_SIZE_BYTES: usize = 64;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UIState {
    Start,
    Parsed,
    SeedSet,
    Signed,
    Pair,
    Error(ZCashUISpikeError),
}

struct Renderer;

impl Renderer {
    const SEED_COLS: usize = 4;
    const MAX_SYMBOLS_PER_LINE: usize = 24;

    pub fn render_signed() {
        hito_ui::clear();
        hito_ui::set_title("Scan Transaction".into());

        hito_ui::set_buttons(&["start"], &["Done"], NavButtonKind::None);
    }

    pub fn render_pair() {
        hito_ui::clear();
        hito_ui::set_title("Scan For Pairing".into());

        hito_ui::set_buttons(&["start"], &["Done"], NavButtonKind::None);
    }
    
    pub fn render_start() {
        QR::clear();
        hito_ui::set_homescreen();
    }

    pub fn render_error(error: &ZCashUISpikeError) {
        hito_ui::clear();
        hito_ui::set_title("Error".into());
        let y_start = 50.0;
        let x_start = 20.0;
        let small_font_size = 14.0;
        let big_font_size = 20.0;
        let error_string = format!("Error: {:?}", error);
        let mut line = String::new();
        let mut line_index = 0;

        for word in error_string.split_ascii_whitespace() {
            let required_len = if line.is_empty() {
                word.len()
            } else {
                line.len() + 1 + word.len()
            };

            if required_len > Self::MAX_SYMBOLS_PER_LINE && !line.is_empty() {
                texts_mut().push(hito_ui::FlatText {
                    x: 0.0,
                    y: y_start + line_index as f32 * big_font_size * 1.2,
                    width: 320.0,
                    height: big_font_size * 1.5,
                    size: big_font_size,
                    text: SharedString::from(line.as_str()),
                    centered: true,
                    monospace: false,
                    opacity: 1.0,
                });

                line_index += 1;
                line.clear();
            }

            if !line.is_empty() {
                line.push(' ');
            }

            line.push_str(word);
        }

        // Render the remaining text
        if !line.is_empty() {
            texts_mut().push(hito_ui::FlatText {
                x: 0.0,
                y: y_start + line_index as f32 * big_font_size * 1.2,
                width: 320.0,
                height: big_font_size * 1.5,
                size: big_font_size,
                text: SharedString::from(line.as_str()),
                centered: true,
                monospace: false,
                opacity: 1.0,
            });
        }

        hito_ui::set_nav_button(NavButtonKind::None);
        hito_ui::set_buttons(&["start"], &["Ok"], NavButtonKind::None);
        hito_ui::bind_texts();
    }

    fn set_specs_summary(summary: &TransactionSummary) {
        let is_self_transfer =
            summary.recipients.is_empty() && summary.self_transfer_amount_zat > 0;

        let (title, displayed_amount_zat) = if is_self_transfer {
            ("Zcash Self-Transfer", summary.self_transfer_amount_zat)
        } else {
            ("Zcash Transfer", summary.sent_amount_zat)
        };

        let recipient = match summary.recipients.as_slice() {
            [] if is_self_transfer => "Own Address".to_string(),
            [] => "No External Recipients".to_string(),
            [recipient] => Self::abbreviate_address(&recipient.address),
            recipients => format!("{} recipients", recipients.len()),
        };

        let amount = Self::format_zec(displayed_amount_zat);
        let fee = Self::format_zec(summary.fee_zat);

        hito_ui::specs::set_summary(
            title,
            amount.as_str(),
            Self::network_name(summary.network),
            vec![
                hito_ui::specs::Spec {
                    name: "To".into(),
                    value: recipient.into(),
                    monospace: true,
                },
                hito_ui::specs::Spec {
                    name: "Fee".into(),
                    value: fee.into(),
                    monospace: true,
                },
            ],
        );
    }

    fn set_specs_details(summary: &TransactionSummary) {
        let mut specs = Vec::new();

        if !summary.source_pools.is_empty() {
            specs.push(hito_ui::specs::Spec {
                name: "From Pools".into(),
                value: format_pool_set(&summary.source_pools).into(),
                monospace: false,
            });
        }

        let multiple_recipients = summary.recipients.len() > 1;

        for (index, recipient) in summary.recipients.iter().enumerate() {
            let suffix = if multiple_recipients {
                format!(" {}", index + 1)
            } else {
                String::new()
            };

            specs.push(hito_ui::specs::Spec {
                name: format!("To{suffix}").into(),
                value: Self::format_address(&recipient.address).into(),
                monospace: true,
            });

            specs.push(hito_ui::specs::Spec {
                name: format!("Value{suffix}").into(),
                value: Self::format_zec(recipient.amount_zat).into(),
                monospace: false,
            });

            specs.push(hito_ui::specs::Spec {
                name: format!("Destination Pool{suffix}").into(),
                value: Self::pool_name(recipient.pool).into(),
                monospace: false,
            });
        }

        if multiple_recipients {
            specs.push(hito_ui::specs::Spec {
                name: "Sent Amount".into(),
                value: Self::format_zec(summary.sent_amount_zat).into(),
                monospace: false,
            });
        }

        if !summary.destination_pools.is_empty() {
            specs.push(hito_ui::specs::Spec {
                name: "Destination Pools".into(),
                value: format_pool_set(&summary.destination_pools).into(),
                monospace: false,
            });
        }

        specs.push(hito_ui::specs::Spec {
            name: "Fee".into(),
            value: Self::format_zec(summary.fee_zat).into(),
            monospace: false,
        });

        specs.push(hito_ui::specs::Spec {
            name: "Total Debit".into(),
            value: Self::format_zec(summary.total_debit_zat).into(),
            monospace: false,
        });

        // change_amount_zat currently includes external-scope self-transfers.
        let internal_change_amount_zat = summary
            .change_amount_zat
            .saturating_sub(summary.self_transfer_amount_zat);

        if internal_change_amount_zat > 0 {
            specs.push(hito_ui::specs::Spec {
                name: "Change".into(),
                value: Self::format_zec(internal_change_amount_zat).into(),
                monospace: false,
            });

            if !summary.change_pools.is_empty() {
                specs.push(hito_ui::specs::Spec {
                    name: "Change Pools".into(),
                    value: format_pool_set(&summary.change_pools).into(),
                    monospace: false,
                });
            }
        }

        if summary.self_transfer_amount_zat > 0 {
            specs.push(hito_ui::specs::Spec {
                name: "Self-Transfer".into(),
                value: Self::format_zec(summary.self_transfer_amount_zat).into(),
                monospace: false,
            });

            if !summary.self_transfer_pools.is_empty() {
                specs.push(hito_ui::specs::Spec {
                    name: "Self-Transfer Pools".into(),
                    value: format_pool_set(&summary.self_transfer_pools).into(),
                    monospace: false,
                });
            }
        }

        if summary.expiry_height != 0 {
            specs.push(hito_ui::specs::Spec {
                name: "Expiry Height".into(),
                value: summary.expiry_height.to_string().into(),
                monospace: false,
            });
        }

        hito_ui::specs::set_details(specs);
    }

    fn network_name(network: ZcashNetwork) -> &'static str {
        match network {
            ZcashNetwork::Mainnet => "Zcash Mainnet",
            ZcashNetwork::Testnet => "Zcash Testnet",
        }
    }

    fn pool_name(pool: Pool) -> &'static str {
        match pool {
            Pool::Transparent => "Transparent",
            Pool::Sapling => "Sapling",
            Pool::Orchard => "Orchard",
        }
    }

    fn format_zec(amount_zat: u64) -> String {
        const ZAT_PER_ZEC: u64 = 100_000_000;

        format!(
            "{}.{:08} ZEC",
            amount_zat / ZAT_PER_ZEC,
            amount_zat % ZAT_PER_ZEC,
        )
    }

    fn abbreviate_address(address: &str) -> String {
        const PREFIX_LEN: usize = 12;
        const SUFFIX_LEN: usize = 8;

        let length = address.chars().count();

        if length <= PREFIX_LEN + SUFFIX_LEN + 2 {
            return address.to_string();
        }

        let prefix: String = address.chars().take(PREFIX_LEN).collect();
        let suffix: String = address
            .chars()
            .skip(length - SUFFIX_LEN)
            .collect();

        format!("{prefix}...{suffix}")
    }

    fn format_address(address: &str) -> String {
        const GROUP_SIZE: usize = 5;
        const GROUPS_PER_LINE: usize = 5;

        let mut result = String::new();

        for (index, character) in address.chars().enumerate() {
            if index > 0 && index % GROUP_SIZE == 0 {
                let group_index = index / GROUP_SIZE;

                if group_index % GROUPS_PER_LINE == 0 {
                    result.push('\n');
                    result.push_str("  ");
                } else {
                    result.push(' ');
                }
            }

            result.push(character);
        }

        result
    }

    pub fn render_parsed(summary: &TransactionSummary) {

        hito_ui::specs::clear();

        Self::set_specs_summary(summary);
        Self::set_specs_details(summary);

        hito_ui::specs::show_summary();
    }

    pub fn render_seed_set(seed: &[u8; SEED_SIZE_BYTES]) {
        hito_ui::clear();
        hito_ui::set_title("Seed".into());
        hito_ui::set_headline("Set Successfully!".into());

        hito_ui::set_buttons(&["start"], &["Done"], NavButtonKind::None);
        // hito_ui::clear();
        // hito_ui::set_title("Seed".into());
        // let y_start = 50.0;
        // let x_start = 20.0;
        // let small_font_size = 14.0;
        // let big_font_size = 20.0;
        // let top_end_y = y_start;
        // let chunk_width = 77.5;
        // let chunk_height = small_font_size * 1.1;
        // let chunk_x_start = 5.0;
        // for (i, chunk) in seed.chunks_exact(4).enumerate() {
        //     let row = i / Self::SEED_COLS;
        //     let col = i % Self::SEED_COLS;

        //     let label = "xxxxxxxx";

        //     texts_mut().push(hito_ui::FlatText {
        //         x: chunk_x_start + chunk_width * col as f32,
        //         y: top_end_y + 2.0 * big_font_size + (5.0 + chunk_height) * row as f32,
        //         width: chunk_width,
        //         height: chunk_height,
        //         text: SharedString::from(label),
        //         centered: true,
        //         size: small_font_size,
        //         opacity: 1.0,
        //         monospace: false,
        //     });
        // }

        // hito_ui::set_nav_button(NavButtonKind::None);
        // hito_ui::set_buttons(&["start"], &["Ok"], NavButtonKind::None);
        // hito_ui::bind_texts();
    }
}

struct ZcashUISpike<T: Transport> {
    seed      : Rc<RefCell<Option<[u8; SEED_SIZE_BYTES]>>>,
    summary   : Rc<RefCell<Option<TransactionSummary>>>,
    pending   : Rc<RefCell<Option<PendingCommand>>>,
    transport : Rc<RefCell<T>>,
    pending_pczt_bytes: Rc<RefCell<Option<Vec<u8>>>>,
    ui_state  : Rc<RefCell<UIState>>,
}

impl From<TransactionSummaryError> for ZCashUISpikeError {
    fn from(e: TransactionSummaryError) -> Self {
        ZCashUISpikeError::Zcash(e.into())
    }
}

impl <T:Transport> ZcashUISpike<T> {
    pub fn new(transport: T) -> Self {
        let seed = libcrypt0_sys::hex::decode(DEFAULT_SEED).expect("Default seed is valid hex");
        let mut seed_array = [0u8; SEED_SIZE_BYTES];
        seed_array.copy_from_slice(&seed);
        Self {
            seed: Rc::new(RefCell::new(Some(seed_array))),
            summary: Rc::new(RefCell::new(None)),
            pending: Rc::new(RefCell::new(None)),
            transport: Rc::new(RefCell::new(transport)),
            pending_pczt_bytes: Rc::new(RefCell::new(None)),
            ui_state: Rc::new(RefCell::new(UIState::Start)),
        }
    }

    fn render_ui(&self, state: &UIState) {
        *self.ui_state.borrow_mut() = *state;
        match *state {
            UIState::Start => Renderer::render_start(),
            UIState::Parsed => Renderer::render_parsed(self.summary.borrow().as_ref().unwrap()),
            UIState::SeedSet => Renderer::render_seed_set(self.seed.borrow().as_ref().unwrap()),
            UIState::Signed => Renderer::render_signed(),
            UIState::Pair => Renderer::render_pair(),
            UIState::Error(e) => Renderer::render_error(&e),
        }
    }

    pub fn on_tick(&self) {
        let current_state = *self.ui_state.borrow();

        if let Err(e) = self.tick() {
            if current_state == UIState::Start {
                let mut transport = self.transport.borrow_mut();
                transport.send(b"err\n");
                transport.clear_payload();
            }

            error!("Error in main loop: {:?}", e);
            self.render_ui(&UIState::Error(e));
        }
    }
    

    fn tick(&self) -> Result<(), ZCashUISpikeError> {
        let current_state = *self.ui_state.borrow();
        match current_state {
            UIState::Start => {
                {
                    let mut pending_mut = self.pending.borrow_mut();
                    if pending_mut.is_none() {
                        let mut transport_mut = self.transport.borrow_mut();
                        *pending_mut = c0m::poll(&mut *transport_mut)?;
                    }
                }
                
                self.handle_pending()?;
            }
            UIState::Parsed => {
                
            }
            UIState::Signed | UIState::Pair => {
                QR::check_for_updates();
            }
            UIState::Error(_) => {

            }
            UIState::SeedSet => {
            }
        }

        Ok(())
    }

    fn handle_seed(&self, pending: &PendingCommand) -> Result<(), ZCashUISpikeError> {

        // TODO parse seed and store it securely
        let mut transport_mut = self.transport.borrow_mut();
        debug!("Received seed command");
        pending.text_hex_to_binary_in_place(&mut *transport_mut)?;

        // copy data into self.seed

        let command = pending.command(&mut *transport_mut)?;

        let seed = command.param(0)?;

        if seed.len() != SEED_SIZE_BYTES {
            return Err(ZCashUISpikeError::InvalidSeedLength);
        }

        let mut stored = [0u8; SEED_SIZE_BYTES];
        stored.copy_from_slice(seed);

        *self.seed.borrow_mut() = Some(stored);

        self.render_ui(&UIState::SeedSet);

        debug!("Seed:\n{}", hexdump!(&stored));

        transport_mut.send(b"ok\n");

        Ok(())
    }

    fn handle_pczt(&self, pending: &PendingCommand) -> Result<(), ZCashUISpikeError> {
        debug!("Received pczt command");

        let seed = self
            .seed
            .borrow()
            .as_ref()
            .copied()
            .ok_or(ZCashUISpikeError::SeedNotSet)?;

        let summary = {
            let mut transport = self.transport.borrow_mut();

            pending.text_hex_to_binary_in_place(&mut *transport)?;

            let command = pending.command(&mut *transport)?;
            let pczt_bytes = command.param(0)?;

            debug!("Parsing PCZT payload of length {}", pczt_bytes.len());
            *self.pending_pczt_bytes.borrow_mut() = Some(pczt_bytes.to_vec());

            let pczt = Pczt::parse_and_validate(pczt_bytes, &seed)?;
            TransactionSummary::from_pczt(&pczt, &seed)?
        };
        *self.summary.borrow_mut() = Some(summary);
        let mut transport_mut = self.transport.borrow_mut();
        transport_mut.send(b"ok\n");
        self.render_ui(&UIState::Parsed);

        Ok(())
    }

    fn handle_pair(&self, pending: &PendingCommand) -> Result<(), ZCashUISpikeError> {
        debug!("Received pair command");

        let seed = self
            .seed
            .borrow()
            .as_ref()
            .copied()
            .ok_or(ZCashUISpikeError::SeedNotSet)?;
        
        let mut transport_mut = self.transport.borrow_mut();
        let command = pending.command(&mut *transport_mut)?;
        for i in 0..command.param_count() {
            debug!("Param {}: {:?}", i, command.param(i)?);
        }
        let coin_type = core::str::from_utf8(command.param(0)?)
            .map_err(|_| ZCashUISpikeError::InvalidCoinType)?
            .parse::<u32>()
            .map_err(|_| ZCashUISpikeError::InvalidCoinType)?;

        let account_index = core::str::from_utf8(command.param(1)?)
            .map_err(|_| ZCashUISpikeError::InvalidAccountIndex)?
            .parse::<u32>()
            .map_err(|_| ZCashUISpikeError::InvalidAccountIndex)?;

        info!("Received pair command with account_index: {:?}, coin_type: {:?}", account_index, coin_type);

        let source = BorrowedSeed::new(&seed)?;
        let account = AccountId::try_from(account_index.clone())?;

        let viewing_keys =
            AccountFullViewingKeys::derive(&source, coin_type, account)?;

        let ufvk =
            UnifiedFullViewingKey::from_account(&viewing_keys)?;
            

        let encoded = match coin_type {
            ZCASH_MAINNET_COIN_TYPE => ufvk.encode(ZcashNetwork::Mainnet),
            ZCASH_TESTNET_COIN_TYPE => ufvk.encode(ZcashNetwork::Testnet),
            _ => return Err(ZCashUISpikeError::InvalidCoinType),
        };

        let seed_fingerprint = VaultDummy::new(seed).get_seed_fingerprint();

        QR::create_from_str(&format!("{}|{}|{}", encoded, libcrypt0_sys::hex::encode(&seed_fingerprint), account_index), None);
        transport_mut.send(b"ok\n");
        self.render_ui(&UIState::Pair);
        // self.complete_pending_command();


        Ok(())
    }

    fn reject_pending_pczt(&self) {
        self.complete_pending_command();
        *self.summary.borrow_mut() = None;
    }

    fn complete_pending_command(&self) {
        if let Some(pending) = self.pending.borrow_mut().take() {
            pending.complete(&mut *self.transport.borrow_mut());
        }
    }

    fn sign_pending_pczt(&self) -> Result<(), ZCashUISpikeError> {
        let seed = self
            .seed
            .borrow()
            .as_ref()
            .copied()
            .ok_or(ZCashUISpikeError::SeedNotSet)?;

        {
            let pczt_bytes = self
                .pending_pczt_bytes
                .borrow_mut()
                .take()
                .ok_or(ZCashUISpikeError::PcztNotSet)?;

            let mut pczt = Pczt::parse_and_validate(&pczt_bytes, &seed)?;

            // Sign the PCZT here.
            pczt.sign(&seed)?;

            info!("Signed PCZT payload, sending response");

            let signed_pczt = pczt.serialize();
            QR::create_from_str(&libcrypt0_sys::hex::encode(&signed_pczt), None);
        }
        self.render_ui(&UIState::Signed);
        self.complete_pending_command();


        Ok(())
    }

    // handle a pending command and send response(s) over transport
    fn handle_pending(&self) -> Result<(), ZCashUISpikeError> {
        let Some(pending) = self.pending.borrow_mut().take() else {
            return Ok(());
        };

        match pending.command_name_str() {
            Some("ping") => {
                debug!("Received ping command, sending pong response");
                self.transport.borrow_mut().send(b"pong\n");
            }

            Some("seed") => {
                self.handle_seed(&pending)?;
                self.transport.borrow_mut().send(b"ok\n");
            }

            Some("pair") => {
                self.handle_pair(&pending)?;
            }

            Some("pczt") => {
                self.handle_pczt(&pending)?;
                // true
            }

            Some(cmd) => {
                trace!("Unknown command: {}", cmd);
                return Err(c0m::Error::UnknownCommand.into());
            },
            None => {
                trace!("Unknown command: <empty>");
                return Err(c0m::Error::UnknownCommand.into());
            }
        };

        pending.complete(&mut *self.transport.borrow_mut());

        Ok(())
    }

} // end of impl ZcashUISpike

// use serde_json::{json, Map, Value};

pub fn run() {
    let transport = Bluetooth::take().unwrap();

    let zcash_ui_spike = Rc::new(ZcashUISpike::new(transport));

    let ui_handler = Rc::clone(&zcash_ui_spike);
    let tick_handler = Rc::clone(&zcash_ui_spike);
    
    hito_ui::run_gui(move|event| {
        info!("Received at zcash_ui_spike event: {}", event);
        match event {
            "init" | "close" | "start" => {
                ui_handler.reject_pending_pczt();
                ui_handler.transport.borrow_mut().init();
                ui_handler.render_ui(&UIState::Start);
                return true;
            }
            "back" => {
                if let Some(summary) = ui_handler.summary.borrow().as_ref() {
                    ui_handler.render_ui(&UIState::Parsed);
                } else {
                    ui_handler.render_ui(&UIState::Start);
                }
                return true;
            }
            "approve" => {
                if let Err(e) = ui_handler.sign_pending_pczt() {
                    error!("Failed to sign pending PCZT: {:?}", e);
                }
                return true;
            }
            _ => info!("Unknown button clicked: {}", event),
        }
        true
    }, 
    move|| {
        tick_handler.on_tick();
    },
    move || {
        QR::draw_if_needed();
    });
}
