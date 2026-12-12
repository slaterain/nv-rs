use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const ENTRY_SIZE: u32 = 0xc;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
const FACTORY_VTABLE: u32 = 0x010d_7c90;
const BASE_VTABLE: u32 = 0x0102_e388;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
// Typed from 00dd9380
pub fn hk_process_factory_register_process(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    creator: u32,
) -> u32 {
    let me = this.addr();
    let section = e.mem.u32(me + 0x18);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let mut entry = 0;
    let mut index: i32 = 0;
    if e.mem.i32(me + 0x10) > 0 {
        let mut offset: u32 = 0;
        loop {
            let data = e.mem.u32(me + 0xc);
            let entry_name = e.mem.u32(offset.wrapping_add(data)) & 0xffff_fffe;
            let difference = if entry_name == 0 {
                // A null name differs only from a non-null one.
                if name != 0 {
                    u32::MAX
                } else {
                    0
                }
            } else if name == 0 {
                u32::MAX
            } else {
                typed_call!(
                    FAMILY,
                    0x00cb_0fa0,
                    crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                        e,
                        Ptr::new(entry_name),
                        Ptr::new(name)
                    )
                ) as u32
            };
            if difference == 0 {
                let data = e.mem.u32(me + 0xc);
                entry = data.wrapping_add((index as u32).wrapping_mul(ENTRY_SIZE));
                break;
            }
            index += 1;
            offset = offset.wrapping_add(ENTRY_SIZE);
            if index >= e.mem.i32(me + 0x10) {
                break;
            }
        }
    }
    if entry == 0 {
        let array = me + 0xc;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = e.mem.i32(array + 4);
        let wanted = size.wrapping_add(1);
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < wanted {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if wanted >= doubled { wanted } else { doubled };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    wanted,
                    ENTRY_SIZE as i32
                )
            );
        }
        let data = e.mem.u32(array);
        let slot = data.wrapping_add((e.mem.u32(array + 4)).wrapping_mul(ENTRY_SIZE));
        if slot != 0 {
            e.call(STRING_PTR_CONSTRUCT, &args![slot]);
        }
        let data = e.mem.u32(array);
        e.mem
            .set_u32(array + 4, e.mem.u32(array + 4).wrapping_add(1));
        entry = data.wrapping_add((size as u32).wrapping_mul(ENTRY_SIZE));
        e.call(STRING_PTR_ASSIGN, &args![entry, name]);
        e.mem.set_u32(entry + 4, creator);
        let next = e.mem.u32(me + 8);
        e.mem.set_u32(entry + 8, next);
        e.mem.set_u32(me + 8, next.wrapping_add(1));
    }
    let section = e.mem.u32(me + 0x18);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    e.mem.u32(entry + 8)
}

// Typed from 00dd9460
pub fn hk_process_factory_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me, FACTORY_VTABLE);
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me + 0x14, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x18u32]).u32();
    if block != 0 {
        let section = typed_call!(FAMILY,0x00cf_6da0, crate::havok::dispatch_ops::hkwin32criticalsection::hk_critical_section_hk_critical_section(e, Ptr::new(block), 2000u32)).addr();
        e.mem.set_u32(me + 0x18, section);
    } else {
        e.mem.set_u32(me + 0x18, 0);
    }
    this
}

// Typed from 00dd94c0
pub fn hk_process_factory_destructor(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let section = e.mem.u32(me + 0x18);
    e.mem.set_u32(me, FACTORY_VTABLE);
    if section != 0 {
        e.call(DELETE_CRITICAL_SECTION, &args![section]);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![section, 0x18u32]);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let size = e.mem.i32(me + 0x10);
    let mut entry = e.mem.u32(me + 0xc);
    if size > 0 {
        let mut remaining = size;
        loop {
            typed_call!(
                FAMILY,
                0x00cb_0c00,
                crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(entry))
            );
            entry = entry.wrapping_add(ENTRY_SIZE);
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
    }
    let capacity = e.mem.u32(me + 0x14);
    e.mem.set_u32(me + 0x10, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0xc);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(ENTRY_SIZE);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 0x14, 0x8000_0000);
    e.mem.set_u32(me, BASE_VTABLE);
}
