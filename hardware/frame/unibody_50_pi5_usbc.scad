// hardware/frame/unibody_50_pi5_usbc.scad
// Parametric OpenSCAD carbon-fiber 5" Deadcat frame.
// Target: ~650-850 g AUW, 225 mm wheelbase, 12° front-arm sweep.
// Mounts: native 58x49 mm Pi 5 base, dual 30.5x30.5 / 20x20 mm FC stack holes.
// Output: STL exportable; DXF export helper included for CNC/plasma cutting.

include <BOSL2/std.scad>;   // optional; remove if BOSL2 not installed

/* -------------------- Parameters -------------------- */

wheelbase   = 225;      // motor-to-motor center distance (mm)
arm_width   = 15;       // arm width (mm)
arm_thick   = 4;        // CF plate thickness (mm)
sweep_angle = 12;       // front arm sweep (°)
motor_holes = [ [0,0], [19,19], [-19,-19] ]; // relative motor mount hole pattern

pi5_footprint = [58, 49]; // Pi 5 native mounting footprint (mm)
pi5_holes     = [ [15,15], [43,15], [15,34], [43,34] ]; // Pi 5 corner standoff holes

fc_305 = [30.5, 30.5];
fc_2020 = [20, 20];
fc_hole_dia = 3.2;   // M3 standoff clearance

stack_height = 20;   // distance between FC top plate and bottom plate

/* -------------------- Geometry Helpers -------------------- */

module motor_arm(position = [0,0], sweep = sweep_angle) {
    // Main arm plate
    hull() {
        translate(position)
            square([arm_width, arm_thick], center = true);
        // extended motor mount end
        translate([position[0] + wheelbase/2, position[1], 0])
            square([arm_width, arm_thick], center = true);
    }
    // motor mounting holes
    for (hole = motor_holes) {
        translate([position[0] + hole[0], position[1] + hole[1], 0])
            rotate([0,0, sweep])
                cylinder(h = arm_thick + 2, d = fc_hole_dia, center = true, $fn = 32);
    }
}

module pi5_mount() {
    // Base plate 58x49 mm
    cube([pi5_footprint[0], pi5_footprint[1], arm_thick], center = true);
    // Standoff holes
    for (hole = pi5_holes) {
        translate([hole[0] - pi5_footprint[0]/2, hole[1] - pi5_footprint[1]/2, 0])
            cylinder(h = arm_thick + 2, d = 3.5, center = true, $fn = 32);
    }
}

module fc_mount(size = fc_305, position = [0,0], height = stack_height) {
    square_plate = size[0] > size[1] ? size[0] : size[1];
    cube([size[0], size[1], arm_thick], center = true);
    // Four corner holes
    for (x = [-1,1])
        for (y = [-1,1])
            translate([x * size[0]/2, y * size[1]/2, 0])
                cylinder(h = arm_thick + 2, d = fc_hole_dia, center = true, $fn = 32);
}

module unibody_frame() {
    difference() {
        union() {
            // Four arms in deadcat X configuration
            motor_arm([0, wheelbase/2]);                     // front right
            motor_arm([0, -wheelbase/2]);                    // front left
            motor_arm([wheelbase/2, 0], -sweep_angle);       // rear right
            motor_arm([-wheelbase/2, 0], -sweep_angle);      // rear left

            // Center plate (Pi 5 mount + FC stack)
            pi5_mount();
            fc_mount(fc_305, [0, 0], stack_height);          // 30.5x30.5 mount
            fc_mount(fc_2020, [0, 0], stack_height + 5);     // 20x20 alternate
        }

        // Cutouts for electronics clearance (optional weight reduction)
        // Battery strap slots
        translate([0, 0, -arm_thick/2 - 1])
            cube([40, 10, arm_thick + 2], center = true);

        // USB-C port cutout (center of Pi 5 footprint)
        translate([-pi5_footprint[0]/4, 0, -arm_thick/2 - 1])
            cube([12, 8, arm_thick + 2], center = true);
    }
}

/* -------------------- DXF Export Helper -------------------- */

module dxf_projection() {
    projection(cut = false) unibody_frame();
}

/* -------------------- Main -------------------- */

// Uncomment one:
// unibody_frame();
// dxf_projection();
