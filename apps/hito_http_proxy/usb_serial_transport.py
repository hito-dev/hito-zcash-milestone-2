"""
usb_serial.py: USB CDC-ACM / serial transport for macOS (/dev/cu.*).

Find device by:
  - VID:PID (default 0x4170:0x2007)
  - OR product/description/manufacturer containing name substring (default "hito.root")

Env vars:
  HITO_USB_VID=0x4170
  HITO_USB_PID=0x2007
  HITO_USB_NAME_CONTAINS=hito.root
  HITO_USB_BAUD=115200
  HITO_USB_TIMEOUT=2.0
"""
from __future__ import annotations
import os
import asyncio
from typing import Optional

from transport import Transport

try:
    import serial  # type: ignore
    from serial.tools import list_ports  # type: ignore
except Exception:
    serial = None
    list_ports = None

USB_VID = int(os.environ.get("HITO_USB_VID", "0x4170"), 0)
USB_PID = int(os.environ.get("HITO_USB_PID", "0x2007"), 0)
USB_NAME_CONTAINS = os.environ.get("HITO_USB_NAME_CONTAINS", "hito.root").lower()
USB_BAUD = int(os.environ.get("HITO_USB_BAUD", "115200"))
USB_TIMEOUT_S = float(os.environ.get("HITO_USB_TIMEOUT", "2.0"))


def _port_matches(p) -> bool:
    # p is ListPortInfo
    try:
        if p.vid is not None and p.pid is not None:
            if int(p.vid) == USB_VID and int(p.pid) == USB_PID:
                return True
    except Exception:
        pass

    # name substring match on product/desc/manufacturer/device
    hay = " ".join([
        str(getattr(p, "product", "") or ""),
        str(getattr(p, "description", "") or ""),
        str(getattr(p, "manufacturer", "") or ""),
        str(getattr(p, "device", "") or ""),
        str(getattr(p, "hwid", "") or ""),
    ]).lower()

    if USB_NAME_CONTAINS and USB_NAME_CONTAINS in hay:
        return True

    # Also match literal "4170:2007" in HWID if vid/pid aren't set
    if "4170:2007" in hay:
        return True

    return False


def find_matching_device_path() -> Optional[str]:
    if list_ports is None:
        return None
    ports = list(list_ports.comports())
    for p in ports:
        if _port_matches(p):
            return getattr(p, "device", None)
    return None


def _serial_send_command_blocking(dev_path: str, command: str) -> str:
    if serial is None:
        raise RuntimeError("pyserial not installed (pip install pyserial)")
    # Use /dev/cu.* preferentially on macOS (better for outgoing)
    with serial.Serial(dev_path, USB_BAUD, timeout=USB_TIMEOUT_S) as ser:
        ser.reset_input_buffer()
        ser.write((command + "\n").encode("utf-8"))
        ser.flush()
        resp = ser.readline()
    if not resp:
        raise RuntimeError("USB-serial returned empty response")
    return resp.decode("utf-8", errors="replace").rstrip("\r\n")


class UsbSerialTransport(Transport):
    name = "usb_serial"

    async def is_available(self) -> bool:
        return find_matching_device_path() is not None

    async def send_command(self, command: str, timeout: float = 60.0) -> str:
        dev_path = find_matching_device_path()
        if not dev_path:
            raise RuntimeError("No matching USB serial device found")

        print("Using USB serial device at", dev_path)
        print("Sending command:", command)

        # Avoid blocking the event loop
        # return await asyncio.to_thread(_serial_send_command_blocking, dev_path, line)
        try:
            return await asyncio.wait_for(
                asyncio.to_thread(_serial_send_command_blocking, dev_path, command),
                timeout=timeout,
            )
        except asyncio.TimeoutError:
            raise TimeoutError(f"USB-serial command timed out after {timeout} seconds")
