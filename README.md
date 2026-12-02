# Demo.edge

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
- calls out to an outside device ("Mini"), establishing a WebSocket (WS) connection

	- Physical means for this is wired Ethernet.
	- In development, your host acts as this counterpart (see: Testing).

This repo covers:

- firmware for the said system
- wiring for the ESP32-C6 + W5500
	- hardware component choices; alternatives

Essentially, this is a **product repo** that brings multiple technical aspects together.


## Requirements

### Hardware

- A devkit, e.g. [ESP32-C6-DevKitM-1](https://docs.espressif.com/projects/esp-dev-kits/en/latest/esp32c6/esp32-c6-devkitm-1/user_guide.html)
- A W5500 board, e.g.

	- [Platypus PP-W5500-POE](https://us-platypus.com/56/?idx=45) (Platypus)

	<!-- #later
	- [Adafruit Wiz5500 breakout board](https://thepihut.com/products/adafruit-wiz5500-ethernet-co-processor-breakout-board) (The Pi Hut)
	-->
- Some protoboard, wire, soldering tin & iron.


### Software

Safest way to develop any software is in a sandbox. The author has prepared [EdgeVM](https://github.com/finalyards/EdgeVM) (its `edge-vm` folder, in particular) as a means to:

- develop this, and other similar projects (ESP-IDF, Rust)
- have an AI sandbox so you don't need to trust the agent harness's safety measures
- with code sharing to your host environment (e.g. macOS); allowing use of a host-side IDE, git etc.

If you instead choose to develop natively, study `edge-vm/project.yaml` in the EdgeVM repo to find out what tools are needed, and how to set them up.

### Networking

Connect an Ethernet cable to the Edge device, with:

- access to the same network where your host (development account) is. We'll use your host as a test server.

### Testing

To reach your host, two things need to be done.

#### 1. Create a host-specific certificate

```
% tools/prep-host.sh
Host IP: 192.168.1.105  Use it? [Y/n/<other IP>] 
✅ tmp/certs/server.{crt,key}  (SAN: IP:192.168.1.105)
✅ tmp/server.url  (wss://192.168.1.105:5678)
```

#### 2. Virtual Python environment

We'll run a Web Socket service on the host. To not disturb your existing Python setup, a virtual environment is created.

```
% python3 -m venv /tmp/ws_venv
% /tmp/ws_venv/bin/pip install 'websockets>=13'
```

>The name `ws_venv` is fully yours to decide. Once you are done with the tests, you can remove the environment by removing its `/tmp/ws_venv` folder.

Later, we'll use this for running the test service.


<!-- tbd.
**Testing**

- [Wiser Zigbee Door/Window Sensor](https://www.se.com/eg/en/product/CCT591011/window-door-sensor-wiser-white/)
-->

<!-- 
Developed on:

- macOS 27.2
- Lima VM 2.3.0
-->


## Steps

### Build

```
$ cargo build --release -vv
```

>Note: The `-vv` helps to follow progress, when `esp-idf-sys` downloads gigabytes of tools to your `~/.espressif` folder.

## Tests

### Running - TLS test against a server

Launch a WSS (WS+TLS) server:

```
% /tmp/ws_venv/bin/python test_server/ws_echo.py
2026-12-01 15:59:52,690 server listening on 0.0.0.0:5678
2026-12-01 15:59:52,690 listening on wss://0.0.0.0:5678 (mTLS)	
```

Leave it running...

Launch the Edge device:

```
$ cargo run --release
```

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

- ESP32-C6 
- ..with wired Ethernet connection
- ..using wss (WS + TLS)

This is a building block for a commercial grade Zigbee proxy.

Remaining:

- [ ] Zigbee inclusion
- [ ] message format (defined by `Demo.mini` project)
- [ ] practical field tests! 😄

## References

- ESP-IDF Programming Guide > [Networking APIs > Ethernet](https://docs.espressif.com/projects/esp-idf/en/latest/esp32c6/api-reference/network/esp_eth.html)
- Platypus [PP-W5500-POE](https://us-platypus.com/56/?idx=45) product page

