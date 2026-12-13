use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SHAPE_POINT_QUERY: u32 = 0x00e1_3660;
const START_VECTOR: u32 = 0x0126_7e30;
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
type Vec4 = [f32; 4];
// Typed from 00dedbb0
pub fn sampling_keeps_points_the_shape_accepts(
    e: &mut Engine,
    shape: u32,
    count: u32,
    points: u32,
    random: u32,
) -> bool {
    let mut remaining = count;
    e.with_stack(0x20, |e, bounds| {
        typed_call!(FAMILY,0x00e1_1530, crate::havok::dispatch_ops::hkgpmesh::gives_the_bounding_box_of_the_vertices(e, Ptr::new(shape), bounds));
        let min = load_vec4(e, bounds.addr());
        let max = load_vec4(e, bounds.addr() + 0x10);
        let extent = sub4(max, min);
        let limit = count.wrapping_mul(8) as i32;
        let mut tries = 0i32;
        if remaining != 0 {
            e.with_stack(0x10, |e, vector| {
                let at = vector.addr();
                e.with_stack(4, |e, flag| {
                    e.with_stack(0x10, |e, result| loop {
                        for lane in 0..4 {
                            let word = e.mem.u32(START_VECTOR + 4 * lane);
                            e.mem.set_u32(at + 4 * lane, word);
                        }
                        e.mem.set_u8(flag.addr(), 1);
                        typed_call!(FAMILY,0x00d5_d660, crate::havok::sdk::support_94_steps_the_generator_four_times::steps_the_generator_four_times(e, Ptr::new(random), vector));
                        let sample = add4(mul4(load_vec4(e, at), extent), min);
                        store_vec4(e, at, sample);
                        e.call(SHAPE_POINT_QUERY, &args![shape, vector, result, flag]);
                        if e.mem.u8(flag.addr()) == 0 {
                            tries += 1;
                            if tries > limit {
                                break;
                            }
                        } else {
                            e.mem.set_f32(at + 0xc, 1.0);
                            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                            let capacity = e.mem.u32(points + 8) & 0x3fff_ffff;
                            if e.mem.u32(points + 4) == capacity {
                                let allocator = e.mem.u32(router + 0x10);
                                typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(points), 0x10u32 as i32));
                            }
                            let size = e.mem.u32(points + 4);
                            let slot = (size << 4).wrapping_add(e.mem.u32(points));
                            remaining -= 1;
                            let accepted = load_vec4(e, at);
                            store_vec4(e, slot, accepted);
                            e.mem.set_u32(points + 4, size.wrapping_add(1));
                            tries = 0;
                        }
                        if remaining == 0 {
                            break;
                        }
                    });
                });
            });
        }
    });
    remaining == 0
}
