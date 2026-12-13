use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAP_DESTRUCTOR: u32 = 0x00a2_9680;
fn edges_are_paired(e: &mut Engine, this: u32, map: u32) -> bool {
    let count = e.mem.i32(this.wrapping_add(0x18));
    let mut offset = 0u32;
    for polygon in 0..count.max(0) as u32 {
        let length = u32::from(
            e.mem
                .u8(e.mem.u32(this.wrapping_add(0x14)).wrapping_add(polygon)),
        );
        let base = e
            .mem
            .u32(this.wrapping_add(8))
            .wrapping_add(offset.wrapping_mul(2));
        let mut previous = u32::from(
            e.mem
                .u16(base.wrapping_add(length.wrapping_mul(2)).wrapping_sub(2)),
        );
        for vertex in 0..length {
            let current = u32::from(e.mem.u16(base.wrapping_add(vertex.wrapping_mul(2))));
            let (key, direction) = if previous < current {
                ((previous << 16) | current, 2)
            } else {
                ((current << 16) | previous, 1)
            };
            let key = key.wrapping_add(1);
            let index = typed_call!(
                FAMILY,
                0x00cb_18f0,
                crate::havok::group_ops::hkmap::hk_map_base_u32_find_key(e, Ptr::new(map), key)
            ) as i32;
            if index <= e.mem.i32(map.wrapping_add(8)) {
                let cell = e.mem.u32(map).wrapping_add((index as u32).wrapping_mul(8));
                let value = e.mem.u32(cell.wrapping_add(4));
                if direction & value != 0 {
                    return false;
                }
                e.mem.set_u32(cell.wrapping_add(4), value | direction);
            } else {
                let allocator = heap_allocator(e);
                e.call(MAP_INSERT, &args![map, allocator, key, direction]);
            }
            previous = current;
        }
        offset = offset.wrapping_add(length);
    }
    let hash_mod = e.mem.i32(map.wrapping_add(8));
    if hash_mod < 0 {
        return true;
    }
    let data = e.mem.u32(map);
    let key_at =
        |e: &Engine, index: i32| e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(8)));
    let mut index = 0i32;
    while index <= hash_mod && key_at(e, index) == u32::MAX {
        index += 1;
    }
    loop {
        if index > hash_mod {
            return true;
        }
        let cell = data.wrapping_add((index as u32).wrapping_mul(8));
        if e.mem.u32(cell.wrapping_add(4)) != 3 {
            return false;
        }
        index += 1;
        while index <= hash_mod && key_at(e, index) == u32::MAX {
            index += 1;
        }
    }
}
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router.wrapping_add(0x10))
}
const MAP_INSERT: u32 = 0x00cb_1870;
// Typed from 00e48e80
pub fn two_sided_triangle_pairs_every_edge(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    let this = this.addr();
    e.with_stack(0x10, |e, map| {
        let map = map.addr();
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map.wrapping_add(4), 0);
        e.mem.set_u32(map.wrapping_add(8), u32::MAX);
        let allocator = heap_allocator(e);
        typed_call!(
            FAMILY,
            0x00cb_1fe0,
            crate::havok::group_ops::hkmap::hk_map_base_u32_reserve(
                e,
                Ptr::new(map),
                Ptr::new(allocator),
                0u32 as i32
            )
        );
        let paired = edges_are_paired(e, this, map);
        e.mem.set_u8(out, u8::from(paired));
        let allocator = heap_allocator(e);
        typed_call!(
            FAMILY,
            0x00cb_1a90,
            crate::havok::group_ops::hkmap::hk_map_base_u32_clear_and_deallocate(
                e,
                Ptr::new(map),
                Ptr::new(allocator)
            )
        );
        e.call(MAP_DESTRUCTOR, &args![map]);
    });
    out
}
