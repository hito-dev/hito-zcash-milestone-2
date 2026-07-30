use super::{NavButtonKind, FlatButton, buttons_mut};

use slint::{SharedString};

/// Show the settings menu
pub fn show() {

    let ids    = ["seed", "info", "passcode", "reset"];
    let labels = ["Seed phrase", "Device info", "Change passcode", "Factory reset"];

    buttons_mut().clear();

    for (i, (id, label)) in ids.iter().zip(labels.iter()).enumerate() {
        buttons_mut().push(FlatButton {
            x: 65.0,
            y: 20.0 + 40.0 * i as f32,
            width: 190.0,
            size: 18.0,
            padding: 0.0,
            height: super::BUTTON_HEIGHT as f32,
            id: SharedString::from(*id),
            text: SharedString::from(*label),
            chevron: true,
            centered: false,
            selected: false,
            keypad_button: false,
	    opacity: 1.0,
	    monospace: false,
        })
    }

    super::set_title("Settings".into());
    super::set_nav_button(NavButtonKind::Back);
    super::set_headline("".into());
    super::show_message("".into());
    super::set_network_state(false);

    super::bind_buttons();

}


