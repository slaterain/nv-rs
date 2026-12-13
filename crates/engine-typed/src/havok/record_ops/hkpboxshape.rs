use super::layouts::HkpBoxShape;
use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BOX_SHAPE_CLASS: u32 = 0x0126_8940;
const HALF_EXTENTS: u32 = 0x20;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn store_smallest_half_extent(e: &mut Engine, shape: u32) {
    let x = e.mem.f32(shape + HALF_EXTENTS);
    let y = e.mem.f32(shape + HALF_EXTENTS + 4);
    let z = e.mem.f32(shape + HALF_EXTENTS + 8);
    let first = x87_quiet(if y > x { x } else { y });
    let smallest = if z < first { z } else { first };
    e.mem.set_u32(
        shape + HALF_EXTENTS + 0xc,
        x87_quiet_bits(smallest.to_bits()),
    );
}

const CORNER_SIGNS: u32 = 0x010c_7030;

const BOX_SHAPE_TYPE: u32 = 4;
const BOX_SHAPE_VTABLE: u32 = 0x010c_70b4;
// Typed from 00c9db60
pub fn hkp_box_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr<HkpBoxShape>,
    collector: u32,
    _unused_1: u32,
) {
    typed_call!(
        FAMILY,
        0x00c9_0360,
        crate::havok::sdk::hkreferencedobject::calc_content_statistics(
            e,
            this.cast(),
            Ptr::new(collector),
            Ptr::new(BOX_SHAPE_CLASS)
        )
    );
}

// Typed from 00c9db90
pub fn half_extent_setter_follows_the_flag_tests_for_nan(
    e: &mut Engine,
    this: Ptr<HkpBoxShape>,
    half_extents: Ptr,
) {
    copy_vec(e, half_extents.addr(), this.addr() + HALF_EXTENTS);
    store_smallest_half_extent(e, this.addr());
}

// Typed from 00c9dbf0
pub fn hkp_box_shape_get_first_vertex(e: &mut Engine, this: Ptr<HkpBoxShape>, out: Ptr) {
    copy_vec(e, this.addr() + HALF_EXTENTS, out.addr());
}

// Typed from 00c9dcb0
pub fn hkp_box_shape_get_centre_impl(e: &mut Engine, _this: Ptr<HkpBoxShape>, out: Ptr) {
    store_vec(e, out.addr(), [0.0; 4]);
}

// Typed from 00c9dcd0
pub fn hkp_box_shape_convert_vertex_ids_to_vertices_impl(
    e: &mut Engine,
    this: Ptr<HkpBoxShape>,
    ids: Ptr,
    count: i32,
    out: Ptr,
) {
    let mut id_address = ids.addr();
    let mut out_address = out.addr();
    // `ADD EDI,-1; JS`, then `SUB EDI,1; JNS`: `count` passes for a positive count.
    let mut remaining = count.wrapping_sub(1);
    while remaining >= 0 {
        let id = u32::from(e.mem.u16(id_address));
        let half = load_vec(e, this.addr() + HALF_EXTENTS);
        let signs = load_vec(e, CORNER_SIGNS.wrapping_add(id << 4));
        let corner = std::array::from_fn(|lane| signs[lane] * half[lane]);
        store_vec(e, out_address, corner);
        e.mem.set_u32(out_address + 0xc, id | 0x3f00_0000);
        out_address = out_address.wrapping_add(0x10);
        id_address = id_address.wrapping_add(2);
        remaining = remaining.wrapping_sub(1);
    }
}

// Typed from 00c9dd30
pub fn hkp_box_shape_get_collision_spheres_impl(
    e: &mut Engine,
    this: Ptr<HkpBoxShape>,
    out: Ptr,
) -> Ptr {
    let half = load_vec(e, this.addr() + HALF_EXTENTS);
    let radius = x87_quiet(e.get(this, HkpBoxShape::m_radius));
    // The `w` lane of the multiplier is the radius (it replaces the stored `w`).
    let scale = [half[0], half[1], half[2], radius];
    for corner in 0..8u32 {
        let signs = load_vec(e, CORNER_SIGNS + 0x10 * corner);
        let sphere = std::array::from_fn(|lane| signs[lane] * scale[lane]);
        store_vec(e, out.addr() + 0x10 * corner, sphere);
    }
    out
}

// Typed from 00c9ddb0
pub fn hkp_box_shape_construct(
    e: &mut Engine,
    this: Ptr<HkpBoxShape>,
    half_extents: Ptr,
    radius: f32,
) -> Ptr<HkpBoxShape> {
    let shape = this.addr();
    e.mem.set_u16(shape + 6, 1);
    e.mem
        .set_u32(shape + 0x10, x87_quiet_bits(radius.to_bits()));
    e.mem.set_u32(shape + 8, 0);
    e.mem.set_u32(shape + 0xc, BOX_SHAPE_TYPE);
    e.mem.set_u32(shape, BOX_SHAPE_VTABLE);
    copy_vec(e, half_extents.addr(), shape + HALF_EXTENTS);
    store_smallest_half_extent(e, shape);
    this
}
