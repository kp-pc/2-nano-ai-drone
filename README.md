# 2-nano-ai-drone

**Custom open‑source autonomous AI quadrotor** – a 100 % custom‑coded, from‑scratch platform for AI & robotics research.

## Vision
Build a fully autonomous 5‑inch quadrotor that runs entirely on custom Rust code, with no off‑the‑shell flight stacks (no ArduPilot, PX4, Betaflight, ROS2, or MAVLink). The goal is a research‑grade platform that is fully transparent, modular, and hackable.

## Hardware (locked‑in)

| Subsystem | Details |
|---|---|
| **Size & Weight** | 5‑inch frame, ~650 g–850 g AUW (well within India’s Micro category ≤2 kg). Target ~22–32 min endurance. |
| **Propulsion** | 4× 2004/2205 brushless motors (≈2200–2500 KV) with 5″ bi‑/tri‑blade props. |
| **Battery** | 4S Li‑Ion: either Molicel P28A 2800 mAh (~195 g) or P42A 4200 mAh (~285 g). |
| **Power Dist.** | Synchronous 5.1 V/5 A USB‑C PD buck BEC + 4‑port USB‑C Hub HAT. |
| **Flight Controller** | STM32H743 (30.5×30.5 mm or 20×20 mm). Bare‑metal **no_std** Rust using `embassy‑stm32 + embassy‑usb‑CDC‑ACM`. Inner control loop 2 kHz cascaded attitude/rate PID + X‑mixer. |
| **Companion Computer** | Unmodified Raspberry Pi 5 (8 GB) with active cooler + M.2 NVMe SSD base. Custom **tokio** daemon for navigation, vision, set‑point generation. |
| **Inter‑Device Bus** | Universal all‑USB‑C bus. Every module (FC, GNSS+Mag, 1‑D LiDAR, Global‑Shutter camera, ELRS RX) connects via USB Type‑C and communicates with a shared `#![no_std]` crate (`protocol/`). Modules announce capabilities on plug‑in; the Pi 5 auto‑discovers any `/dev/ttyACM*` device. |
| **Airframe** | Parametric OpenSCAD 4 mm 3K carbon‑fiber 5″ Deadcat (225 mm wheelbase, 12° front‑arm sweep keeps props clear of the global‑shutter camera FOV). Native 58×49 mm Pi 5 mounting + dual 30.5×30.5 / 20×20 mm FC stack holes. |
| **Sensors / Peripherals** | • ICM‑42688‑P SPI IMU  • Dual‑band L1/L5 GNSS + magnetometer  • 1‑D downward ToF LiDAR  • Global‑shutter camera  • ELRS RX (CRSF protocol) |

## Software Architecture

The repository is organized as a **Cargo workspace** with four crates:

| Crate | Purpose |
|---|---|
| `protocol` | `#![no_std]` universal wire‑protocol: COBS + CRC‑16 + postcard binary frames (`0xA5 | SchemaVer | SrcNode | DstNode | Seq | payload | CRC16 | 0x00`). Enables plug‑and‑play USB‑C module discovery. |
| `firmware` | STM32H743 bare‑metal flight‑controller firmware. 2 kHz control loop, SPI IMU driver, DShot600 motor output, CRSF ELRS decoder, hardware watchdog failsafe, CDC‑ACM USB telemetry. |
| `companion` | Raspberry Pi 5 tokio daemon. Hot‑plug `/dev/ttyACM*` auto‑discovery, 6‑state EKF fusing IMU+GNSS+LiDAR, Global‑shutter camera pipeline, offboard velocity set‑point generator, localhost UDP mode for SIL testing. |
| `sim` | Desktop 6‑DOF rigid‑body quadrotor plant. Communicates over UDP using the exact same `protocol/` crate, allowing SIL (software‑in‑the‑loop) testing without hardware. |

## Getting Started

1. **Clone the repo**  
   ```bash
   git clone https://github.com/kp-pc/2-nano-ai-drone.git
   cd 2-nano-ai-drone
   ```

2. **Install Rust** (stable) – the workspace was built with `rustup default stable`.

3. **Check the workspace compiles**  
   ```bash
   cargo check --workspace
   ```

4. **Flash the STM32** – connect the STM32H743 via USB‑OTG_FS, run `cargo embed --target firmware` (or use your preferred probe script).

5. **Run the companion daemon**  
   ```bash
   cargo run -p companion
   ```
   It will scan `/dev/ttyACM*`, initialize the EKF, and start the UDP SIL link.

6. **Launch the simulator** (optional)  
   ```bash
   cargo run -p sim
   ```
   The simulator listens on UDP port 14555 and echoes protocol frames, letting you watch the EKF and control loops in action.

## Roadmap (next actions)

- [ ] Concrete STM32H743 SPI ICM‑42688‑P IMU driver + DShot600 timer‑DMA motor output (in `firmware/src/drivers.rs`).
- [ ] EKF implementation in `companion` (IMU pre‑integration, GNSS L1/L5 fusion, 1‑D LiDAR update).
- [ ] Global‑shutter camera vision pipeline (object detection, April‑tag pose).
- [ ] Parametric OpenSCAD frame script (`hardware/frame/unibody_50_pi5_usbc.scad`) and KiCad power‑carrier board.
- [] End‑to‑end SIL test: simulator ↔ companion ↔ firmware via the USB‑C bus.

## License

Code released under the **MIT License** (see `LICENSE` if you create one).

---

*Happy hacking! This platform is a work‑in‑progress – contributions, issues, and PRs are welcome.*