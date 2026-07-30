use hito_core::drivers::Time;
use qrcodegen_no_heap::QrCode;
use qrcodegen_no_heap::QrCodeEcc;
use qrcodegen_no_heap::Version;
extern crate alloc;
use alloc::vec;

use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use alloc::format;

use core::cell::UnsafeCell;

const QR_VERSION_NUM: u8 = 13;
const QR_VERSION: Version = Version::new(QR_VERSION_NUM);
const QR_MAX_WIDTH: u8 = 170; // Maximum width in pixels for the QR code on the display
const QR_MODULES_MAX: usize = QR_WIDTH * QR_WIDTH;
const QR_BITMAP_LEN: usize = QR_MODULES_MAX.div_ceil(8);

use hito_core::drivers::Display;

const BYTE_CAPACITY_L: [usize; 40] = [
    /* v1 */ 17,
    /* v2 */ 32,
    /* v3 */ 53,
    /* v4 */ 78,
    /* v5 */ 106,
    /* v6 */ 134,
    /* v7 */ 154,
    /* v8 */ 192,
    /* v9 */ 230,
    /* v10 */ 271,
    /* v11 */ 321,
    /* v12 */ 367,
    /* v13 */ 425,
    /* v14 */ 458,
    /* v15 */ 520,
    /* v16 */ 586,
    /* v17 */ 644,
    /* v18 */ 718,
    /* v19 */ 792,
    /* v20 */ 858,
    /* v21 */ 929,
    /* v22 */ 1003,
    /* v23 */ 1091,
    /* v24 */ 1171,
    /* v25 */ 1273,
    /* v26 */ 1367,
    /* v27 */ 1465,
    /* v28 */ 1528,
    /* v29 */ 1628,
    /* v30 */ 1732,
    /* v31 */ 1840,
    /* v32 */ 1952,
    /* v33 */ 2068,
    /* v34 */ 2188,
    /* v35 */ 2303,
    /* v36 */ 2431,
    /* v37 */ 2563,
    /* v38 */ 2699,
    /* v39 */ 2809,
    /* v40 */ 2953,
];

const QR_WIDTH: usize = QR_VERSION_NUM as usize * 4 + 17; // Size of the QR code in modules (e.g., version 1 is 21x21, version 25 is 117x117)
const MAX_QR_UTF8_CAPACITY: usize = BYTE_CAPACITY_L[QR_VERSION_NUM as usize - 1];

struct SingleThreaded<T>(UnsafeCell<T>);
unsafe impl<T> Sync for SingleThreaded<T> {}

struct QrState {
    bitmap: [u8; QR_BITMAP_LEN],
    coords: Option<(u16, u16)>,
    drawn: bool,
    qr_type: QrType,
}

impl QrState {
    const fn new() -> Self {
        Self {
            bitmap: [0u8; QR_BITMAP_LEN],
            coords: None,
            drawn: false,
            qr_type: QrType::Empty,
        }
    }

    fn has_data(&self) -> bool {
        match self.qr_type {
            QrType::Empty => false,
            QrType::Static => true,
            QrType::Animated { ref parts, .. } => !parts.is_empty(),
        }
    }

    fn clear(&mut self) {
        self.bitmap.fill(0);
        self.coords = None;
        self.drawn = false;
        self.qr_type = QrType::Empty;
    }
}

static QR_STATE: SingleThreaded<QrState> = SingleThreaded(UnsafeCell::new(QrState::new()));

impl<T> SingleThreaded<T> {
    fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        unsafe { f(&mut *self.0.get()) }
    }

    fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        unsafe { f(&*self.0.get()) }
    }
}

struct QREncoder;

impl QREncoder {
    const QR_ECC_LEVEL: QrCodeEcc = QrCodeEcc::Low; // Adjust error correction level as needed

    pub fn encode_to_bitmap(data: &str) {
        let version = QR_VERSION;
        let mut dataandtemp = vec![0u8; version.buffer_len()];
        let mut out_buffer = vec![0u8; version.buffer_len()];

        let qr = QrCode::encode_text(
            data,
            &mut dataandtemp,
            out_buffer.as_mut_slice(),
            Self::QR_ECC_LEVEL,
            version,
            version,
            None,
            true,
        );

        let qr = match qr {
            Ok(qr) => qr,
            Err(e) => {
                error!("Failed to create QR code from {}: {}", data, e);
                QR_STATE.with_mut(|state| {
                    state.clear();
                });
                return;
            }
        };

        QR_STATE.with_mut(|state| {
            let bitmap = &mut state.bitmap;
            bitmap.fill(0);

            let size = qr.size() as usize;
            for y in 0..size {
                for x in 0..size {
                    let index = y * QR_WIDTH + x;
                    Self::set_bit(bitmap, index, qr.get_module(x as i32, y as i32));
                }
            }
        });
    }

    pub fn get_module(x: u8, y: u8) -> bool {
        QR_STATE.with(|state| {
            if !state.has_data() {
                return false;
            }
            let bitmap = &state.bitmap;
            let index = y as usize * QR_WIDTH + x as usize;
            Self::get_bit(bitmap, index)
        })
    }

    fn set_bit(bitmap: &mut [u8], index: usize, value: bool) {
        let byte = index / 8;
        let bit = index % 8;
        if value {
            bitmap[byte] |= 1 << bit;
        } else {
            bitmap[byte] &= !(1 << bit);
        }
    }

    fn get_bit(bitmap: &[u8], index: usize) -> bool {
        let byte = index / 8;
        let bit = index % 8;
        (bitmap[byte] & (1 << bit)) != 0
    }
}

#[derive(Clone, PartialEq, Debug)]
enum QrType {
    Empty,
    Static,
    Animated {
        parts: Vec<String>,
        current_index: usize,
        last_updated_ms: Option<u64>,
    },
}

pub struct QR;
impl QR {
    fn size() -> u8 {
        if Self::has_data() {
            QR_WIDTH as u8
        } else {
            0
        }
    }

    fn calculate_centered_coords() -> (u16, u16) {
        let y_offset  = 40;
        let x = (Display::WIDTH - Self::image_width()) / 2;
        let y = (Display::HEIGHT - y_offset / 4 - Self::image_width()) / 2;
        (x, y)
    }

    fn image_width() -> u16 {
        if Self::has_data() {
            let qr_density = Self::density() as usize;
            (Self::size() as usize * qr_density) as u16
        } else {
            0
        }
    }

    fn density() -> u8 {
        if Self::has_data() {
            QR_MAX_WIDTH / Self::size() as u8
        } else {
            0
        }
    }

    pub fn clear() {
        debug!("Clearing QR code");
        let (x, y) = Self::get_coords().unwrap_or_else(Self::calculate_centered_coords);
        Display::fill_rect(x, y, Self::image_width(), Self::image_width(), 0xFFFF);
        QR_STATE.with_mut(|state| {
            state.clear();
        });
    }

    fn get_module(x: u8, y: u8) -> bool {
        QREncoder::get_module(x, y)
    }

    fn match_len_to_type(len: usize) -> QrType {
        if len == 0 {
            QrType::Empty
        } else if len <= MAX_QR_UTF8_CAPACITY {
            QrType::Static
        } else {
            let parts = "dummy".to_string(); // placeholder, actual splitting will be done in create_from_str
            QrType::Animated {
                parts: vec![parts],
                current_index: 0,
                last_updated_ms: None,
            }
        }
    }

    pub fn create_from_array(data: &Vec<String>, coords: Option<(u16, u16)>) {
        AnimatedQR::create_from_array(data, coords);
    }

    pub fn create_from_str(data: &str, coords: Option<(u16, u16)>) {
        let qr_type = Self::match_len_to_type(data.len());
        let force_recreate = match qr_type {
            QrType::Empty => true, // always recreate if clearing
            QrType::Static => !matches!(Self::get_type(), QrType::Static),
            QrType::Animated { .. } => !matches!(Self::get_type(), QrType::Animated { .. }),
         };
        if Self::has_data() && !force_recreate {
            debug!("QR code already has data, skipping creation");
            return;
        }
        match qr_type {
            QrType::Empty => {
                debug!("Clearing QR code");
                Self::clear();
            },
            QrType::Static => {
                debug!("Creating static QR code for data length {}", data.len());
                StaticQR::create_from_str(data, coords);
            },
            QrType::Animated { .. } => {
                debug!("Creating animated QR code for data length {}", data.len());
                AnimatedQR::create_from_str(data, coords);
            },
        }
    }

    fn get_type() -> QrType {
        QR_STATE.with(|state| state.qr_type.clone())
    }

    fn has_data() -> bool {
        match Self::get_type() {
            QrType::Empty => false,
            QrType::Static => true,
            QrType::Animated { ref parts, .. } => !parts.is_empty(),
        }
    }

    pub fn check_for_updates() {
        if !Self::has_data() {
            return;
        }
        match Self::get_type() {
            QrType::Animated { .. } => {
                let now = Time::now_ms();
                let should_update = QR_STATE.with(|state| {
                    if let QrType::Animated { last_updated_ms, .. } = state.qr_type {
                        match last_updated_ms {
                            Some(last) => now.saturating_sub(last) >= AnimatedQR::TIME_PER_FRAME_MS,
                            None => true,
                        }
                    } else {
                        false
                    }
                });
                if should_update {
                    AnimatedQR::update();
                    QR_STATE.with_mut(|state| {
                        if let QrType::Animated { ref mut last_updated_ms, .. } = state.qr_type {
                            *last_updated_ms = Some(now);
                        }
                    });
                }
                QR::draw_if_needed();
            },
            _ => { /* Static QR codes don't need updating */ }
        }
    }

    pub fn get_coords() -> Option<(u16, u16)> {
        if Self::has_data() {
            QR_STATE.with(|state| state.coords)
        } else {
            None
        }
    }

    fn draw() {
        let (x_start, y_start) = Self::get_coords().unwrap_or_else(Self::calculate_centered_coords);
        debug!("Drawing QR at ({}, {})", x_start, y_start);

        let image_width = Self::image_width();
        let qr_density = Self::density() as usize;

        let mut line_buffer = vec![0u16; image_width as usize];
        const WHITE: u16 = 0xFFFF; // RGB565 white
        const BLACK: u16 = 0x0000; // RGB565 black

        for y in 0..Self::size() {
            // k = y (row of module)
            for x in 0..Self::size() {
                // i = x (module in one row)
                let is_black = Self::get_module(x, y);
                let col = if is_black { BLACK } else { WHITE };
                let dst = x as usize * qr_density as usize;
                for j in 0..qr_density as usize {
                    line_buffer[dst + j] = col;
                }
            }

            //debug!("Drawing QR line {} with image width {}", y, image_width);
            for y_times in 0..qr_density {
                Display::draw_line_buffer(
                    x_start,
                    y_start + y as u16 * qr_density as u16 + y_times as u16,
                    &line_buffer[0..image_width as usize],
                );
            }
        }
        QR_STATE.with_mut(|state| {
            state.drawn = true;
        });
    }

    pub fn draw_if_needed() {
        if !Self::has_data() {
            return;
        }
        if QR_STATE.with(|state| state.drawn) {
            return;
        }
        Self::draw();
    }
}

fn split_payload(payload: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut buf = String::new();
    let mut n = 0;
    let mut current_part: u32 = 0;
    for ch in payload.chars() {
        if buf.is_empty() {
            let index_str = match current_part {
                0..=9 => format!("0{}", current_part),
                _ => current_part.to_string(),
            };
            buf = format!("{}:", index_str);
            n += 3; // account for the part number and colon
        }
        buf.push(ch);
        n += ch.len_utf8();
        if n >= MAX_QR_UTF8_CAPACITY {
            // buf = format!("{}:", current_part) + &buf;
            out.push(buf);
            buf = String::new();
            n = 0;
            current_part += 1;
        }
    }
    if !buf.is_empty() {
        //buf = format!("{}:", current_part) + &buf;
        out.push(buf);
    }
    out
}


struct StaticQR;
impl StaticQR {
    pub fn create_from_str(data: &str, coords: Option<(u16, u16)>) {
        QR_STATE.with_mut(|state| {
            state.coords = coords;
            state.qr_type = QrType::Static;
            state.drawn = false;
        });
        QREncoder::encode_to_bitmap(data);
    }
}

struct AnimatedQR;
impl AnimatedQR {
    pub const TIME_PER_FRAME_MS: u64 = 1250;

    pub fn create_from_array(data: &Vec<String>, coords: Option<(u16, u16)>) {
        QR_STATE.with_mut(|state| {
            state.coords = coords;
            state.qr_type = if data.is_empty() {
                QrType::Empty
            } else {
                QrType::Animated {
                    parts: data.clone(),
                    current_index: 0,
                    last_updated_ms: None,
                }
            };
            state.drawn = false;
        });
        Self::encode_current_frame();
    }

    pub fn create_from_str(data: &str, coords: Option<(u16, u16)>) {
        let parts = split_payload(data);
        QR_STATE.with_mut(|state| {
            state.coords = coords;
            state.qr_type = QrType::Animated {
                parts,
                current_index: 0,
                last_updated_ms: None,
            };
            state.drawn = false;
        });
        Self::encode_current_frame();
    }

    pub fn update() {
        QR_STATE.with_mut(|state| {
            if let QrType::Animated { ref parts, ref mut current_index, .. } = state.qr_type {
                *current_index = (*current_index + 1) % parts.len();
                state.drawn = false;
            } else {
                return;
            }
        });
        Self::encode_current_frame();
    }

    fn encode_current_frame() {
        let state = QR_STATE.with(|state| state.qr_type.clone());
        if let QrType::Animated { ref parts, current_index, .. } = state {
            QREncoder::encode_to_bitmap(&parts[current_index]);
        }
    }
}


#[cfg(test)]
mod qr_tests {
    use super::*;
    #[test]
    fn test_qr_creation() {
        extern crate std;
        use std::{println, print};
        QR::create_from_str("Hello, world!", None);
        assert!(QR::has_data());
        assert_eq!(QR::size(), QR_WIDTH as u8);
        match QR::get_type() {
            QrType::Static => {},
            _ => panic!("Expected static QR code"),
        }
        println!("");
        for y in 0..QR::size() {
            for x in 0..QR::size() {
                let module = QR::get_module(x, y);
                if module {
                    print!("█");
                } else {
                    print!("  ");
                }
            }
            println!();
        }
    }

    #[test]
    fn test_coords() {
        QR::create_from_str("Test QR code with coords", Some((10, 20)));
        assert_eq!(QR::get_coords(), Some((10, 20)));
    }

    #[test]
    fn test_long_qr_should_be_animated() {
        let long_data = "A".repeat(2000); // 2000 characters, which exceeds the capacity of version 13 with low ECC
        QR::create_from_str(&long_data, None);
        assert!(QR::has_data());
        assert_eq!(QR::size(), QR_WIDTH as u8);
        match QR::get_type() {
            QrType::Animated { ref parts, .. } => {
                assert!(!parts.is_empty());
                assert_eq!(parts[0], "00:".to_string() + &"A".repeat(MAX_QR_UTF8_CAPACITY - 3));
            },
            _ => panic!("Expected animated QR code"),
        }
    }
    
    #[test]
    fn test_qr_from_array_of_string() {
        let data = vec!["123".to_string(), "456".to_string(), "789".to_string()];
        QR::create_from_array(&data, None);
        assert!(QR::has_data());
        assert_eq!(QR::size(), QR_WIDTH as u8);
        match QR::get_type() {
            QrType::Animated { ref parts, .. } => {
                assert_eq!(parts.len(), 3);
                assert_eq!(parts[0], "123".to_string());
                assert_eq!(parts[1], "456".to_string());
                assert_eq!(parts[2], "789".to_string());
            },
            _ => panic!("Expected animated QR code"),
        }
    }
}