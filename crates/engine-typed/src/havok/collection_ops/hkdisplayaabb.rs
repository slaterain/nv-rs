use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BOX_TRIANGLES: [[u32; 3]; 12] = [
    [0, 3, 1],
    [1, 3, 2],
    [2, 6, 5],
    [5, 1, 2],
    [5, 6, 4],
    [4, 6, 7],
    [7, 3, 0],
    [0, 4, 7],
    [0, 1, 4],
    [4, 1, 5],
    [2, 3, 6],
    [6, 3, 7],
];
const BOX_VERTICES: [[u32; 3]; 8] = [
    [0, 0, 0],
    [0, 0, 1],
    [1, 0, 1],
    [1, 0, 0],
    [0, 1, 0],
    [0, 1, 1],
    [1, 1, 1],
    [1, 1, 0],
];
const FOURTH_LANE: u32 = 0x0101_1d78;
fn append_slot(e: &mut Engine, array: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let size = e.mem.u32(array + 4);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    let wanted = (size as i32).wrapping_add(1);
    if capacity < wanted {
        let new_capacity = wanted.max(capacity.wrapping_add(capacity));
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity,
                0x10u32 as i32
            )
        );
    }
    let current = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, current.wrapping_add(1));
    size.wrapping_shl(4).wrapping_add(e.mem.u32(array))
}
fn store_vector(e: &mut Engine, address: u32, lanes: [u32; 4]) {
    assert_aligned(address);
    for (index, lane) in lanes.iter().enumerate() {
        e.mem.set_u32(
            address + 4 * u32::try_from(index).expect("index fits in a game word"),
            *lane,
        );
    }
}
fn assert_aligned(address: u32) {
    assert_eq!(
        address & 0xf,
        0,
        "MOVAPS address {address:#010x} is not 16-byte aligned"
    );
}
// Typed from 00de15c0
pub fn hk_display_aabb_build_geometry(e: &mut Engine, this: Ptr) {
    let box_address = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x18u32]).u32();
    let geometry = if block != 0 {
        e.mem.set_u32(block, 0);
        e.mem.set_u32(block + 4, 0);
        e.mem.set_u32(block + 8, 0x8000_0000);
        e.mem.set_u32(block + 0xc, 0);
        e.mem.set_u32(block + 0x10, 0);
        e.mem.set_u32(block + 0x14, 0x8000_0000);
        block
    } else {
        0
    };
    e.mem.set_u32(box_address + 8, geometry);
    for corner in BOX_VERTICES {
        let geometry = e.mem.u32(box_address + 8);
        let slot = append_slot(e, geometry);
        let x = e.mem.u32(box_address + 0x60 + 0x10 * corner[0]);
        let y = e.mem.u32(box_address + 0x64 + 0x10 * corner[1]);
        let z = e.mem.u32(box_address + 0x68 + 0x10 * corner[2]);
        let fourth = e.mem.u32(FOURTH_LANE);
        store_vector(e, slot, [x, y, z, fourth]);
    }
    for triangle in BOX_TRIANGLES {
        let geometry = e.mem.u32(box_address + 8);
        let slot = append_slot(e, geometry + 0xc);
        e.mem.set_u32(slot, triangle[0]);
        e.mem.set_u32(slot + 4, triangle[1]);
        e.mem.set_u32(slot + 8, triangle[2]);
        e.mem.set_u32(slot + 0xc, 0xffff_ffff);
    }
}
