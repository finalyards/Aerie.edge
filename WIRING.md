# Wiring

The wirings are defined in `pins.toml`.

Here are some background and visuals.

Revisions:

|||
|---|---|
|ESP32-C6-DevKit M1|| <!-- tbd. which revision are the devkits? -->
|Platypus PP|Rev 2.1|


## ESP32-C6-DevKitM-1 & Platypus PP

![](.images/Demo.Edge\ -\ johdotus.svg)

>The Platypus PP board is clearly more designed for inclusion in products (as a module) than for prototyping alone.

The wiring was easy. We may use any GPIO pins, except:

- **GPIO 8** is reserved for the RGB LED
- keep clear of the usual `USB_D` and `JTAG`, `BOOT` pins (the button), if possible.

The boards need to share a common ground, in order for the signals to operate.

Whether you want them also to share +5V depends (see below); the author placed a jumper on the board to make it easy to enable/disable this connection.

Use a heftier cable, if possible, for the GND and +5V cabling.


### A. Devkit powered (USB)

This is the ideal mode for development. 

- Power the devkit from USB (as usual)
- Have the jumper **connected**

Outcome: Platypus gets its power via the devkit. Things work. You can use the Ethernet cable but **do not** attach it to a PoE injector or hub.


### B. Production testing (PoE, USB; common ground and signals)

If you need a setup where Platypus is connected to PoE and (e.g. for flashing or debugging) you also need to connect a USB cable,

- **open** the jumper

This is obviously safe. There are slight variations between the signal levels, but signals have a wide window of acceptability.


### C. Production (PoE powered)

Everything powered via Platypus.

The devkit gets its 5V from the pins of the Platypus.

DO NOT have a USB cable connected.

All great.


### D. Production + USB

TL;DR. Even this is safe.

But it might be good to get into the habit of **detaching the Ethernet cable prior to attaching a USB** for e.g. on-site flashing. Let's see the details.

1. **Platypus employs a "DPA423 Flyback Switching IC"** (their website).

	This means that the high incoming PoE power is isolated from the +5V feed Platypus offers to other electronics. This is great.
	
2. **ESP32-C6-DevKitM-1 employs a Schottky diode** between its 5V and the USB port. This prevents a situation where *Platypus* would be feeding power back onto the USB cable (i.e. your computer is safe).

In practise, the devices will feed a little bit of power in either direction, until their 5V's are on par. Quite normal.


### Suggestions

- Use USB power for development
- Use PoE for production

	>Note: Obviously, one can scrap the whole PoE side, if you have an always-on plug point near the device. However, the author prefers centralized power delivery.
	
- **If** needing to flash a device while connected to PoE, **detach the Ethernet cable while USB is being used**. 

	This is merely a double safety concern. But since you are anyways bringing the device down, there's no harm.

If you ever were to work with some other board not protected in this way, the procedure you've picked up would save you from an accident.


### Practical hints

**Soldering**

- Use [stacking headers](https://thepihut.com/products/36-pin-stacking-header-pack-of-5?variant=31955933841) (The Pi Hut) for allowing the devkit to be replaced, easily.


**Solderless Breadboard**

- Solderless connections cannot carry the same frequencies as soldered ones. Adjust the `pins.toml` to work with less speed.


### Surprises!!

**Pin spacing**

For some reason, the distance between the two lines of pins on the Platypus board **does not fall into a prototyping board**. The author resolved this by leaving the outer pins (GND, +5V) completely out of the board.

The reason for this is unknown. It's likely a size optimization?


**Pin labels are not silk pressed**

The Platypus signal pins do not have labels printed on the circuit board, itself.





