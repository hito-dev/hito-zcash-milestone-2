#![cfg_attr(not(feature = "simulator"), no_std)]
#![cfg_attr(debug_assertions, allow( dead_code, unused_imports, unused_variables, unused_mut, unreachable_code,))]

#[macro_use]
extern crate hito_core;

hito_slint::include_modules!();
hito_core::hito_main!(run);

pub fn run() {
    ok!("hito keypad dynamic demo starting...");
    hito_ui::run_gui(|id|{
        hito_ui::keypad::handle_event(id);
        return true;
    }, hito_ui::keypad::on_tick);
}

