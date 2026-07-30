fn main() {
    //let filename = "../../crates/hito_ui/ui/main_new.slint";
    //let filename = "../../crates/hito_ui/ui/home_new_preview.slint";
    //let filename = "../../apps/passkeys_spike/ui/webauthn_preview.slint";
    //let filename = "../../apps/passkeys_spike/ui/ethereum_preview.slint";
    //let filename = "../../crates/hito_ui/ui/menu_preview.slint";
    let filename = "../../crates/hito_ui/ui/main_dyn.slint";
    //let filename = "../../crates/hito_ui/ui/main_new.slint";
    //let filename = "ui/helloworld.slint";
    hito_slint::build(filename, false);
}
