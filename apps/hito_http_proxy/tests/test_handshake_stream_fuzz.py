# test_handshake_stream_fuzz.py
import asyncio
import hashlib
import random

import pytest

from handshake_stream import HandshakeStream, HandshakeError


class Wire:
    """Deliver each write as exactly one notify (packet boundary preserved)."""

    async def deliver(self, src_name, dst, data: bytes) -> None:
        print(f"[wire] {src_name} -> deliver {len(data)} bytes")
        dst.on_notify(data)


class Endpoint(HandshakeStream):
    """
    One side of the link.

    - `_write()` sends to peer via Wire (1 write == 1 notify).
    - `on_notify()` can auto-ACK incoming 'i'/'d' frames.
    """

    def __init__(self, name: str, *, auto_ack: bool = True):
        super().__init__()
        self.name = name
        self.peer: "Endpoint" | None = None
        self.wire: Wire | None = None
        self._auto_ack = auto_ack

    async def _write(self, data: bytes) -> None:
        assert self.peer is not None
        assert self.wire is not None
        print(f"[{self.name}] WRITE {len(data)} bytes: {data[:8]!r}...")
        await self.wire.deliver(self.name, self.peer, data)

    def on_notify(self, data: bytes) -> None:
        print(f"[{self.name}] NOTIFY {len(data)} bytes: {data[:8]!r}...")
        super().on_notify(data)

        # Protocol requires per-frame ACKs for 'i' and each 'd' packet.
        #if self._auto_ack and data[:1] in (b"i", b"d"):
            # ACK asynchronously so we don't re-enter the sender stack.
        #    asyncio.create_task(self._write(b"ok"))


@pytest.mark.asyncio
async def test_protocol_roundtrip_fuzz():
    """
    End-to-end protocol fuzz (request->ack->response->ack).

    Client:
      send_data_package(req)
      wait_data_package() -> resp

    Device (concurrent task):
      wait_data_package() -> req
      send_data_package(resp)

    Response is a stable function of request (sha256 digest) to assert integrity.
    """
    rnd = random.Random(1337)

    async def run_one(req: bytes):
        wire = Wire()
        client = Endpoint("client", auto_ack=True)
        device = Endpoint("device", auto_ack=True)

        client.peer = device
        device.peer = client
        client.wire = wire
        device.wire = wire

        expected_resp = hashlib.sha256(req).digest()

        async def device_task():
            got = await device.wait_data_package(timeout=2.0, chunk_timeout=0.5)
            assert got == req
            await device.send_data_package(expected_resp)

        async def client_task():
            await client.send_data_package(req)
            resp = await client.wait_data_package(timeout=2.0, chunk_timeout=0.5)
            assert resp == expected_resp

        await asyncio.gather(device_task(), client_task())

    # Iterate a bunch of sizes, including boundaries around packet_size.
    #ps = HandshakeStream.packet_size
    ps = HandshakeStream()._packet_size
    sizes = (
        [0, 1, 2, ps - 1, ps, ps + 1, 2 * ps - 1, 2 * ps, 2 * ps + 1, 700]
        + [rnd.randint(0, 6_000) for _ in range(120)]
    )

    for sz in sizes:
        req = (
            rnd.randbytes(sz)
            if hasattr(rnd, "randbytes")
            else bytes(rnd.getrandbits(8) for _ in range(sz))
        )
        await run_one(req)


@pytest.mark.asyncio
async def test_missing_ack_header_times_out():
    """If receiver doesn't ACK header, sender must stall (we time-bound with asyncio.wait_for)."""
    wire = Wire()
    sender = Endpoint("sender", auto_ack=True)
    receiver = Endpoint("receiver", auto_ack=False)  # <-- no ACKs

    sender.peer = receiver
    receiver.peer = sender
    sender.wire = wire
    receiver.wire = wire

    with pytest.raises(asyncio.TimeoutError):
        await asyncio.wait_for(sender.send_data_package(b"hello"), timeout=0.05)


@pytest.mark.asyncio
async def test_err_ack_raises_handshake_error():
    """If device responds with err..., send_data_package must raise HandshakeError."""

    class ErrAckEndpoint(Endpoint):
        def on_notify(self, data: bytes) -> None:
            HandshakeStream.on_notify(self, data)  # call base without Endpoint auto-ack
            # send err ack for the first frame only
            if data[:1] in (b"i", b"d"):
                asyncio.create_task(self._write(b"errnope"))

    wire = Wire()
    client = Endpoint("client", auto_ack=True)
    device = ErrAckEndpoint("device", auto_ack=False)  # custom ack behavior

    client.peer = device
    device.peer = client
    client.wire = wire
    device.wire = wire

    with pytest.raises(HandshakeError) as e:
        await client.send_data_package(b"abc")

    assert "nope" in str(e.value)

