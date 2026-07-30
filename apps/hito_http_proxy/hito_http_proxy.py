#!/usr/bin/env python3
"""
hito_http_proxy: HTTP -> device proxy with pluggable transports.

Default transport order: usb_serial,socket
Run:
  uvicorn hito_http_proxy:app --host 127.0.0.1 --port 8765

Or:
  python3 hito_http_proxy.py --host 127.0.0.1 --port 8765 --transport usb_serial,socket
"""
import base64
import json
import os
import argparse
import traceback
from typing import Any, Dict, List, Optional, Tuple

from fastapi import FastAPI, Request
from fastapi.responses import JSONResponse
from rich.console import Console

from transport import Transport
from usb_serial_transport import UsbSerialTransport
from socket_transport import UnixSocketTransport
from bluetooth_transport import BluetoothTransport

console = Console()
app = FastAPI()

# ----- b64url helpers -----
def b64u_enc(b: bytes) -> str:
    return base64.urlsafe_b64encode(b).rstrip(b"=").decode("ascii")


def b64u_dec(s: str) -> bytes:
    if isinstance(s, bytes):
        s = s.decode("ascii")
    pad = "=" * ((4 - (len(s) % 4)) % 4)
    return base64.urlsafe_b64decode(s + pad)


def norm_bytes(x):
    """
    Accept base64url string, hex string, list[int], dict-ish from JS,
    bytes/bytearray, etc. Return bytes.
    """
    if x is None:
        return b""
    if isinstance(x, (bytes, bytearray)):
        return bytes(x)
    if isinstance(x, str):
        # base64url first, then hex, then utf-8
        try:
            return b64u_dec(x)
        except Exception:
            try:
                return bytes.fromhex(x)
            except Exception:
                return x.encode("utf-8")
    if isinstance(x, list):
        return bytes(int(i) & 0xFF for i in x)
    if isinstance(x, dict):
        # common: {"__ab": "..."} or {"type":"Buffer","data":[...]}
        if "__ab" in x:
            return b64u_dec(x["__ab"])
        if "data" in x and isinstance(x["data"], list):
            return bytes(int(i) & 0xFF for i in x["data"])
        # webauthn-ish: {"0":..,"1":..}
        try:
            keys = list(x.keys())
            if keys and all(str(k).isdigit() for k in keys):
                return bytes(int(x[str(i)]) & 0xFF for i in range(len(keys)))
        except Exception:
            pass
        return json.dumps(x).encode("utf-8")
    return str(x).encode("utf-8")

def deep_get(d, path, default=None):
    cur = d
    for k in path.split("."):
        if not isinstance(cur, dict) or k not in cur:
            return default
        cur = cur[k]
    return cur

def unwrap_ab(x):
    # JS sometimes wraps ArrayBuffer as {"__ab": "<base64url>"}
    if isinstance(x, dict) and "__ab" in x:
        return x["__ab"]
    return x


def decode_device_response(resp_line: str):
    """
    Expected format (same as simulator):
      OK:<base64url(json)>
      ERR:<msg>
    """
    if resp_line.startswith("OK:"):
        payload_b64u = resp_line[3:]
        try:
            payload = json.loads(b64u_dec(payload_b64u).decode("utf-8"))
        except Exception:
            # some device firmwares may already send raw JSON (not b64u)
            payload = json.loads(payload_b64u)
        return True, payload
    if resp_line.startswith("ERR:"):
        return False, {"error": resp_line[4:]}
    # Try parse JSON directly
    try:
        return True, json.loads(resp_line)
    except Exception:
        return False, {"error": f"Unrecognized device response: {resp_line}"}


class TransportChain:
    def __init__(self, transports: List[Transport]):
        self.transports = transports

    async def send_command(self, line: str) -> Tuple[str, str]:
        """
        Try each transport in order. Return (transport_name, response_line).
        Raises if all fail.
        """
        last_err: Optional[Exception] = None
        for t in self.transports:
            try:
                # print("Trying transport:", t.name)
                if not await t.is_available():
                    continue
                print("Using transport:", t.name)
                print(f"payload: [{line}]")
                resp = await t.send_command(line)
                return t.name, resp
            except Exception as e:
                traceback.print_exc()
                last_err = e
                continue
        raise RuntimeError(f"All transports failed. Last error: {last_err!r}")


TRANSPORTS = {}

def build_transports(order_csv: str) -> List[Transport]:
    order = [x.strip() for x in order_csv.split(",") if x.strip()]
    # Defaults match your earlier requirement: usb first, socket second
    if not order:
        order = ["usb_serial", "socket", "bluetooth"]

    registry: Dict[str, Transport] = {
        "usb_serial": UsbSerialTransport(),
        "bluetooth": BluetoothTransport(),
        "socket": UnixSocketTransport(sock_path=os.environ.get("HITO_SIM_SOCK", "/tmp/hito_simulator_transport.sock")),
        # placeholder: "bluetooth": BluetoothTransport(...)
    }

    unknown = [x for x in order if x not in registry]
    if unknown:
        raise SystemExit(f"Unknown transport(s): {unknown}. Known: {sorted(registry.keys())}")

    for x in order:
        console.log(f"Using transport: {x}")
        TRANSPORTS[x] = registry[x]

    return [registry[x] for x in order]


# Default chain (used when running via uvicorn import)
_DEFAULT_TRANSPORT_ORDER = os.environ.get("HITO_TRANSPORT", "usb_serial,socket,bluetooth")
_chain = TransportChain(build_transports(_DEFAULT_TRANSPORT_ORDER))

@app.on_event("startup")
async def startup():
    bt = TRANSPORTS.get("bluetooth")
    if bt:
        await bt.start_scanner()


async def send_to_device(payload: Dict[str, Any]) -> Dict[str, Any]:
    # Envelope sent to device/simulator: one-line JSON
    tname, resp_line = await _chain.send_command(payload)

    ok, decoded = decode_device_response(resp_line)
    if not ok:
        raise RuntimeError(f"Device error via {tname}: {decoded.get('error')}")
    decoded["_transport"] = tname
    return decoded


#@app.get("/hito/v1/send/")
@app.api_route("/hito/v1/send/", methods=["GET", "POST"])
async def hito_v1_send(req: Request):
    # command sent as get or post parameter "command"
    command = req.query_params.get("command")

    try:
        resp = await send_to_device(command)
        return JSONResponse(resp)
    except Exception as e:
        traceback.print_exc()
        console.print(f"[red]get error:[/red] {e!r}")
        return JSONResponse({"error": str(e)}, status_code=500)


def _rebuild_chain(transport_order: str):
    global _chain
    _chain = TransportChain(build_transports(transport_order))


def main():
    parser = argparse.ArgumentParser(description="Hito HTTP -> device proxy")
    parser.add_argument("--host", default="127.0.0.1")
    parser.add_argument("--port", type=int, default=8787)
    parser.add_argument(
        "--transport",
        default=_DEFAULT_TRANSPORT_ORDER,
        help="Comma-separated transport priority list. Example: usb_serial,socket",
    )
    args = parser.parse_args()

    _rebuild_chain(args.transport)

    import uvicorn  # local import so module import stays light

    uvicorn.run("hito_http_proxy:app", host=args.host, port=args.port, reload=True)


if __name__ == "__main__":
    main()
