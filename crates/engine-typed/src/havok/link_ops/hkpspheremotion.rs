use super::{load_vec, shufps};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
const ANGULAR_VELOCITY: u32 = 0xe0;
const CENTRE_OF_MASS: u32 = 0x60;
const INVERSE_INERTIA: u32 = 0xc0;
const INVERSE_MASS: u32 = 0xcc;
const LINEAR_VELOCITY: u32 = 0xd0;

// Typed from 00d1e5a0
pub fn hkp_sphere_motion_get_projected_point_velocity(
    e: &mut Engine,
    this: Ptr,
    point: Ptr,
    normal: Ptr,
    out_velocity: Ptr,
    out_mass: Ptr,
) {
    let base = this.addr();
    let centre = load_vec(e, base + CENTRE_OF_MASS);
    let arm = engine_core::sse::subps(load_vec(e, point.addr()), centre);
    let direction = load_vec(e, normal.addr());
    let first = engine_core::sse::mulps(shufps(direction, direction, 0xc9), shufps(arm, arm, 0xd2));
    let second =
        engine_core::sse::mulps(shufps(direction, direction, 0xd2), shufps(arm, arm, 0xc9));
    let linear = engine_core::sse::mulps(load_vec(e, base + LINEAR_VELOCITY), direction);
    let cross = engine_core::sse::subps(first, second);
    let angular = engine_core::sse::mulps(load_vec(e, base + ANGULAR_VELOCITY), cross);
    // `ADDSS` with the higher lane as the destination (the SSE NaN rules).
    let sum = |v: Vec4| engine_core::sse::add(v[2], engine_core::sse::add(v[1], v[0]));
    let angular_sum = sum(angular);
    let linear_sum = sum(linear);
    let squares = engine_core::sse::mulps(cross, cross);
    let velocity = engine_core::sse::add(angular_sum, linear_sum);
    e.mem
        .set_u32(out_velocity.addr(), x87_quiet_bits(velocity.to_bits()));
    // `FLD [+0xC0]`, `FMUL` the scratch float, `FADD [+0xCC]` (a memory operand): the x87
    // choice of NaN.
    let inertia = x87_load32(e.mem.u32(base + INVERSE_INERTIA));
    let square_sum = sum(squares);
    let mass = rounded(
        rounded(inertia * x87_m32(square_sum.to_bits())) + x87_m32(e.mem.u32(base + INVERSE_MASS)),
    );
    e.mem.set_u32(out_mass.addr(), store_float(mass));
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
