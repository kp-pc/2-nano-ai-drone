// sim/src/main.rs — 6‑DOF desktop physics simulator for the 5" quadrotor
// Communicates over UDP using the same protocol/ crate as the real system.

use defmt::info;
use tokio::net::UdpSocket;
use futures::StreamExt;
use protocol::{decode_frame, encode_frame, Frame, MsgId, UniversalMsg};

#[tokio::main]
async fn main() {
    env_logger::init();
    info!("Starting quadrotor simulator");

    let sock = UdpSocket::bind("127.0.0.1:14555").await.expect("sim bind");
    let sink = UdpSocket::bind("127.0.0.1:14550").await.expect("sink bind");

    loop {
        // In a real setup we'd drive the plant dynamics here.
        // For now just wait for a protocol message from the companion.
        let mut buf = [0u8; 256];
        let n = sock.recv(&mut buf).await.expect("sim recv");
        let frame = decode_frame(&buf[..n]).expect("decode frame");
        info!("Sim received frame: {:?}", frame.msg.msg_id);

        // Echo back a setpoint so the companion knows the link is live
        let setpoint = UniversalMsg {
            msg_id: MsgId::AttitudeSetpoint,
            payload: postcard::postcard::to_vec(&(0f32, 0f32, 0f32)).unwrap(),
        };
        let enc = encode_frame(1, 2, 0, &setpoint);
        sink.send(&enc).await.expect("sim send");
    }
}
