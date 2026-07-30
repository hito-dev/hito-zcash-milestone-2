#[macro_use]
extern crate hito_core;

hito_main!(run);
fn run() {
    hito_ui::run_gui(|button_id| {
        info!("Button clicked: {}", button_id);

        if button_id == "init" {
            hito_ui::set_homescreen();
        }
        // let gui process event as well
        return false;

    //    match button_id {
    //        "home" => {
    //            //hito_ui::set_title("Home");
    //            //hito_ui::set_headline("Welcome to the Home Screen!");
    //            //hito_ui::set_battery_level(75);
    //            //hito_ui::set_brightness(50);
    //            //hito_ui::set_nfc_icon(true);
    //            //hito_ui::set_ble_icon(false);
    //        }
    //        "settings" => {
    //            //hito_ui::set_title("Settings");
    //            //hito_ui::set_headline("Adjust your preferences.");
    //            //hito_ui::set_battery_level(50);
    //            //hito_ui::set_brightness(80);
    //            //hito_ui::set_nfc_icon(false);
    //            //hito_ui::set_ble_icon(true);
    //        }
    //        _ => {}
    //    }
    }, || {});
    
}

fn main() {
   hito_main();
}
