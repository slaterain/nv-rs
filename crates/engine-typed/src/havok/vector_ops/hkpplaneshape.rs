use super::{load_vec, store_vec};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
const PLANE: u32 = 0x10;
fn plane_distance(first: Vec4, second: Vec4, plane_offset: f32) -> f32 {
    let p = engine_core::sse::mulps(first, second);
    engine_core::sse::add(
        engine_core::sse::add(p[2], plane_offset),
        engine_core::sse::add(p[1], p[0]),
    )
}

const CENTRE: u32 = 0x20;
const HALF_EXTENTS: u32 = 0x30;
const HALF_VECTOR: u32 = 0x010c_71d0;
const PLANE_SHAPE_VTABLE: u32 = 0x010d_0e18;
// Typed from 00d55160
pub fn plane_shape_collide_spheres(e: &mut Engine, this: Ptr, spheres: u32, output: u32) {
    let shape = this.addr();
    let mut sphere = e.mem.u32(spheres);
    let mut remaining = e.mem.i32(spheres + 4).wrapping_sub(1);
    let mut out = output;
    if remaining >= 0 {
        loop {
            let plane = load_vec(e, shape + PLANE);
            store_vec(e, out, plane);
            let plane = load_vec(e, shape + PLANE);
            let centre = load_vec(e, sphere);
            let distance = plane_distance(centre, plane, plane[3]);
            // `FLD` of the sum, `FSUB dword [sphere + 0xc]` (00d551b8): the radius is a memory
            // operand (a signalling NaN in it stays signalling), and the x87 picks the NaN.
            let result = store_float(rounded(
                x87_load32(distance.to_bits()) - x87_m32(e.mem.u32(sphere + 0xc)),
            ));
            out = out.wrapping_add(0x10);
            sphere = sphere.wrapping_add(0x10);
            remaining = remaining.wrapping_sub(1);
            e.mem.set_u32(out.wrapping_sub(4), result);
            if remaining < 0 {
                break;
            }
        }
    }
}

// Typed from 00d551d0
pub fn the_box_constructor_sets_the_header_and_the_centre_and_half_extents(
    e: &mut Engine,
    this: Ptr,
    plane: u32,
    aabb: u32,
) -> Ptr {
    let shape = this.addr();
    e.mem.set_u32(shape + 8, 0);
    e.mem.set_u32(shape + 0xc, 0x1c);
    e.mem.set_u32(shape, PLANE_SHAPE_VTABLE);
    e.mem.set_u16(shape + 6, 1);
    let normal = load_vec(e, plane);
    store_vec(e, shape + PLANE, normal);
    let min = load_vec(e, aabb);
    let max = load_vec(e, aabb + 0x10);
    let half = load_vec(e, HALF_VECTOR);
    // `ADDPS max, min` (00d55209), `MULPS sum, half` (00d55213); the same NaN rule as
    // `00d55240` (#269).
    let sum = engine_core::sse::addps(max, min);
    store_vec(e, shape + CENTRE, engine_core::sse::mulps(sum, half));
    let min = load_vec(e, aabb);
    let max = load_vec(e, aabb + 0x10);
    let half = load_vec(e, HALF_VECTOR);
    // `SUBPS max, min` (00d55221), `MULPS difference, half` (00d5522b).
    let difference = engine_core::sse::subps(max, min);
    store_vec(
        e,
        shape + HALF_EXTENTS,
        engine_core::sse::mulps(difference, half),
    );
    this
}

// Typed from 00d55240
pub fn the_centre_constructor_derives_the_plane_offset(
    e: &mut Engine,
    this: Ptr,
    normal: u32,
    centre: u32,
    half_extents: u32,
) -> Ptr {
    let shape = this.addr();
    e.mem.set_u16(shape + 6, 1);
    e.mem.set_u32(shape + 8, 0);
    e.mem.set_u32(shape + 0xc, 0x1c);
    e.mem.set_u32(shape, PLANE_SHAPE_VTABLE);
    let vector = load_vec(e, normal);
    store_vec(e, shape + PLANE, vector);
    let vector = load_vec(e, normal);
    let centre_vector = load_vec(e, centre);
    // `MULPS normal, centre` (00d5527e), `ADDSS p.y, p.x` (00d5528b), `ADDSS p.z, that`
    // (00d55293): the destination's NaN wins (#269).
    let p = engine_core::sse::mulps(vector, centre_vector);
    let sum = engine_core::sse::add(p[2], engine_core::sse::add(p[1], p[0]));
    e.mem.set_f32(shape + 0x1c, -x87_quiet(sum));
    let centre_vector = load_vec(e, centre);
    store_vec(e, shape + CENTRE, centre_vector);
    let half = load_vec(e, half_extents);
    store_vec(e, shape + HALF_EXTENTS, half);
    this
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
