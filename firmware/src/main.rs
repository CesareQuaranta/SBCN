#![no_std]
#![no_main]

use defmt_rtt as _;
use panic_probe as _;

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let _peripherals = embassy_stm32::init(Default::default());

    defmt::info!("SBCN Centralina v0.1 avviata");

    loop {
        defmt::info!("Centralina operativa");

        Timer::after(Duration::from_secs(5)).await;
    }
}
