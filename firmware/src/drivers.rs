//! ICM‑42688‑P IMU driver via SPI1.
//! Minimal, dependency-light driver: accepts any `read`/`write` callable,
//! so it works on STM32H743 (embassy-stm32) and on host for compile-check.

#![no_std]

use core::fmt;
use nb::block;

// WHO_AM_I expected value for ICM-42688-P
const WHO_AM_I_VAL: u8 = 0xEA;

/// Register addresses (selected subset).
mod regs {
    pub const WHO_AM_I: u8 = 0x00;
    pub const PWR_MGMNT_1: u8 = 0x01;
    pub const ACCEL_XOUT_H: u8 = 0x3B;
    pub const GYRO_XOUT_H: u8 = 0x43;
    pub const TEMP_OUT_H: u8 = 0x41;
}

/// Minimal SPI abstraction the driver needs.
pub trait Spi {
    fn write(&mut self, buf: &[u8]) -> Result<(), ()>;
    fn read(&mut self, buf: &mut [u8]) -> Result<(), ()>;
}

/// Minimal chip-select abstraction.
pub trait CsPin {
    fn set_high(&mut self) -> Result<(), ()>;
    fn set_low(&mut self) -> Result<(), ()>;
}

/// Device instance.
pub struct Icm42688P<SPI, CS> {
    spi: SPI,
    cs: CS,
}

impl<SPI: Spi, CS: CsPin> Icm42688P<SPI, CS> {
    /// Initialise the IMU: wake up, verify WHO_AM_I.
    pub fn init(mut spi: SPI, mut cs: CS) -> Result<Self, Error> {
        cs.set_high().ok();

        // Wake up device
        let _ = spi.write(&[regs::PWR_MGMNT_1, 0x00]);

        // Read WHO_AM_I
        cs.set_low().ok();
        let _ = spi.write(&[regs::WHO_AM_I]);
        let mut buf = [0u8; 1];
        let _ = spi.read(&mut buf);
        cs.set_high().ok();

        if buf[0] != WHO_AM_I_VAL {
            return Err(Error::UnexpectedDevice);
        }

        Ok(Self { spi, cs })
    }

    /// Read raw 16‑bit signed accelerometer values (X, Y, Z).
    pub fn read_accel(&mut self) -> Result<(i16, i16, i16), Error> {
        self.read_axis(regs::ACCEL_XOUT_H)
    }

    /// Read raw 16‑bit signed gyroscope values (X, Y, Z).
    pub fn read_gyro(&mut self) -> Result<(i16, i16, i16), Error> {
        self.read_axis(regs::GYRO_XOUT_H)
    }

    /// Read raw temperature (16‑bit signed).
    pub fn read_temp(&mut self) -> Result<i16, Error> {
        self.read_axis(regs::TEMP_OUT_H).map(|(t, _, _)| t)
    }

    fn read_axis(&mut self, start_reg: u8) -> Result<(i16, i16, i16), Error> {
        self.cs.set_low().ok();
        let _ = self.spi.write(&[start_reg | 0x80]);
        let mut buf = [0u8; 6];
        let _ = self.spi.read(&mut buf);
        self.cs.set_high().ok();

        let x = i16::from_be_bytes([buf[0], buf[1]]);
        let y = i16::from_be_bytes([buf[2], buf[3]]);
        let z = i16::from_be_bytes([buf[4], buf[5]]);
        Ok((x, y, z))
    }
}

#[derive(Debug, Copy, Clone)]
pub enum Error {
    Spi,
    UnexpectedDevice,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Spi => write!(f, "SPI transfer failed"),
            Error::UnexpectedDevice => write!(f, "ICM-42688 WHO_AM_I mismatch"),
        }
    }
}
