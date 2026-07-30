use super::{NavButtonKind, FlatButton, buttons_mut, texts_mut, FlatText};

use slint::{SharedString};
use alloc::vec::Vec;

//extern crate alloc;
use alloc::format;

const BUTTON_WIDTH: f32 = 25.0;

const Y_OFFSET: u8 = 35;

const ITEMS_PER_PAGE: u8 = 3;
static mut PAGE: u8 = 0;
static mut SELECTED: u8 = 0;

fn page() -> usize {
    unsafe { PAGE as usize }
}

fn selected() -> usize {
    unsafe { SELECTED as usize }
}

static mut VALUES: Vec<alloc::string::String> = Vec::new();

fn values() -> Vec<alloc::string::String> {
    unsafe { VALUES.clone() }
}

static mut SUBTITLE: Option<alloc::string::String> = None;

/// Show the settings menu
pub fn show(title: &str, headline: &str, subtitle: &str, values: Vec<&str> )
{

    use alloc::string::String;

    super::clear();

    super::set_title(title.into());
    super::set_headline(headline.into());

    #[allow(static_mut_refs)]
    unsafe {
        VALUES.clear();
        VALUES.extend(values.iter().map(|s| String::from(*s)));
        SUBTITLE = Some(String::from(subtitle));
    }

    //unsafe { VALUES = values; }

    render();

}

fn render_controls() -> u8 {

    let mut y = Y_OFFSET;

    if values().len() > ITEMS_PER_PAGE as usize {
        buttons_mut().push(FlatButton {
            x: 0.0,
            y: y as f32 - super::LABEL_SIZE as f32,
            width: BUTTON_WIDTH,
            size: super::LABEL_SIZE as f32,
            height: super::LABEL_SIZE as f32 * 3.5,
            //height: super::SCREEN_HEIGHT - Y_OFFSET - FONT_SIZE * 2.0,
            id: SharedString::from("prev"),
            text: SharedString::from("‹"),
            padding: 0.0,
            chevron: false,
            centered: true,
            selected: false,
            keypad_button: false,
            opacity: 1.0,
            monospace: false,
        });
        buttons_mut().push(FlatButton {
            x: super::SCREEN_WIDTH as f32 - BUTTON_WIDTH,
            y: y as f32 - super::LABEL_SIZE as f32,
            width: BUTTON_WIDTH,
            size: super::LABEL_SIZE as f32,
            height: super::LABEL_SIZE as f32 * 3.5,
            //height: super::SCREEN_HEIGHT - Y_OFFSET - FONT_SIZE * 2.0,
            id: SharedString::from("next"),
            text: SharedString::from("›"),
            padding: 0.0,
            chevron: false,
            centered: true,
            selected: false,
            keypad_button: false,
            opacity: 1.0,
            monospace: false,
        });

        // subtitle with page info
        texts_mut().push(FlatText {
            x: super::SCREEN_WIDTH as f32 - BUTTON_WIDTH - 10.0,
            y: y as f32,
            width: 0.0,
            height: super::LABEL_SIZE as f32 * 1.5,
            size: super::LABEL_SIZE as f32,
            text: SharedString::from(format!("{}/{}", page() + 1, (values().len() as u8 + ITEMS_PER_PAGE - 1) / ITEMS_PER_PAGE)),
            centered: false,
            monospace: false,
            opacity: 1.0,
        });
    } else {
        y = y + (ITEMS_PER_PAGE - values().len() as u8) * super::FONT_SIZE as u8 * 3u8 / 5u8;
    }

    // subtitle
    texts_mut().push(FlatText {
        x: BUTTON_WIDTH + 10.0,
        y: y as f32,
        width: super::SCREEN_WIDTH as f32 - 2.0 * BUTTON_WIDTH,
        height: super::LABEL_SIZE as f32 * 1.5,
        size: super::LABEL_SIZE as f32,
        text: SharedString::from(unsafe { SUBTITLE.as_deref().unwrap_or("") }),
        centered: false,
        monospace: false,
        opacity: 1.0,
    });

    return y + super::LABEL_SIZE * 3u8 / 2u8;
}

pub fn render() {

    super::clear();

    super::set_buttons(&["close", "approve"], &["Cancel", "Approve"], NavButtonKind::Close);

    let y = render_controls();

    let start = page() * ITEMS_PER_PAGE as usize;
    let end = (start + ITEMS_PER_PAGE as usize).min(values().len());

    let slice = &values()[start..end];


    for (i, value) in slice.iter().enumerate() {

        let id = format!("item{}", start + i);

        buttons_mut().push(FlatButton {
            x: BUTTON_WIDTH,
            y: y as f32 + super::FONT_SIZE as f32 * (i as f32) * 1.7,
            width: super::SCREEN_WIDTH as f32 - 2.0 * BUTTON_WIDTH,
            height: super::FONT_SIZE as f32 * 1.5,
            size: super::FONT_SIZE as f32,
            id: SharedString::from(id),
            text: SharedString::from(value),
            padding: 10.0,
            chevron: false,
            centered: false,
            selected: i + start == selected(),
            keypad_button: false,
            opacity: 1.0,
            monospace: false,
        });
    }

    super::bind_buttons();
    super::bind_texts();

}

pub fn handle_event(id: &str) -> bool {
    if id == "prev" {
        unsafe {
            if PAGE > 0 {
                PAGE -= 1;
            } else {
                PAGE = (values().len() as u8 - 1) / ITEMS_PER_PAGE;
            }
        }
        render();
        return true;
    } else if id == "next" {
        unsafe {
            PAGE += 1;
            if (PAGE as usize) * (ITEMS_PER_PAGE as usize) >= values().len() {
                PAGE = 0;
            }
        }
        render();
        return true;
    } else if id.starts_with("item") {
        let index: usize = id[4..].parse().unwrap_or(0);
        unsafe {
            SELECTED = index as u8;
        }
        render();
        return true;
    }
    return false;
}


