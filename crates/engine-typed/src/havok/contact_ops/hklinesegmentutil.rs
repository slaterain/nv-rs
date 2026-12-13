use engine_core::prelude::*;
fn dot3(a: Vec4, b: Vec4) -> f32 {
    use engine_core::sse::{add as add_lanes, mulps};
    let p = mulps(a, b);
    add_lanes(p[2], add_lanes(p[1], p[0]))
}
fn load(e: &Engine, at: Ptr) -> Vec4 {
    let at = at.addr();
    [
        e.mem.f32(at),
        e.mem.f32(at + 4),
        e.mem.f32(at + 8),
        e.mem.f32(at + 12),
    ]
}
fn scaled_add(scale: f32, direction: Vec4, base: Vec4) -> Vec4 {
    engine_core::sse::addps(engine_core::sse::mulps([scale; 4], direction), base)
}
fn store(e: &mut Engine, at: u32, value: Vec4) {
    for (lane, component) in value.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            component,
        );
    }
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    engine_core::sse::subps(a, b)
}
type Vec4 = [f32; 4];
// Typed from 00d230e0
pub fn hk_line_segment_closest_point(e: &mut Engine, point: Ptr, a: Ptr, b: Ptr, out: Ptr) -> u32 {
    let a = load(e, a);
    let b = load(e, b);
    let p = load(e, point);
    let along = sub(b, a);
    let projection = dot3(sub(p, a), along);
    let length_squared = dot3(along, along);
    if projection <= 0.0 {
        store(e, out.addr(), a);
        return 8;
    }
    if length_squared <= projection {
        store(e, out.addr(), b);
        return 4;
    }
    // `FDIVP` of the two loaded floats (the x87 choice of NaN).
    let fraction = f32::from_bits(store_float(rounded(
        x87_load32(projection.to_bits()) / x87_load32(length_squared.to_bits()),
    )));
    store(e, out.addr(), scaled_add(fraction, along, a));
    0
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
