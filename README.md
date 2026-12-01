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
I (11102) demo_edge: TEST: fetching a page...
I (12608) demo_edge: Got it! HTTP status: 200
```


## Test


*tbd.*

## References

- ESP-IDF Programming Guide > [Networking APIs > Ethernet](https://docs.espressif.com/projects/esp-idf/en/latest/esp32c6/api-reference/network/esp_eth.html)
- Platypus [PP-W5500-POE](https://us-platypus.com/56/?idx=45) product page

