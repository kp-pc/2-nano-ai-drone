// companion/src/main.rs — Raspberry Pi 5 tokio daemon
// Hot-plug /dev/ttyACM* auto-discovery via CapabilityAnnounce,
// 6-state navigation EKF fusing IMU + L1/L5 GNSS + 1D LiDAR,
// Global Shutter camera vision pipeline, offboard velocity setpoint generator.
// Communicates over UDP using the same protocol/ crate as the real system.

use defmt::info;
use log::{error, info as log_info};
use tokio::net::UdpSocket;
use postcard::{from_bytes, to_stdvec};
use protocol::{encode_frame, decode_frame, Frame, MsgId, UniversalMsg};

// ---------------------------------------------------------------------------
// IMU data from the ICM-42688-P (mirrors the firmware driver output)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ImuData {
    pub accel: [i16; 3],   // raw accelerometer ticks
    pub gyro: [i16; 3],    // raw gyroscope ticks
    pub temp: i16,         // raw temperature
}

// ---------------------------------------------------------------------------
// Message types sent over the universal bus
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct CapabilityAnnounce {
    src_node: u8,
    capabilities: Vec<String>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct AttitudeSetpoint {
    roll: f32,
    pitch: f32,
    yaw_rate: f32,
}

// ---------------------------------------------------------------------------
// EKF state (6-DOF)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct EKFState {
    pos: [f64; 3],
    vel: [f64; 3],
    att: [f64; 3], // roll, pitch, yaw
}

impl EKFState {
    fn predict(&mut self, _dt: f64) {
        // TODO: constant-velocity prediction with process noise
    }

    fn update_imu(&mut self, _imu: &ImuData) {
        // TODO: gyro/accel preintegration, attitude update
    }

    fn update_gnss(&mut self, _lon: f64, _lat: f64) {
        // TODO: L1/L5 GNSS position update
    }

    fn update_lidar(&mut self, _dist: f64, _angle: f64) {
        // TODO: 1-D downward LiDAR height update
    }
}

// ---------------------------------------------------------------------------
// Hot-plug discovery over serial (stubbed for now)
// ---------------------------------------------------------------------------

async fn discover_modules() -> Vec<(String, Vec<String>)> {
    // Scan /dev/ttyACM* and send CapabilityAnnounce, collect responses
    // For now return empty — real discovery opens each /dev/ttyACM*,
    // sends CapabilityAnnounce, waits for reply.
    vec![]
}

// ---------------------------------------------------------------------------
// Main loop
// ---------------------------------------------------------------------------

#[tokio::main]
async fn main() {
    env_logger::init();
    log_info!("Companion daemon starting");

    let mut ekf = EKFState {
        pos: [0.0; 3],
        vel: [0.0; 3],
        att: [0.0; 3],
    };

    // Auto-discover serial modules
    let modules = discover_modules().await;
    log_info!("Discovered {} module(s)", modules.len());

    // UDP socket for SIL / ground-station
    let udp = UdpSocket::bind("0.0.0.0:14550")
        .await
        .expect("udp bind 14550");

    let mut buf = [0u8; 512];

    log_info!("Companion ready on UDP 14550, 200 Hz loop");

    loop {
        // 200 Hz control / sensor fusion cycle
        ekf.predict(0.005);

        // Non-blocking poll for incoming setpoints from ground station / sim
        match udp.recv_from(&mut buf) {
            Ok((n, src)) => {
                match decode_frame(&buf[..n]) {
                    Ok(frame) => match frame.msg.msg_id {
                        MsgId::AttitudeSetpoint => {
                            if let Ok(set) =
                                from_bytes::<AttitudeSetpoint>(&frame.msg.payload)
                            {
                                log_info!(
                                    "Setpoint: roll={:.2} pitch={:.2} yaw_rate={:.2}",
                                    set.roll, set.pitch, set.yaw_rate
                                );
                            }
                        }
                        MsgId::Command => {
                            log_info!("Received Command frame");
                        }
                        _ => {
                            log_info!("Received frame type {:?}", frame.msg.msg_id);
                        }
                    },
                    Err(e) => error!("Decode error: {:?}", e),
                }
                let _ = src;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) => error!("UDP recv error: {:?}", e),
        }

        // Send setpoint to FC via protocol (mock: zero setpoint)
        let setpoint = AttitudeSetpoint {
            roll: 0.0,
            pitch: 0.0,
            yaw_rate: 0.0,
        };
        let msg = UniversalMsg {
            msg_id: MsgId::AttitudeSetpoint,
            payload: to_stdvec(&setpoint).unwrap(),
        };
        let enc = encode_frame(1, 2, 0, &msg);
        let _ = udp.send(&enc).await;

        // Sleep until next 200 Hz cycle
        tokio::time::sleep(tokio::time::Duration::from_millis(5)).await;
    }
}
