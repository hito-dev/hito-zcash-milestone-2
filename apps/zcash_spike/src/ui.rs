#![cfg(feature = "zephyr")]
#![cfg_attr(
    debug_assertions,
    allow(
        dead_code,
        unused_imports,
        unused_variables,
        unused_mut,
        unreachable_code,
    )
)]

hito_slint::include_modules!();

extern crate libcrypt0_sys;

use crypt0x::zcash::{pczt, signer::vault::VaultDummy};
use hito_core::{drivers::Display, error, info, ok};

const PCZT_DUMMY: [u8; 10] = [0; 10]; // Placeholder for actual PCZT bytes

static PCZT_PARSING_FAILED: &str = "Failed to parse PCZT";
static PCZT_SIGNING_FAILED: &str = "Failed to sign PCZT";

use hito_ui::*;

use alloc::{collections::BTreeMap, format, string::String, vec, vec::Vec};
// use serde_json::{json, Map, Value};

fn render(title: &str) {
    hito_ui::set_title(title.into());
    if title.starts_with(PCZT_PARSING_FAILED) {
        error!("Failed to parse PCZT, cannot render UI");
        hito_ui::set_buttons(&[], &[], NavButtonKind::None);
        return;
    } else if title.starts_with(PCZT_SIGNING_FAILED) {
        error!("Failed to sign PCZT, cannot render UI");
        hito_ui::set_buttons(&[], &[], NavButtonKind::None);
        return;
    }
    let button_ids = ["sign"];
    let button_labels = ["Sign Transaction"];

    hito_ui::set_buttons(&button_ids, &button_labels, NavButtonKind::None);

    hito_ui::bind_buttons();
}

// fn print_pczt_data(pczt: &pczt::Pczt) {
//     fn hex_value(data: &[u8]) -> Value {
//         Value::String(libcrypt0_sys::hex::encode(data))
//     }

//     fn optional_hex_value<T: AsRef<[u8]>>(data: &Option<T>) -> Value {
//         match data {
//             Some(data) => hex_value(data.as_ref()),
//             None => Value::Null,
//         }
//     }

//     fn proprietary_json(map: &BTreeMap<String, Vec<u8>>) -> Value {
//         let mut object = Map::new();
//         for (key, value) in map {
//             object.insert(key.clone(), hex_value(value));
//         }
//         Value::Object(object)
//     }

//     fn byte_vec_map_json<const KEY_LEN: usize>(map: &BTreeMap<[u8; KEY_LEN], Vec<u8>>) -> Value {
//         let mut object = Map::new();
//         for (key, value) in map {
//             object.insert(libcrypt0_sys::hex::encode(key), hex_value(value));
//         }
//         Value::Object(object)
//     }

//     fn zip32_derivation_json(derivation: &pczt::Zip32Derivation) -> Value {
//         json!({
//             "seed_fingerprint": libcrypt0_sys::hex::encode(&derivation.seed_fingerprint),
//             "derivation_path": derivation.derivation_path,
//         })
//     }

//     fn derivation_map_json(map: &BTreeMap<[u8; 33], pczt::Zip32Derivation>) -> Value {
//         let mut object = Map::new();
//         for (key, value) in map {
//             object.insert(libcrypt0_sys::hex::encode(key), zip32_derivation_json(value));
//         }
//         Value::Object(object)
//     }

//     fn optional_zip32_derivation_json(derivation: &Option<pczt::Zip32Derivation>) -> Value {
//         match derivation {
//             Some(derivation) => zip32_derivation_json(derivation),
//             None => Value::Null,
//         }
//     }

//     fn witness_json(witness: &Option<(u32, [[u8; 32]; 32])>) -> Value {
//         match witness {
//             Some((position, auth_path)) => Value::Array(vec![
//                 json!(position),
//                 Value::Array(auth_path.iter().map(|node| hex_value(node)).collect()),
//             ]),
//             None => Value::Null,
//         }
//     }

//     fn proof_generation_key_json(proof_generation_key: &Option<([u8; 32], [u8; 32])>) -> Value {
//         match proof_generation_key {
//             Some((ak, nsk)) => Value::Array(vec![hex_value(ak), hex_value(nsk)]),
//             None => Value::Null,
//         }
//     }

//     fn transparent_input_json(input: &pczt::TransparentInput) -> Value {
//         json!({
//             "prevout_txid": libcrypt0_sys::hex::encode(&input.prevout_txid),
//             "prevout_index": input.prevout_index,
//             "sequence": input.sequence,
//             "required_time_lock_time": input.required_time_lock_time,
//             "required_height_lock_time": input.required_height_lock_time,
//             "script_sig": optional_hex_value(&input.script_sig),
//             "value": input.value,
//             "script_pubkey": libcrypt0_sys::hex::encode(&input.script_pubkey),
//             "redeem_script": optional_hex_value(&input.redeem_script),
//             "partial_signatures": byte_vec_map_json(&input.partial_signatures),
//             "sighash_type": input.sighash_type,
//             "bip32_derivation": derivation_map_json(&input.bip32_derivation),
//             "ripemd160_preimages": byte_vec_map_json(&input.ripemd160_preimages),
//             "sha256_preimages": byte_vec_map_json(&input.sha256_preimages),
//             "hash160_preimages": byte_vec_map_json(&input.hash160_preimages),
//             "hash256_preimages": byte_vec_map_json(&input.hash256_preimages),
//             "proprietary": proprietary_json(&input.proprietary),
//         })
//     }

//     fn transparent_output_json(output: &pczt::TransparentOutput) -> Value {
//         json!({
//             "value": output.value,
//             "script_pubkey": libcrypt0_sys::hex::encode(&output.script_pubkey),
//             "redeem_script": optional_hex_value(&output.redeem_script),
//             "bip32_derivation": derivation_map_json(&output.bip32_derivation),
//             "user_address": output.user_address,
//             "proprietary": proprietary_json(&output.proprietary),
//         })
//     }

//     fn sapling_spend_json(spend: &pczt::SaplingSpend) -> Value {
//         json!({
//             "cv": libcrypt0_sys::hex::encode(&spend.cv),
//             "nullifier": libcrypt0_sys::hex::encode(&spend.nullifier),
//             "rk": libcrypt0_sys::hex::encode(&spend.rk),
//             "zkproof": optional_hex_value(&spend.zkproof),
//             "spend_auth_sig": optional_hex_value(&spend.spend_auth_sig),
//             "recipient": optional_hex_value(&spend.recipient),
//             "value": spend.value,
//             "rcm": optional_hex_value(&spend.rcm),
//             "rseed": optional_hex_value(&spend.rseed),
//             "rcv": optional_hex_value(&spend.rcv),
//             "proof_generation_key": proof_generation_key_json(&spend.proof_generation_key),
//             "witness": witness_json(&spend.witness),
//             "alpha": optional_hex_value(&spend.alpha),
//             "zip32_derivation": optional_zip32_derivation_json(&spend.zip32_derivation),
//             "dummy_ask": optional_hex_value(&spend.dummy_ask),
//             "proprietary": proprietary_json(&spend.proprietary),
//         })
//     }

//     fn sapling_output_json(output: &pczt::SaplingOutput) -> Value {
//         json!({
//             "cv": libcrypt0_sys::hex::encode(&output.cv),
//             "cmu": libcrypt0_sys::hex::encode(&output.cmu),
//             "ephemeral_key": libcrypt0_sys::hex::encode(&output.ephemeral_key),
//             "enc_ciphertext": libcrypt0_sys::hex::encode(&output.enc_ciphertext),
//             "out_ciphertext": libcrypt0_sys::hex::encode(&output.out_ciphertext),
//             "zkproof": optional_hex_value(&output.zkproof),
//             "recipient": optional_hex_value(&output.recipient),
//             "value": output.value,
//             "rseed": optional_hex_value(&output.rseed),
//             "rcv": optional_hex_value(&output.rcv),
//             "ock": optional_hex_value(&output.ock),
//             "zip32_derivation": optional_zip32_derivation_json(&output.zip32_derivation),
//             "user_address": output.user_address,
//             "proprietary": proprietary_json(&output.proprietary),
//         })
//     }

//     fn orchard_spend_json(spend: &pczt::OrchardSpend) -> Value {
//         json!({
//             "nullifier": libcrypt0_sys::hex::encode(&spend.nullifier),
//             "rk": libcrypt0_sys::hex::encode(&spend.rk),
//             "spend_auth_sig": optional_hex_value(&spend.spend_auth_sig),
//             "recipient": optional_hex_value(&spend.recipient),
//             "value": spend.value,
//             "rho": optional_hex_value(&spend.rho),
//             "rseed": optional_hex_value(&spend.rseed),
//             "fvk": optional_hex_value(&spend.fvk),
//             "witness": witness_json(&spend.witness),
//             "alpha": optional_hex_value(&spend.alpha),
//             "zip32_derivation": optional_zip32_derivation_json(&spend.zip32_derivation),
//             "dummy_sk": optional_hex_value(&spend.dummy_sk),
//             "proprietary": proprietary_json(&spend.proprietary),
//         })
//     }

//     fn orchard_output_json(output: &pczt::OrchardOutput) -> Value {
//         json!({
//             "cmx": libcrypt0_sys::hex::encode(&output.cmx),
//             "ephemeral_key": libcrypt0_sys::hex::encode(&output.ephemeral_key),
//             "enc_ciphertext": libcrypt0_sys::hex::encode(&output.enc_ciphertext),
//             "out_ciphertext": libcrypt0_sys::hex::encode(&output.out_ciphertext),
//             "recipient": optional_hex_value(&output.recipient),
//             "value": output.value,
//             "rseed": optional_hex_value(&output.rseed),
//             "ock": optional_hex_value(&output.ock),
//             "zip32_derivation": optional_zip32_derivation_json(&output.zip32_derivation),
//             "user_address": output.user_address,
//             "proprietary": proprietary_json(&output.proprietary),
//         })
//     }

//     fn orchard_action_json(action: &pczt::OrchardAction) -> Value {
//         json!({
//             "cv_net": libcrypt0_sys::hex::encode(&action.cv_net),
//             "spend": orchard_spend_json(&action.spend),
//             "output": orchard_output_json(&action.output),
//             "rcv": optional_hex_value(&action.rcv),
//         })
//     }

//     let pczt_json = json!({
//         // "envelope": {
//         //     "version": pczt.envelope.version,
//         //     "payload": libcrypt0_sys::hex::encode(pczt.envelope.payload),
//         // },
//         "global": {
//             "tx_version": pczt.global.tx_version,
//             "version_group_id": pczt.global.version_group_id,
//             "consensus_branch_id": pczt.global.consensus_branch_id,
//             "fallback_lock_time": pczt.global.fallback_lock_time,
//             "expiry_height": pczt.global.expiry_height,
//             "coin_type": pczt.global.coin_type,
//             "tx_modifiable": pczt.global.tx_modifiable,
//             "proprietary": proprietary_json(&pczt.global.proprietary),
//         },
//         "transparent": {
//             "inputs": pczt.transparent.inputs.iter().map(transparent_input_json).collect::<Vec<_>>(),
//             "outputs": pczt.transparent.outputs.iter().map(transparent_output_json).collect::<Vec<_>>(),
//         },
//         "sapling": {
//             "spends": pczt.sapling.spends.iter().map(sapling_spend_json).collect::<Vec<_>>(),
//             "outputs": pczt.sapling.outputs.iter().map(sapling_output_json).collect::<Vec<_>>(),
//             "value_sum": pczt.sapling.value_sum,
//             "anchor": libcrypt0_sys::hex::encode(&pczt.sapling.anchor),
//             "bsk": optional_hex_value(&pczt.sapling.bsk),
//         },
//         "orchard": {
//             "actions": pczt.orchard.actions.iter().map(orchard_action_json).collect::<Vec<_>>(),
//             "flags": pczt.orchard.flags,
//             "value_sum": [pczt.orchard.value_sum.0, pczt.orchard.value_sum.1],
//             "anchor": libcrypt0_sys::hex::encode(&pczt.orchard.anchor),
//             "zkproof": optional_hex_value(&pczt.orchard.zkproof),
//             "bsk": optional_hex_value(&pczt.orchard.bsk),
//         },
//     });
//     match serde_json::to_string_pretty(&pczt_json) {
//         Ok(json) => info!("PCZT unsigned: {}", json),
//         Err(e) => error!("Failed to serialize PCZT to JSON: {:?}", e),
//     }
// }

pub fn run() {
    let hardcoded_pczt = &PCZT_DUMMY;
    let vault = VaultDummy::new([0u8; 64]);
    ok!("hito zcash spike starting...");

    let mut pczt = crypt0x::zcash::pczt::Pczt::parse(hardcoded_pczt, &vault.seed());

    let title = if let Err(e) = pczt {
        error!("Failed to parse PCZT: {:?}", e);
        PCZT_PARSING_FAILED
    } else {
        // print_pczt_data(&pczt.as_ref().unwrap());
        "Press button to sign transaction"
    };

    let mut pczt = pczt.unwrap();

    hito_ui::run_gui(
        move |id| {
            match id {
                "init" => {
                    render(title);
                    return true;
                }
                "sign" => {
                    if let Err(e) = crypt0x::zcash::signer::sign_pczt(&mut pczt, &vault.seed()) {
                        error!("Failed to sign PCZT: {:?}", e);
                        render(PCZT_SIGNING_FAILED);
                        return false;
                    } else {
                        for (i, input) in pczt.transparent.inputs.iter().enumerate() {
                            info!(
                                "Signature for transparent input {}: {:?}",
                                i, input.partial_signatures
                            );
                        }
                        for (i, sapling_spend) in pczt.sapling.spends.iter().enumerate() {
                            if let Some(sig) = sapling_spend.spend_auth_sig {
                                info!(
                                    "Signature for sapling spend {}: {:?}",
                                    i,
                                    libcrypt0_sys::hex::encode(&sig)
                                );
                            } else {
                                info!("No signature for sapling spend {}", i);
                            }
                        }
                        for (i, action) in pczt.orchard.actions.iter().enumerate() {
                            if let Some(sig) = action.spend.spend_auth_sig {
                                info!(
                                    "Signature for orchard action {}: {:?}",
                                    i,
                                    libcrypt0_sys::hex::encode(&sig)
                                );
                            } else {
                                info!("No signature for orchard action {}", i);
                            }
                        }
                        render("Success!");
                        return true;
                    }
                }
                _ => info!("Unknown button clicked: {}", id),
            }
            return true;
        },
        hito_ui::keypad::on_tick,
    );
}
