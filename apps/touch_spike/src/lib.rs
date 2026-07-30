#![no_std]
#[macro_use]
extern crate hito_core;

use hito_core::drivers::{ Time, Display, Touch };

// Colors in RGB565 format
const BLUE   : u16 = 0x03df;
const WHITE  : u16 = 0xffff;
const RADIUS : u16 = 20;

hito_main!(run);

pub fn run() {

    info!("touch_spike v0.1.0 starting...");

    Display::init();
    Touch::init();

    ok!("Display and Touch initialized");

    Display::fill_screen(WHITE);
    Display::set_brightness(100);

    let mut p: (u16, u16) = (Display::WIDTH / 2 - RADIUS, Display::HEIGHT / 2 - RADIUS); 
                                
    debug!("Entering main loop...");

    Display::fill_rect(p.0, p.1, RADIUS * 2, RADIUS * 2, BLUE);

    loop {

        if let Some((mut tx, mut ty)) = Touch::xy() {
            debug!("Touch at ({}, {})", tx, ty);

            // Ensure the touch coordinates are within bounds to avoid underflow
            if tx < RADIUS { tx = RADIUS; }
            if ty < RADIUS { ty = RADIUS; }
            tx -= RADIUS; ty -= RADIUS;
            if tx + RADIUS * 2 > Display::WIDTH { tx = Display::WIDTH - RADIUS * 2; }
            if ty + RADIUS * 2 > Display::HEIGHT { ty = Display::HEIGHT - RADIUS * 2; }

            // Only redraw if the touch position has changed
            if tx != p.0 || ty != p.1 {
                Display::fill_rect(p.0, p.1, RADIUS * 2, RADIUS * 2, 0xffff);
                Display::fill_rect(tx, ty, RADIUS * 2, RADIUS * 2, BLUE);
                p = (tx, ty);
            }
        }

        Time::sleep_ms(5);
    }
}
