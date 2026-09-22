# Track


## `esp-idf-svc` expects the PPP component to always exist (in one place)

- [`espressif/w5500` 1.0.1 and ESP-IDF 6.0.3](https://github.com/esp-rs/esp-idf/issues/607)

	Needs a change in `esp-idf-svc` (or the external component).
	
	Once changed, try if we can remove the work-around in `sdkconfig.defaults`.
