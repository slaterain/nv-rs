use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00df2640
pub fn the_owners_pointers_move_into_the_scene_array_and_the_list_is_freed(
    e: &mut Engine,
    this: Ptr,
    a1: Ptr,
    a2: Ptr,
) -> u32 {
    let me = this.addr();
    let owner = e.mem.u32(me.wrapping_add(0x18));
    let count = if owner != 0 {
        e.mem.u32(owner.wrapping_add(0x60))
    } else {
        0
    };
    if count != 0 {
        let first = e.mem.u32(owner.wrapping_add(0xc)).wrapping_add(count);
        e.mem.set_u32(owner.wrapping_add(0xc), first);
        let second = e.mem.u32(owner.wrapping_add(0x10)).wrapping_add(count);
        e.mem.set_u32(owner.wrapping_add(0x10), second);
        let word = e.mem.u16(a1.addr().wrapping_add(4));
        e.mem.set_u16(me.wrapping_add(0x10), word);
        e.mem.set_u16(
            me.wrapping_add(0x20),
            u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]),
        );
        let scene = e.mem.u32(a2.addr().wrapping_add(0x14));
        let array = e.mem.u32(scene.wrapping_add(0x18)).wrapping_add(0x28);
        let mut index = 0u32;
        if (count as i32) > 0 {
            loop {
                let list = e.mem.u32(owner.wrapping_add(0x5c));
                let item = e.mem.u32(list.wrapping_add(index.wrapping_mul(4)));
                let size16 = e.mem.u16(array.wrapping_add(4));
                e.mem.set_u16(item.wrapping_add(0x20), size16);
                let router =
                    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let capacity = e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff;
                if e.mem.u32(array.wrapping_add(4)) == capacity {
                    let allocator = e.mem.u32(router.wrapping_add(0x10));
                    typed_call!(
                        FAMILY,
                        0x00c9_0940,
                        crate::havok::world::reserve_more(
                            e,
                            Ptr::new(allocator),
                            Ptr::new(array),
                            4u32 as i32
                        )
                    );
                }
                let size = e.mem.u32(array.wrapping_add(4));
                let data = e.mem.u32(array);
                e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), item);
                e.mem.set_u32(array.wrapping_add(4), size.wrapping_add(1));
                index = index.wrapping_add(1);
                if (index as i32) >= (count as i32) {
                    break;
                }
            }
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        let capacity = e.mem.u32(owner.wrapping_add(0x64));
        e.mem.set_u32(owner.wrapping_add(0x60), 0);
        if (capacity as i32) >= 0 {
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
            let list = e.mem.u32(owner.wrapping_add(0x5c));
            e.vcall(allocator, 0x10, &args![list, bytes]);
        }
        e.mem.set_u32(owner.wrapping_add(0x5c), 0);
        e.mem.set_u32(owner.wrapping_add(0x64), 0x8000_0000);
        return 1;
    }
    let left = e.mem.u16(me.wrapping_add(0x20));
    if left <= 1 {
        return 0;
    }
    let left = left - 1;
    let step = e.mem.u16(me.wrapping_add(0x10)).wrapping_add(1);
    e.mem.set_u16(me.wrapping_add(0x10), step);
    e.mem.set_u16(me.wrapping_add(0x20), left);
    e.mem.set_u16(a2.addr().wrapping_add(0x20), 1);
    1
}
