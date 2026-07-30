"""
socket.py: UNIX domain socket transport to simulator.

Env vars:
  HITO_SIM_SOCK=/tmp/hito_simulator_transport.sock
"""
from __future__ import annotations
import asyncio
import os
from typing import Optional
from transport import Transport

class UnixSocketTransport(Transport):
    name = "socket"

    def __init__(self, sock_path: 'Optional[str]' = None):
        self.sock_path = sock_path or os.environ.get("HITO_SIM_SOCK", "/tmp/hito_simulator_transport.sock")

    async def is_available(self) -> bool:
        # Cheap check: does path exist and is connectable?
        try:
            reader, writer = await asyncio.open_unix_connection(self.sock_path)
            writer.close()
            try:
                await writer.wait_closed()
            except Exception:
                pass
            return True
        except Exception:
            return False

    async def send_command(self, line: str) -> str:
        reader, writer = await asyncio.open_unix_connection(self.sock_path)
        writer.write((line + "\n").encode("utf-8"))
        await writer.drain()

        resp = await reader.readline()
        writer.close()
        try:
            await writer.wait_closed()
        except Exception:
            pass

        if not resp:
            raise RuntimeError("empty response")
        return resp.decode("utf-8", errors="replace").rstrip("\r\n")
