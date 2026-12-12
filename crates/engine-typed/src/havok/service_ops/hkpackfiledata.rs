use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
const BASE_VTABLE: u32 = 0x0102_e388;
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const NOT_OWNED: u32 = 0x8000_0000;
const NO_EFFECT: u32 = 0x00a2_9680;
const PACKFILE_DATA_VTABLE: u32 = 0x010e_a51c;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn free_owned(e: &mut Engine, allocator: u32, data: u32, capacity_word: u32, element: u32) {
    if capacity_word & NOT_OWNED == 0 {
        let bytes = (capacity_word & CAPACITY_MASK).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00e055f0
pub fn hkp_packfile_data_get_contents_pointer(
    e: &mut Engine,
    this: Ptr,
    requested: u32,
    source: u32,
) -> u32 {
    let base = this.addr();
    let contents = e.mem.u32(base + 8);
    if contents == 0 {
        return 0;
    }
    let type_name = e
        .call(MAP_GET_WITH_DEFAULT, &args![base + 0x10, contents, 0u32])
        .u32();
    if requested != 0 {
        let lookup = e.mem.u32(base + 0x2c);
        let actual = e.vcall(lookup, 0x10, &args![type_name]).u32();
        let wanted = e.vcall(lookup, 0x10, &args![requested]).u32();
        let found = e.with_stack(4, |e, out| {
            let result = typed_call!(
                FAMILY,
                0x00d4_6d80,
                crate::havok::reflection::is_superclass_of(
                    e,
                    Ptr::new(wanted),
                    out,
                    Ptr::new(actual)
                )
            );
            e.mem.u8(result)
        });
        if found == 0 {
            return 0;
        }
    }
    if !typed_call!(
        FAMILY,
        0x00e0_5240,
        crate::havok::dispatch_ops::hkpackfiledata::tests_the_count_word(e, this)
    ) && source != 0
    {
        let mut failed = false;
        let mut index = typed_call!(
            FAMILY,
            0x00e0_5950,
            crate::havok::dispatch_ops::hkpackfiledata::finds_the_first_used_entry(
                e,
                Ptr::<()>::new(base + 0x10)
            )
        );
        if index <= e.mem.i32(base + 0x18) {
            loop {
                let entries = e.mem.u32(base + 0x10);
                let at = entries.wrapping_add((index as u32).wrapping_mul(8));
                let value = e.mem.u32(at + 4);
                let key = e.mem.u32(at);
                let created = e.vcall(source, 0x10, &args![key, value]).u32();
                if created != 0 {
                    e.call(STRING_MAP_INSERT, &args![base + 0x1c, value, created]);
                } else {
                    failed = true;
                }
                let mask = e.mem.i32(base + 0x18);
                let mut next = index + 1;
                if next <= mask {
                    let mut entry = e
                        .mem
                        .u32(base + 0x10)
                        .wrapping_add((next as u32).wrapping_mul(8));
                    loop {
                        if e.mem.u32(entry) != 0xffff_ffff {
                            break;
                        }
                        next += 1;
                        entry = entry.wrapping_add(8);
                        if next > mask {
                            break;
                        }
                    }
                }
                index = next;
                if index > e.mem.i32(base + 0x18) {
                    break;
                }
            }
            if failed {
                return 0;
            }
        }
    }
    e.mem.u32(base + 8)
}

// Typed from 00e057c0
pub fn hkp_packfile_data_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, PACKFILE_DATA_VTABLE);
    typed_call!(
        FAMILY,
        0x00e0_5370,
        crate::havok::dispatch_ops::hkpackfiledata::hkp_packfile_data_call_destructors(e, this)
    );
    let mut index = 0u32;
    if e.mem.i32(base + 0x38) > 0 {
        loop {
            let array = e.mem.u32(base + 0x34);
            let pointer = e.mem.u32(array.wrapping_add(index.wrapping_mul(4)));
            let allocator = router_allocator(e);
            typed_call!(
                FAMILY,
                0x00c8_56c0,
                crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(
                    e, allocator, pointer
                )
            );
            index += 1;
            if index as i32 >= e.mem.i32(base + 0x38) {
                break;
            }
        }
    }
    let mut index = 0u32;
    let mut offset = 0u32;
    if e.mem.i32(base + 0x44) > 0 {
        loop {
            let chunks = e.mem.u32(base + 0x40);
            let size = e.mem.u32(chunks.wrapping_add(offset) + 4);
            let pointer = e.mem.u32(chunks.wrapping_add(offset));
            let allocator = router_allocator(e);
            e.vcall(allocator, 8, &args![pointer, size]);
            index += 1;
            offset = offset.wrapping_add(0xc);
            if index as i32 >= e.mem.i32(base + 0x44) {
                break;
            }
        }
    }
    let name = e.mem.u32(base + 0xc);
    let allocator = router_allocator(e);
    typed_call!(
        FAMILY,
        0x00c8_56c0,
        crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(e, allocator, name)
    );
    // Imports, exports, chunks and pointers: data, size and capacity word fields and the
    // element size.
    for (data, size, capacity, element) in [
        (0x58, 0x5c, 0x60, 8),
        (0x4c, 0x50, 0x54, 8),
        (0x40, 0x44, 0x48, 12),
        (0x34, 0x38, 0x3c, 4),
    ] {
        let allocator = router_allocator(e);
        let capacity_word = e.mem.u32(base + capacity);
        e.mem.set_u32(base + size, 0);
        let array = e.mem.u32(base + data);
        free_owned(e, allocator, array, capacity_word, element);
        e.mem.set_u32(base + data, 0);
        e.mem.set_u32(base + capacity, NOT_OWNED);
    }
    let referenced = e.mem.u32(base + 0x2c);
    if referenced != 0 {
        e.call(REMOVE_REFERENCE, &args![referenced]);
    }
    e.mem.set_u32(base + 0x2c, 0);
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, Ptr::new(base + 0x1c))
    );
    let allocator = router_allocator(e);
    e.call(MAP_CLEAR_AND_DEALLOCATE, &args![base + 0x10, allocator]);
    e.call(NO_EFFECT, &args![base + 0x10]);
    e.mem.set_u32(base, BASE_VTABLE);
}
