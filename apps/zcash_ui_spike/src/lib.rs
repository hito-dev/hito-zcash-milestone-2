#![cfg_attr(feature = "zephyr", no_std)]

//mod signing_flow;
mod ui;
mod summary;
mod qr;

#[macro_use]
extern crate hito_core;

use crate::ui::run;

hito_main!(run);

