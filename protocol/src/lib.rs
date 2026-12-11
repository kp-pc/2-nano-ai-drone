//! Universal COBS + CRC16 + postcard binary frame crate
//!
//! Wire format: `0xA5 | SchemaVer(1) | SrcNode(1) | DstNode(1) | Seq(1) |
//! payload | CRC16(2) | 0x00`
//!

mod postcard_wire;

pub use postcard_wire::{encode_frame, decode_frame, Frame, MsgId};
