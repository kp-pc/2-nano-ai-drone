// protocol/src/lib.rs — Universal COBS + CRC16 + postcard binary frame crate
// 0xA5 | SchemaVer | SrcNode | DstNode | Seq | UniversalMsg | CRC16 | 0x00

#![no_std]

core::include_bytes!("postcard_wire.rs");

mod postcard_wire;

pub use postcard_wire::{encode_frame, decode_frame, Frame, MsgId};
