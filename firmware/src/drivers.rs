//! ICM‑42688‑P IMU driver for STM32H743 via SPI1.
//! Uses embedded‑hal SPI traits, suitable for no_std + embassy‑stm32.
//! Provides a simple interface to read accelerometer, gyroscope and temperature.

#![no_std]

use core::convert::TryInto;
use embedded_hal::spi::{Self, SpiDevice};
use nb::block;
use defmt;
use panic_hub as _;

/// Register addresses (selected subset).
mod registers {
    pub const WHO_AM_I: u8 = 0x00;
    pub const PWR_MGMNT_1: u8 = 0x01;
    pub const ACCEL_XOUT_H: u8 = 0x3B;
    pub const ACCEL_YOUT_H: u8 = 0x3D;
    pub const ACCEL_ZOUT_H: u8 = 0x3F;
    pub const GYRO_XOUT_H: u8 = 0x43;
    pub const GYRO_YOUT_H: u8 = 0x45;
    pub const GYRO_ZOUT_H: u8 = 0x47;
    pub const TEMP_OUT_H: u8 = 0x41;
}

/// Device instance.
#[derive(Debug)]
pub struct Icm42688P<SPI, CS> {
    spi: SPI,
    cs: CS,
}

impl<SPI, CS> Icm42688P<SPI, CS>
where
    SPI: SpiDevice,
    CS: embedded_hal::digital::OutputPin,
{
    /// Initialise the IMU.  Performs a soft reset and verifies the WHO_AM_I byte.
    pub fn init(mut spi: SPI, cs: CS) -> Result<Self, Error> {
        // Bring the device out of sleep.
        cs.set_high().ok();
        let _ = block!(spi.write(&[registers::PWR_MGMNT_1, 0x00])).ok();
        cs.set_low().ok();

        // Read WHO_AM_I to confirm presence.
        cs.set_low().ok();
        let mut buf = [0u8; 1];
        block!(spi.transfer(&mut buf, &[registers::WHO_AM_I])).ok();
        cs.set_high().ok();

        let who_am_i = buf[0];
        if who_am_i != 0xB0 {
            return Err(Error:: unexpected_device);
        }

        Ok(Self { spi, cs })
    }

    /// Read raw 16‑bit signed accelerometer values (X, Y, Z).
    pub fn read_accel(&mut self) -> Result<(i16, i16, i16), Error> {
        self.read_multi(registers::ACCEL_XOUT_H, &mut [0u8; 6])
    }

    /// Read raw 16‑bit signed gyroscope values (X, Y, Z).
    pub fn read_gyro(&mut self) -> Result<(i16, i16, i16), Error> {
        self.read_multi(registers::GYRO_XOUT_H, &mut [0u8; 6])
    }

    /// Read raw temperature (16‑bit signed).
    pub fn read_temp(&mut self) -> Result<i16, Error> {
        self.read_multi(registers::TEMP_OUT_H, &mut [0u8; 2])
    }

    fn read_multi(&mut self, start: u8, buf: &mut [u8]) -> Result<(), Error> {
        self.cs.set_low().ok();
        // Write start register (increment‑bit set in future, here just single write).
        let _ = block!(self.spi.write(&[start | 0x80])).ok(); // MSB set for read multiple? Actually for ICM-42688 we can just write start reg then read.
        // Read data
        for byte in buf.iter_mut() {
            *byte = block!(self.spi.write(&[0x00])).ok(); // clock out data
        }
        self.cs.set_high().ok();
        Ok(())
    }
}

#[derive(Debug, Copy, Clone, defmt::Format)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    Spi,
    UnexpectedDevice,
    // Add more as needed
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Spi => write!(f, "SPI transfer failed"),
            Error::UnexpectedDevice => write!(f, "ICM-42688 WHO_AM_I mismatch"),
        }
    }
}

impl core::fmt::Error for Error {
    fn custom(_: core::fmt::Context) -> core::fmt::Result { Ok(()) }
}
