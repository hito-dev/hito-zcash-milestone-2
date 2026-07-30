use anyhow::{anyhow, Context, Result};
use regex::Regex;
use serialport::{SerialPort, SerialPortType};
use std::{
    process::{Command, Stdio},
    io::{self, Read, Write},
    time::Duration,
};

const PRJ_CONF: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../crates/hito_core/prj.conf"));

fn main() -> Result<()> {
    let (vid, pid) = read_vid_pid(PRJ_CONF)?;

    reset_board()?;
    let port_name = find_usb_serial_port(vid, pid, Duration::from_secs(3))?;

    let mut port = serialport::new(&port_name, 115_200)
        .timeout(Duration::from_millis(100))
        .open()
        .with_context(|| format!("open serial port {port_name}"))?;

    port.set_timeout(Duration::from_secs(10))?;

    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;

    // count newlines
    let newline_count = input.iter().filter(|&&b| b == b'\n').count();

    // write with 2048 chunks 
    for chunk in input.chunks(64) {
        port.write_all(chunk)?;
        port.flush()?;
        std::thread::sleep(Duration::from_millis(5));
    }

    // read until newline_count newlines are received

    for _ in 0..newline_count {
        let response = read_until_newline(&mut *port)?;
        print!("{}", String::from_utf8_lossy(&response));
    }

    Ok(())
}

fn read_vid_pid(text: &str) -> Result<(u16, u16)> {
    //let text = fs::read_to_string(&path).with_context(|| format!("read {}", path.as_ref().display()))?;

    let vid = read_hex_config(&text, "CONFIG_USB_DEVICE_VID")?;
    let pid = read_hex_config(&text, "CONFIG_USB_DEVICE_PID")?;

    Ok((vid, pid))
}

fn read_hex_config(text: &str, key: &str) -> Result<u16> {
    let re = Regex::new(&format!(r"(?m)^\s*{}\s*=\s*0x([0-9a-fA-F]+)", key))?;

    let caps = re
        .captures(text)
        .ok_or_else(|| anyhow!("missing {key}"))?;

    u16::from_str_radix(&caps[1], 16).with_context(|| format!("parse {key}"))
}

fn find_usb_serial_port(vid: u16, pid: u16, timeout: Duration) -> Result<String> {
    let started = std::time::Instant::now();

    loop {
        for port in serialport::available_ports()? {
            if let SerialPortType::UsbPort(info) = port.port_type {
                if info.vid == vid && info.pid == pid {
                    return Ok(port.port_name);
                }
            }
        }

        if started.elapsed() >= timeout {
            anyhow::bail!(
                "USB serial device not found: VID=0x{vid:04x}, PID=0x{pid:04x}"
            );
        }

        std::thread::sleep(Duration::from_millis(100));
    }
}

fn read_until_newline(port: &mut dyn SerialPort) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut buf = [0u8; 1];

    loop {
        match port.read(&mut buf) {
            Ok(1) => {
                out.push(buf[0]);
                if buf[0] == b'\n' {
                    return Ok(out);
                }
            }
            Ok(_) => {}
            //Err(ref e) if e.kind() == io::ErrorKind::TimedOut => {}
            Err(e) => return Err(e.into()),
        }
    }
}

fn reset_board() -> Result<()> {
    let status = Command::new("nrfjprog")
        .arg("--reset")
        .stdout(Stdio::null())
        .status()?;

    if !status.success() {
        anyhow::bail!("nrfjprog --reset failed");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static DEVICE_TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    #[ignore = "requires connected Hito dev board"]
    fn finds_device() -> Result<()> {

        let _lock = DEVICE_TEST_LOCK.lock().unwrap();

        reset_board()?;
        let port_name = find_usb_serial_port(0x4170, 0x2007, Duration::from_millis(1500))?;

        Ok(())
    }

    #[test]
    #[ignore = "requires connected Hito dev board running ping-pong firmware"]
    fn ping_pong() -> Result<()> {

        let _lock = DEVICE_TEST_LOCK.lock().unwrap();

        reset_board()?;
        let port_name = find_usb_serial_port(0x4170, 0x2007, Duration::from_millis(1500))?;

        let mut port = serialport::new(&port_name, 115_200)
            .timeout(Duration::from_secs(2))
            .open()?;

        port.write_all(b"ping\n")?;
        port.flush()?;

        let response = read_until_newline(&mut *port)?;

        assert_eq!(response, b"pong\n");

        Ok(())
    }
}
