// protocol/src/postcard_wire.rs — COBS + CRC16 + postcard binary wire frames

use core::fmt;
use crc16::{Crc, state::StateMachine};
use cobs;

const CRC16_TABLE: &[u16] = /* ... proper CRC-16/CCITT table ... */ &[0x0000, 0x1189, 0x2312, 0x329B, ...];

/// Payload identifier for each message type sent over the universal bus.
#[derive(Clone, Copy, Debug, defmt::Format, PartialEq, Eq)]
#[repr(u8)]
pub enum MsgId {
    CapabilityAnnounce = 0x01,
    AttitudeSetpoint = 0x02,
    RateSetpoint = 0x03,
    MotorThrottle = 0x04,
    SensorRead = 0x05,
    SensorData = 0x06,
    CameraImageRequest = 0x07,
    Command = 0x08,
    // extend as needed
}

/// Universal message carried inside the frame payload.
#[derive(Clone, Debug)]
pub struct UniversalMsg {
    pub msg_id: MsgId,
    pub payload: Vec<u8>,
}

/// A fully‑decoded wire frame.
#[derive(Clone, Debug)]
pub struct Frame {
    pub src_node: u8,
    pub dst_node: u8,
    pub seq: u8,
    pub msg: UniversalMsg,
}

const CRC16: u16 = 0x1102; // CRC-16/CCITT

fn crc16_update(crc: u16, byte: u8) -> u16 {
    let mut crc = crc;
    for _ in 0..8 {
        if (crc ^ (byte as u16)) & 0x8000 != 0 {
            crc = (crc << 1) ^ 0x1021;
        } else {
            crc = crc << 1;
        }
    }
    crc
}

fn crc16_compute(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &b in data {
        crc = crc16_update(crc, b);
    }
    crc
}

/// Encode a postcard payload into the universal COBS+CRC16 frame.
/// Layout: 0xA5 | SchemaVer(1) | SrcNode(1) | DstNode(1) | Seq(1) | postcard payload | CRC16(2) | 0x00
pub fn encode_frame(src: u8, dst: u8, seq: u8, msg: &UniversalMsg) -> Vec<u8> {
    // postcard encode (no std)
    let postcard_bytes = postcard::postcard::to_stdvec(msg).expect("postcard encode fail");

    let mut payload = vec![0xA5]; // magic start
    payload.push(0x01);           // SchemaVer
    payload.push(src);
    payload.push(dst);
    payload.push(seq);
    payload.extend_from_slice(&postcard_bytes);

    let crc = crc16_compute(&payload);
    payload.push((crc & 0xFF) as u8);
    payload.push(((crc >> 8) & 0xFF) as u8);
    payload.push(0x00); // end marker

    // COBS encode (replace 0x00 delimiter with length+1, inject 0x00 at end)
    let cobs_encoded = cobs::encode(&payload);
    cobs_encoded
}

/// Decode a COBS+CRC16 frame back into src/dst/seq/UniversalMsg.
pub fn decode_frame(data: &[u8]) -> Result<Frame, DecodeError> {
    // Strip COBS: find and remove the 0x00 terminator, then decode
    let mut cobs_decoded = cobs::decode(data).map_err(|_| DecodeError::Cobs)?;
    // Remove trailing 0x00 if present
    if cobs_decoded.last() == Some(&0x00) {
        cobs_decoded.pop();
    }
    // First byte must be 0xA5
    if cobs_decoded.first() != Some(&0xA5) {
        return Err(DecodeError::Magic);
    }
    let payload = &cobs_decoded[1..cobs_decoded.len()-2]; // strip magic+schema+crc+end

    // Verify CRC
    let expected_crc = u16::from(payload[payload.len()-2]) | (u16::from(payload[payload.len()-1]) << 8);
    let computed_crc = crc16_compute(&payload[..payload.len()-2]);
    if expected_crc != computed_crc {
        return Err(DecodeError::CrcMismatch);
    }

    // Remove CRC from payload slice
    let msg_payload = &payload[..payload.len()-2];

    // Decode postcard
    let (msg, remaining) = postcard::postcard::from_bytes::<UniversalMsg>(msg_payload)
        .map_err(|_| DecodeError::PostcardDecode)?;

    let src = payload[0];
    let dst = payload[1];
    let seq = payload[2];

    Ok(Frame {
        src_node: src,
        dst_node: dst,
        seq,
        msg: UniversalMsg { msg_id: msg.msg_id, payload: msg.payload.to_vec() },
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    Magic,
    Cobs,
    CrcMismatch,
    PostcardDecode,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::Magic => write!(f, "Invalid frame magic byte"),
            DecodeError::Cobs => write!(f, "COBS decode failed"),
            DecodeError::CrcMismatch => write!(f, "CRC16 mismatch"),
            DecodeError::PostcardDecode => write!(f, "Postcard payload decode failed"),
        }
    }
}
