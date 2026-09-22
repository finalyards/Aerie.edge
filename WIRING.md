# Wiring

The wirings are defined in `pins.toml`. Here are some background and visuals.


## ESP32-C6-DevKitM-1 & Platypus PP

![](.images/johdotus.svg)

The wiring was easy. We may use any GPIO pins, except:

- **GPIO 8** is reserved for the RGB LED (of the devkit)
- keep clear of the usual `USB_D` and `JTAG`, `BOOT` pins (the button), if possible.

### A. Devkit powered (USB)

This is the ideal mode for development. 

- Power the devkit from USB (as usual)
- Connect 1..2 wires between `GND`s and `5V`-`5V0`

Outcome: Platypus gets its power via the devkit. Things work. You can use the Ethernet cable but **do not** attach it to a PoE injector or hub.


### B. Production testing (PoE, USB; common ground and signals)

If you need a setup where Platypus is connected to PoE and (e.g. for flashing or debugging) you also need to connect a USB cable, 

- just omit the 5V bridge between the two

This is obviously safe. There are slight variations between the signal levels, but signals have a wide window of acceptability.


### C. Production (PoE powered)

Everything powered via Platypus.

The devkit gets its 5V from the pins of the Platypus.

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
- Use either USB or PoE for production
- **If** needing to flash a device while connected to PoE, **detach the Ethernet cable while USB is being used**. 

	This is merely a double safety concern. But since you are anyways bringing the device down, there's no harm.

If you ever were to work with boards not protected in this way, the procedure you've picked up would save you from an accident.

