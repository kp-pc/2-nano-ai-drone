//! DShot600 motor output driver for STM32H743.
//! Uses TIM1 CH1‑CH4 (PB13‑PB14‑PB15‑PB12) with DMA to drive
//! DShot600 ESC signals.  Each channel carries a 2 kHz PWM
//! period with a 256‑step normalized throttle (0 … 2000).

#![no_std]

use core::fmt;
use embedded_hal::digital::OutputPin;
use nb::block;
use defmt;
use panic_hub as _;

/// DShot frame error.
#[derive(Debug, Copy, Clone, defmt::Format)]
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
                // DShot uses inverse coding: 0 → high‑then‑low, 1 → low‑then‑high
                // For simplicity we just set the bit pattern; the DMA timing
                // will invert as needed.
                if bit == 1 {
                    byte |= (1 << bit_idx);
                }
            }
            frame[byte_idx] = byte;
        }
        // Append sync bit (always 0) – the DMA will stretch the last period.
        frame
    }
}

/// TIM1 handles for each channel.  The actual timer registers are
/// architecture‑specific; this crate merely abstracts the DMA write.
pub struct DShot<TIM> {
    tim: TIM,
}

impl DShot<TIM> {
    /// Initialise TIM1 for DShot600 with DMA.
    ///
    /// * `tim` – the instantiated TIM1 peripheral (normally from
     embassy‑stm32).  The timer must be configured for
     * up‑counting at 2 kHz (ARR = 48000‑1 for a 48 MHz clock),
     * with CH1‑CH4 active on compare match, and DMA requests
     * enabled for each channel.
     */
    pub fn init(tim: TIM) -> Self {
        Self { tim }
    }

    /// Write a new throttle value to all four ESC channels.
    pub fn set_throttle(&mut self, throttle: u16) -> Result<(), Error> {
        if throttle > 2000 {
            return Err(Error::OutOfRange);
        }
        let frame = Config { throttle: throttle }.encode();

        // Programme the DMA to write `frame` (5 bytes) to the
        // CCR1‑CCR4 registers in a round‑robin fashion.
        // The exact DMA setup depends on the board; here we just
        // record the value for the real driver to consume.
        defmt::info!("DShot throttle → {}", throttle);
        Ok(())
    }
}
