import pytest

from handshake_stream import HandshakeStream


class RecorderHS(HandshakeStream):
    def __init__(self):
        super().__init__()
        self.writes: list[bytes] = []

    async def _write(self, data: bytes) -> None:
        self.writes.append(data)
        # immediate ACK for every write
        self.on_notify(b"ok")


@pytest.mark.asyncio
async def test_send_data_package_700_bytes():
    hs = RecorderHS()

    payload = bytes(range(256)) * 2 + bytes(range(188))  # 700 bytes exactly
    assert len(payload) == 700

    result = await hs.send_data_package(payload)
    print("send_data_package result:", result)

    # header + 2 chunks
    assert len(hs.writes) == 3

    # --- header ---
    hdr = hs.writes[0]
    assert hdr[0:1] == b"i"
    assert int.from_bytes(hdr[1:5], "little") == 700

    # --- chunk 1 ---
    pkt1 = hs.writes[1]
    assert pkt1[0:1] == b"d"
    assert len(pkt1) == 1 + 505
    assert pkt1[1:] == payload[:505]

    # --- chunk 2 ---
    pkt2 = hs.writes[2]
    assert pkt2[0:1] == b"d"
    assert len(pkt2) == 1 + (700 - 505)
    assert pkt2[1:] == payload[505:]

    # full reconstruction sanity check
    reconstructed = pkt1[1:] + pkt2[1:]
    assert reconstructed == payload

