import math
import pytest

from handshake_stream import HandshakeStream


class RecorderHS(HandshakeStream):
    def __init__(self):
        super().__init__()
        self.writes: list[bytes] = []
        self.ack_count = 0

    async def _write(self, data: bytes) -> None:
        # record what would be sent to the device
        self.writes.append(data)

        # immediately "ACK" each write (device -> client)
        # so send_data_package() can proceed deterministically
        self.ack_count += 1
        self.on_notify(b"ok")


@pytest.mark.asyncio
async def test_send_data_package_sizes_less_exact_half_for_n_1_to_100():
    #ps = HandshakeStream._packet_size
    ps = RecorderHS()._packet_size

    async def run_case(n: int, size: int):
        hs = RecorderHS()
        payload = bytes((i * 37 + n) & 0xFF for i in range(size))  # deterministic

        await hs.send_data_package(payload)

        # writes: 1 header + ceil(size/ps) chunk packets
        expected_chunks = math.ceil(size / ps) if size > 0 else 0
        assert len(hs.writes) == 1 + expected_chunks
        assert hs.ack_count == 1 + expected_chunks

        # header: b"i" + u32le(size)
        hdr = hs.writes[0]
        assert len(hdr) == 5
        assert hdr[0:1] == b"i"
        assert int.from_bytes(hdr[1:5], "little") == size

        # chunk packets
        reconstructed = bytearray()
        for pkt in hs.writes[1:]:
            assert pkt[0:1] == b"d"
            assert 1 <= len(pkt) <= 1 + ps
            reconstructed += pkt[1:]

        assert bytes(reconstructed) == payload

        # check chunk sizing is exactly as expected (except last)
        for i, pkt in enumerate(hs.writes[1:], start=1):
            remaining = size - (len(reconstructed) - (len(pkt) - 1))  # not super useful, just sanity
            # better: explicit expected sizes per packet
        # explicit expected sizes per packet:
        expected_sizes = []
        sent = 0
        while sent < size:
            chunk_len = min(ps, size - sent)
            expected_sizes.append(1 + chunk_len)
            sent += chunk_len

        actual_sizes = [len(pkt) for pkt in hs.writes[1:]]
        assert actual_sizes == expected_sizes

    for n in range(1, 101):
        # "< n packets" => exactly n-1 data packets (ceil(size/ps)=n-1)
        # for n=1, use size=1 so we still have one packet.
        size_less = 1 if n == 1 else (n - 1) * ps

        # "exactly n packets" => size = n*ps
        size_exact = n * ps

        # "n + 0.5 packet" => size = n*ps + ps//2
        size_half = n * ps + ps // 2

        await run_case(n, size_less)
        await run_case(n, size_exact)
        await run_case(n, size_half)

