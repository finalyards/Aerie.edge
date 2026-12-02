#!/usr/bin/env python3
"""
wss echo server with mutual TLS, standing in for the "Mini" during development.

Clients must present a certificate signed by the test CA ('test/ca.crt'); others are rejected
during the TLS handshake.

Setup (on the machine running this; e.g. macOS host):
    $ tools/prep-host.sh            # creates 'tmp/certs/server.{crt,key}' and 'tmp/server.url'
    $ python3 -m venv /tmp/ws_venv
    $ /tmp/ws_venv/bin/pip install 'websockets>=13'

Run:
    $ /tmp/ws_venv/bin/python test_server/ws_echo.py

Files (relative to the repo root):
    test/ca.crt                     CA that client (device) certs must chain to
    tmp/certs/server.{crt,key}      this server's cert + key
    tmp/server.url                  "wss://{ip}:{port}"; the port is listened on (all interfaces)
"""
import asyncio
import logging
import pathlib
import re
import ssl
import sys

from websockets.asyncio.server import serve
from websockets.exceptions import ConnectionClosedError


def peer_cn(ws) -> str:
    ssl_obj = ws.transport.get_extra_info("ssl_object")
    cert = ssl_obj.getpeercert() if ssl_obj else None
    if not cert:
        return "?"
    for rdn in cert.get("subject", ()):
        for key, value in rdn:
            if key == "commonName":
                return value
    return "?"


async def handler(ws):
    who = f"{peer_cn(ws)} @ {ws.remote_address[0]}"
    logging.info("connected: %s", who)
    try:
        async for msg in ws:
            logging.info("%s -> %r", who, msg)
            await ws.send(msg)
    except ConnectionClosedError as e:
        # Abnormal close. Typically: the device was reset/reflashed while connected, and the
        # keepalive ping timed out on the half-open connection. Not worth a traceback.
        close = e.sent or e.rcvd
        why = f"{close.code} {close.reason}" if close else "no close frame"
        logging.info("connection lost: %s (%s)", who, why)
    finally:
        logging.info("disconnected: %s", who)


ROOT = pathlib.Path(__file__).resolve().parent.parent
CA_CRT = ROOT / "test/ca.crt"
SERVER_CRT = ROOT / "tmp/certs/server.crt"
SERVER_KEY = ROOT / "tmp/certs/server.key"
URL_FILE = ROOT / "tmp/server.url"


def port_from_url_file() -> int:
    m = re.search(r'"wss://[^":/]+:(\d+)"', URL_FILE.read_text())
    if not m:
        sys.exit(f"❗️ No 'wss://{{ip}}:{{port}}' in '{URL_FILE}'")
    return int(m.group(1))


async def main():
    missing = [p for p in (CA_CRT, SERVER_CRT, SERVER_KEY, URL_FILE) if not p.exists()]
    if missing:
        sys.exit("❗️ Missing: " + ", ".join(str(p.relative_to(ROOT)) for p in missing)
                 + "\n   Run 'tools/prep-host.sh' first.")

    port = port_from_url_file()

    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.minimum_version = ssl.TLSVersion.TLSv1_2
    ctx.load_cert_chain(SERVER_CRT, SERVER_KEY)
    ctx.load_verify_locations(CA_CRT)
    ctx.verify_mode = ssl.CERT_REQUIRED     # mutual TLS: no client cert -> no connection

    async with serve(handler, "0.0.0.0", port, ssl=ctx):
        logging.info("listening on wss://0.0.0.0:%d (mTLS)", port)
        await asyncio.get_running_loop().create_future()   # run forever


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(asctime)s %(message)s")
    # Show rejected handshakes (e.g. missing/foreign client cert).
    logging.getLogger("websockets.server").setLevel(logging.INFO)
    asyncio.run(main())
