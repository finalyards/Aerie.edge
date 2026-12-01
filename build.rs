/*
* build.rs
*
* Gets run by:
*   - IDE on host; WRONG FEATURES!!
*   - 'cargo build' (CLI); correct features
*/
use anyhow::*;

use std::{env, fs};

#[path = "build_tools/pins_gen.rs"]
mod pins_gen;
use pins_gen::process_pins;

const OUT_FN: &str = "tmp/pins.rs";

/*
* Note: 'build.rs' is only run when some triggers change, not for each build.
*
* References:
*   - Environment variables set
*       -> https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-build-scripts
*/
fn main() -> Result<()> {

    // Detect when IDE is running us:
    //  - Rust Rover (host):
    //      __CFBundleIdentifier=com.jetbrains.rustrover-EAP
    //  - Rust Rover (remote development):
    //      - IDEA_RESTART_VIA_EXIT_CODE=88
    //      - REMOTE_DEV_LAUNCHER_NAME_FOR_USAGE=remote-dev-server.sh
    //      - REMOTE_DEV_SERVER_IS_NATIVE_LAUNCHER=1
    {
        if env::var("__CFBundleIdentifier").is_ok() ||
            env::var("REMOTE_DEV_SERVER_IS_NATIVE_LAUNCHER").is_ok() {
            panic!("IDE build cut short");   // try to avoid spending a _lot_ of time, building ESP-IDF on the IDE
            //return;  // skip the rest
        }
    }

    // DEBUG: Show what we know about the compilation.
    //  <<
    //      ..
    //    DEP_ESP_IDF_EMBUILD_ENV_PATH=/home/ubuntu/.espressif/tools/esp-clang/esp-19.1.2_20250312/esp-clang/bin:/home/ubuntu/.espressif/tools/riscv32-esp-elf/esp-14.2.0_20251107/riscv32-esp-elf/bin:/home/ubuntu/.espressif/tools/esp32ulp-elf/2.38_20240113/esp32ulp-elf/bin:/home/ubuntu/.espressif/tools/cmake/3.30.2/bin:/home/ubuntu/.espressif/tools/ninja/1.12.1:/home/ubuntu/.espressif/tools/esp-rom-elfs/20241011:/home/ubuntu/.espressif/python_env/idf5.5_py3.12_env/bin:/home/ubuntu/bin:/home/ubuntu/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin:/usr/games:/usr/local/games:/snap/bin:/home/ubuntu/bin
    //    DEP_ESP_IDF_EMBUILD_ESP_IDF_PATH=/home/ubuntu/.espressif/esp-idf/v5.5.3
    //      ..
    //    OUT_DIR=/home/ubuntu/target/riscv32imac-esp-espidf/release/build/esp_zb_raw-8250c09cd209b0ce/out
    //  <<
    //
    #[cfg(false)]
    {
        env::vars().for_each(|(a, b)| { eprintln!("{a}={b}"); });
        core::process::exit(1);
    }

    ensure_no_sdkconfig();

    // Create '.BUILD_ENV' that contains *some* env.variables. This is ONLY FOR MANUAL HELPING,
    // i.e. to see where the created snippet ends up.
    //
    #[cfg(false)]
    {
        const FN: &str = "tmp/.BUILD_ENV";

        let out_dir = env::var("OUT_DIR").unwrap();

        let s = format!("OUT_DIR={}", out_dir);

        fs::write(FN, s)
            .with_context(|| format!("Unable to write {FN}"))?;
    }

    //---
    // Turn 'pins.toml' -> 'tmp/pins.rs'
    //
    // Note: Normally, a Rust project would create such a dynamic module to '{out dir}'. We are
    //      geared towards VM development, and run IDE on a different file system than the build.
    //      The IDE would not have access to the same '{out dir}', thus 'tmp' feels a better choice.
    {
        #[cfg(feature = "esp32c6-m1")]
        const DEVKIT_ID: &str = "esp32c6-devkit_m1";     // ESP32-C6-DevKitM-1
        #[cfg(feature = "platypus_pp_w5500")]
        const ETH_ID: &str = "platypus_pp_w5500";

        let toml = include_str!("./pins.toml");
        let content: String = process_pins(toml, DEVKIT_ID, ETH_ID)?;

        let fn_ = OUT_FN;
        fs::write(&fn_, content)
            .with_context(|| format!("Unable to write {fn_}"))?;

        println!("cargo::warning=Created snippet: {fn_}");
    }

    // NOTE!!: FOR NOW, we just take 'pki/test/dev.{crt,key}' and run with those.
    //
    //      This section became a hack. "Good enough for now", to carry on development using
    //      only the one (fixed) set of auth in 'pki/test'. EVENTUALLY, a provisioning system
    //      is needed where:
    //          - binary and identity are kept apart
    //          - keys+certs etc. go in NVS as (encrypted; write-only from outside) key-value pairs
    //
    //---
    // TLS credentials: 'pki/out/...' -> 'tmp/certs/...'
    //
    // ESP-IDF's C API needs PEM data to be NUL-terminated ('X509::pem_until_nul'). 'include_bytes!'
    // does not add one, so we place NUL-terminated copies in 'tmp/'.
    //
    // Note: the device key gets embedded in the firmware. Fine for development; production
    //      devices will get theirs provisioned (Stage 3).
    {
        #[cfg(false)]
        let pairs = {
            let device_id = env::var("EDGE_DEVICE_ID").unwrap_or_else(|_| {
                println!("cargo::warning=🛑Please define 'EDGE_DEVICE_ID' env.var.");
                std::process::exit(1);
            });
            println!("cargo::rerun-if-env-changed=EDGE_DEVICE_ID");

            [
                ("pki/out/ca.crt".to_string(), "tmp/certs/ca.crt"),
                (format!("pki/out/devices/{device_id}.crt"), "tmp/certs/device.crt"),
                (format!("pki/out/devices/{device_id}.key"), "tmp/certs/device.key"),
            ]
        };

        let pairs = [
            ("pki/test/ca.crt".to_string(), "tmp/certs/ca.crt"),
            ("pki/test/dev.crt".to_string(), "tmp/certs/device.crt"),
            ("pki/test/dev.key".to_string(), "tmp/certs/device.key"),
        ];

        fs::create_dir_all("tmp/certs")?;
        for (from, to) in &pairs {
            println!("cargo::rerun-if-changed={from}");

            let mut pem = fs::read(from).unwrap();
                /*** .with_context(|| format!(
                    "Missing '{from}'. Create the credentials with:\n\
                    \tpki/pki.sh ca\n\
                    \tpki/pki.sh device {device_id}\n"
                ))?; ***/

            ensure!(pem.starts_with(b"-----BEGIN "), "'{from}' is not PEM");
            ensure!(!pem.contains(&0), "'{from}' contains a NUL byte");
            pem.push(0);
            fs::write(to, pem).with_context(|| format!("Unable to write {to}"))?;
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(to, fs::Permissions::from_mode(0o600))?;   // the key, at least, is private
            }
        }
    }

    // What files should trigger a new 'build.rs' run, if they change?
    //
    // Cargo note: 'build.rs' is _not_ executed for every build. It does not (need to) run e.g. if the sources change
    //      (generally). Here, we list the files we know will need us to run, again.
    //
    // Note: 'Cargo.{toml|lock}' are tracked, always.
    //
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=pins.toml");
    println!("cargo::rerun-if-changed=build_tools/pins_gen.rs");

    // Pulls down the whole shebang on first build...
    idf_stuff();

    Ok(())
}

fn idf_stuff() {
    // Do NOT allow build if a system-wide ESP-IDF is active.
    {
        if env::var("IDF_PATH").is_ok() {
            panic!("❗️Please build with a shell that doesn't know of system-wide esp-idf. 'IDF_PATH' env.var. detected.");
        }
    }

    // Needed for linking of executables to succeed.
    embuild::espidf::sysenv::output();
}

/**
* Ensure there isn't a 'sdkconfig' file accidentally left at project root. It *would* get picked
* up as the truth (instead of generating one below "out dir"), and confuse builds.
*/
fn ensure_no_sdkconfig() {
    let fn_ = std::path::Path::new("sdkconfig");
    if fn_.exists() {
        panic!(
            "❗️There's an 'sdkconfig' file in the project root. It will prevent changes in 'sdkconfig.default'\n\
             taking foot and is generally UNWELCOME. Please remove it and try again. 🙂"
        );
    }
}
