use core::cell::UnsafeCell;

use crate::{FlatRect, FlatText, rects_mut, texts_mut};

use super::{NavButtonKind, FlatButton, buttons_mut};

use alloc::{string::ToString};
use hito_core::drivers::Display;
use slint::{SharedString};

// ─── Keypad state ────────────────────────────────────────────────────────────────
#[derive(Clone, Copy)]
enum KeypadInputMode {
    Passcode,
    Regular,
}

const ALPHA_ONLY: bool = false; // set to true to only allow alphabetic input (e.g. for a name entry screen), false allows both letters and digits (e.g. for a passcode entry screen)

#[derive(Clone, Copy, Debug, PartialEq)]
enum KeypadMode {
    Alpha,
    Numeric,
    Letter,
}

const PASSCODE_MAX_LENGTH: usize = 6;
const CHAR_BUTTON_X: f32 = 20.0;
const CHAR_BUTTON_Y: f32 = 100.0;
const CHAR_BUTTON_W: f32 = 56.0;
const CHAR_BUTTON_H: f32 = 63.0;
const COLS: usize = 5;
const COLS_ALPHA: usize = 4;

struct SingleThreaded<T>(UnsafeCell<T>);
unsafe impl<T> Sync for SingleThreaded<T> {}

const LETTER_SHOWN_TIME_MS: u64 = 1250;

use alloc::string::String;
#[derive(Clone)]
struct KeypadState {
    alpha_only: bool,
    input_mode: KeypadInputMode,
    mode: KeypadMode,
    input_entered: String,
    passcode_displayed: String,
    hide_input: bool,
    character_requence: String,
    last_updated_ms: Option<u64>,
    should_shuffle: bool,
}

impl KeypadState {
    const fn new(alpha_only: bool) -> Self {
        KeypadState {
            alpha_only,
            input_mode: KeypadInputMode::Passcode,
            mode: if alpha_only { KeypadMode::Alpha } else { KeypadMode::Numeric },
            input_entered: String::new(),
            passcode_displayed: String::new(),
            hide_input: true,
            character_requence: String::new(),
            last_updated_ms: None,
            should_shuffle: true,
        }
    }
}

static KEYPAD_STATE: SingleThreaded<KeypadState> = SingleThreaded(UnsafeCell::new(KeypadState::new(ALPHA_ONLY)));    
impl<T> SingleThreaded<T> {
    fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        unsafe { f(&mut *self.0.get()) }
    }

    fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        unsafe { f(&*self.0.get()) }
    }
}

struct Keypad;

impl Keypad {
    fn init(alpha_only: bool) {
        KEYPAD_STATE.with_mut(|state| {
            state.alpha_only = alpha_only;
            state.input_mode = KeypadInputMode::Passcode;
            state.mode = if alpha_only { KeypadMode::Alpha } else { KeypadMode::Numeric };
            state.input_entered.clear();
            state.passcode_displayed.clear();
            state.hide_input = !alpha_only;
            state.character_requence.clear();
            state.should_shuffle = true;
        });
    }

    fn is_alpha_only() -> bool {
        KEYPAD_STATE.with(|state| state.alpha_only)
    }

    fn set_last_updated_ms(ms: Option<u64>) {
        KEYPAD_STATE.with_mut(|state| {
            state.last_updated_ms = ms;
        });
    }

    fn get_last_updated_ms() -> Option<u64> {
        KEYPAD_STATE.with(|state| state.last_updated_ms)
    }

    fn get_character_requence() -> String {
        KEYPAD_STATE.with(|state| state.character_requence.clone())
    }

    fn set_character_requence(new_requence: &str) {
        KEYPAD_STATE.with_mut(|state| {
            state.character_requence = new_requence.to_string();
        });
    }
    
    fn get_mode() -> KeypadMode {
        KEYPAD_STATE.with(|state| state.mode) 
    }

    fn get_passcode_displayed() -> String {
        KEYPAD_STATE.with(|state| {
            if state.hide_input {
                state.passcode_displayed.clone()
            } else {
                state.input_entered.clone()
            }
        })
    }

    fn get_input_entered() -> String {
        KEYPAD_STATE.with(|state| state.input_entered.clone()) 
    }

    // fn pop_from_input() {
    //     KEYPAD_STATE.with_mut(|state| {
    //         if !state.input_entered.is_empty() {
    //             state.input_entered.pop();
    //             state.passcode_displayed = if state.hide_input {
    //                 "* ".repeat(state.input_entered.len())
    //             } else {
    //                 state.input_entered.clone()
    //             };
    //         }
    //     });
    // }

    fn update_input(updated_input: &str) {
        KEYPAD_STATE.with_mut(|state| {
            state.input_entered = updated_input.to_string();
            state.passcode_displayed = if state.hide_input {
                "* ".repeat(state.input_entered.len())
            } else {
                state.input_entered.clone()
            };
        });
    }

    // fn push_to_input(s: &str) {
    //     KEYPAD_STATE.with_mut(|state| {
    //         if state.input_entered.len() < PASSCODE_MAX_LENGTH {
    //             state.input_entered.push_str(s);
    //             state.passcode_displayed = if state.hide_input {
    //                 "* ".repeat(state.input_entered.len())
    //             } else {
    //                 state.input_entered.clone()
    //             };
    //         }
    //     });
    // }

    fn is_passcode_empty() -> bool {
        KEYPAD_STATE.with(|state| state.input_entered.is_empty())
    }

    fn toggle_input_hidden() {
        KEYPAD_STATE.with_mut(|state| {
            state.hide_input = !state.hide_input;
            state.passcode_displayed = if state.hide_input {
                "* ".repeat(state.input_entered.len())
            } else {
                state.input_entered.clone()
            };
        });
    }

    fn set_mode(mode: KeypadMode) {
        KEYPAD_STATE.with_mut(|state| {
            state.mode = mode;
        });
    }

    fn should_shuffle() -> bool {
        KEYPAD_STATE.with(|state| state.should_shuffle)
    }
}

pub fn shuffle_digits(mut arr: [u8; 10]) -> [u8; 10] {
    use libcrypt0_sys::rng::get_random_u32;
    fn rand10() -> usize {
        (get_random_u32() % 10) as usize
    }
    for _ in 0..128 {
        let i = rand10();
        let j = rand10();

        if i != j {
            arr.swap(i, j);
        }
    }
    arr
}

fn add_numeric_grid() {
    let arr      = [b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9'];
    let shuffled = if Keypad::should_shuffle() {
        shuffle_digits(arr)
    } else {
        arr
    };
    let ids = shuffled.map(|c| (c - b'0') as usize).map(|n| (n as u8 + b'0') as char);

    for (i, (id, label)) in ids.iter().zip(shuffled.iter()).enumerate() {
        let row = i / COLS;
        let col = i % COLS;
        buttons_mut().push(FlatButton {
            x: CHAR_BUTTON_X + CHAR_BUTTON_W * col as f32,
            y: CHAR_BUTTON_Y + 5.0 * row as f32 + CHAR_BUTTON_H * row as f32,
            width: CHAR_BUTTON_W,
            height: CHAR_BUTTON_H,
            id: SharedString::from(*id),
            text: SharedString::from(*label as char),
            keypad_button: true,
            chevron: false,
            selected: false,
            centered: true,
            padding: 0.0,
            size: 28.0,
            opacity: 1.0,
            monospace: false,
        });
    }
}

fn add_alpha_grid() {
    let ids = ["abc", "def", "ghi", "jkl", "mno", "pqrs", "tuv", "wxyz"];
    let arr = ids.clone();

    for (i, (id, label)) in ids.iter().zip(arr.iter()).enumerate() {
        let row = i / COLS_ALPHA;
        let col = i % COLS_ALPHA;
        buttons_mut().push(FlatButton {
            x: 9.0 + 75.0 * col as f32,
            y: CHAR_BUTTON_Y + 5.0 * row as f32 + CHAR_BUTTON_H * row as f32,
            width: 75.0,
            height: CHAR_BUTTON_H,
            size: 28.0,
            padding: 0.0,
            id: SharedString::from(*id),
            text: SharedString::from(*label),
            chevron: false,
            centered: true,
            selected: false,
            keypad_button: true,
            opacity: 1.0,
            monospace: false,
        });
    }
}

fn add_letter_grid() {
    let mut ids = alloc::vec::Vec::new();
    for c in Keypad::get_character_requence().chars() {
        ids.push(c);
    }
    let arr = ids.clone();
    let button_gap = 80.0;
    let mut button_x = 45.0;
    if ids.len() > 3 {
        button_x = 5.0;
    }
    let button_y = 125.0;
    let button_w = 70.0;
    let button_h = 40.0;
    for (i, (id, label)) in ids.iter().zip(arr.iter()).enumerate() {
        buttons_mut().push(FlatButton {
            x: button_x + button_gap * i as f32,
            y: button_y,
            width: button_w,
            height: button_h,
            id: SharedString::from(*id),
            text: SharedString::from(*label),
            keypad_button: true,
            chevron: false,
            selected: false,
            centered: true,
            padding: 0.0,
            size: 28.0,
            opacity: 1.0,
            monospace: false,
        });
    }
}

fn on_switch_mode() {
    let new_mode = match Keypad::get_mode() {
        KeypadMode::Numeric => KeypadMode::Alpha,
        KeypadMode::Alpha => KeypadMode::Numeric,
        KeypadMode::Letter => KeypadMode::Numeric, // switch back to numeric from letter mode
    };
    Keypad::set_mode(new_mode);
    buttons_mut().iter_mut().for_each(|button| {
        if button.id == "switch_mode" {
            button.text = SharedString::from(if new_mode == KeypadMode::Numeric { "abc" } else { "123" });  
        }
    });
    render("Enter Passcode", ALPHA_ONLY);
}

pub fn render(title: &str, alpha_only: bool) {
    buttons_mut().clear();
    texts_mut().clear();
    rects_mut().clear();
    // keypad_buttons_mut().clear();

    let y_line: f32 = 50.0;
    let rect_x = (Display::WIDTH as f32 - 118.0) / 2.0;
    if !alpha_only && Keypad::get_mode() != KeypadMode::Letter {
        buttons_mut().push(FlatButton {
            x: rect_x - 72.0,
            y: y_line - 9.0,
            width: 58.0,
            height: 58.0,
            size: 28.0,
            padding: 0.0,
            id: SharedString::from("switch_mode"),
            text: SharedString::from(if Keypad::get_mode() == KeypadMode::Numeric { "abc" } else { "123" }),
            chevron: false,
            centered: true,
            selected: false,
            keypad_button: false,
            opacity: 1.0,
            monospace: false,
        });
    }
    buttons_mut().push(FlatButton {
        x: rect_x + 118.0 + 15.0,
        y: y_line - 9.0,
        width: 58.0,
        height: 58.0,
        size: 28.0,
        padding: 0.0,
        id: SharedString::from("backspace"),
        text: SharedString::from("<"),
        chevron: false,
        centered: true,
        selected: false,
        keypad_button: false,
        opacity: 1.0,
        monospace: false,
    });

    match Keypad::get_mode() {
        KeypadMode::Numeric => add_numeric_grid(),
        KeypadMode::Alpha => add_alpha_grid(),
        KeypadMode::Letter => add_letter_grid(),
    }

    if Keypad::is_passcode_empty() {
        rects_mut().push(FlatRect {
            x: rect_x,
            y: y_line + 18.0,
            width: 118.0,
            height: 2.0,
	    border_radius: 0.0,
            color: slint::Color::from_rgb_u8(0, 0, 0),
        });
    } else {
        if alpha_only {
            texts_mut().push(FlatText {
                x: rect_x,
                y: y_line,
                width: 118.0,
                height: 50.0,
                size: 28.0,
                text: SharedString::from(Keypad::get_passcode_displayed()),
                centered: true,
	        monospace: false,
                opacity: 1.0,
            });
        }
        else {
            buttons_mut().push(
                FlatButton {
                    x: rect_x,
                    y: y_line - 5.0,
                    width: 118.0,
                    height: 50.0,
                    size: 28.0,
                    id: SharedString::from("passcode"),
                    text: SharedString::from(Keypad::get_passcode_displayed()),
                    chevron: false,
                    centered: true,
                    selected: false,
                    padding: 0.0,
                    keypad_button: false,
    		    monospace: false,
		    opacity: 1.0,
                }
            );
        }
    }

    super::set_title(title.into());
    super::set_nav_button(NavButtonKind::None);
    super::show_message("");
    super::set_network_state(false);

    super::bind_buttons();
    super::bind_rects();
    super::bind_texts();
}

fn toggle_input_hidden() {
    Keypad::toggle_input_hidden();
    buttons_mut().iter_mut().for_each(|button| {
        if button.id == "passcode" {
            button.text = SharedString::from(Keypad::get_passcode_displayed());
        }
    });
    super::bind_buttons();
}

pub fn update_passcode(alpha_only: bool, updated_passcode: &str) {
    let old_passcode = Keypad::get_passcode_displayed();
    let rect_x = (Display::WIDTH as f32 - 118.0) / 2.0;
    let y_line: f32 = 50.0;
    Keypad::update_input(updated_passcode);
    if old_passcode.is_empty() {
        rects_mut().pop();
        buttons_mut().push(
            FlatButton {
                x: rect_x,
                y: y_line - 5.0,
                width: 118.0,
                height: 50.0,
                size: 28.0,
                id: SharedString::from("passcode"),
                text: SharedString::from(Keypad::get_passcode_displayed()),
                chevron: false,
                centered: true,
                selected: false,
                padding: 0.0,
                keypad_button: false,
		opacity: 1.0,
		monospace: false,
            }
        );
    }
    if Keypad::is_passcode_empty() {
        let rect_x = (Display::WIDTH as f32 - 118.0) / 2.0;
        let y_line: f32 = 50.0;
        rects_mut().push(FlatRect {
            x: rect_x,
            y: y_line + 18.0,
            width: 118.0,
            height: 2.0,
            color: slint::Color::from_rgb_u8(0, 0, 0),
	    border_radius: 0.0,
        });
        buttons_mut().retain(|button| button.id != "passcode");
    }
    if alpha_only {
        texts_mut().iter_mut().for_each(|text| {
            if text.text == old_passcode {
                text.text = SharedString::from(Keypad::get_passcode_displayed());
            }
        });
    } else {
        buttons_mut().iter_mut().for_each(|button| {
            if button.id == "passcode" {
                button.text = SharedString::from(Keypad::get_passcode_displayed());
            }
        });
    }
    debug!("Updated passcode: {}, displayed as: {}", updated_passcode, Keypad::get_passcode_displayed());
    super::bind_buttons();
    super::bind_rects();
    super::bind_texts();
}

/// Show the keypad window
// pub fn show(title: &str, alpha_only: bool) {
//     // buttons_mut().clear();
//     // texts_mut().clear();
//     // rects_mut().clear();
//     // // keypad_buttons_mut().clear();

//     // let y_line: f32 = 50.0;
//     // let rect_x = (Display::WIDTH as f32 - 118.0) / 2.0;
//     // if !alpha_only {
//     //     buttons_mut().push(FlatButton {
//     //         x: rect_x - 72.0,
//     //         y: y_line - 9.0,
//     //         width: 58.0,
//     //         height: 58.0,
//     //         size: 28.0,
//     //         padding: 0.0,
//     //         id: SharedString::from("switch_mode"),
//     //         text: SharedString::from(if Keypad::get_mode() == KeypadMode::Numeric { "abc" } else { "123" }),
//     //         chevron: false,
//     //         centered: true,
//     //         selected: false,
//     //         keypad_button: false,
//     //     });
//     // }
//     // if Keypad::is_passcode_empty() {
//     //     rects_mut().push(FlatRect {
//     //         x: rect_x,
//     //         y: y_line + 18.0,
//     //         width: 118.0,
//     //         height: 2.0,
//     //         color: slint::Color::from_rgb_u8(0, 0, 0),
//     //     });
//     // } else {
//     //     if alpha_only {
//     //         texts_mut().push(FlatText {
//     //             x: rect_x,
//     //             y: y_line,
//     //             width: 118.0,
//     //             height: 50.0,
//     //             size: 28.0,
//     //             text: SharedString::from(Keypad::get_passcode_displayed()),
//     //             centered: true,
//     //         });
//     //     }
//     //     else {
//     //         buttons_mut().push(
//     //             FlatButton {
//     //                 x: rect_x,
//     //                 y: y_line - 5.0,
//     //                 width: 118.0,
//     //                 height: 50.0,
//     //                 size: 28.0,
//     //                 id: SharedString::from("passcode"),
//     //                 text: SharedString::from(Keypad::get_passcode_displayed()),
//     //                 chevron: false,
//     //                 centered: true,
//     //                 selected: false,
//     //                 padding: 0.0,
//     //                 keypad_button: false,
//     //             }
//     //         );
//     //     }
//     // }
//     // buttons_mut().push(FlatButton {
//     //     x: rect_x + 118.0 + 15.0,
//     //     y: y_line - 9.0,
//     //     width: 58.0,
//     //     height: 58.0,
//     //     size: 28.0,
//     //     padding: 0.0,
//     //     id: SharedString::from("backspace"),
//     //     text: SharedString::from("<"),
//     //     chevron: false,
//     //     centered: true,
//     //     selected: false,
//     //     keypad_button: false,
//     // });

//     // match Keypad::get_mode() {
//     //     KeypadMode::Numeric => add_numeric_grid(),
//     //     KeypadMode::Alpha => add_alpha_grid(),
//     //     KeypadMode::Letter => add_letter_grid(),
//     // }

//     // super::set_title(title);
//     // super::set_nav_button(NavButtonKind::None);
//     // super::show_message("");
//     // super::set_network_state(false);

//     // super::bind_buttons();
//     // super::bind_rects();
//     // super::bind_texts();
// }

pub fn on_tick() {
    if Keypad::get_mode() != KeypadMode::Letter {
        return;
    }
    let last_updated_ms = Keypad::get_last_updated_ms();
    let now_ms = hito_core::drivers::Time::now_ms();
    if let Some(last_ms) = last_updated_ms {
        if now_ms - last_ms >= LETTER_SHOWN_TIME_MS {
            debug!("now_ms: {}, last_updated_ms: {}, difference: {}", now_ms, last_ms, now_ms - last_ms);
            Keypad::set_character_requence("");
            Keypad::set_mode(if Keypad::is_alpha_only() { KeypadMode::Alpha } else { KeypadMode::Numeric });
            Keypad::set_last_updated_ms(None);
            render("Enter Passcode", ALPHA_ONLY);
            return;
        }
    } else {
        Keypad::set_last_updated_ms(Some(now_ms));
        return;
    }
}

pub fn handle_event(id: &str) -> bool {
    debug!("Keypad event: {}", id);
    if id == "init" {
      Keypad::init(ALPHA_ONLY);
      render("Enter Passcode", ALPHA_ONLY);
      return true;
    }
    if id == "switch_mode" {
        on_switch_mode();
        // show("Enter Passcode", ALPHA_ONLY);
        return true;
    }
    if id == "backspace" {
        let mut passcode = Keypad::get_input_entered();
        if !passcode.is_empty() {
            passcode.pop();
        }
        // if !Keypad::is_passcode_empty() {
        //     Keypad::pop_from_input();
        // }
        update_passcode(ALPHA_ONLY, &passcode);
        return true;
    }
    if id == "passcode" {
        toggle_input_hidden();
        // Keypad::toggle_input_hidden();
        // update_passcode(ALPHA_ONLY, &Keypad::get_passcode_displayed());
        return true;
    }
    if id.len() > 1 && id != "init" {
        // handle multi-character buttons (e.g. "abc", "def", etc.)
        if let KeypadMode::Alpha = Keypad::get_mode() {
            Keypad::set_character_requence(id);
        }
        Keypad::set_mode(KeypadMode::Letter);
        render("Enter Passcode", ALPHA_ONLY);
        return true;
    } else if id.parse::<f64>().is_ok() {
        // handle single-character buttons (digits or letters)
        let mut passcode = Keypad::get_input_entered();
        if passcode.len() < PASSCODE_MAX_LENGTH {
            passcode.push_str(id);
        }
        update_passcode(ALPHA_ONLY, &passcode);
        return true;
    } else {
        let mut passcode = Keypad::get_input_entered();
        if passcode.len() < PASSCODE_MAX_LENGTH {
            passcode.push_str(id);
        }
        Keypad::set_last_updated_ms(None);
        Keypad::set_mode(if Keypad::is_alpha_only() { KeypadMode::Alpha } else { KeypadMode::Numeric });
        update_passcode(ALPHA_ONLY, &passcode);
        render("Enter Passcode", ALPHA_ONLY);
        return true;
    }
    // Here you would handle the button presses, update the KEYPAD_STATE accordingly, and then call show() again to refresh the UI
}


