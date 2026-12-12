use super::layouts::{Copier, HkArrayBase, HkMapBase};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_CLASS: u32 = 0x0126_8748;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn router_allocator(e: &mut Engine, field: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + field)
}
// Typed from 00dc4430
pub fn copier_find_or_copy(e: &mut Engine, this: Ptr<Copier>, out: Ptr, object: Ptr, flag: u32) {
    let pair = e.with_stack(0x30, |e, frame| {
        let class_a = frame.addr();
        let class_b = frame.addr() + 4;
        let class_c = frame.addr() + 8;
        let handle = frame.addr() + 0x10;
        let handle_2 = frame.addr() + 0x18;
        let bool_out = frame.addr() + 0x20;
        let tracking = e.get(this, Copier::flag) != 0 && flag != 0;
        if typed_call!(FAMILY,0x00db_a980, crate::havok::hkdataobject_b::hk_data_object_is_null(e, object)) {
            return (0u32, 0u32);
        }
        let first = typed_call!(FAMILY,0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, object, Ptr::new(class_a))).addr();
        let mut invalid = true;
        if !typed_call!(FAMILY,0x00db_a670, crate::havok::hkdataobject_a::hk_data_class_is_null(e, Ptr::new(first))) {
            let second = typed_call!(FAMILY,0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, object, Ptr::new(class_b))).addr();
            invalid = typed_call!(FAMILY,0x00db_a680, crate::havok::hkdataobject_a::hk_data_class_get_name(e, Ptr::new(second))) == 0;
            typed_call!(FAMILY,0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(class_b)));
        }
        typed_call!(FAMILY,0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(class_a)));
        if invalid {
            return (0, 0);
        }
        let in_progress = this.at(Copier::in_progress);
        if tracking {
            let found = typed_call!(FAMILY,0x00db_a810, crate::havok::hkdataobject_a::hk_data_object_get_handle(e, object, Ptr::new(handle))).addr();
            let count = e.get(in_progress, HkArrayBase::m_size);
            if count > 0 {
                let data = e.get(in_progress, HkArrayBase::m_data).addr();
                let (low, high) = (e.mem.u32(found), e.mem.u32(found + 4));
                for index in 0..count as u32 {
                    let entry = data.wrapping_add(index.wrapping_mul(8));
                    if e.mem.u32(entry) == low && e.mem.u32(entry + 4) == high {
                        return (0, 0);
                    }
                }
            }
            let found = typed_call!(FAMILY,0x00db_a810, crate::havok::hkdataobject_a::hk_data_object_get_handle(e, object, Ptr::new(handle))).addr();
            let allocator = router_allocator(e, 0x10);
            let size = e.get(in_progress, HkArrayBase::m_size);
            let capacity = e.get(in_progress, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK;
            if size as u32 == capacity {
                typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), in_progress.cast(), 8u32 as i32));
            }
            let size = e.get(in_progress, HkArrayBase::m_size);
            let data = e.get(in_progress, HkArrayBase::m_data).addr();
            let entry = data.wrapping_add((size as u32).wrapping_mul(8));
            if entry != 0 {
                let (low, high) = (e.mem.u32(found), e.mem.u32(found + 4));
                e.mem.set_u32(entry, low);
                e.mem.set_u32(entry + 4, high);
            }
            e.set(in_progress, HkArrayBase::m_size, size.wrapping_add(1));
        }
        let registry = e.get(this, Copier::registry).addr();
        let class_ret = typed_call!(FAMILY,0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, object, Ptr::new(class_a))).addr();
        let class_name = typed_call!(FAMILY,0x00db_a680, crate::havok::hkdataobject_a::hk_data_class_get_name(e, Ptr::new(class_ret)));
        let mut class = e.vcall(registry, 0x10, &args![class_name]).u32();
        typed_call!(FAMILY,0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(class_a)));
        let found = typed_call!(FAMILY,0x00db_a810, crate::havok::hkdataobject_a::hk_data_object_get_handle(e, object, Ptr::new(handle))).addr();
        let (low, high) = (e.mem.u32(found), e.mem.u32(found + 4));
        let objects = this.at(Copier::objects);
        let mut native = typed_call!(FAMILY,0x00dc_36b0, crate::havok::query_ops::hkdataobjectutil::hk_map_base_get_with_default(e, objects, low, high, 0));
        // Whether the block (found or new) goes on to the reference counting.
        let mut counted = true;
        if native == 0 {
            let data_class = typed_call!(FAMILY,0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, object, Ptr::new(class_c))).addr();
            typed_call!(FAMILY,0x00db_a690, crate::havok::hkdataobject_a::hk_data_class_get_version(e, Ptr::new(data_class)));
            typed_call!(FAMILY,0x00d4_7120, crate::havok::fields::hk_class_get_described_version(e, Ptr::new(class)));
            typed_call!(FAMILY,0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(class_c)));
            let size = typed_call!(FAMILY,0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))) as u32;
            let allocator = router_allocator(e, 0x10);
            native = e.vcall(allocator, 4, &args![size]).u32();
            let packfile = e.get(this, Copier::packfile);
            typed_call!(FAMILY,0x00dc_3ce0, crate::havok::dispatch_ops::hkdataobjectutil::hk_packfile_data_add_chunk(e, packfile, native, size, 6));
            let object_size = typed_call!(FAMILY,0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))) as u32;
            typed_call!(FAMILY,0x00cb_1280, crate::havok::callback_ops::hkstring::hk_string_mem_set(e, Ptr::new(native), 0u32 as i32, object_size));
            let found = typed_call!(FAMILY,0x00db_a810, crate::havok::hkdataobject_a::hk_data_object_get_handle(e, object, Ptr::new(handle_2))).addr();
            let (low, high) = (e.mem.u32(found), e.mem.u32(found + 4));
            let allocator = router_allocator(e, 0x10);
            typed_call!(FAMILY,0x00dc_3600, crate::havok::link_ops::hkdataobjectutil::the_small_map_inserts_looks_up_clears_and_resizes(e, objects, Ptr::new(allocator), low, high, native));
            if typed_call!(FAMILY,0x00dc_2d60, crate::havok::agent_ops::hkdataobjectutil::copier_fill_native_members(e, this.cast(), native, object)) == 1 {
                native = 0;
                class = 0;
                counted = false;
            } else if native == 0 {
                counted = false;
            }
        }
        if counted {
            if !tracking {
                return (native, class);
            }
            let vtable_ptr = typed_call!(FAMILY,0x00d4_70f0, crate::havok::reflection::hk_class_has_vtable(e, Ptr::new(class), Ptr::new(bool_out)));
            if e.mem.u8(vtable_ptr) != 0 {
                let derived = typed_call!(FAMILY,0x00d4_6d80, crate::havok::reflection::is_superclass_of(e, Ptr::new(BASE_CLASS), Ptr::new(bool_out + 4), Ptr::new(class)));
                if e.mem.u8(derived) != 0 {
                    let allocator = router_allocator(e, 0x10);
                    let references = this.at(Copier::native_references);
                    let index = typed_call!(FAMILY,0x00cb_1f40, crate::havok::group_ops::hkmap::hk_map_base_u32_find_or_insert_key(e, references, Ptr::new(allocator), native, 0u32));
                    let table = e.get(references, HkMapBase::m_elem);
                    let slot = table.wrapping_add(index.wrapping_mul(8)).wrapping_add(4);
                    let count = e.mem.u32(slot);
                    e.mem.set_u32(slot, count.wrapping_add(1));
                }
            }
        }
        if tracking {
            let size = e.get(in_progress, HkArrayBase::m_size);
            e.set(in_progress, HkArrayBase::m_size, size.wrapping_sub(1));
        }
        (native, class)
    });
    e.mem.set_u32(out.addr(), pair.0);
    e.mem.set_u32(out.addr() + 4, pair.1);
}
