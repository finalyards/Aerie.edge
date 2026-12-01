/*
* Logging setup, with separate levels for Rust and C (ESP-IDF) code.
*
* Rust:
*   - 'RUST_LOG' env.var., read at COMPILE time (default in '.cargo/config.toml').
*   - Syntax (subset of 'env_logger'): comma-separated items, each either 'level' (the default)
*     or 'target=level'. Targets match by prefix on '::' boundaries; the longest match wins.
*       e.g. "info,demo_edge=debug,esp_idf_svc::eth=trace"
*   - Applies to all Rust crates (this app, 'esp-idf-svc', 'esp-idf-hal'), never to C code.
*
* C:
*   - Default level: 'CONFIG_LOG_DEFAULT_LEVEL_*' in 'sdkconfig.defaults'. This also covers the boot logs
*     printed before 'main'.
*   - Per-tag overrides: 'C_TAG_LEVELS', below. Applied at runtime with 'esp_log_level_set'.
*/
use esp_idf_svc::log::{EspIdfLogger, LogFilterBackend};
use esp_idf_svc::sys::{self, esp_log_level_t};
use log::{info, warn, LevelFilter, Metadata};
use std::ffi::CString;
use std::sync::OnceLock;

/// Per-tag log levels for C (ESP-IDF) components. "*" would change the default for all tags.
const C_TAG_LEVELS: &[(&str, LevelFilter)] = &[
    //("esp_eth", LevelFilter::Warn),
    //("esp_netif_handlers", LevelFilter::Debug),
];

const RUST_LOG: Option<&str> = option_env!("RUST_LOG");

struct Rules {
    default: LevelFilter,
    targets: Vec<(String, LevelFilter)>,    // sorted: longest target first
}

struct RustLogFilter {
    rules: OnceLock<Rules>,
}

impl RustLogFilter {
    const fn new() -> Self {
        Self { rules: OnceLock::new() }
    }

    fn level_for(&self, target: &str) -> LevelFilter {
        let Some(rules) = self.rules.get() else {
            return LevelFilter::Info;   // not initialized (should not happen)
        };
        rules.targets.iter()
            .find(|(t, _)| matches_target(target, t))
            .map(|(_, lvl)| *lvl)
            .unwrap_or(rules.default)
    }
}

impl LogFilterBackend for RustLogFilter {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.level_for(metadata.target())
    }
}

static LOGGER: EspIdfLogger<RustLogFilter> = EspIdfLogger::new(RustLogFilter::new());

/// 'prefix' matches 'target' if they are equal, or 'target' continues with '::'.
fn matches_target(target: &str, prefix: &str) -> bool {
    target.strip_prefix(prefix)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
}

/// Parse 'spec'; returns the rules, and the items that could not be parsed.
fn parse(spec: &str) -> (Rules, Vec<&str>) {
    let mut default = LevelFilter::Info;
    let mut targets = Vec::new();
    let mut bad = Vec::new();

    for item in spec.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        match item.split_once('=') {
            None => match item.parse::<LevelFilter>() {
                Ok(lvl) => default = lvl,
                Err(_) => bad.push(item),
            },
            Some((t, lvl)) => match lvl.trim().parse::<LevelFilter>() {
                Ok(lvl) if !t.trim().is_empty() => targets.push((t.trim().to_string(), lvl)),
                _ => bad.push(item),
            },
        }
    }
    targets.sort_by(|a, b| b.0.len().cmp(&a.0.len()));

    (Rules { default, targets }, bad)
}

fn to_esp_level(lvl: LevelFilter) -> esp_log_level_t {
    match lvl {
        LevelFilter::Off => sys::esp_log_level_t_ESP_LOG_NONE,
        LevelFilter::Error => sys::esp_log_level_t_ESP_LOG_ERROR,
        LevelFilter::Warn => sys::esp_log_level_t_ESP_LOG_WARN,
        LevelFilter::Info => sys::esp_log_level_t_ESP_LOG_INFO,
        LevelFilter::Debug => sys::esp_log_level_t_ESP_LOG_DEBUG,
        LevelFilter::Trace => sys::esp_log_level_t_ESP_LOG_VERBOSE,
    }
}

/// Initialize logging. Call once, early in 'main'.
pub fn init() {
    let level = RUST_LOG.unwrap_or("info");
    let (rules, bad) = parse(level);

    let max = rules.targets.iter()
        .map(|(_, lvl)| *lvl)
        .fold(rules.default, Ord::max);

    let _ = LOGGER.filter().rules.set(rules);
    ::log::set_logger(&LOGGER).expect("logger already set");
    ::log::set_max_level(max);

    for (tag, lvl) in C_TAG_LEVELS {
        let ctag = CString::new(*tag).expect("C log tag contains NUL");
        // ESP-IDF copies the tag; 'ctag' needn't outlive the call.
        unsafe { sys::esp_log_level_set(ctag.as_ptr(), to_esp_level(*lvl)) };
    }

    info!("Rust log levels: RUST_LOG=\"{level}\"");
    for item in bad {
        warn!("Ignored unparseable 'RUST_LOG' item: \"{item}\"");
    }
}
