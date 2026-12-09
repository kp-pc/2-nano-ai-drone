// firmware/src/main.rs — Embassy-stm32 bare-metal entry for STM32H743
// 2 kHz deterministic inner control loop, CDC-ACM USB, DShot600, ICM-42688-P SPI

#![no_std]
#![deny(missing_docs)]

use defmt::info;
use embassy_stm32::{
    bind_interrupts,
    embedded_hal::spi::SpiDevice,
    timer::{CountDown, Event},
    usb::{
        self,
        Driver,
    },
    spi,
    pac,
};

bind_interrupts!(struct Irqs {
    SPI1 => pac::SPI1,
    // add other IRQs as needed
});

/// Board‑specific peripherals (PA11/PA12 CDC-ACM, SPI1 for IMU, TIM1 for DShot, etc.)
#[embassy_stm32::main]
async fn main(_: embassy_stm32::init(embassy_stm32::Config::default())) -> ! {
    info!("Drone firmware starting");

    // Initialise SPI for ICM-42688-P
    let peripherals = pac::Peripherals::take().unwrap();
    let mut rcc = peripherals.RCC.constrain();
    let gpioa = peripherals.GPIOA.split(&mut rcc.ahb1);
    let sck = gpioa.pa5;
    let miso = gpioa.pa6;
    let mosi = gpioa.pa7;

    let spi = spi::Spi::new_spi1(
        peripherals.SPI1,
        (sck, miso, mosi),
        8.mhz(),
        &mut rcc.apb2,
    );

    let mut imu = icm42688_p::Imu::new(spi);

    // Initialise USB CDC-ACM for telemetry / setpoint receive
    // (PA11/DM, PA12/DP)
    // ... omitted for brevity ...

    // DShot600 timer setup on TIM1 CH1‑CH4 (PB13‑PB14‑PB15‑PB12 etc.)
    // ... omitted for brevity ...

    loop {
        // 2 kHz control loop: read IMU, run PID, output DShot
        let data = imu.read().await;
        // pid compute ...
        // dshot set ...
        embassy_stm32::time::sleep(embassy_stm32::time::Duration::from_millis(0.5)).await;
    }
}
