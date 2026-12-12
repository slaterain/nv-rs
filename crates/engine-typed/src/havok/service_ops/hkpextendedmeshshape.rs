use super::zip_with;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn is_degenerate(e: &mut Engine, triangle: u32, result: u32) -> bool {
    let tolerance = x87_quiet_bits(e.mem.u32(DEGENERACY_TOLERANCE));
    let flag = e
        .call(
            IS_DEGENERATE,
            &args![
                result,
                triangle + 0x20,
                triangle + 0x30,
                triangle + 0x40,
                tolerance
            ],
        )
        .u32();
    e.mem.u8(flag) != 0
}
const DEGENERACY_TOLERANCE: u32 = 0x011b_2e90;
const IS_DEGENERATE: u32 = 0x00ce_b8d0;
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}
fn store_center_and_extents(e: &mut Engine, shape: u32, low: Vec4, high: Vec4) {
    let factors = load_vec(e, HALF_FACTORS);
    let center = zip_with(zip_with(high, low, |h, l| h + l), factors, |s, f| s * f);
    store_vec(e, shape + 0xa0, center);
    let extents = zip_with(zip_with(high, low, |h, l| h - l), factors, |s, f| s * f);
    store_vec(e, shape + 0x90, extents);
}

const HALF_FACTORS: u32 = 0x010c_71d0;
type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
// Typed from 00d56160
pub fn get_num_child_shapes_in_triangles_subpart(
    e: &mut Engine,
    this: Ptr,
    part: u32,
    index: u32,
) -> i32 {
    let me = this.addr();
    let mut count = 0i32;
    let mut child = 0i32;
    if 0 < e.mem.i32(part + 0x14) {
        e.with_stack(0x210, |e, buffer| loop {
            let shift = 32u32.wrapping_sub(e.mem.u32(me + 0xb0));
            let key = (index << (shift & 31)) | child as u32;
            let shape = typed_call!(
                FAMILY,
                0x00d5_5ce0,
                crate::havok::dispatch_ops::hkpextendedmeshshape::get_child_shape(
                    e,
                    Ptr::<()>::new(me + 0x10),
                    key,
                    buffer
                )
            )
            .cast::<()>();
            if !is_degenerate(e, shape.addr(), buffer.addr() + 0x200) {
                count += 1;
            }
            child += 1;
            if child >= e.mem.i32(part + 0x14) {
                break;
            }
        });
    }
    count
}

// Typed from 00d56900
pub fn adds_a_convex_subpart_and_grows_the_box(e: &mut Engine, this: Ptr, subpart: u32) -> i32 {
    let me = this.addr();
    let added = typed_call!(
        FAMILY,
        0x00d5_6880,
        crate::havok::dispatch_ops::hkpextendedmeshshape::appends_a_default_convex_subpart(e, this)
    );
    typed_call!(FAMILY,0x00d4_ad60, crate::havok::object_ops::hkpstorageextendedmeshshape::the_common_part_copy_makes_the_reference_array_equal_to_the_sources(e, Ptr::new(added), Ptr::new(subpart)));
    let center = load_vec(e, me + 0xa0);
    let extents = load_vec(e, me + 0x90);
    let old_low = zip_with(center, extents, |c, h| c - h);
    let old_high = zip_with(extents, center, |h, c| h + c);
    let (box_low, box_high) = e.with_stack(0x20, |e, out| {
        typed_call!(FAMILY,0x00d5_58b0, crate::havok::dispatch_ops::hkpextendedmeshshape::boxes_the_children_with_the_subpart_transform(e, out.addr(), added));
        (load_vec(e, out.addr()), load_vec(e, out.addr() + 0x10))
    });
    let low = zip_with(old_low, box_low, minps);
    let high = zip_with(old_high, box_high, maxps);
    store_center_and_extents(e, me, low, high);
    let children = typed_call!(
        FAMILY,
        0x00d5_5520,
        crate::havok::dispatch_ops::hkpextendedmeshshape::get_num_child_shapes_in_shapes_subpart(
            e, subpart
        )
    );
    let total = e.mem.u32(me + 0xe0);
    e.mem.set_u32(me + 0xe0, total.wrapping_add(children));
    e.mem.i32(me + 0xc4).wrapping_sub(1)
}
