# Logging

Rust and C (ESP-IDF) code have separate log levels.

## Rust

Rust levels come from `RUST_LOG`, which is read at *compile time*. The default is in `.cargo/config.toml`; a value in the shell takes precedence:

```
$ RUST_LOG=info,demo_edge=debug cargo run --release
```

- Items are separated by commas. Each is either a plain level (the default) or `{target}={level}`.
- Targets match by prefix, so `demo_edge` also covers `demo_edge::ws`.
- Levels: `off`, `error`, `warn`, `info`, `debug`, `trace`.
- Applies to all Rust crates (also `esp-idf-svc`, `esp-idf-hal`), but not to C code.

## C

- The default level is `CONFIG_LOG_DEFAULT_LEVEL_*` in `sdkconfig.defaults`. It also covers the boot logs before `main`.
- Per-tag overrides (e.g. `esp_eth`) go in `C_TAG_LEVELS`, in `src/logging.rs`.

- Maximum level is defined by `CONFIG_LOG_MAXIMUM_LEVEL_{...}=y`. It only affects the C logging.


