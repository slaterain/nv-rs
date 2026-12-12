use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const RECOMPUTE_CLASS_MEMBER_OFFSETS: u32 = 0x00db_7a80;
// Typed from 00db7b70
pub fn hk_static_class_name_registry_get_classes(e: &mut Engine, this: Ptr, out: u32) {
    let base = this.addr();
    e.call(RECOMPUTE_CLASS_MEMBER_OFFSETS, &args![this]);
    let mut entry = e.mem.u32(base + 0xc);
    let mut count: i32 = 0;
    if e.mem.u32(entry) != 0 {
        loop {
            entry = entry.wrapping_add(4);
            count += 1;
            if e.mem.u32(entry) == 0 {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let size = e.mem.i32(out + 4);
    let capacity = (e.mem.u32(out + 8) & 0x3fff_ffff) as i32;
    let total = count.wrapping_add(size);
    if capacity < total {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if total >= doubled { total } else { doubled };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(out),
                wanted,
                4u32 as i32
            )
        );
    }
    let new_size = e.mem.i32(out + 4).wrapping_add(count);
    e.mem.set_i32(out + 4, new_size);
    let data = e.mem.u32(out);
    let mut entry = e.mem.u32(base + 0xc);
    let destination = data.wrapping_add((size as u32).wrapping_mul(4));
    let mut index: u32 = 0;
    if e.mem.u32(entry) != 0 {
        loop {
            let class = e.mem.u32(entry);
            e.mem
                .set_u32(destination.wrapping_add(index.wrapping_mul(4)), class);
            entry = e.mem.u32(base + 0xc);
            index += 1;
            entry = entry.wrapping_add(index.wrapping_mul(4));
            if e.mem.u32(entry) == 0 {
                break;
            }
        }
    }
}
