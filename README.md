# `Den.edge`

<!-- tbd. image of the physical end product
-->

```
(Mini)     |-------------------------------|
  `--{PoE}--(W5500 board)                  |
  		   |	`--{SPI}--(ESP32C6-devkit) |
  		   |-------------------------------|		
  							`- - {Zigbee network}
```

`Den.edge` is the physical product that:

- is responsible for a single Zigbee network
- passes messages from Zigbee to a Mini PC (`Den.mini`), and back

This repo covers:

- firmware for the said system
- wiring for the ESP32-C6 + W5500 addon
- hardware component choices; alternatives

Essentially, this is a *product* repo that brings multiple threads together. <!-- e.g. `SLED` for steering the LED; `ezb-node` for the Zigbee coordinator role -->


## Requirements

**Hardware**

- A devkit, e.g. [ESP32-C6-DevKitM-1](https://docs.espressif.com/projects/esp-dev-kits/en/latest/esp32c6/esp32-c6-devkitm-1/user_guide.html)

- A W5500 board (PoE or without), e.g.

	- [Platypus PP-W5500-POE](https://us-platypus.com/56/?idx=45) (Platypus)

	<!-- #later
	- [Adafruit Wiz5500 breakout board](https://thepihut.com/products/adafruit-wiz5500-ethernet-co-processor-breakout-board) (The Pi Hut)
	-->

- Some breadboard, wire, soldering tin & iron.

**Software**

Safest way to develop any software is in a sandbox. The author has prepared [EdgeVM](https://github.com/finalyards/EdgeVM) (its `edge-vm` folder, to be precise) as a means to:

- develop this project, and other similar ones (ESP-IDF, Rust)

Flashing from a VM is slightly more complicated to set up than on a single "native" computer, but have a look at:
	
- [probe-rs-remote](https://github.com/finalyards-org/probe-rs-remote) 

	It provides non-intrusive remoting for both `probe-rs` (its namesake) and `espflash` (that suits better for ESP-IDF projects).

>Note: Setting these up is a one time task and might serve you well for your other ESP32 / Rust work. It also gives a documented, reproducible set of tooling instead of "works for me".
>
>If you do choose to develop natively, study the `edge-vm/project.yaml` in the EdgeVM repo to find out what tools are needed, and how to set them up.


**Testing**

- [Sonoff Zigbee Door/Window Sensor](https://sonoff.tech/en-uk/products/sonoff-zigbee-door-window-sensor-snzb-04p?srsltid=AU7gw4Wu-SZ_qHI1FZqn3YGuUT_oNbbqHwPY5QRa2vMcz9jYTicDxOK-) (Sonoff.tech)

	<!-- tbd. image? -->

<!-- #later!
- [Wiser Zigbee Door/Window Sensor](https://www.verkkokauppa.com/fi/product/724613/Schneider-Electric-Wiser-ovi-ikkunatunnistin-langaton) (Verkkokauppa.com)

	<_!-- tbd. image? --_>
-->

<!-- 
Developed on:

- macOS 27
- Lima VM 2.3.0-beta.0
-->

## Prepare

### Hardware

*tbd.*

### Software

>- Commands shown expected to be run within a Linux (Ubuntu) VM, e.g. the `edge-vm` mentioned above.
>
>- `espflash` is expected to be working.
>
>- An ESP32-C6 devkit is expected to be reachable.

```
$ espflash --version
espflash 4.5.0
```

```
$ espflash board-info
[2026-09-21T11:35:49Z INFO ] 🚀 A new version of espflash is available: v4.6.0
[2026-09-21T11:35:49Z INFO ] Serial port: '/dev/ttyUSB0'
[2026-09-21T11:35:49Z INFO ] Connecting...
[2026-09-21T11:35:50Z INFO ] Using flash stub
Chip type:         esp32c6 (revision v0.2)
Crystal frequency: 40 MHz
Flash size:        4MB
Features:          WiFi 6, BT 5
MAC address:       fc:01:2c:f9:04:38

Security Information:
=====================
Flags: 0x00000000 (0)
Key Purposes: [0, 0, 0, 0, 0, 0, 12]
Chip ID: 13
API Version: 0
Secure Boot: Disabled
Flash Encryption: Disabled
SPI Boot Crypt Count (SPI_BOOT_CRYPT_CNT): 0x0
```


## Build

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


## Test

*tbd.*

## References

- ESP-IDF Programming Guide > [Networking APIs > Ethernet](https://docs.espressif.com/projects/esp-idf/en/latest/esp32c6/api-reference/network/esp_eth.html)

### Hardware

- Platypus [PP-W5500-POE](https://us-platypus.com/56/?idx=45) product page

