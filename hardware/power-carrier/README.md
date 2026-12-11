// hardware/power-carrier/
// Notes for custom KiCad board: 4-port USB-C hub + 5.1V/5A buck BEC.
//
// Board: 2-layer, 70x70 mm (fits inside Pi 5 footprint)
// Schematic notes:
//
//   1. Input: 4S Li-Ion (12.6V–16.8V) → XT60 connector → reverse-polarity MOSFET + fuse.
//   2. Buck BEC: TPS5430 / MP1584EN style synchronous buck,
//      set to 5.1V @ 5A continuous, output to USB-C hub VBUS rail.
//   3. USB-C hub: GL3523 or FE1.1s 4-port USB 2.0 hub,
//      each port ESD protected, current limited (2.4A per port max).
//   4. PD negotiation: two CC lines per port to PD controller (e.g. STM32G0),
//      advertise 5V/3A or 9V/2A PDO; default 5V/3A safe for Pi 5.
//   5. GPIO/headers:
//      - I2C to Pi 5 for current/voltage telemetry (INA219).
//      - Enable pin per port (hot-swap / power-cycle modules).
//   6. Layout rules:
//      - Power trace width ≥ 2 mm for 5A path.
//      - Place buck inductor close to BEC IC, ground plane beneath.
//      - USB-C differential pairs: 90 Ω controlled impedance, length matched.
//
// BOM (top-level):
//   - XT60 connector, 1 pcs
//   - Synchronous buck regulator (5.1V/5A), 1 pcs
//   - USB-C receptacle (reversed for hub), 4 pcs
//   - USB 2.0 hub IC, 1 pcs
//   - ESD protection array, 4 pcs
//   - Schottky diode (reverse polarity), 1 pcs
//   - 100 µF + 10 µF ceramic caps (input/output), several
//   - INA219 current shunt monitor, 1 pcs
//   - 2x3 pin header (I2C + enable), 1 pcs
//
// KiCad project files (.kicad_sch, .kicad_pub) to be added once
// the schematic is drafted in KiCad 8+.
