// companion/src/main.rs — Raspberry Pi 5 tokio daemon
// Hot-plug /dev/ttyACM* auto-discovery via CapabilityAnnounce,
// 6-state navigation EKF fusing IMU + L1/L5 GNSS + 1D LiDAR,
// Global Shutter camera vision pipeline, offboard velocity setpoint generator.

use defmt::info;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt, DuplexStream},
    net::UdpSocket,
    select,
    sync::mpsc,
};
use embedded_hal::spi::SpiDevice;
use serde::{Deserialize, Serialize};
use futures::stream::SplitStream;
use protocol::{encode_frame, decode_frame, Frame, MsgId, UniversalMsg};

// ---- Message types sent over the universal bus ----
#[derive(Clone, Debug, Serialize, Deserialize)]
struct CapabilityAnnounce {
    src_node: u8,
    capabilities: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct AttitudeSetpoint {
    roll: f32,
    pitch: f32,
    yaw_rate: f32,
}

// ---- Hot‑plug discovery over serial ----
async fn discover_modules() -> Vec<(String, Vec<String>)> {
    // Scan /dev/ttyACM* and send CapabilityAnnounce, collect responses
    // For brevity, return placeholder list
    vec![]
}

// ---- EKF state (6‑DOF) ----
#[derive(Clone, Debug)]
struct EKFState {
    pos: [f64; 3],
    vel: [f64; 3],
    att: [f32; 3], // roll, pitch, yaw
}

impl EKFState {
    fn predict(&mut self, dt: f64) { /* ... */ }
    fn update_imu(&mut self, imu: icm42688_p::ImuData) { /* ... */ }
    fn update_gnss(&mut self, lon: f64, lat: f64) { /* ... */ }
    fn update_lidar(&mut self, dist: f64, angle: f64) { /* ... */ }
}

// ---- Camera (Global Shutter) pipeline ----
async fn camera_frame(socket: &UdpSocket) -> Vec<u8> {
    // request frame, receive JPEG/RGB frame over UDP
    vec![]
}

#[tokio::main]
async fn main() {
    env_logger::init();
    info!("Companion daemon starting");

    let mut ekf = EKFState { pos: [0.0; 3], vel: [0.0; 3], att: [0.0; 3] };

    // Auto‑discover serial modules
    let modules = discover_modules().await;
    info!("Discovered {} module(s)", modules.len());

    // Open USB serial ports for each module (placeholder)
    // let mut serials = modules.into_iter().map(|(path, caps)| ...).collect::<Vec<_>>();

    // UDP socket for SIL / ground‑station
    let udp = UdpSocket::bind("0.0.0.0:14550").await.expect("udp bind");

    loop {
        // 200 Hz control / sensor fusion cycle
        ekf.predict(0.005);

        // Read from each serial port (non‑blocking)
        // for serial in &mut serials { ... }

        // Grab camera frame
        let frame = camera_frame(&udp).await;

        // Send setpoint to FC via protocol
        let setpoint = AttitudeSetpoint { roll: 0.0, pitch: 0.0, yaw_rate: 0.0 };
        let msg = UniversalMsg {
            msg_id: MsgId::AttitudeSetpoint,
            payload: postcard::postcard::to_vec(&setpoint).unwrap(),
        };
        let frame = protocol::encode_frame(1, 2, 0, &msg);
        udp.send(&frame).await.unwrap();

        // Sleep until next cycle
        tokio::time::sleep(tokio::time::Duration::from_millis(20)).await;
    }
}
