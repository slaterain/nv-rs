use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];

fn allocate_geometry_block(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![GEOMETRY_BLOCK_SIZE]).u32();
    if block != 0 {
        for array in [0, 0xc] {
            e.mem.set_u32(block + array, 0);
            e.mem.set_u32(block + array + 4, 0);
            e.mem.set_u32(block + array + 8, 0x8000_0000);
        }
    }
    block
}
const GEOMETRY_BLOCK_SIZE: u32 = 0x18;

fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn push_back_slot(e: &mut Engine, array: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let size = e.mem.u32(array + 4);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    let wanted = size.wrapping_add(1);
    if (capacity as i32) < (wanted as i32) {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = (wanted as i32).max(doubled as i32) as u32;
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity as i32,
                0x10u32 as i32
            )
        );
    }
    let counted = e.mem.u32(array + 4).wrapping_add(1);
    e.mem.set_u32(array + 4, counted);
    size.wrapping_mul(16).wrapping_add(e.mem.u32(array))
}
// Typed from 00de5050
pub fn hk_display_plane_get_wireframe_geometry(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    allocator: u32,
) {
    let array = out.addr();
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if (capacity as i32) < 0xc {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = (doubled as i32).max(0xc) as u32;
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity as i32,
                0x10u32 as i32
            )
        );
    }
    e.with_stack(0x40, |e, corners| {
        e.mem.set_u32(array + 4, 0xc);
        e.call(0x00de_4e20, &args![this, corners]).ptr::<()>();
        let points: [Vec4; 4] = std::array::from_fn(|i| {
            load_vec(
                e,
                corners.addr() + 0x10 * u32::try_from(i).expect("index fits in a game word"),
            )
        });
        // Segment end points by index into the four corners, in the order they are stored.
        const SEGMENTS: [usize; 12] = [0, 1, 1, 2, 2, 3, 3, 0, 0, 2, 1, 3];
        for (slot, corner) in SEGMENTS.into_iter().enumerate() {
            let data = e.mem.u32(array);
            store_vec(
                e,
                data + 0x10 * u32::try_from(slot).expect("index fits in a game word"),
                points[corner],
            );
        }
    });
}

// Typed from 00de5110
pub fn hk_display_plane_build_geometry(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let block = allocate_geometry_block(e);
    e.mem.set_u32(me + 8, block);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(block + 8) & 0x3fff_ffff;
    if (capacity as i32) < 5 {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = (doubled as i32).max(5) as u32;
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(block),
                new_capacity as i32,
                0x10u32 as i32
            )
        );
    }
    e.mem.set_u32(block + 4, 5);
    let vertices = e.mem.u32(e.mem.u32(me + 8));
    copy_vec(e, me + 0x70, vertices + 0x40);
    let vertices = e.mem.u32(e.mem.u32(me + 8));
    e.call(0x00de_4e20, &args![this, vertices]).ptr::<()>();
    for record in [[2, 4, 3], [0, 4, 2], [1, 4, 0], [3, 4, 1]] {
        let index_array = e.mem.u32(me + 8).wrapping_add(0xc);
        let slot = push_back_slot(e, index_array);
        for (lane, word) in record.into_iter().enumerate() {
            e.mem.set_u32(
                slot + 4 * u32::try_from(lane).expect("index fits in a game word"),
                word,
            );
        }
        e.mem.set_u32(slot + 0xc, 0xffff_ffff);
    }
}
