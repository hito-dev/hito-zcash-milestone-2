#![no_std]
#![cfg_attr(debug_assertions, allow( dead_code, unused_imports, unused_variables, unused_mut, unreachable_code,))]

#[macro_use]
extern crate hito_core;

hito_slint::include_modules!();
hito_core::hito_main!(run);

pub fn run() {
    ok!("hito slint spike starting...");
    backtrace!("This is a trace message");

    //let _main_window = hito_slint::init(|| WebauthnLoginPreview::new().unwrap());
    //let _main_window = hito_slint::init(|| EthereumErc20Preview::new().unwrap());
    //let _main_window = hito_slint::init(|| MenuPreview::new().unwrap());
    let _main_window = hito_slint::init(|| MainWindow::new().unwrap());

    hito_slint::run(|| {}, || {});
}

