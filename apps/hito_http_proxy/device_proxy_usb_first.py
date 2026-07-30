#!/usr/bin/env python3
import asyncio
import base64
import json
import os
from fastapi import FastAPI, Request
from fastapi.responses import JSONResponse
from rich.console import Console

# Optional USB-serial transport (requires: pip install pyserial)
try:
    import serial  # type: ignore
    from serial.tools import list_ports  # type: ignore
except Exception:
    serial = None
    list_ports = None

SIM_SOCK = "/tmp/hito_simulator_transport.sock"

# Prefer talking to a physical device over USB-serial when present.
# Match by VID:PID and (optionally) product/description containing the name.
USB_VID = int(os.environ.get("HITO_USB_VID", "0x4170"), 0)
USB_PID = int(os.environ.get("HITO_USB_PID", "0x2007"), 0)
USB_NAME_CONTAINS = os.environ.get("HITO_USB_NAME_CONTAINS", "hito.root")
USB_BAUD = int(os.environ.get("HITO_USB_BAUD", "115200"))
USB_TIMEOUT_S = float(os.environ.get("HITO_USB_TIMEOUT", "2.0"))

app = FastAPI()

console = Console()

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
        # common: {"__ab": "..."} or {"data":[...]} or {"0":12,"1":34,...}
        if "__ab" in x:
            return b64u_dec(x["__ab"])
        if "data" in x:
            return norm_bytes(x["data"])
        try:
            items = sorted(((int(k), v) for k, v in x.items()), key=lambda kv: kv[0])
            return bytes(int(v) & 0xFF for _, v in items)
        except Exception:
            return json.dumps(x, separators=(",", ":")).encode("utf-8")
    return json.dumps(x, separators=(",", ":")).encode("utf-8")


def deep_get(d, path, default=None):
    cur = d
    for k in path.split("."):
        if not isinstance(cur, dict) or k not in cur:
            return default
        cur = cur[k]
    return cur


def unwrap_ab(x):
    # Your extension wraps ArrayBuffer as {"__ab": "<base64url>"}
    if isinstance(x, dict) and "__ab" in x:
        return x["__ab"]
    return x


def _matches_device_id(port, device_id: str) -> bool:
    # device_id examples: '4170:2007', '0x4170:0x2007'
    try:
        a, b = device_id.split(":", 1)
        vid = int(a, 0)
        pid = int(b, 0)
    except Exception:
        return False

    p_vid = getattr(port, "vid", None)
    p_pid = getattr(port, "pid", None)
    if p_vid is not None and p_pid is not None:
        return (p_vid == vid) and (p_pid == pid)

    hwid = (getattr(port, "hwid", "") or "").upper()
    needle = f"VID:PID={vid:04X}:{pid:04X}"
    return needle in hwid


def find_usb_serial_port(device_id: str | None = None, name: str | None = None) -> str | None:
    """Return a /dev/* path for the first matching USB serial device on macOS."""
    if list_ports is None:
        return None

    name_lc = (name or USB_NAME_CONTAINS or "").lower()
    preferred = None
    fallback = None

    for p in list_ports.comports():
        # p.device is like '/dev/cu.usbmodemXXXX' on macOS
        dev = getattr(p, "device", None)
        if not dev:
            continue

        # Match by explicit device_id (VID:PID)
        if device_id and _matches_device_id(p, device_id):
            fallback = dev

        # Match by configured VID/PID
        p_vid = getattr(p, "vid", None)
        p_pid = getattr(p, "pid", None)
        if p_vid is not None and p_pid is not None and p_vid == USB_VID and p_pid == USB_PID:
            fallback = dev

        # Match by name/description/manufacturer (best-effort)
        desc = (getattr(p, "description", "") or "").lower()
        prod = (getattr(p, "product", "") or "").lower()
        mfg = (getattr(p, "manufacturer", "") or "").lower()
        if name_lc and (name_lc in desc or name_lc in prod or name_lc in mfg):
            fallback = dev

        # Prefer /dev/cu.* on macOS (call-out devices) over /dev/tty.*
        if fallback and "/dev/cu." in fallback:
            preferred = fallback
            break

    return preferred or fallback


async def usb_call_line(line: str, device_id: str | None = None, name: str | None = None) -> str:
    """Send a single line over USB-serial and read a single line response."""
    if serial is None:
        raise RuntimeError("pyserial not installed")

    port_path = find_usb_serial_port(device_id=device_id, name=name)
    if not port_path:
        raise RuntimeError("USB device not found")

    def _do() -> str:
        ser = serial.Serial(
            port=port_path,
            baudrate=USB_BAUD,
            timeout=USB_TIMEOUT_S,
            write_timeout=USB_TIMEOUT_S,
        )
        try:
            ser.write((line + "\n").encode("utf-8"))
            ser.flush()
            resp = ser.readline()
            if not resp:
                raise RuntimeError("USB device returned empty response")
            return resp.decode("utf-8").rstrip("\n")
        finally:
            try:
                ser.close()
            except Exception:
                pass

    return await asyncio.to_thread(_do)


async def call_line_prefer_usb(line: str) -> str:
    """Try USB-serial first, then fall back to the simulator UNIX socket."""
    try:
        return await usb_call_line(line, device_id=f"{USB_VID:04x}:{USB_PID:04x}", name=USB_NAME_CONTAINS)
    except Exception as e:
        console.log(f"USB path failed, falling back to simulator: {e}")
        return await sim_call_line(line)


async def sim_call_line(line: str) -> str:
    reader, writer = await asyncio.open_unix_connection(SIM_SOCK)
    writer.write((line + "\n").encode("utf-8"))
    await writer.drain()

    resp = await reader.readline()
    writer.close()
    try:
        await writer.wait_closed()
    except Exception:
        pass

    if not resp:
        raise RuntimeError("Simulator returned empty response")
    return resp.decode("utf-8").rstrip("\r\n")


def decode_sim_response(resp_line: str):
    if resp_line.startswith("OK:"):
        payload_b64u = resp_line[3:]
        # payload = json.loads(b64u_dec(payload_b64u).decode("utf-8"))
        payload = json.loads(payload_b64u)
        return ("ok", payload)

    if resp_line.startswith("ERR:"):
        # ERR:<code>:<msg_b64u>
        try:
            _, code, msg_b64u = resp_line.split(":", 2)
        except ValueError:
            return ("err", {"error": "InternalError", "message": "Bad ERR frame"})
        msg = b64u_dec(msg_b64u).decode("utf-8", "replace")
        return ("err", {"error": code or "InternalError", "message": msg})

    return ("err", {"error": "InternalError", "message": "Bad response framing"})


@app.post("/webauthn/create")
async def webauthn_create(req: Request):
    body = await req.json()

    console.log(body)

    pk = deep_get(body, "options.publicKey", {}) or {}
    rp_id = deep_get(pk, "rp.id") or body.get("rpId") or "localhost"

    challenge = unwrap_ab(pk.get("challenge") or body.get("challenge"))
    challenge_bytes = norm_bytes(challenge)

    #rp_b64u = b64u_enc(rp_id.encode("utf-8"))
    ch_b64u = b64u_enc(challenge_bytes)

    line = f"hito.webauthn.create {rp_id} {ch_b64u}"
    resp_line = await call_line_prefer_usb(line)

    kind, payload = decode_sim_response(resp_line)
    if kind == "err":
        return JSONResponse(payload, status_code=400)

    console.log(payload)
    return JSONResponse(payload)


@app.post("/webauthn/get")
async def webauthn_get(req: Request):
    body = await req.json()
    console.log(body)

    pk = deep_get(body, "options.publicKey", {}) or {}
    rp_id = deep_get(pk, "rp.id") or deep_get(pk, "rpId") or body.get("rpId") or "localhost"

    challenge = unwrap_ab(pk.get("challenge") or body.get("challenge"))
    challenge_bytes = norm_bytes(challenge)

    allow = (
        deep_get(body, "options.publicKey.allowCredentials")
        or deep_get(body, "publicKey.allowCredentials")
        or []
    )

    allowed_b64u = []
    for c in allow:
        if isinstance(c, dict):
            cid = unwrap_ab(c.get("id"))
            if cid is not None:
                cid_bytes = norm_bytes(cid)
                allowed_b64u.append(b64u_enc(cid_bytes))

    #rp_b64u = b64u_enc(rp_id.encode("utf-8"))
    ch_b64u = b64u_enc(challenge_bytes)

    allow_part = "..".join(allowed_b64u)
    # Keep the final ':' even if empty list
    line = f"hito.webauthn.get {rp_id} {ch_b64u} {allow_part}"

    resp_line = await call_line_prefer_usb(line)
    kind, payload = decode_sim_response(resp_line)
    if kind == "err":
        return JSONResponse(payload, status_code=400)

    console.log(payload)
    return JSONResponse(payload)


# Run:
#   pip install fastapi uvicorn
#   uvicorn server:app --host 127.0.0.1 --port 8765
