use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BOX_TRIANGLES: [[u32; 3]; 12] = [
    [3, 2, 1],
    [3, 1, 0],
    [6, 7, 4],
    [6, 4, 5],
    [4, 7, 3],
    [4, 3, 0],
    [2, 6, 5],
    [2, 5, 1],
    [7, 6, 2],
    [7, 2, 3],
    [1, 5, 4],
    [1, 4, 0],
];
const BOX_VERTEX_NEGATED: [[u32; 3]; 8] = [
    [1, 0, 0],
    [0, 0, 0],
    [0, 1, 0],
    [1, 1, 0],
    [1, 0, 1],
    [0, 0, 1],
    [0, 1, 1],
    [1, 1, 1],
];
const FOURTH_LANE: u32 = 0x0101_1d78;
const NEGATIVE_ZERO: u32 = 0x010c_4990;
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
// Typed from 00de2190
pub fn hk_display_box_build_geometry(e: &mut Engine, this: Ptr) {
    let display = this.addr();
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
    e.mem.set_u32(display + 8, geometry);
    for negated in BOX_VERTEX_NEGATED {
        let geometry = e.mem.u32(display + 8);
        let slot = append_slot(e, geometry);
        let mut lanes = [0u32; 4];
        for (axis, lane) in lanes.iter_mut().take(3).enumerate() {
            let value = e
                .mem
                .u32(display + 0x60 + 4 * u32::try_from(axis).expect("index fits in a game word"));
            *lane = if negated[axis] != 0 {
                let zero = f32::from_bits(e.mem.u32(NEGATIVE_ZERO));
                (zero - f32::from_bits(value)).to_bits()
            } else {
                value
            };
        }
        lanes[3] = e.mem.u32(FOURTH_LANE);
        store_vector(e, slot, lanes);
    }
    let geometry = e.mem.u32(display + 8);
    if e.mem.i32(geometry + 4) > 0 {
        let mut index = 0i32;
        let mut offset = 0u32;
        loop {
            let geometry = e.mem.u32(display + 8);
            let vertex = e.mem.u32(geometry) + offset;
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(
                    e,
                    Ptr::new(vertex),
                    Ptr::new(display + 0x10),
                    Ptr::new(vertex)
                )
            );
            let geometry = e.mem.u32(display + 8);
            index += 1;
            offset += 0x10;
            if index >= e.mem.i32(geometry + 4) {
                break;
            }
        }
    }
    for triangle in BOX_TRIANGLES {
        let geometry = e.mem.u32(display + 8);
        let slot = append_slot(e, geometry + 0xc);
        e.mem.set_u32(slot, triangle[0]);
        e.mem.set_u32(slot + 4, triangle[1]);
        e.mem.set_u32(slot + 8, triangle[2]);
        e.mem.set_u32(slot + 0xc, 0xffff_ffff);
    }
}
