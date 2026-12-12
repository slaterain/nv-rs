use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const AABB_CENTRE: u32 = 0x30;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const PLANE_EQUATIONS: u32 = 0x54;
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn vertex_through_x87(e: &Engine, this: u32, index: u32) -> [f32; 3] {
    let (block, lane) = vertex_slot(e, this, index);
    std::array::from_fn(|axis| {
        x87_quiet(
            e.mem.f32(
                block + 0x10 * u32::try_from(axis).expect("index fits in a game word") + 4 * lane,
            ),
        )
    })
}
type Vec4 = [f32; 4];
fn vertex_slot(e: &Engine, this: u32, index: u32) -> (u32, u32) {
    let data = e.mem.u32(this + ROTATED_VERTICES);
    (
        data.wrapping_add((index >> 2).wrapping_mul(FOUR_VECTORS)),
        index & 3,
    )
}
const FOUR_VECTORS: u32 = 0x30;
const ROTATED_VERTICES: u32 = 0x40;
const NUM_VERTICES: u32 = 0x4c;
const RADIUS: u32 = 0x10;
const CONVEX_PIECE: u32 = 0x50;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const ROTATED_VERTICES_SIZE: u32 = 0x44;
const SHAPE_VTABLE: u32 = 0x010d_0fc4;
const HALF: u32 = 0x0101_6248;
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
const BASE_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn release_array(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = allocator_of_router(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, EMPTY_CAPACITY);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn allocator_of_router(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d58d20
pub fn hkp_convex_vertices_shape_get_centre_impl(e: &mut Engine, this: Ptr, out: Ptr) {
    copy_vec(e, this.addr() + AABB_CENTRE, out.addr());
}

// Typed from 00d58d50
pub fn hkp_convex_vertices_shape_get_plane_equations(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr() + PLANE_EQUATIONS)
}

// Typed from 00d58d60
pub fn hkp_convex_vertices_shape_get_first_vertex(e: &mut Engine, this: Ptr, out: Ptr) {
    let vertex = vertex_through_x87(e, this.addr(), 0);
    store_vec(e, out.addr(), [vertex[0], vertex[1], vertex[2], 0.0]);
}

// Typed from 00d58d80
pub fn hkp_convex_vertices_shape_get_collision_spheres_impl(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) -> Ptr {
    let me = this.addr();
    let count = e.mem.i32(me + NUM_VERTICES);
    let radius_bits = e.mem.u32(me + RADIUS);
    let mut sphere = out.addr();
    for index in 0..count.max(0) as u32 {
        let (block, lane) = vertex_slot(e, me, index);
        for axis in 0..3 {
            let word = e.mem.u32(block + 0x10 * axis + 4 * lane);
            e.mem.set_u32(sphere + 4 * axis, word);
        }
        e.mem.set_u32(sphere + 0xc, radius_bits);
        sphere = sphere.wrapping_add(0x10);
    }
    out
}

// Typed from 00d59710
pub fn empties_the_shape(e: &mut Engine, this: Ptr, radius: f32) -> Ptr {
    let me = this.addr();
    e.mem.set_f32(me + RADIUS, x87_quiet(radius));
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0xc, 6);
    e.mem.set_u32(me, SHAPE_VTABLE);
    e.mem.set_u32(me + ROTATED_VERTICES, 0);
    e.mem.set_u32(me + ROTATED_VERTICES_SIZE, 0);
    e.mem.set_u32(me + 0x48, EMPTY_CAPACITY);
    e.mem.set_u32(me + CONVEX_PIECE, 0);
    e.mem.set_u32(me + PLANE_EQUATIONS, 0);
    e.mem.set_u32(me + 0x58, 0);
    e.mem.set_u32(me + 0x5c, EMPTY_CAPACITY);
    e.mem.set_u32(me + 0x60, 0);
    this
}

// Typed from 00d59760
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn borrows_the_blocks_and_derives_the_box(
    e: &mut Engine,
    this: Ptr,
    vertices: Ptr,
    count: i32,
    planes: Ptr,
    plane_count: u32,
    bounds: Ptr,
    radius: f32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_f32(me + RADIUS, x87_quiet(radius));
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0xc, 6);
    e.mem.set_u32(me, SHAPE_VTABLE);
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + ROTATED_VERTICES, vertices.addr());
    let rounded = count.wrapping_add(3) & !3;
    let fours = rounded.wrapping_add((rounded >> 31) & 3) >> 2;
    e.mem.set_u32(me + ROTATED_VERTICES_SIZE, fours as u32);
    e.mem.set_u32(me + 0x48, fours as u32 | EMPTY_CAPACITY);
    e.mem.set_u32(me + NUM_VERTICES, count as u32);
    e.mem.set_u32(me + CONVEX_PIECE, 0);
    e.mem.set_u32(me + PLANE_EQUATIONS, planes.addr());
    e.mem.set_u32(me + 0x58, plane_count);
    e.mem.set_u32(me + 0x5c, plane_count | EMPTY_CAPACITY);
    e.mem.set_u32(me + 0x60, 0);
    let minimum = load_vec(e, bounds.addr());
    let maximum = load_vec(e, bounds.addr() + 0x10);
    let half: f32 = e.global(HALF);
    let extents = std::array::from_fn(|lane| half * (maximum[lane] - minimum[lane]));
    store_vec(e, me + 0x20, extents);
    let centre = std::array::from_fn(|lane| half * (minimum[lane] + maximum[lane]));
    store_vec(e, me + AABB_CENTRE, centre);
    this
}

// Typed from 00d59870
pub fn releases_the_reference_and_the_owned_storage(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, SHAPE_VTABLE);
    let held = e.mem.u32(me + 0x60);
    if held != 0 {
        e.call(REMOVE_REFERENCE, &args![held]);
    }
    release_array(e, me + PLANE_EQUATIONS, 0x10);
    release_array(e, me + ROTATED_VERTICES, FOUR_VECTORS);
    e.mem.set_u32(me, BASE_VTABLE);
}
