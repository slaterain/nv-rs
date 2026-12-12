use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NUM_VERTICES: u32 = 0x4c;
const ZERO: u32 = 0x0101_1d78;
fn reserve_array(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let allocator = allocator_of_router(e);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity,
                element_size as i32
            )
        );
    }
}
fn vertex_slot(e: &Engine, this: u32, index: u32) -> (u32, u32) {
    let data = e.mem.u32(this + ROTATED_VERTICES);
    (
        data.wrapping_add((index >> 2).wrapping_mul(FOUR_VECTORS)),
        index & 3,
    )
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const FOUR_VECTORS: u32 = 0x30;
const ROTATED_VERTICES: u32 = 0x40;
fn allocator_of_router(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const SHAPE_VTABLE: u32 = 0x010d_0fc4;
const AABB_CENTRE: u32 = 0x30;
const CALC_AABB: u32 = 0x00cb_eaf0;
const HALF_VECTOR: u32 = 0x010c_71d0;
const ROTATED_VERTICES_SIZE: u32 = 0x44;

fn store_vertex(e: &mut Engine, this: u32, index: u32, from: u32) {
    let (block, lane) = vertex_slot(e, this, index);
    for axis in 0..3 {
        let bits = x87_quiet_bits(e.mem.u32(from + 4 * axis));
        e.mem.set_u32(block + 0x10 * axis + 4 * lane, bits);
    }
}
// Typed from 00d59200
pub fn hkp_convex_vertices_shape_get_original_vertices(e: &mut Engine, this: Ptr, array: Ptr) {
    let me = this.addr();
    let array = array.addr();
    let count = e.mem.i32(me + NUM_VERTICES);
    reserve_array(e, array, count, 0x10);
    e.mem.set_u32(array + 4, count as u32);
    let zero = e.mem.u32(ZERO);
    let mut index = 0i32;
    while index < e.mem.i32(me + NUM_VERTICES) {
        let (block, lane) = vertex_slot(e, me, index as u32);
        let out = e
            .mem
            .u32(array)
            .wrapping_add((index as u32).wrapping_mul(0x10));
        for axis in 0..3 {
            let bits = e.mem.u32(block + 0x10 * axis + 4 * lane);
            e.mem.set_u32(out + 4 * axis, bits);
        }
        e.mem.set_u32(out + 0xc, zero);
        index += 1;
    }
}

// Typed from 00d59830
pub fn ends_with_type_6_only_when_the_flag_is_set(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, 0x0103_05a8);
    if flag != 0 {
        e.mem.set_u32(me + 0xc, 0);
    }
    e.mem.set_u32(me + 0xc, 0x12);
    e.mem.set_u32(me, SHAPE_VTABLE);
    if flag != 0 {
        e.mem.set_u32(me + 0xc, 6);
    }
    this
}

// Typed from 00d59900
pub fn hkp_convex_vertices_shape_copy_vertex_data(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
    stride: u32,
    count: i32,
) {
    let me = this.addr();
    e.mem.set_u32(me + NUM_VERTICES, count as u32);
    let rounded = count.wrapping_add(3) & !3;
    let fours = rounded.wrapping_add((rounded >> 31) & 3) >> 2;
    reserve_array(e, me + ROTATED_VERTICES, fours, FOUR_VECTORS);
    e.mem.set_u32(me + ROTATED_VERTICES_SIZE, fours as u32);
    let mut from = source.addr();
    for index in 0..count {
        store_vertex(e, me, index as u32, from);
        from = from.wrapping_add(stride);
    }
    let last = from.wrapping_sub(stride);
    for index in count.max(0)..rounded {
        store_vertex(e, me, index as u32, last);
    }
    let (minimum, maximum) = e.with_stack(0x20, |e, bounds| {
        e.call(CALC_AABB, &args![source, count, stride, bounds]);
        (
            load_vec(e, bounds.addr()),
            load_vec(e, bounds.addr() + 0x10),
        )
    });
    let scale = load_vec(e, HALF_VECTOR);
    let extents = std::array::from_fn(|lane| (maximum[lane] - minimum[lane]) * scale[lane]);
    store_vec(e, me + 0x20, extents);
    let centre = std::array::from_fn(|lane| (minimum[lane] + maximum[lane]) * scale[lane]);
    store_vec(e, me + AABB_CENTRE, centre);
}
