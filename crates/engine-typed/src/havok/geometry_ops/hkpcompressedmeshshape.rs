use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LANE_W: u32 = 0x0101_1d78;
// Typed from 00e3d9d0
pub fn hkp_compressed_mesh_shape_convex_piece_get_vertices(
    e: &mut Engine,
    this: Ptr,
    scale: f32,
    transform: Ptr,
    out: Ptr,
) {
    let piece = this.addr();
    let array = out.addr();
    let size = (e.mem.u32(piece + 0x14) as i32) / 3;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if size < doubled { doubled } else { size };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(allocator), out, wanted, 0x10u32 as i32)
        );
    }
    e.mem.set_u32(array + 4, size as u32);
    if (e.mem.u32(piece + 0x14) as i32) <= 0 {
        return;
    }
    e.with_stack(0x10, |e, vertex| {
        let mut index = 0i32;
        loop {
            let coordinates = e.mem.u32(piece + 0x10);
            let at = coordinates.wrapping_add((index as u32).wrapping_mul(2));
            let x = f32::from(e.mem.u16(at));
            let y = f32::from(e.mem.u16(at.wrapping_add(2)));
            let z = f32::from(e.mem.u16(at.wrapping_add(4)));
            let w = e.mem.f32(LANE_W);
            for (lane, value) in [x, y, z, w].into_iter().enumerate() {
                let offset = e
                    .mem
                    .f32(piece + 4 * u32::try_from(lane).expect("index fits in a game word"));
                e.mem.set_f32(
                    vertex.addr() + 4 * u32::try_from(lane).expect("index fits in a game word"),
                    value * scale + offset,
                );
            }
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(e, vertex, transform, vertex)
            );
            let data = e.mem.u32(array);
            let target = data.wrapping_add(((index / 3) as u32).wrapping_mul(16));
            for lane in 0..4 {
                let word = e.mem.u32(vertex.addr() + 4 * lane);
                e.mem.set_u32(target + 4 * lane, word);
            }
            index += 3;
            if index >= (e.mem.u32(piece + 0x14) as i32) {
                break;
            }
        }
    });
}
