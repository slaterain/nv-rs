use super::layouts::HkpListShape;
use crate::havok::quiet_bits;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HALF_VECTOR: u32 = 0x010c_71d0;
const IDENTITY_TRANSFORM: u32 = 0x0126_8370;
fn child_shape(e: &Engine, this: Ptr<HkpListShape>, index: i32) -> u32 {
    let data = e.get(this, HkpListShape::m_childInfo);
    e.mem
        .u32(data.addr().wrapping_add((index as u32).wrapping_mul(0x10)))
}
fn lanes(e: &Engine, at: u32) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn merge_aabb(e: &mut Engine, into: u32, from: u32) {
    let minimum_corner = lanes(e, into);
    let new_minimum = lanes(e, from);
    set_lanes(
        e,
        into,
        [0, 1, 2, 3].map(|i| minimum(minimum_corner[i], new_minimum[i])),
    );
    let maximum_corner = lanes(e, into + 0x10);
    let new_maximum = lanes(e, from + 0x10);
    set_lanes(
        e,
        into + 0x10,
        [0, 1, 2, 3].map(|i| maximum(maximum_corner[i], new_maximum[i])),
    );
}
fn set_lanes(e: &mut Engine, at: u32, values: [f32; 4]) {
    for (i, value) in values.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            value,
        );
    }
}
fn maximum(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minimum(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}
const EXTENT_THRESHOLD: u32 = 0x0126_7e30;
const SIGN_MASK: u32 = 0x010c_44d0;
const START_MINIMUM: u32 = 0x010c_c3b0;
// Typed from 00cf4fb0
pub fn merge_child_bounds(e: &mut Engine, this: Ptr<HkpListShape>, aabb: Ptr) {
    let first = child_shape(e, this, 0);
    e.vcall(first, 0x1c, &args![IDENTITY_TRANSFORM, 0u32, aabb]);
    let count = e.get(this, HkpListShape::m_childInfoSize);
    if count > 1 {
        e.with_stack(0x20, |e, scratch| {
            for index in 1..count {
                let child = child_shape(e, this, index);
                e.vcall(child, 0x1c, &args![IDENTITY_TRANSFORM, 0u32, scratch]);
                merge_aabb(e, aabb.addr(), scratch.addr());
            }
        });
    }
    let minimum_corner = lanes(e, aabb.addr());
    let maximum_corner = lanes(e, aabb.addr() + 0x10);
    let half = lanes(e, HALF_VECTOR);
    let center = [0, 1, 2, 3].map(|i| (maximum_corner[i] + minimum_corner[i]) * half[i]);
    set_lanes(e, this.addr() + 0x40, center);
    let extents = [0, 1, 2, 3].map(|i| (maximum_corner[i] - minimum_corner[i]) * half[i]);
    set_lanes(e, this.addr() + 0x30, extents);
}

// Typed from 00cf5590
pub fn hkp_list_shape_get_aabb_impl(
    e: &mut Engine,
    this: Ptr<HkpListShape>,
    transform: Ptr,
    tolerance: f32,
    aabb: Ptr,
) {
    let extents = lanes(e, this.addr() + 0x30);
    let threshold = lanes(e, EXTENT_THRESHOLD);
    if (0..4).all(|i| extents[i] <= threshold[i]) {
        typed_call!(
            FAMILY,
            0x00cf_5420,
            crate::havok::variant_ops::hkplistshape::hkp_list_shape_recalc_aabb_extents(
                e,
                this.cast()
            )
        );
    }
    let start = e.mem.u32(START_MINIMUM);
    for lane in 0..4 {
        let mask = e.mem.u32(SIGN_MASK + 4 * lane);
        e.mem.set_u32(aabb.addr() + 4 * lane, start);
        e.mem.set_u32(aabb.addr() + 0x10 + 4 * lane, start ^ mask);
    }
    let count = e.get(this, HkpListShape::m_childInfoSize);
    if count > 0 {
        let tolerance_bits = quiet_bits(tolerance.to_bits());
        e.with_stack(0x20, |e, scratch| {
            for index in 0..count {
                let child = child_shape(e, this, index);
                e.vcall(child, 0x1c, &args![transform, tolerance_bits, scratch]);
                merge_aabb(e, aabb.addr(), scratch.addr());
            }
        });
    }
}
