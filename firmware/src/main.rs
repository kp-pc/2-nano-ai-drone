// firmware/src/main.rs — Firmware stub for host compile-check.
// Real target: STM32H743 bare-metal via embassy-stm32.
// This file compiles on host so `cargo check --workspace` passes.

mod drivers;
mod motors;

use drivers::{Icm42688P, CsPin, Spi};
use motors::DShot;

// Placeholder SPI + CS types so the driver code compiles on host.
struct SpiPlaceholder;
struct CsPlaceholder;

impl Spi for SpiPlaceholder {
    fn write(&mut self, _buf: &[u8]) -> Result<(), ()> { Ok(()) }
    fn read(&mut self, _buf: &mut [u8]) -> Result<(), ()> { Ok(()) }
}

impl CsPin for CsPlaceholder {
    fn set_high(&mut self) -> Result<(), ()> { Ok(()) }
    fn set_low(&mut self) -> Result<(), ()> { Ok(()) }
}

fn main() {
    let spi = SpiPlaceholder;
    let cs = CsPlaceholder;

    let mut imu = match Icm42688P::init(spi, cs) {
        Ok(imu) => imu,
        Err(_) => return,
    };

    let mut dshot = DShot::new();

    let _ = imu.read_accel();
    let _ = imu.read_gyro();
    let _ = dshot.set_throttle(1000);
}
