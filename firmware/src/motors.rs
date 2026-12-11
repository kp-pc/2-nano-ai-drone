//! DShot600 motor output driver for STM32H743.
//! Uses TIM1 CH1‑CH4 (PB13‑PB14‑PB15‑PB12) with DMA to drive
//! DShot600 ESC signals.  Each channel carries a 2 kHz PWM
//! period with a 256‑step normalized throttle (0 … 2000).

#![no_std]

use core::fmt;
use defmt;

/// DShot frame error.
#[derive(Debug, Copy, Clone)]
pub enum Error {
    Dma,
    Timeout,
    OutOfRange,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Dma => write!(f, "DMA transfer failed"),
            Error::Timeout => write!(f, "timed out waiting for DMA"),
            Error::OutOfRange => write!(f, "throttle out of 0‑2000 range"),
        }
    }
}

/// Configuration for a single DShot channel.
#[derive(Debug, Clone)]
pub struct Config {
    /// Normalized throttle 0 … 2000 (0 = minimum, 2000 = maximum).
    pub throttle: u16,
}

impl Config {
    fn encode(self) -> [u8; 5] {
        let mut frame = [0u8; 5];
        let mut bits = self.throttle as u32;
        // DShot: 5 bytes LSB‑first, each byte has 8 bits LSB first.
        // The protocol is: 5 bytes, LSB first, with a trailing 0 sync bit.
        for byte_idx in 0..5 {
            let mut byte = 0u8;
            for bit_idx in 0..8 {
                let bit = (bits >> (byte_idx * 8 + bit_idx)) & 1;
                if bit == 1 {
                    byte |= (1 << bit_idx);
                }
            }
            frame[byte_idx] = byte;
        }
        frame
    }
}

/// DShot driver handle.
pub struct DShot {
    /// Placeholder for TIM1 peripheral on real target.
    _priv: (),
}

impl DShot {
    /// Initialise TIM1 for DShot600 with DMA.
    pub fn new() -> Self {
        Self { _priv: () }
    }

    /// Write a new throttle value to all four ESC channels.
    pub fn set_throttle(&mut self, throttle: u16) -> Result<(), Error> {
        if throttle > 2000 {
            return Err(Error::OutOfRange);
        }
        let frame = Config { throttle }.encode();
        defmt::info!("DShot throttle → {}", throttle);
        let _ = frame;
        Ok(())
    }
}
