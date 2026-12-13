use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const RECORD_SIZE: u32 = 0x6c;
fn direction_extents(e: &Engine, vertices: u32, count: i32, direction: u32) -> (f32, f32) {
    let dir: [f32; 4] = std::array::from_fn(|lane| {
        e.mem
            .f32(direction + 4 * u32::try_from(lane).expect("index fits in a game word"))
    });
    let bounds = |vertex: u32| {
        let products: [f32; 4] = std::array::from_fn(|lane| {
            e.mem
                .f32(vertex + 4 * u32::try_from(lane).expect("index fits in a game word"))
                * dir[lane]
        });
        let dot = products[2] + (products[1] + products[0]);
        let w = x87_quiet(e.mem.f32(vertex + 0xc));
        (
            crate::native::to_float(f64::from(dot) - f64::from(w)),
            crate::native::to_float(f64::from(dot) + f64::from(w)),
        )
    };
    let (mut low, mut high) = bounds(vertices);
    for index in 1..count as u32 {
        let (candidate_low, candidate_high) = bounds(vertices + 16 * index);
        if low > candidate_low {
            low = candidate_low;
        }
        if high < candidate_high {
            high = candidate_high;
        }
    }
    (low, high)
}
// Typed from 00dd5b00
pub fn hkp_mopp_cached_shape_mediator_add_convex_shape(
    e: &mut Engine,
    this: Ptr,
    shape: Ptr,
    value: u32,
    directions: Ptr,
    direction_count: i32,
) {
    let me = this.addr();
    let s = shape.addr();
    let vertex_count = e.vcall(s, 0x2c, &args![]).u32() as i32;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let vertices = e.mem.u32(router);
    let rounded = (vertex_count as u32).wrapping_shl(4).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, rounded.wrapping_add(vertices));
    e.vcall(s, 0x30, &args![vertices]);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let array = me + 8;
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                RECORD_SIZE as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let record = size
        .wrapping_mul(RECORD_SIZE)
        .wrapping_add(e.mem.u32(array));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.mem.set_u32(record, value);
    if direction_count > 0 {
        let mut direction = directions.addr();
        let mut pair = record + 4;
        for _ in 0..direction_count {
            let (low, high) = if vertex_count > 0 {
                direction_extents(e, vertices, vertex_count, direction)
            } else {
                (0.0, 0.0)
            };
            e.mem.set_f32(pair, low);
            e.mem.set_f32(pair + 4, high);
            direction = direction.wrapping_add(0x20);
            pair += 8;
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, vertices);
}
