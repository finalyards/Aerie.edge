# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

Firmware (Rust, `std` on ESP-IDF) for "Demo.edge": an ESP32-C6 devkit wired over SPI to a W5500 Ethernet board (Platypus PP-W5500-POE). The device is meant to coordinate a single Zigbee network and open a WebSocket connection out to a "Demo.Mini" device over wired Ethernet. At the moment `src/main.rs` only brings Ethernet up, waits for DHCP, and fetches `https://cloudflare.com` as a smoke test.

The repo is also the product repo, so it covers wiring (`WIRING.md`, `pins.toml`) and hardware choices, not just code.

## Commands

```bash
cargo build --release -vv      # or: just build (adds --jobs 1)
cargo check / cargo clippy     # need the same ESP target; first run downloads ESP-IDF (~4 GB into ~/.espressif)
```

- The target (`riscv32imac-esp-espidf`), `build-std`, the ESP-IDF version (`ESP_IDF_VERSION`) and the trimmed `ESP_IDF_COMPONENTS` list are all set in `.cargo/config.toml`. The toolchain is pinned to a specific nightly in `rust-toolchain.toml`, because recent nightlies have repeatedly broken `std` builds for this target.
- There are no tests yet.
- `Justfile`s are developer helpers and the source of truth for build commands, but documentation (`README`s etc.) aims at preferring raw `cargo` commands.
  - The developer *may* leave HTML comments in `.md` files explaining the intent of a section/command. Use them to tell a real documentation error (compared to the `Justfile` contents) from an intentional difference; point out real errors, don't fix doc/Justfile drift unasked.

## ASK FIRST (or leave for the user to run)

- `cargo clean`, `rm -rf ~/target …`, `rm -rf ~/.espressif` — Rust target folder is shared across projects at `~/target`. Rebuilding ESP-IDF takes >1 min and downloads ~4–5 GB. Only run clean builds if strictly necessary and explicitly approved.
- **ANYTHING that flashes or touches the device:** `espflash …`, `cargo run`, `just r` (`cargo run` uses the runner `espflash flash --monitor`). Development runs in a Lima VM; the user runs flashing and monitoring manually on the host and pastes logs into the conversation.
- Changes to `ESP_IDF_VERSION` / `ESP_IDF_COMPONENTS` / `sdkconfig.defaults` / `partitions.csv` (they force a full ESP-IDF rebuild or change the flash layout).
- Commits and pushes only on request.

## Build-time gotchas (enforced in `build.rs`)

- **A `sdkconfig` file in the project root makes the build panic.** It would silently override `sdkconfig.defaults`. Inspect the generated `sdkconfig` under `<target>/.../build/esp-idf-sys-*/out/sdkconfig` instead (`find ~/target -name sdkconfig`).
- **The build panics if `IDF_PATH` is set.** A system-wide ESP-IDF in the shell conflicts with the one `esp-idf-sys` manages.
- **The build panics when run from RustRover** (detected via env vars), so the IDE doesn't spend ages building ESP-IDF.

## Architecture

- **Pin mapping is generated.** `build.rs` uses `build_tools/pins_gen.rs` to turn `pins.toml` into `tmp/pins.rs`, and `src/main.rs` includes it via `#[path = "../tmp/pins.rs"]`. The file goes in `tmp/` rather than `OUT_DIR` on purpose: development runs in a VM, and the host-side IDE has to be able to see the generated file. To change pins, edit `pins.toml`, never `tmp/pins.rs`. Each `pins.toml` section is `[<devkit>.<eth-adapter>]`, and Cargo features pick the section (`esp32c6-m1` → `esp32c6-devkit_m1`, `platypus_pp_w5500`). Adding a new board means adding both a feature and a matching `cfg` const in `build.rs`.
- **Feature `dev_spi_at_8MHz`** drops the W5500 SPI clock from 20 MHz to 8 MHz, for breadboard wiring.
- **Async runtime**: `embassy-executor` (`platform-std`), with `embassy-time` driven by `esp-idf-svc`'s `embassy-time-driver`. Ethernet comes from `esp_idf_svc::eth::EthDriver::new_spi` with the `W5500` chipset.
- **The W5500 driver is an ESP-IDF managed component** (`espressif/w5500`), declared in `Cargo.toml` under `[[package.metadata.esp-idf-sys.extra_components]]`.
- **Logging (`src/logging.rs`)**: Rust and C levels are independent. Rust uses `RUST_LOG`, which is compiled in via `option_env!` with env_logger-like prefix rules; its default is in `.cargo/config.toml` `[env]`. C uses `CONFIG_LOG_DEFAULT_LEVEL_*` plus the `C_TAG_LEVELS` table. Don't use `EspIdfLogger::initialize_default()`, which couples the two.
- **TLS / wss (`src/ws_test_client.rs`)**: mutual TLS with a test CA. The test CA and device credentials are committed in `test/` (`ca`, `dev`); `test/README.md` explains how to regenerate them, and they are for testing only. The firmware embeds them at compile time via `include_pem!`, which appends the NUL ESP-IDF needs. Files on disk stay plain PEM; don't create NUL-terminated copies.
  - The host-specific server cert and URL are created by `tools/prep-host.sh`, which the user runs on the host (macOS or Linux). It writes `tmp/certs/server.{crt,key}`, with the host IP as the SAN, and `tmp/server.url`, which `src/main.rs` `include!`s, so a rebuild is needed after it changes.
  - `test_server/ws_echo.py` stands in for the Mini. It reads those fixed paths and is launched by the user.
  - Keys must be named-curve P-256 (`ec_param_enc:named_curve`): mbedTLS rejects explicit curve parameters, which macOS LibreSSL produces by default.
- **`src/panic_hook.rs`** replaces the default panic behaviour: it prints the message and backtrace via ROM printf, then loops forever instead of reset-looping.
- **ESP-IDF configuration** lives in `sdkconfig.defaults`. Its `=n` entries are only preferences: other components can silently flip them back to `=y`. After changing a key, check the generated `sdkconfig` to confirm it took effect, and don't invent `CONFIG_*` keys (see `DEVS/Understanding sdkconfig.md`).
- **`partitions.csv`**: nvs, phy_init, and one 1400K factory app (OTA not set up yet). espflash uses it via the cargo runner.

## Hardware notes relevant to code

- GPIO 8 is the devkit's RGB LED. Avoid it, and the USB/JTAG/BOOT pins, when choosing pins.
- `WIRING.md` covers power modes (USB vs PoE) and the jumper setup.

