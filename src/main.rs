use embassy_executor::Spawner;

use esp_idf_svc::{
    sys::{link_patches},
};

#[allow(unused_imports)]
use log::{debug, info, error};

#[path = "../tmp/pins.rs"]
mod pins_gen;
use pins_gen::Pins;

mod logging;

mod panic_hook;
use panic_hook::set_panic_hook;

mod ws_test_client;

use esp_idf_hal::{
    peripherals::Peripherals,
    spi::{self, SpiDriver, SpiDriverConfig},
    units::FromValueType,   // 20.MHz()
};

use esp_idf_svc::{
    eventloop::EspSystemEventLoop,
    eth::{self, EthDriver, EspEth},
};

use embassy_time::{Duration, Timer};
use esp_idf_hal::units::Hertz;

use anyhow as _;

// Note: Keep it an 'Option' - allows mere building to proceed.
const WS_URL: Option<&str> = option_env!("WS_URL");

/**
* The entry point.
*
* The main thread runs the application.
*/
#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // 'esp-idf-sys' needs it. See https://github.com/esp-rs/esp-idf-template/issues/71
    link_patches();

    set_panic_hook();

    // Rust levels from 'RUST_LOG' (env.var.; compile time); C levels from 'sdkconfig.defaults'.
    logging::init();

    log::info!("Testing 1");
    log::debug!("Testing 2");
    log::trace!("Testing 3");

    let pps = Peripherals::take().unwrap();

    #[allow(non_snake_case)]
    let Pins{ SPI_MISO, SPI_MOSI, SPI_SCLK, SPI_CSn, INTn, RSTn } = Pins::with(pps.pins);

    // DMA channel (e.g. 'Dma::Auto(4096)') is recommended for Ethernet speeds.
    let spi_driver = SpiDriver::new(
        pps.spi2,
        SPI_SCLK,
        SPI_MOSI,
        Some(SPI_MISO),
        &SpiDriverConfig::new().dma(spi::Dma::Auto(4096)),
    ).unwrap();

    let freq: Hertz = 20.MHz() .into();    // relaxed speed for a soldered connection
    #[cfg(feature = "dev_spi_at_8MHz")]
    let freq: Hertz = 8.MHz() .into();     // suitable for breadboard

    let sys_loop = EspSystemEventLoop::take().unwrap();

    let eth_driver = EthDriver::new_spi(
        spi_driver,            // eats
        INTn,
        Some(SPI_CSn),
        Some(RSTn),
        eth::SpiEthChipset::W5500,
        freq,  // Note: API calls it "baud rate" but it really is the SCLK frequency (and bps = freq * 1s).
        None,   // no custom MAC address
        None,
        &eth::EthConfiguration::default(),  // RX task: 4096 B stack, priority 15
        sys_loop
    ).unwrap();

    let mut eth = EspEth::wrap(eth_driver).unwrap();

    info!("Starting Ethernet...");
    eth.start().unwrap();

    info!("Waiting for an IP address...");
    loop {
        if eth.is_up().unwrap() {
            if let Ok(ip_info) = eth.netif().get_ip_info() {
                if !ip_info.ip.is_unspecified() {
                    info!("We're up! IP: {}", ip_info.ip);
                    break;
                }
            }
        }
        Timer::after(Duration::from_millis(100)).await;
    }

    if let Some(ws_url) = WS_URL {
        let _ws = ws_test_client::run(ws_url) .await;

        // Keep things running.
        loop {
            Timer::after(Duration::from_secs(99)).await;
        }
    } else {
        info!("No 'WS_URL' env.var. provided; skipped testing.")
    }
}

#[cfg(false)] //r
fn fetch_test_page() -> anyhow::Result<u16> {
    use esp_idf_svc::http::{
        client::{Configuration as HttpConfig, EspHttpConnection},
        Method,
    };

    let config = HttpConfig {
        crt_bundle_attach: Some(esp_idf_svc::sys::esp_crt_bundle_attach), // enable https
        ..Default::default()
    };

    let mut connection = EspHttpConnection::new(&config)?;

    connection.initiate_request(
        Method::Get,
        "https://www.abc.com",
        &[]
    )?;

    // Connection has moved to response state.
    let () = connection.initiate_response()?;
    let status = connection.status();

    Ok(status)
}
