use engine_core::prelude::*;
const SEARCH_LIMIT: u32 = 0x0105_6528;
const SEARCH_STEP: u32 = 0x0101_6408;
fn fistp(value: f32) -> i32 {
    engine_core::x87::fistp(f64::from(value))
}
const CONVEX_RADIUS: u32 = 0x10;
const CYLINDER_RADIUS: u32 = 0x14;
const VERTEX_A: u32 = 0x20;
const VERTEX_B: u32 = 0x30;
// Typed from 00d571d0
pub fn the_search_stops_at_the_first_step_that_rounds_to_one(e: &mut Engine) -> f32 {
    let step: f64 = e.global(SEARCH_STEP);
    let limit: f32 = e.global(SEARCH_LIMIT);
    let mut value = 0.0f32;
    while fistp(value) == 0 {
        value = crate::native::to_float(f64::from(value) + step);
        if limit.partial_cmp(&value) != Some(std::cmp::Ordering::Greater) {
            return 1.0;
        }
    }
    value
}

// Typed from 00d573e0
pub fn radius_setter_fills_the_end_point_fourth_lanes(e: &mut Engine, this: Ptr, radius: f32) {
    let me = this.addr();
    let radius = x87_quiet(radius);
    e.mem.set_f32(me + CYLINDER_RADIUS, radius);
    // `FLD [+0x10]`, `FADD ST0,ST1`; then `FADD [+0x10]` (a memory operand) onto the radius:
    // the x87 choice of NaN.
    let convex = e.mem.u32(me + CONVEX_RADIUS);
    let sum = rounded(x87_load32(convex) + f64::from(radius));
    e.mem.set_u32(me + VERTEX_A + 0xc, store_float(sum));
    let sum = rounded(f64::from(radius) + x87_m32(convex));
    e.mem.set_u32(me + VERTEX_B + 0xc, store_float(sum));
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
