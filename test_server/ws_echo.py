#!/usr/bin/env python3
"""
wss echo server with mutual TLS, standing in for the "Mini" during development.

Clients must present a certificate signed by our CA ('pki/out/ca.crt'); others are rejected
during the TLS handshake.

Setup (on the machine running this; e.g. macOS host):
    $ python3 -m venv /tmp/ws_venv
    $ /tmp/ws_venv/bin/pip install 'websockets>=13'

Run:
    $ /tmp/ws_venv/bin/python test_server/ws_echo.py --dir pki/out [--host 0.0.0.0] [--port 8765]

Needs from '--dir': ca.crt, server.crt, server.key  (see 'pki/pki.sh')
"""
import argparse
import asyncio
import logging
import pathlib
import ssl

from websockets.asyncio.server import serve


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
    finally:
        logging.info("disconnected: %s", who)


async def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--dir", default="../pki/out", type=pathlib.Path, help="folder with ca.crt, server.crt, server.key")
    ap.add_argument("--host", default="0.0.0.0")
    ap.add_argument("--port", default=8765, type=int)
    args = ap.parse_args()

    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.minimum_version = ssl.TLSVersion.TLSv1_2
    ctx.load_cert_chain(args.dir / "server.crt", args.dir / "server.key")
    ctx.load_verify_locations(args.dir / "ca.crt")
    ctx.verify_mode = ssl.CERT_REQUIRED     # mutual TLS: no client cert -> no connection

    async with serve(handler, args.host, args.port, ssl=ctx):
        logging.info("listening on wss://%s:%d (mTLS)", args.host, args.port)
        await asyncio.get_running_loop().create_future()   # run forever


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(asctime)s %(message)s")
    # Show rejected handshakes (e.g. missing/foreign client cert).
    logging.getLogger("websockets.server").setLevel(logging.INFO)
    asyncio.run(main())
