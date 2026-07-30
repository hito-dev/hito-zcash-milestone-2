// crates/hito_ui/src/lib.rs
#![no_std]
#[macro_use]
extern crate hito_core;

use hito_core::drivers::{Display};

extern crate alloc;

use alloc::vec::Vec;

use slint::{ModelRc, VecModel, SharedString};

pub mod menu;
pub mod specs;
pub mod list_view;
pub mod keypad;

pub const SCREEN_WIDTH  : u16 = Display::WIDTH;
pub const SCREEN_HEIGHT : u16 = Display::HEIGHT;

pub const FONT_SIZE: u8 = 18;
pub const BUTTON_FONT_SIZE: f32 = FONT_SIZE as f32 * 1.2;
pub const LABEL_SIZE: u8 = 14;
pub const BUTTON_HEIGHT: u8 = FONT_SIZE * 2;
pub const HEADLINE_SIZE: u8 = 29;

// ─── Types ────────────────────────────────────────────────────────────────────
/// 0–100
pub type Percentage = u8;

// ─── Window handle ────────────────────────────────────────────────────────────
static mut WINDOW: Option<slint::Weak<MainWindow>> = None;

fn window_option() -> Option<MainWindow> {
    unsafe { (*core::ptr::addr_of!(WINDOW)).as_ref()?.upgrade() }
}

fn window() -> MainWindow {
    window_option().expect("No window")
}

macro_rules! app_state {
    ($method:ident($($arg:expr),*)) => {
        paste::paste! {
            //if let Some(w) = window() {
                window().global::<AppState>().[<invoke_ $method>]($($arg.into()),*);
            //}
        }
    };
}

// ─── Chrome ───────────────────────────────────────────────────────────────────
pub fn set_title(title: SharedString) {
    app_state!(set_title(title));
}

pub fn show_message(message: &str) {
    app_state!(set_message(message));
}

pub fn set_headline(headline: SharedString) {
    app_state!(set_headline(headline));
}

pub fn header_height() -> f32 {
    let window = window();
    if window.global::<AppState>().get_headline_text().is_empty() {
        window.get_headline_y()
    } else {
        window.get_headline_height() + window.get_headline_y()
    }
}

pub fn label_width(text: SharedString) -> f32 {
    //window().expect("no window").global::<Theme>().get_label().size
    //let window = window();

    //window.set_text_measure(text);
    //window.set_text_measure_size(window.global::<Theme>().get_label().size);
    //window.set_text_measure_size(LABEL_SIZE as f32);
    //window.set_text_measure_monospace(false);

    //window.get_text_measure_width()
    text_measure(text, LABEL_SIZE as i8, false).0
}

//pub fn text_height() -> f32 {
//    window().get_text_measure_height()
//}
pub fn text_width(text: SharedString, size: i8, is_monospace: bool) -> f32 {
    text_measure(text, size, is_monospace).0
}

pub fn text_height(text: SharedString, size: i8, is_monospace: bool) -> f32 {
    text_measure(text, size, is_monospace).1
}

// returns (width, height)
pub fn text_measure(text: SharedString, size: i8, is_monospace: bool) -> (f32, f32) {
    let window = window();
    window.set_text_measure(text);
    window.set_text_measure_size(size as f32);
    window.set_text_measure_monospace(is_monospace);

    let width = window.get_text_measure_width();
    let preferred_width = window.get_text_measure_preferred_width();

    let height = window.get_text_measure_height();

    (if preferred_width > width {
        width
    } else {
        preferred_width
    }, height)
}

pub fn set_network_state(visible: bool) {
    window().global::<NetworkState>().set_visible(visible);
}

pub fn set_scrollbar_visible(visible: bool) {
    window().set_scrollbar_visible(visible);
}

pub fn clear() {
    set_scrollbar_visible(false);
    set_headline("".into());
    buttons_mut().clear();
    texts_mut().clear();
    rects_mut().clear();
    // keypad_buttons_mut().clear();
    set_network_state(false);
    bind_buttons();
    bind_texts();
    bind_rects();
    set_nav_button(NavButtonKind::None);
    // bind_keypad_buttons();
}

#[derive(PartialEq)]
pub enum NavButtonKind {
    None,
    Close,
    Back,
    Menu,
}

static mut BUTTONS: Vec<FlatButton> = Vec::new();

#[allow(static_mut_refs)]
fn buttons() -> Vec<FlatButton> {
    unsafe { BUTTONS.clone() }
}
#[allow(static_mut_refs)]
fn buttons_mut() -> &'static mut Vec<FlatButton> {
    unsafe { &mut BUTTONS }
}

static mut RECTS: Vec<FlatRect> = Vec::new();

#[allow(static_mut_refs)]
fn rects() -> Vec<FlatRect> {
    unsafe { RECTS.clone() }
}
#[allow(static_mut_refs)]
fn rects_mut() -> &'static mut Vec<FlatRect> {
    unsafe { &mut RECTS }
}


// static mut KEYPAD_BUTTONS: Vec<FlatKeypadButton> = Vec::new();

// #[allow(static_mut_refs)]
// fn keypad_buttons() -> Vec<FlatKeypadButton> {
//     unsafe { KEYPAD_BUTTONS.clone() }
// }
// #[allow(static_mut_refs)]
// fn keypad_buttons_mut() -> &'static mut Vec<FlatKeypadButton> {
//     unsafe { &mut KEYPAD_BUTTONS }
// }

static mut TEXTS: Vec<FlatText> = Vec::new();

#[allow(static_mut_refs)]
fn texts() -> Vec<FlatText> {
    unsafe { TEXTS.clone() }
}
#[allow(static_mut_refs)]
pub fn texts_mut() -> &'static mut Vec<FlatText> {
    unsafe { &mut TEXTS }
}

pub fn bind_buttons() {
    window().set_buttons(ModelRc::new(VecModel::from(buttons())));
}
pub fn bind_texts() {
    window().set_texts(ModelRc::new(VecModel::from(texts())));
}

pub fn bind_rects() {
    window().set_rects(ModelRc::new(VecModel::from(rects())));
}

impl FlatRect {
    fn default() -> Self {
        FlatRect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
            color: slint::Color::from_rgb_u8(0, 0, 0),
            border_radius: 0.0,
        }
    }

    pub fn rect(x: f32, y: f32, width: f32, height: f32, color: (u8, u8, u8)) -> Self {
        Self {
            x,
            y,
            width,
            height,
            color: slint::Color::from_rgb_u8(color.0, color.1, color.2),
            ..Self::default()
        }
    }

    pub fn rounded(x: f32, y: f32, width: f32, height: f32, color: (u8, u8, u8), border_radius: f32) 
        -> Self 
    {
        Self {
            x,
            y,
            width,
            height,
            color: slint::Color::from_rgb_u8(color.0, color.1, color.2),
            border_radius,
        }
    }
}

// pub fn bind_keypad_buttons() {
//     if let Some(window) = window() {
//         window.set_keypad_buttons(ModelRc::new(VecModel::from(keypad_buttons())));
//     }
// }

pub struct RectData {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub color: (f32, f32, f32),
}

pub fn set_rects(rects_data: &[RectData]) {
    unsafe {
        RECTS = rects_data.iter()
            .map(|coord| {
                FlatRect {
                    x: coord.x,
                    y: coord.y,
                    width: coord.width,
                    height: coord.height,
                    color: slint::Color::from_rgb_f32(coord.color.0, coord.color.1, coord.color.2),
                    border_radius: 0.0,
                }
            })
            .collect();
    }
    bind_rects();
}

pub fn set_buttons(ids: &[&str], labels: &[&str], nav_kind: NavButtonKind ) {
    let n = ids.len();

    unsafe {
        BUTTONS = ids.iter().zip(labels.iter()).enumerate()
            .map(|(i, (id, label))| {
                //let x = (320 * (2 * i + 1) / (2 * n)) as f32;
                //let width = (320 / (n + 1)) as f32;
                //let x = width * i as f32 + width / (n as f32);
                let width = (320 / n) as f32;
                let x = width * i as f32;
                FlatButton {
                    x,
                    y: 205.0 - BUTTON_HEIGHT as f32,
                    width,
                    //x: 100.0,
                    //y: 100.0,
                    size: BUTTON_FONT_SIZE,
                    height: BUTTON_HEIGHT as f32,
                    id: SharedString::from(*id),
                    text: SharedString::from(*label),
                    //color: slint::Color::from_rgb_u8(0, 0, 0),
                    padding: 0.0,
                    chevron: false,
                    centered: true,
                    selected: false,
                    keypad_button: false,
                    opacity: 1.0, 
                    monospace: false,
                }
            })
            .collect();
    }

    set_nav_button(nav_kind);

    //app_window.set_buttons(ModelRc::new(VecModel::from(buttons)));
    window().set_buttons(ModelRc::new(VecModel::from(buttons())));
}

pub fn set_nav_button(kind: NavButtonKind) {

    let id = match kind {
        NavButtonKind::Close => "close",
        NavButtonKind::Back => "back",
        NavButtonKind::Menu => "menu",
        NavButtonKind::None => "",
    };

    window().set_nav_button_id(id.into());
}

pub fn set_homescreen() {

    clear();

    app_state!(set_homescreen());

    //set_buttons(&["home", "settings"], &["Home", "Settings"]);
    set_buttons(&["bluetooth"], &["Enable Bluetooth"], NavButtonKind::Menu);
}

pub fn enable_bluetooth(enabled: bool) {
    //show_message(if enabled { "Bluetooth enabled" } else { "Bluetooth disabled" });
    set_buttons(&["bluetooth"], &[
        if enabled { "Disable Bluetooth" } else { "Enable Bluetooth" }
    ], NavButtonKind::Menu);
}

pub fn set_battery_level(level: Percentage) {
}
pub fn set_brightness(level: Percentage) {
}

// save state (buttons, texts - so we can go back to it - when user clicks back)
fn push_history() {
}

hito_slint::include_modules!();

pub fn run_gui(mut on_event: impl FnMut(&str) -> bool + 'static, on_tick: impl FnMut() + 'static, on_redraw: impl Fn() + 'static) -> ! {

    let main_window = hito_slint::init(|| MainWindow::new().unwrap());

    unsafe { WINDOW = Some(main_window.as_weak()); }

    // fire init event 
    on_event("init");

    main_window.on_clicked(move |button_id| {
        if button_id == "menu" {
            menu::show();
            return on_event(&button_id);
        } else if list_view::handle_event(&button_id) {
            // TODO check if listview is active
            return on_event(&button_id);
        } else if specs::handle_event(&button_id) {
            // TODO check if specs is active
            return on_event(&button_id);
        } else if button_id == "back" || button_id == "close" {
            set_homescreen();
            return on_event(&button_id);
        } else {
            return on_event(&button_id);
        }
    });

    hito_slint::run(on_tick, on_redraw);
}

//hito_core::hito_main!(run_gui);
