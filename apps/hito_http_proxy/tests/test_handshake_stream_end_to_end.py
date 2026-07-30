import asyncio
import random
import pytest

from handshake_stream import HandshakeStream


class Wire:
    """
    In-memory duplex wire with fragmentation + debug output.
    """
    def __init__(self, rnd_seed: int = 123):
        self.rnd = random.Random(rnd_seed)

    async def deliver(self, src_name: str, dst, data: bytes):
        i = 0
        print(f"[wire] {src_name} -> deliver {len(data)} bytes")
        dst.on_notify(data)
        # while i < len(data):
        #     n = self.rnd.randint(1, min(40, len(data) - i))
        #     chunk = data[i : i + n]
        #     print(f"[wire]   fragment {len(chunk)} bytes: {chunk[:8]!r}...")
        #     dst.on_notify(chunk)
        #     i += n
        #     if self.rnd.random() < 0.35:
        #         await asyncio.sleep(self.rnd.random() * 0.002)


class DuplexEndpoint(HandshakeStream):
    def __init__(self, name: str):
        super().__init__()
        self.name = name
        self.peer = None
        self.wire = None

    async def _write(self, data: bytes) -> None:
        print(f"[{self.name}] WRITE {len(data)} bytes: {data[:8]!r}...")
        await self.wire.deliver(self.name, self.peer, data)

    def on_notify(self, data: bytes) -> None:
        print(f"[{self.name}] NOTIFY {len(data)} bytes: {data[:8]!r}...")
        super().on_notify(data)


@pytest.mark.asyncio
async def test_end_to_end_700_bytes_with_debug():

    client = DuplexEndpoint("client")
    device = DuplexEndpoint("device")
    client.peer = device
    device.peer = client

    wire = Wire(rnd_seed=1337)
    client.wire = wire
    device.wire = wire

    # 700-byte request
    req = bytes(range(256)) * 2 + bytes(range(188))
    assert len(req) == 700

    async def client_task():
        print("\n=== CLIENT SEND REQUEST ===")
        await client.send_data_package(req)

        print("\n=== CLIENT WAIT RESPONSE ===")
        resp = await client.wait_data_package(timeout=2.0, chunk_timeout=0.5)

        print(f"\n[client] RESPONSE RECEIVED: {resp!r}")
        assert resp == b"resp:700"

    async def device_task():
        print("[device] wait request")
        got = await device.wait_data_package(timeout=2.0, chunk_timeout=0.5)
        print(f"[device] got request: {len(got)} bytes")

        # respond (device also uses send_data_package, so it will wait for ACKs
        # from client; client auto-ACKs in on_notify)
        resp = b"resp:" + str(len(got)).encode()
        print(f"[device] send response: {resp!r}")
        await device.send_data_package(resp)

    await asyncio.gather(device_task(), client_task())

