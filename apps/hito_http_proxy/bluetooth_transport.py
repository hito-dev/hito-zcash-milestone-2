#!/usr/bin/env python3
"""
bluetooth.py: BLE transport for Hito devices (macOS/Chrome WebBluetooth-style protocol).

Protocol (mirrors your JS example):
  1) write "upload info" packet: 0x69 + payload_size_le_u32  (total 5 bytes)
     wait for notification == "ok"
  2) stream data chunks: 0x64 + up to 505 bytes
     after each chunk, wait for notification == "ok"
  3) after upload completes, wait for a final response line from the device:
       OK:<...>   or   ERR:<...>   or raw JSON line
     (newline-terminated if device sends lines; otherwise we accept a single notification)

Environment variables:
  HITO_BLE_NAME_PREFIXES   default "hito,Hito"
  HITO_BLE_SERVICE_UUID    default 5cc44b16-070a-11ed-b939-0242ac120002
  HITO_BLE_TX_UUID         default 5cc44b17-070a-11ed-b939-0242ac120002
  HITO_BLE_TIMEOUT         default 10.0   (connect/scan)
  HITO_BLE_ACK_TIMEOUT     default 1.0    (ack per chunk; last chunk ack still uses this)
  HITO_BLE_CHUNK_ACK_LONG   default 60.0  (ack timeout for non-last chunks if you want it longer)
  HITO_BLE_FINAL_TIMEOUT   default 10.0   (wait for OK:/ERR: after upload)

Deps:
  pip install bleak
"""
from __future__ import annotations

import os
import asyncio
from dataclasses import dataclass
from typing import Optional, List, Deque
from collections import deque

from transport import Transport
from handshake_stream import HandshakeStream

try:
    from bleak import BleakClient, BleakScanner
except Exception as e:  # pragma: no cover
    raise RuntimeError("bleak is required for BluetoothTransport. Install with: pip install bleak") from e


def _env_csv(name: str, default: str) -> List[str]:
    return [x.strip() for x in os.environ.get(name, default).split(",") if x.strip()]


def _norm_txt(b: bytes) -> str:
    # device often sends short ASCII notifications like b"ok" or b"OK:....\n"
    return b.decode("utf-8", errors="ignore").strip("\x00").strip()


@dataclass
class BleUuids:
    service_uuid: str
    tx_uuid: str


class BluetoothTransport(Transport, HandshakeStream):
    name = "bluetooth"

    def __init__(self):
        Transport.__init__(self)
        HandshakeStream.__init__(self)

        self._name_prefixes = _env_csv("HITO_BLE_NAME_PREFIXES", "hito,Hito")
        self._uuids = BleUuids(
            service_uuid=os.environ.get("HITO_BLE_SERVICE_UUID", "5cc44b16-070a-11ed-b939-0242ac120002"),
            tx_uuid=os.environ.get("HITO_BLE_TX_UUID", "5cc44b17-070a-11ed-b939-0242ac120002"),
        )
        self._scan_timeout = float(os.environ.get("HITO_BLE_TIMEOUT", "10.0"))
        self._ack_timeout = float(os.environ.get("HITO_BLE_ACK_TIMEOUT", "1.0"))
        self._ack_long = float(os.environ.get("HITO_BLE_CHUNK_ACK_LONG", "60.0"))
        self._final_timeout = float(os.environ.get("HITO_BLE_FINAL_TIMEOUT", "10.0"))

        self._client: Optional[BleakClient] = None
        self._device_addr: Optional[str] = None

        self._device = None
        self._scanner_task = False
        self._device_event = asyncio.Event()

        # Some devices send response lines split across notifications; buffer until newline.
        self._buf = ""

    async def start_scanner(self):
        if self._scanner_task:
            return

        async def run_discovery():
            def on_detect(device, adv):
                name = device.name or ""
                if name.startswith(("hito", "Hito")):
                    if self._device != device:
                        print("Discovered Hito device:", device)
                        self._device = device
                        self._device_event.set()

            scanner = BleakScanner(on_detect)
            await scanner.start()
            await asyncio.Event().wait()  # run forever

        self._scanner_task = asyncio.create_task(run_discovery())

    async def is_available(self) -> bool:
        await self.start_scanner()

        if self._device:
            return True

        try:
            await asyncio.wait_for(self._device_event.wait(), timeout=0.1)
            return True
        except asyncio.TimeoutError:
            return False


    async def _write(self, data: bytes) -> None:
        if not self._client or not self._client.is_connected:
            raise RuntimeError("Bluetooth client not connected")
        await self._client.write_gatt_char(self._uuids.tx_uuid, data, response=False)

    async def _wait_ack(self, expected: str, timeout: float) -> None:
        self._ack_event.clear()
        self._ack_value = None
        try:
            await asyncio.wait_for(self._ack_event.wait(), timeout=timeout)
        except asyncio.TimeoutError as e:
            raise TimeoutError(f"No BLE ack in {timeout} seconds") from e

        if expected and (self._ack_value != expected):
            # If we got a response line instead of ack, push it into lines and error out explicitly.
            if self._ack_value and (self._ack_value.startswith("OK:") or self._ack_value.startswith("ERR:") or self._ack_value.startswith("{")):
                self._lines.append(self._ack_value)
                raise RuntimeError(f"Expected BLE ack '{expected}', got '{self._ack_value}' (looks like a response)")
            raise RuntimeError(f"Wrong BLE ack: expected '{expected}', got '{self._ack_value}'")

    async def _wait_final_response(self, timeout: float) -> str:
        # If a response already arrived during chunking, return it.
        if self._lines:
            return self._lines.popleft()

        # Otherwise wait for something that looks like a response.
        deadline = asyncio.get_event_loop().time() + timeout
        while True:
            if self._lines:
                return self._lines.popleft()
            if asyncio.get_event_loop().time() > deadline:
                raise TimeoutError(f"No BLE final response in {timeout} seconds")
            await asyncio.sleep(0.01)

    async def _ensure_connected(self) -> None:
        await self.start_scanner()

        if not self._device:
            await asyncio.wait_for(self._device_event.wait(), timeout=2.0)

        self._client = BleakClient(self._device)
        await self._client.connect(timeout=self._scan_timeout)

        # Start notifications on the TX characteristic (same as JS example)
        await self._client.start_notify(self._uuids.tx_uuid, self._on_ble_notify)

    def _on_ble_notify(self, _sender, data: bytearray):
        # txt = data.decode("utf-8", errors="ignore")
        # self._buf += txt
        # self._notify_event.set()
        print("_on_ble_notify:", data)
        self.on_notify(data)

    async def _find_device(self):
        # If we had a previous address, try fast reconnect by address
        print(1)
        if self._device_addr:
            try:
                dev = await BleakScanner.find_device_by_address(self._device_addr, timeout=1.0)
                if dev:
                    return dev
            except Exception:
                pass

        print(2)
        devices = await BleakScanner.discover(timeout=self._scan_timeout)
        print(devices)

        print(3)
        for d in devices:
            name = (d.name or "")
            if any(name.startswith(p) for p in self._name_prefixes):
                return d

        # Fallback: some platforms don't provide service UUIDs in the discover result reliably,
        # so we don't strictly filter by service UUID here.
        return None

    async def send_command(self, line: str, timeout=60) -> str:
        await self._ensure_connected()
        #await self.send_data_package(line)
        await self.send_data_package(line.encode("utf-8"))

        response = await self.wait_data_package(timeout=timeout)
        # disconnect
        self._client.disconnect()
        # convert bytes to str
        return response.decode("utf-8", errors="ignore")


