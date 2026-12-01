# Demo.edge

<!-- tbd. image of the physical end product
-->

![](.images/board.jpg)

```
                     .-------------------------------.
(Edge.Mini)---{PoE}---- W5500 board                  |
                     |     `--{SPI}-- ESP32C6-devkit |
                     `-------------------------------´
                                       `- - {Zigbee network}
```

Physical product that:

- is responsible (coordinator) for a single Zigbee network
- calls out to an outside device ("Demo.mini"), establishing a WebSocket (WS) connection

	- Physical means for this is wired Ethernet.

The "Edge" works as a "whisker" for the `Demo.Mini`, possibly as one of many such devices.

This repo covers:

- firmware for the said system
- wiring for the ESP32-C6 + W5500
- hardware component choices; alternatives

Essentially, this is a *product* repo that brings multiple threads together.


## Requirements

### Hardware

- A devkit, e.g. [ESP32-C6-DevKitM-1](https://docs.espressif.com/projects/esp-dev-kits/en/latest/esp32c6/esp32-c6-devkitm-1/user_guide.html)

- A W5500 board (PoE or without), e.g.

	- [Platypus PP-W5500-POE](https://us-platypus.com/56/?idx=45) (Platypus)

	<!-- #later
	- [Adafruit Wiz5500 breakout board](https://thepihut.com/products/adafruit-wiz5500-ethernet-co-processor-breakout-board) (The Pi Hut)
	-->

- Some breadboard, wire, soldering tin & iron.

### Software

Safest way to develop any software is in a sandbox. The author has prepared [EdgeVM](https://github.com/finalyards/EdgeVM) (its `edge-vm` and `docker-vm` folders, in particular) as a means to:

- develop this, and other similar ones (ESP-IDF, Rust)
- use Docker without installing it on a host

>If you instead choose to develop natively, study the `edge-vm/project.yaml` in the EdgeVM repo to find out what tools are needed, and how to set them up.

### Networking

Connect an Ethernet cable to the Edge device, with:

- access to the outside Internet (`cloudflare.com` is pinged)


<!-- tbd.
**Testing**

- [Wiser Zigbee Door/Window Sensor](https://www.se.com/eg/en/product/CCT591011/window-door-sensor-wiser-white/)
-->

<!-- 
Developed on:

- macOS 27.2
- Lima VM 2.3.0
-->


<!-- #hidden: NOT needed, now that `pki/test` carries pre-made stuff
## Preparation

### TLS credentials (once)

The scenario for Edge is to be in touch with a central PC ("Mini") over a WSS (WS + TLS) connection.

In development, your *host* acts as this WS server.

To test the connection, Edge needs certificates to be created. 

```
% pki/pki.sh ca
% pki/pki.sh server {host ip}
% pki/pki.sh device edge-dev
```

Note! The `ca` creation needs to happen very rarely. **If you recreate the `ca`, all your previous keys and certs become obsolete**. In reality (production), you'd want one `ca` per customer installation.

The keys and certs are created under `pki/out`. During the build, the particular device's key and cert is embedded into the binary.

>Note: For production, a different setup will be needed, where the certificates are placed in a file system, not the binary itself.
-->

## Steps

### Build

```
$ cargo build --release -vv
```

>The `-vv` helps to follow progress, when `esp-idf-sys` downloads gigabytes of tools to your `~/.espressif` folder.
>
>```
>$ du -h -d1 ~/.espressif
>[...]
>4.3G	/home/lima/.espressif
>```


### Run

```
$ cargo run --release -vv
[...]
I (492) demo_edge: Waiting for an IP address...
I (11006) esp_netif_handlers: eth ip: 192.168.50.11, mask: 255.255.255.0, gw: 192.168.50.1
I (11101) demo_edge: We're up! IP: 192.168.50.11
[...]
```


## Tests

### Mutual TLS test against a server

Your host OS (e.g. macOS) can stand in for the "Mini". 

>**Safety note:** The script uses a virtual Python environment; it does not tamper with your main setup.

<p />

❗️**NOTE:** The `pki/test/server.{crt,key}` are done with `192.168.1.105` as the host's URL. You won't be able to use other host at the moment.

#### 1. Host

Get started:

```
% python3 -m venv /tmp/ws_venv
% /tmp/ws_venv/bin/pip install 'websockets>=13'
```

Launch the server:

```
% /tmp/ws_venv/bin/python test_server/ws_echo.py --dir pki/test --port 8765
2026-12-01 15:59:52,690 server listening on 0.0.0.0:8765
2026-12-01 15:59:52,690 listening on wss://0.0.0.0:8765 (mTLS)	
```

(leave it running...)

#### 2. VM

Launch the Edge device, with information about the server.

```
$ WS_URL=wss://192.168.1.105:8765 cargo run --release
```

> Note: Multiple key/cert pairs (for multiple edge devices) can be kept in `pki/out`. Use the same string as in the beginning, when creating the certs.

#### Expected

On the VM:

```
[...]
I (11673) demo_edge::ws_test_client: wss: connected
I (11693) demo_edge::ws_test_client: wss: sent: "hello from Edge"
I (11730) demo_edge::ws_test_client: wss: received: "hello from Edge"
```

On the host:

```
[...]
2026-12-01 19:51:09,767 edge2-dev @ 192.168.1.200 -> 'hello from Edge'
```

## Summary

We now have:

- ESP32-C6 with wired Ethernet connection
- ..using wss (WS + TLS)

This is a building block for a commercial grade Zigbee proxy.

Remaining:

- [ ] Zigbee inclusion
- [ ] message format (defined by `Demo.mini` project)
- [ ] practical field tests! 😄

## References

- ESP-IDF Programming Guide > [Networking APIs > Ethernet](https://docs.espressif.com/projects/esp-idf/en/latest/esp32c6/api-reference/network/esp_eth.html)
- Platypus [PP-W5500-POE](https://us-platypus.com/56/?idx=45) product page

