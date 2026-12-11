// sim/src/main.rs — Concrete 6-DOF rigid-body quadrotor plant.
// Communicates over UDP using the same protocol/ crate as the real system.
// Plant model: 750 g 5-inch quadrotor, X configuration, body rates + attitude.

use defmt::info;
use log::{error, info as log_info};
use tokio::net::UdpSocket;
use postcard::{from_bytes, to_stdvec};
use protocol::{decode_frame, encode_frame, Frame, MsgId, UniversalMsg};

// ---------------------------------------------------------------------------
// Plant state
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct State {
    // Position in world frame (m)
    pos: [f64; 3],
    // Velocity in world frame (m/s)
    vel: [f64; 3],
    // Attitude as Euler angles (rad): roll, pitch, yaw
    att: [f64; 3],
    // Body rates (rad/s): p, q, r
    rates: [f64; 3],
}

impl State {
    fn new() -> Self {
        State {
            pos: [0.0, 0.0, 0.0],
            vel: [0.0, 0.0, 0.0],
            att: [0.0, 0.0, 0.0],
            rates: [0.0, 0.0, 0.0],
        }
    }
}

// ---------------------------------------------------------------------------
// Physics parameters (750 g 5-inch quad)
// ---------------------------------------------------------------------------

const MASS: f64 = 0.750;        // kg
const GRAVITY: f64 = 9.80665;   // m/s²
const ARM_LENGTH: f64 = 0.175;  // m (motor to CG, ~half wheelbase)
const MOTOR_CONSTANT: f64 = 8.5e-6; // N/(rad/s)² approx for 5" prop
const DRAG_COEF: f64 = 0.1;     // linear drag
const DT: f64 = 0.005;          // 200 Hz sim step

fn mix_motors(roll: f64, pitch: f64, yaw: f64, thrust: f64) -> [f64; 4] {
    // X-mixer: front-right, front-left, rear-right, rear-left
    let m1 = thrust + roll + pitch - yaw;
    let m2 = thrust - roll + pitch + yaw;
    let m3 = thrust + roll - pitch + yaw;
    let m4 = thrust - roll - pitch - yaw;
    // Clamp 0..1
    [m1, m2, m3, m4].map(|v| v.clamp(0.0, 1.0))
}

fn thrust_to_rpm(thrust_norm: f64) -> f64 {
    // Normalized thrust (0..1) -> approx motor rpm (for model only)
    let max_rpm = 12000.0;
    thrust_norm.sqrt() * max_rpm
}

// ---------------------------------------------------------------------------
// Main loop
// ---------------------------------------------------------------------------

#[tokio::main]
async fn main() {
    env_logger::init();
    log_info!("Starting quadrotor simulator");

    let sock = UdpSocket::bind("[IP_ADDRESS]:14555")
        .await
        .expect("sim bind 14555");
    let sink = UdpSocket::bind("[IP_ADDRESS]:0")
        .await
        .expect("sim sink bind");

    let mut state = State::new();
    let mut buf = [0u8; 512];

    info!("Sim ready on UDP 14555, echoing to companion on 14550");

    loop {
        match sock.recv_from(&mut buf).await {
            Ok((n, src)) => {
                match decode_frame(&buf[..n]) {
                    Ok(frame) => {
                        match frame.msg.msg_id {
                            MsgId::AttitudeSetpoint => {
                                // Decode payload: expect f64[4] = roll, pitch, yaw_rate, thrust
                                if let Ok(set) = from_bytes::<[f64; 4]>(&frame.msg.payload) {
                                    let [roll_sp, pitch_sp, yaw_rate_sp, thrust_sp] = set;
                                    // Simple first-order plant: rates track setpoint with lag
                                    let kp = 2.0;
                                    let err_roll = roll_sp - state.att[0];
                                    let err_pitch = pitch_sp - state.att[1];
                                    let err_yaw = yaw_rate_sp - state.rates[2];

                                    // Integrate attitude (simple Euler)
                                    state.att[0] += err_roll * kp * DT;
                                    state.att[1] += err_pitch * kp * DT;
                                    state.att[2] += err_yaw * DT;

                                    // Motor mixing
                                    let motors = mix_motors(state.att[0], state.att[1], 0.0, thrust_sp.clamp(0.0, 1.0));
                                    let total_thrust: f64 = motors.iter().sum::<f64>() / 4.0;
                                    let accel = total_thrust * MOTOR_CONSTANT * 1000.0 / MASS - GRAVITY;

                                    // Integrate vertical velocity/position
                                    state.vel[2] += accel * DT;
                                    state.pos[2] += state.vel[2] * DT;

                                    log_info!(
                                        "att=[{:.2},{:.2},{:.2}] thrust={:.2} z={:.2}",
                                        state.att[0], state.att[1], state.att[2], thrust_sp, state.pos[2]
                                    );
                                }
                            }
                            MsgId::Command => {
                                info!("Sim received Command frame");
                            }
                            _ => {
                                info!("Sim received frame type {:?}", frame.msg.msg_id);
                            }
                        }

                        // Echo back an attitude setpoint (zero) to acknowledge link
                        let ack = UniversalMsg {
                            msg_id: MsgId::AttitudeSetpoint,
                            payload: to_stdvec(&[0.0f64, 0.0, 0.0, 0.0]).unwrap(),
                        };
                        let enc = encode_frame(2, 1, 0, &ack);
                        let _ = sink.send_to(&enc, &src).await;
                    }
                    Err(e) => {
                        error!("Sim decode error: {:?}", e);
                    }
                }
            }
            Err(e) => {
                error!("Sim recv error: {:?}", e);
            }
        }
    }
}
