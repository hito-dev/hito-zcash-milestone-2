#![cfg_attr(debug_assertions, allow( dead_code, unused_imports, unused_variables, unused_mut, unreachable_code,))]
#![no_std]
#[macro_use]
extern crate hito_core;

use hito_ui::specs::{ Spec };

hito_core::hito_main!(run_gui);

fn init_listview() {
    hito_ui::list_view::show(
        "Login request",               // title
        "coinbase.com",                // headline to show relying party (website url)
        "Choose username", 
        //["john.doe@example.com", "mike@hito.xyz", "alice@hito.dev"].into(),   
        ["john.doe@example.com", "mike@hito.xyz", "alice@hito.dev", "bob@hito.ai"].into(),   
    );
}

fn set_specs_summary() {

    hito_ui::specs::set_summary(
        "Token transfer",
        "250 USDC",
        "Ethereum Mainnet",
        [
            Spec {
                name: "To".into(),
                value: "0x9dce dfb6 .. adbe 31da".into(),
                //value: "0xa2Bb 8F3f 62B9 3107 9F86\n  572f 9448 2C20 C625 c40c".into(),
                monospace: true,
            },
            Spec {
                name: "Fee".into(),
                value: "~ 0.01 ETH / < 0.01 %".into(),
                monospace: false,
            },
        ].into(),
    );
}

fn set_specs_details() {
    hito_ui::specs::set_details([
        Spec { name: "From".into(), monospace: true, 
               value: "0x59Ca dF91 9924 8b50 d40a\n  6891 c9E3 29eA 13a8 8d31".into() },
        Spec { name: "To".into(), monospace: true, 
               value: "0xa2Bb 8F3f 62B9 3107 9F86\n  572f 9448 2C20 C625 c40c".into() },
        Spec { name: "Value".into(), value: "0.027141729185564995 ETH".into(), monospace: false },
        Spec { name: "Method".into(), value: "transfer(address, uint256)".into(), monospace: false }, 
        Spec { name: "- address".into(), monospace: true, 
               value: "0x9dce dfb6 d49f e001 4e8f\n  18b9 39ef ce70 adbe 31da".into() },
        Spec { name: "- uint256".into(), value: "0x12e1d8".into(), monospace: true },
        Spec { name: "Fee".into(), value: "0.01 ETH".into(), monospace: false },
        Spec { name: "Raw data".into(), value: "0xa9059cbb0000000000000000000000009dcedfb6d49fe0014e8f18b939efce70adbe31da000000000000000000000000000000000000000000000000000000000012e1d8".into(), monospace: true },
    ].into());
}

fn init_specs_summary() {

    hito_ui::specs::clear();

    set_specs_summary();
    set_specs_details();

    hito_ui::specs::show_summary();
}

fn init_specs_details() {

    hito_ui::specs::clear();

    set_specs_summary();
    set_specs_details();

    hito_ui::specs::show_details();
}

pub fn run_gui() {

    let mut on_event = |event_id : &str| {
        info!("Received event: {}", event_id);
        if event_id == "init" {
            init_listview();
            //init_specs_summary();
            //init_specs_details();
            true
        } else {
          false
        }
    };

    hito_ui::run_gui(on_event, || {
        // check pending actions
    });
}

