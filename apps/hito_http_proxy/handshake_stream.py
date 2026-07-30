"""
HandshakeStream
================

Minimal framed transport for request/response handshakes.

Protocol (byte-oriented):

Client → Device
----------------
i <u32le size>          upload header (total payload size)
d <bytes...>            payload chunk (repeat until size sent)

Device → Client
----------------
ok <optional text>      ACK success (text length <= packet_size - 1)
err <optional text>     ACK failure (text length <= packet_size - 1)

Notes:
- No newlines, no JSON, no implicit framing.
- All parsing is byte-based.
- connect / disconnect handled at a higher level.
- Incoming data must be fed via `on_notify(data: bytes)`.

Public API:
- send_data_package(payload: bytes) -> None
- wait_data_package(...) -> bytes
- wait_ack(...) -> (ok: bool, desc: str)
"""

import asyncio
import time
from typing import Optional
import logging

logging.basicConfig(level=logging.DEBUG, datefmt='%H:%M:%S',
                    format='[%(asctime)s.%(msecs)03d] %(levelname)s:%(name)s: %(message)s')
logging.getLogger('bleak').setLevel(logging.INFO)

class HandshakeError(RuntimeError):
    pass


class HandshakeStream:

    def __init__(self, packet_size=505):
        self._buf = b""
        self._lock = asyncio.Lock()
        self._packet_size = packet_size

        self._ack_event = asyncio.Event()
        self._ack_value: Optional[tuple[bool, str]] = None

        self._data_event = asyncio.Event()

    # ---------------------------------------------------------------------
    # Incoming data hook
    # ---------------------------------------------------------------------

    def on_notify(self, data: bytes) -> None:
        """
        Call this from BLE notify
        """
        self._buf += data
        self._data_event.set()

        self._try_parse_ack()

    # ---------------------------------------------------------------------
    # ACK handling
    # ---------------------------------------------------------------------

    def _try_parse_ack(self) -> None:
        if self._ack_value is not None:
            return

        if self._buf.startswith(b"ok"):
            desc = self._buf[2:].decode(errors="ignore")
            self._buf = b""
            self._ack_value = (True, desc)
            self._ack_event.set()

        elif self._buf.startswith(b"err"):
            desc = self._buf[3:].decode(errors="ignore")
            self._buf = b""
            self._ack_value = (False, desc)
            self._ack_event.set()

    async def wait_ack(self, timeout: float = 5.0) -> tuple[bool, str]:
        try:
            await asyncio.wait_for(self._ack_event.wait(), timeout)
        except asyncio.TimeoutError:
            raise HandshakeError("ack timeout")

        ok, desc = self._ack_value
        self._ack_value = None
        self._ack_event.clear()

        if not ok:
            raise HandshakeError(desc or "device error")

        return ok, desc

    # ---------------------------------------------------------------------
    # Sending
    # ---------------------------------------------------------------------

    async def send_data_package(self, payload: bytes) -> None:
        async with self._lock:
            size = len(payload)

            # reset state
            self._buf = b""
            self._ack_value = None
            self._ack_event.clear()

            # 1) header
            hdr = bytearray(5)
            hdr[0] = ord("i")
            hdr[1] = (size >> 0) & 0xFF
            hdr[2] = (size >> 8) & 0xFF
            hdr[3] = (size >> 16) & 0xFF
            hdr[4] = (size >> 24) & 0xFF

            await self._write(bytes(hdr))
            await self.wait_ack()
            logging.debug(f"[handshake] SENT HEADER, size={size}")

            # 2) chunks
            sent = 0
            while sent < size:
                chunk_len = min(self._packet_size, size - sent)
                pkt = b"d" + payload[sent : sent + chunk_len]
                await self._write(pkt)
                await self.wait_ack()
                sent += chunk_len
                logging.debug("[handshake] SENT CHUNK, sent=%d/%d", sent, size)

    # ---------------------------------------------------------------------
    # Receiving
    # ---------------------------------------------------------------------

    async def wait_data_package(
        self,
        timeout: float = 60.0,
        chunk_timeout: float = 5,
    ) -> bytes:
        """
        Wait until device sends a full response package.

        Assumes device mirrors the same protocol:
        - i<size>
        - d<chunks>
        """
        deadline      = time.monotonic() + timeout
        last_progress = time.monotonic()

        expected_size: Optional[int] = None
        received = bytearray()

        while time.monotonic() < deadline:
            try:
                await asyncio.wait_for(self._data_event.wait(), 0.05)
            except asyncio.TimeoutError:
                pass
            self._data_event.clear()

            if self._buf:
                last_progress = time.monotonic()

            # parse header
            if expected_size is None and len(self._buf) >= 5 and self._buf[0:1] == b"i":
                expected_size = int.from_bytes(self._buf[1:5], "little")
                logging.debug(f"[handshake] RESPONSE HEADER received, expected={expected_size}")
                await self._write("ok".encode())
                self._buf = self._buf[5:]

            if expected_size == 0:
                return bytes(received)

            # parse chunks
            while expected_size is not None and self._buf.startswith(b"d"):
                if len(self._buf) < 2:
                    break

                chunk = self._buf[1:]
                take = min(len(chunk), expected_size - len(received))
                received += chunk[:take]
                self._buf = self._buf[1 + take :]
                await self._write("ok".encode())

                if len(received) == expected_size:
                    # await self._write("ok".encode())
                    logging.debug("[handshake] RESPONSE complete, received=%d/%d",
                                  len(received), expected_size)
                    return bytes(received)

            if expected_size == 0:
                wait_timeout = timeout
            else:
                wait_timeout = chunk_timeout
            if time.monotonic() - last_progress > wait_timeout:
                await self._write("err chunk_timeout".encode())
                logging.warn("[handshake] RESPONSE chunk timeout")
                raise HandshakeError("no data progress")

        await self._write("err data_timeout".encode())
        logging.debug("[handshake] RESPONSE total timeout")
        raise HandshakeError("data timeout")

    # ---------------------------------------------------------------------
    # Transport hooks (must be implemented)
    # ---------------------------------------------------------------------

    async def _write(self, data: bytes) -> None:
        raise NotImplementedError

