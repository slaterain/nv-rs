use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BYTES: u32 = 0x2c;
const CLASS_NAME: u32 = 0xac;
const COPIER: u32 = 0x8c;
const HAS_VTABLE_OUT: u32 = 0x3b;
const HOST_LAYOUT_RULES: u32 = 0x011b_7b88;
const LAYOUT_CONSTRUCT: u32 = 0x00dc_1680;
const LAYOUT_IN_AND_COUNTER: u32 = 0x28;
const LAYOUT_OUT_AND_SCRATCH: u32 = 0x48;
const MAP_INSERT: u32 = 0x00cb_1870;
const OFFSET_MAP: u32 = 0x3c;
const OFFSET_MAP_LIMIT: u32 = 0x44;
const PAIRS: u32 = 0x1c;
const REFERENCES: u32 = 0x58;
const RELOCATIONS: u32 = 0x4c;
const STREAM: u32 = 0x80;
const WORK_LIST: u32 = 0x10;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn push_pair(e: &mut Engine, list: u32, offset: u32, object: u32, name: u32) {
    let allocator = allocator(e);
    let capacity = e.mem.u32(list + 8) & 0x3fff_ffff;
    if e.mem.u32(list + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(list),
                0xcu32 as i32
            )
        );
    }
    let size = e.mem.u32(list + 4);
    let slot = e.mem.u32(list).wrapping_add(size.wrapping_mul(12));
    if slot != 0 {
        e.mem.set_u32(slot, offset);
        e.mem.set_u32(slot + 4, object);
        e.mem.set_u32(slot + 8, name);
    }
    let size = e.mem.u32(list + 4);
    e.mem.set_u32(list + 4, size.wrapping_add(1));
}
fn push_work_item(e: &mut Engine, list: u32, object: u32, class: u32) {
    let allocator = allocator(e);
    let capacity = e.mem.u32(list + 8) & 0x3fff_ffff;
    if e.mem.u32(list + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(list), 8u32 as i32)
        );
    }
    let size = e.mem.u32(list + 4);
    let slot = e.mem.u32(list).wrapping_add(size.wrapping_mul(8));
    e.mem.set_u32(slot, object);
    e.mem.set_u32(slot + 4, class);
    e.mem.set_u32(list + 4, size.wrapping_add(1));
}
fn release_locals(e: &mut Engine, frame: u32) {
    typed_call!(
        FAMILY,
        0x00e0_3160,
        crate::havok::scene_ops::hkobjectcopier::hk_object_copier_destructor(
            e,
            Ptr::new(frame + COPIER)
        )
    );
    release_array(e, frame + PAIRS, 12, true);
    let allocator = allocator(e);
    typed_call!(
        FAMILY,
        0x00cb_1a90,
        crate::havok::group_ops::hkmap::hk_map_base_u32_clear_and_deallocate(
            e,
            Ptr::new(frame + OFFSET_MAP),
            Ptr::new(allocator)
        )
    );
    e.call(NO_OP_DESTRUCTOR, &args![frame + OFFSET_MAP]);
    release_array(e, frame + WORK_LIST, 8, true);
    typed_call!(
        FAMILY,
        0x00e0_28e0,
        crate::havok::service_ops::hkrelocationinfo::hk_relocation_info_destructor(
            e,
            Ptr::new(frame + RELOCATIONS)
        )
    );
    typed_call!(
        FAMILY,
        0x00cc_00e0,
        crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
            e,
            Ptr::new(frame + STREAM)
        )
    );
    release_array(e, frame + BYTES, 1, false);
}
const NO_OP_DESTRUCTOR: u32 = 0x00a2_9680;
fn release_array(e: &mut Engine, list: u32, element_size: u32, reset: bool) {
    let allocator = allocator(e);
    let capacity_word = e.mem.u32(list + 8);
    e.mem.set_u32(list + 4, 0);
    if capacity_word & 0x8000_0000 == 0 {
        let bytes = (capacity_word & 0x3fff_ffff).wrapping_mul(element_size);
        let data = e.mem.u32(list);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    if reset {
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 8, 0x8000_0000);
    }
}
// Typed from 00e4afe0
pub fn hk_deep_copier_deep_copy(
    e: &mut Engine,
    object: Ptr,
    class: Ptr,
    copy_map: Ptr,
    class_resolver: Ptr,
    sink: Ptr,
    copier_argument: u32,
) -> Ptr {
    e.with_stack(0xb0, |e, frame| {
        let f = frame.addr();
        // The byte array and the stream over it.
        e.mem.set_u32(f + BYTES, 0);
        e.mem.set_u32(f + BYTES + 4, 0);
        e.mem.set_u32(f + BYTES + 8, 0x8000_0000);
        typed_call!(FAMILY,0x00cc_0630, crate::havok::service_ops::hkostream::hk_ostream_constructor_ov2(e, Ptr::new(f + STREAM), Ptr::new(f + BYTES)));
        // The relocation info: four empty arrays and a cleared word.
        for array in [RELOCATIONS, REFERENCES, 0x64, 0x70] {
            e.mem.set_u32(f + array, 0);
            e.mem.set_u32(f + array + 4, 0);
            e.mem.set_u32(f + array + 8, 0x8000_0000);
        }
        e.mem.set_u32(f + 0x7c, 0);
        // The work list, starting with the object and its class.
        e.mem.set_u32(f + WORK_LIST, 0);
        e.mem.set_u32(f + WORK_LIST + 4, 0);
        e.mem.set_u32(f + WORK_LIST + 8, 0x8000_0000);
        push_work_item(e, f + WORK_LIST, object.addr(), class.addr());
        // The offset map.
        e.mem.set_u32(f + OFFSET_MAP, 0);
        e.mem.set_u32(f + OFFSET_MAP + 4, 0);
        e.mem.set_u32(f + OFFSET_MAP_LIMIT, 0xffff_ffff);
        let pool = allocator(e);
        typed_call!(FAMILY,0x00cb_1fe0, crate::havok::group_ops::hkmap::hk_map_base_u32_reserve(e, Ptr::new(f + OFFSET_MAP), Ptr::new(pool), 0u32 as i32));
        // The pair array, the two layouts and the object copier.
        e.mem.set_u32(f + PAIRS, 0);
        e.mem.set_u32(f + PAIRS + 4, 0);
        e.mem.set_u32(f + PAIRS + 8, 0x8000_0000);
        e.call(
            LAYOUT_CONSTRUCT,
            &args![f + LAYOUT_IN_AND_COUNTER, HOST_LAYOUT_RULES],
        );
        e.call(
            LAYOUT_CONSTRUCT,
            &args![f + LAYOUT_OUT_AND_SCRATCH, HOST_LAYOUT_RULES],
        );
        typed_call!(FAMILY,0x00e0_3120, crate::havok::scene_ops::hkobjectcopier::constructor_and_destructor(e, Ptr::new(f + COPIER), Ptr::new(f + LAYOUT_OUT_AND_SCRATCH), Ptr::new(f + LAYOUT_IN_AND_COUNTER), copier_argument));
        // The work list loop; the counter lives in the (dead) input layout slot.
        e.mem.set_u32(f + LAYOUT_IN_AND_COUNTER, 0);
        if (e.mem.u32(f + WORK_LIST + 4) as i32) > 0 {
            let mut index = 0u32;
            loop {
                let list = e.mem.u32(f + WORK_LIST);
                let item = list.wrapping_add(index.wrapping_mul(8));
                let item_object = e.mem.u32(item);
                let mut item_class = e.mem.u32(item + 4);
                let offset = e.mem.u32(f + BYTES + 4);
                let pool = allocator(e);
                e.call(
                    MAP_INSERT,
                    &args![f + OFFSET_MAP, pool, item_object, offset],
                );
                let first_reference = e.mem.u32(f + REFERENCES + 4);
                let flag = typed_call!(FAMILY,0x00d4_70f0, crate::havok::reflection::hk_class_has_vtable(e, Ptr::new(item_class), Ptr::new(f + HAS_VTABLE_OUT)));
                if e.mem.u8(flag) != 0 {
                    item_class = e
                        .vcall(class_resolver.addr(), 0x10, &args![item_object])
                        .u32();
                }
                let written = e.mem.u32(f + BYTES + 4);
                let name = typed_call!(FAMILY,0x00d4_6d40, crate::havok::reflection::hk_class_get_name(e, Ptr::new(item_class)));
                e.mem.set_u32(f + CLASS_NAME, name);
                push_pair(e, f + PAIRS, written, item_object, name);
                let stream = e.mem.u32(f + STREAM + 8);
                typed_call!(FAMILY,0x00e0_4920, crate::havok::scene_ops::hkobjectcopier::copy_object(e, Ptr::new(f + COPIER), Ptr::new(item_object), Ptr::new(item_class), Ptr::new(stream), Ptr::new(item_class), Ptr::new(f + RELOCATIONS)));
                // The references the copy added.
                let mut position = first_reference as i32;
                let mut at = first_reference << 4;
                if position < e.mem.u32(f + REFERENCES + 4) as i32 {
                    loop {
                        let records = e.mem.u32(f + REFERENCES);
                        let key = e.mem.u32(records.wrapping_add(at).wrapping_add(4));
                        let value = e.mem.u32(records.wrapping_add(at).wrapping_add(8));
                        if key != 0 && value != 0 {
                            let mut existing = 0;
                            if !copy_map.is_null() {
                                existing = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, copy_map.cast(), key, 0u32));
                            }
                            if existing != 0 {
                                let records = e.mem.u32(f + REFERENCES);
                                e.mem
                                    .set_u32(records.wrapping_add(at).wrapping_add(4), existing);
                            } else {
                                let slot = typed_call!(FAMILY,0x00cb_18f0, crate::havok::group_ops::hkmap::hk_map_base_u32_find_key(e, Ptr::new(f + OFFSET_MAP), key)) as i32;
                                if slot > e.mem.u32(f + OFFSET_MAP_LIMIT) as i32 {
                                    push_work_item(e, f + WORK_LIST, key, value);
                                }
                            }
                        }
                        position = position.wrapping_add(1);
                        at = at.wrapping_add(0x10);
                        if position >= e.mem.u32(f + REFERENCES + 4) as i32 {
                            break;
                        }
                    }
                }
                index = e.mem.u32(f + LAYOUT_IN_AND_COUNTER).wrapping_add(1);
                e.mem.set_u32(f + LAYOUT_IN_AND_COUNTER, index);
                if index as i32 >= e.mem.u32(f + WORK_LIST + 4) as i32 {
                    break;
                }
            }
        }
        let size = e.mem.u32(f + BYTES + 4);
        if size == 0 {
            release_locals(e, f);
            return Ptr::new(0);
        }
        // The output block, the bytes in it, then the pointers.
        let pool = allocator(e);
        let block = typed_call!(FAMILY,0x00c8_5690, crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(e, pool, size));
        let data = e.mem.u32(f + BYTES);
        let size = e.mem.u32(f + BYTES + 4);
        typed_call!(FAMILY,0x00cb_1260, crate::havok::callback_ops::hkstring::hk_string_mem_cpy(e, Ptr::new(block), Ptr::new(data), size));
        // Local relocations: the pointer stored is the block address of the target.
        if (e.mem.u32(f + RELOCATIONS + 4) as i32) > 0 {
            let mut index = 0u32;
            loop {
                let records = e.mem.u32(f + RELOCATIONS);
                let at = records.wrapping_add(index.wrapping_mul(8));
                let target = e.mem.u32(at + 4);
                let patch = e.mem.u32(at);
                e.mem
                    .set_u32(patch.wrapping_add(block), target.wrapping_add(block));
                index = index.wrapping_add(1);
                if index as i32 >= e.mem.u32(f + RELOCATIONS + 4) as i32 {
                    break;
                }
            }
        }
        // References: the block address of the copied key, or the key as it is.
        if (e.mem.u32(f + REFERENCES + 4) as i32) > 0 {
            let mut index = 0u32;
            loop {
                let at = index.wrapping_mul(0x10);
                let records = e.mem.u32(f + REFERENCES);
                let mut stored = e.mem.u32(records.wrapping_add(at).wrapping_add(4));
                let found = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, Ptr::new(f + OFFSET_MAP), stored, 0xffff_ffffu32));
                if found != 0xffff_ffff {
                    stored = found.wrapping_add(block);
                }
                let records = e.mem.u32(f + REFERENCES);
                let patch = e.mem.u32(records.wrapping_add(at));
                e.mem.set_u32(patch.wrapping_add(block), stored);
                index = index.wrapping_add(1);
                if index as i32 >= e.mem.u32(f + REFERENCES + 4) as i32 {
                    break;
                }
            }
        }
        // The caller's map of copies: every object now has an address.
        if !copy_map.is_null() && (e.mem.u32(f + PAIRS + 4) as i32) > 0 {
            let mut index = 0u32;
            loop {
                let at = index.wrapping_mul(12);
                let pairs = e.mem.u32(f + PAIRS);
                let offset = e.mem.u32(pairs.wrapping_add(at));
                let pair_object = e.mem.u32(pairs.wrapping_add(at).wrapping_add(4));
                let address = offset.wrapping_add(block);
                e.mem.set_u32(f + LAYOUT_OUT_AND_SCRATCH, pair_object);
                let pool = allocator(e);
                let key = e.mem.u32(f + LAYOUT_OUT_AND_SCRATCH);
                e.call(MAP_INSERT, &args![copy_map, pool, key, address]);
                index = index.wrapping_add(1);
                if index as i32 >= e.mem.u32(f + PAIRS + 4) as i32 {
                    break;
                }
            }
        }
        // The sink hears about every object and its class name.
        if !sink.is_null() && (e.mem.u32(f + PAIRS + 4) as i32) > 0 {
            let mut index = 0u32;
            loop {
                let at = index.wrapping_mul(12);
                let pairs = e.mem.u32(f + PAIRS);
                let name = e.mem.u32(pairs.wrapping_add(at).wrapping_add(8));
                let offset = e.mem.u32(pairs.wrapping_add(at));
                e.vcall(sink.addr(), 0x10, &args![offset.wrapping_add(block), name]);
                index = index.wrapping_add(1);
                if index as i32 >= e.mem.u32(f + PAIRS + 4) as i32 {
                    break;
                }
            }
        }
        release_locals(e, f);
        Ptr::new(block)
    })
}
