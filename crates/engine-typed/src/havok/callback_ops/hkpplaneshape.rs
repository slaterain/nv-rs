use super::{load_bits, load_vec, store_vec, zip_with};
use engine_core::prelude::*;
const PLANE: u32 = 0x10;
fn plane_distance(first: Vec4, second: Vec4, plane_offset: f32) -> f32 {
    let p = engine_core::sse::mulps(first, second);
    engine_core::sse::add(
        engine_core::sse::add(p[2], plane_offset),
        engine_core::sse::add(p[1], p[0]),
    )
}
fn point_inside_box(e: &Engine, shape: u32, from: Vec4, to: Vec4, t: f32) -> bool {
    let ones = load_vec(e, ONES);
    let splat = [t; 4];
    let blended = zip_with(zip_with(ones, splat, |a, b| a - b), from, |a, b| a * b);
    let moved = zip_with(to, splat, |a, b| a * b);
    let point = zip_with(blended, moved, |a, b| a + b);
    let offset = zip_with(point, load_vec(e, shape + CENTRE), |a, b| a - b);
    let mask = load_bits(e, ABSOLUTE_MASK);
    let half = load_vec(e, shape + HALF_EXTENTS);
    (0..3).all(|lane| f32::from_bits(offset[lane].to_bits() & mask[lane]) <= half[lane])
}
const ABSOLUTE_MASK: u32 = 0x0101_7d10;
const CENTRE: u32 = 0x20;
const HALF_EXTENTS: u32 = 0x30;
const ONES: u32 = 0x010e_c7f0;

type Vec4 = [f32; 4];

const PROFILE_BEGIN_CAST_RAY: u32 = 0x010d_0e4c;
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const PROFILE_END: u32 = 0x010c_41f8;
// Typed from 00d55000
pub fn plane_shape_cast_sphere(e: &mut Engine, this: Ptr, input: u32, body: u32, collector: u32) {
    let shape = this.addr();
    let plane = load_vec(e, shape + PLANE);
    let from = load_vec(e, input);
    let radius = x87_quiet(e.mem.f32(input + 0x30));
    let dist_from = plane_distance(plane, from, plane[3]);
    let to = load_vec(e, input + 0x10);
    let dist_to = plane_distance(plane, to, plane[3]);
    let a = crate::native::to_float(f64::from(dist_from) - f64::from(radius));
    let b = crate::native::to_float(f64::from(dist_to) - f64::from(radius));
    if b >= 0.0 {
        return;
    }
    let span = f64::from(a) - f64::from(b);
    let limit = f64::from(e.mem.f32(input + 0x34));
    if limit > span {
        return;
    }
    let fraction = if a <= 0.0 {
        0.0f32
    } else {
        crate::native::to_float(f64::from(a) / span)
    };
    if !point_inside_box(e, shape, from, to, fraction) {
        return;
    }
    e.with_stack(0x50, |e, output| {
        let out = output.addr();
        store_vec(e, out, plane);
        e.mem.set_f32(out + 0x10, x87_quiet(fraction));
        e.mem.set_u32(out + 0x14, u32::MAX);
        e.mem.set_u32(out + 0x20, u32::MAX);
        e.mem.set_u32(out + 0x40, 0);
        e.vcall(collector, 0, &args![body, output]);
    });
}

// Typed from 00d552f0
pub fn plane_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr,
    result: u32,
    input: u32,
    output: u32,
) -> u32 {
    let shape = this.addr();
    profile_record(e, PROFILE_BEGIN_CAST_RAY);
    let from = load_vec(e, input);
    let plane = load_vec(e, shape + PLANE);
    let d1 = plane_distance(from, plane, plane[3]);
    let plane = load_vec(e, shape + PLANE);
    let to = load_vec(e, input + 0x10);
    let d2 = plane_distance(plane, to, plane[3]);
    let mut hit = false;
    if d1 >= 0.0 && d2 < 0.0 {
        let fraction = crate::native::to_float(f64::from(d1) / (f64::from(d1) - f64::from(d2)));
        if point_inside_box(e, shape, from, to, fraction) {
            let index = e.mem.u32(output + 0x40);
            e.mem.set_f32(output + 0x10, x87_quiet(fraction));
            let plane = load_vec(e, shape + PLANE);
            store_vec(e, output, plane);
            e.mem.set_u32(
                output
                    .wrapping_add(index.wrapping_mul(4))
                    .wrapping_add(0x20),
                u32::MAX,
            );
            hit = true;
        }
    }
    e.mem.set_u8(result, u8::from(hit));
    profile_record(e, PROFILE_END);
    result
}
