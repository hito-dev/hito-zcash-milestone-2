"""
transport.py: transport interface for talking to the device.

All transports are line-based:
  - send one JSON line (utf-8, newline-terminated)
  - read one response line (utf-8)
"""
from __future__ import annotations
from abc import ABC, abstractmethod

class Transport(ABC):
    name: str

    @abstractmethod
    async def is_available(self) -> bool:
        ...

    @abstractmethod
    async def send_command(self, line: str, timeout=60) -> str:
        ...

# Transport Errors
