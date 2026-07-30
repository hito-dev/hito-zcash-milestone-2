use hex_literal::hex;
use anyhow::{Context};
use std::{
    io::{Write},
    process::{Command},
    sync::Mutex,
};

use crypt0x::zcash::{
    pczt::Pczt,
    signer::sign_pczt,
};

use paste::paste;

static DEVBOARD_LOCK: Mutex<()> = Mutex::new(());

macro_rules! pczt_signing_test {
    ($test_name:ident, { $($fixture_fields:tt)* }) => {
        paste! {

            #[test]
            #[ignore = "required devboard"]
            fn [<$test_name _devboard>]() -> anyhow::Result<()> {
                let fixture = PcztFixture { $($fixture_fields)* };
                check_and_sign(stringify!($test_name), fixture, sign_tx_with_zephyr)
            }

            #[test]
            fn $test_name() -> anyhow::Result<()> {
                let fixture = PcztFixture { $($fixture_fields)* };
                check_and_sign(stringify!($test_name), fixture, sign_tx_with_simulator)
            }
        }
    };
}

pczt_signing_test!(first_orchard, {
    source_transparent_inputs: 0,
    source_sapling_spends: 0,
    source_orchard_actions: 2,

    source_transparent_sigs: 0,
    source_sapling_sigs: 0,
    source_orchard_sigs: 1,

    signed_transparent_sigs: 0,
    signed_sapling_sigs: 0,
    signed_orchard_sigs: 2,
});

pczt_signing_test!(orchard_orchard, {
    source_transparent_inputs: 0,
    source_sapling_spends: 0,
    source_orchard_actions: 3,

    source_transparent_sigs: 0,
    source_sapling_sigs: 0,
    source_orchard_sigs: 2,

    signed_transparent_sigs: 0,
    signed_sapling_sigs: 0,
    signed_orchard_sigs: 3,
});

pczt_signing_test!(orchard_sapling, {
    source_transparent_inputs: 0,
    source_sapling_spends: 1,
    source_orchard_actions: 3,

    source_transparent_sigs: 0,
    source_sapling_sigs: 0,
    source_orchard_sigs: 0,

    signed_transparent_sigs: 0,
    signed_sapling_sigs: 1,
    signed_orchard_sigs: 3,
});

pczt_signing_test!(orchard_sapling2, {
    source_transparent_inputs: 0,
    source_sapling_spends: 1,
    source_orchard_actions: 3,

    source_transparent_sigs: 0,
    source_sapling_sigs: 0,
    source_orchard_sigs: 0,

    signed_transparent_sigs: 0,
    signed_sapling_sigs: 1,
    signed_orchard_sigs: 3,
});

pczt_signing_test!(orchard_transparent, {
    source_transparent_inputs: 0,
    source_sapling_spends: 1,
    source_orchard_actions: 3,

    source_transparent_sigs: 0,
    source_sapling_sigs: 0,
    source_orchard_sigs: 0,

    signed_transparent_sigs: 0,
    signed_sapling_sigs: 1,
    signed_orchard_sigs: 3,
});

pczt_signing_test!(orchard2, {
    source_transparent_inputs: 0,
    source_sapling_spends: 0,
    source_orchard_actions: 2,

    source_transparent_sigs: 0,
    source_sapling_sigs: 0,
    source_orchard_sigs: 1,

    signed_transparent_sigs: 0,
    signed_sapling_sigs: 0,
    signed_orchard_sigs: 2,
});

pczt_signing_test!(shield, {
    source_transparent_inputs: 2,
    source_sapling_spends: 0,
    source_orchard_actions: 2,

    source_transparent_sigs: 0,
    source_sapling_sigs: 0,
    source_orchard_sigs: 2,

    signed_transparent_sigs: 2,
    signed_sapling_sigs: 0,
    signed_orchard_sigs: 2,
});

struct PcztFixture {
    source_transparent_inputs: usize,
    source_sapling_spends: usize,
    source_orchard_actions: usize,

    source_transparent_sigs: usize,
    source_sapling_sigs: usize,
    source_orchard_sigs: usize,

    signed_transparent_sigs: usize,
    signed_sapling_sigs: usize,
    signed_orchard_sigs: usize,
}

const SEED: [u8; 64] = hex!("38b6a363e88b28138cc71f0145ab429c251baa8cd8fa6d80bcfb39c35076f1766e24dfc01ce0e22e8dfec185ad7a67ce748cd6551ad1b738619b8859808bbf88");
//

macro_rules! assert_eq_named {
    ($actual:expr, $expected:expr $(,)?) => {{
        let actual = $actual;
        let expected = $expected;

        assert!(
            actual == expected,
            "assertion failed\n  actual `{}`: {:?}\nexpected `{}`: {:?}",
            stringify!($actual),
            actual,
            stringify!($expected),
            expected,
        );
    }};

    ($actual:expr, $expected:expr, $($arg:tt)+) => {{
        let actual = $actual;
        let expected = $expected;

        assert!(
            actual == expected,
            "{}\nassertion failed\n  actual `{}`: {:?}\nexpected `{}`: {:?}",
            format_args!($($arg)+),
            stringify!($actual),
            actual,
            stringify!($expected),
            expected,
        );
    }};
}

fn sign_tx_with_simulator(pczt_bytes: &[u8]) -> anyhow::Result<Vec<u8>> {

    let mut pczt = Pczt::parse_and_validate(&pczt_bytes, &SEED)
       .map_err(|e| anyhow::anyhow!("failed to parse PCZT: {:?}", e))?;

    sign_pczt(&mut pczt, &SEED)
        .map_err(|e| anyhow::anyhow!("failed to sign PCZT: {:?}", e))?;

    let signed_bytes = pczt.serialize();
    Ok(signed_bytes)
}

fn sign_tx_with_zephyr(pczt_bytes: &[u8]) -> anyhow::Result<Vec<u8>> {
    let _devboard_lock = DEVBOARD_LOCK.lock().unwrap();
    let mut child = Command::new("cargo")
        .args(&["run", "-p", "hito-usb-proxy", "--quiet"])
        //.args(&["run", "-p", "hito-usb-proxy",])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .with_context(|| "failed to spawn zcash-spike process")?;

    let stdin = child.stdin.as_mut().ok_or_else(|| anyhow::anyhow!("failed to open stdin"))?;

    eprintln!("Sending PCZT bytes ({}) to zcash-spike for signing...", pczt_bytes.len());

    // send a seed phrase to device
    stdin.write("seed 0x".as_bytes())
        .with_context(|| "failed to write seed command to stdin")?;
    stdin.write(hex::encode(SEED).as_bytes())
        .with_context(|| "failed to write seed bytes to stdin")?;
    stdin.write("\n".as_bytes())
        .with_context(|| "failed to write newline to stdin")?;
        
    // send the PCZT bytes to device
    stdin.write("pczt 0x".as_bytes())
        .with_context(|| "failed to write seed command to stdin")?;
    stdin.write(hex::encode(pczt_bytes).as_bytes())
        .with_context(|| "failed to write PCZT bytes to stdin")?;
    stdin.write("\n".as_bytes())
        .with_context(|| "failed to write newline to stdin")?;

    let output = child.wait_with_output()
        .with_context(|| "failed to read output from zcash-spike")?;

    if !output.status.success() {
        return Err(anyhow::anyhow!("zcash-spike process failed with status: {:?}", output.status));
    }

    // skip "ok\n" prefix and "pczt 0x" prefix, and parse hex
    let output_str = std::str::from_utf8(&output.stdout)
        .with_context(|| "failed to parse output from zcash-spike as UTF-8")?;
    let output_str = output_str.trim();
    let output_str = output_str.strip_prefix("ok\npczt 0x")
        .ok_or_else(|| anyhow::anyhow!("unexpected output from zcash-spike: {}", output_str))?;

    let signed_bytes = hex::decode(output_str)
        .with_context(|| format!("failed to decode hex output from zcash-spike: {}", output_str))?;

    Ok(signed_bytes)
}

fn check_and_sign(name: &str, fixture: PcztFixture, sign_one: impl Fn(&[u8]) -> anyhow::Result<Vec<u8>>) -> anyhow::Result<()> {

    let in_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(format!("{}.pczt", name));

    let bytes = std::fs::read(&in_path).with_context(|| 
        format!("failed to read PCZT file: {}", in_path.display()))?;

    let pczt = Pczt::parse_and_validate(&bytes, &SEED)
        .map_err(|e| anyhow::anyhow!("failed to parse source PCZT: {:?}", e))?;
    assert_eq_named!(pczt.transparent.inputs.len(), fixture.source_transparent_inputs);
    assert_eq_named!(pczt.sapling.spends.len(), fixture.source_sapling_spends);
    assert_eq_named!(pczt.orchard.actions.len(), fixture.source_orchard_actions);

    assert_eq_named!(
        pczt.transparent.inputs.iter().filter(|input| 
            !input.partial_signatures.is_empty()).count(),
        fixture.source_transparent_sigs);
    assert_eq_named!(
        pczt.sapling.spends.iter().filter(|spend| 
            spend.spend_auth_sig.is_some()).count(),
        fixture.source_sapling_sigs);
    assert_eq_named!(
        pczt.orchard.actions.iter().filter(|action| 
            action.spend.spend_auth_sig.is_some()).count(), 
        fixture.source_orchard_sigs);

    let signed_bytes = sign_one(&bytes)?;

    let signed = Pczt::parse_and_validate(&signed_bytes, &SEED)
        .map_err(|e| anyhow::anyhow!("failed to parse signed PCZT: {:?}", e))?;

    assert_eq_named!(
        signed.transparent.inputs.iter().filter(|input| 
            !input.partial_signatures.is_empty()).count(),
        fixture.signed_transparent_sigs);
    assert_eq_named!(
        signed.sapling.spends.iter().filter(|spend| 
            spend.spend_auth_sig.is_some()).count(),
        fixture.signed_sapling_sigs);

    assert_eq_named!(
        signed.orchard.actions.iter().filter(|action| 
            action.spend.spend_auth_sig.is_some()).count(), 
        fixture.signed_orchard_sigs);

    let out_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(format!("{}.signed.hito.pczt", name));
    
    std::fs::write(&out_path, &signed_bytes).with_context(|| 
        format!("failed to write signed PCZT file: {}", out_path.display()))?;

    Ok(())
}

