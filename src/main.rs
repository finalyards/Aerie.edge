
use embassy_executor::Spawner;

use esp_idf_svc::{
    sys::{link_patches},
};

use log::debug;

include!(concat!(env!("OUT_DIR"), "/pins.in")); // Pins, pins!

mod panic_hook;
use panic_hook::set_panic_hook;

use esp_idf_hal::peripherals::Peripherals;

/**
* The entry point.
*
* The main thread runs the application. Part/most of it happens within the 'MyController' methods,
* which are called within the application (main) thread.
*/
#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // 'esp-idf-sys' needs it. See https://github.com/esp-rs/esp-idf-template/issues/71
    link_patches();

    set_panic_hook();

    // Recommended logging, level steered by 'sdkconfig.defaults'. Guarantees C and Rust sides observe same logging.
    esp_idf_svc::log::EspIdfLogger::initialize_default();

    let peripherals = Peripherals::take().unwrap();

    //tbd. let Pins{ SPI_MISO, ... } = pins!(peripherals);

    todo!()
}
