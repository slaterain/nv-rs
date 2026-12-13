use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LAYOUT_RULES: u32 = 0x011b_7b88;
const MEM_SET: u32 = 0x00cb_1280;
const MESSAGE_BAD_MAGIC: u32 = 0x010d_6a44;
const MESSAGE_LAYOUT_BYTE_0: u32 = 0x010d_69f0;
const MESSAGE_LAYOUT_BYTE_1: u32 = 0x010d_69a0;
const MESSAGE_LAYOUT_BYTE_2: u32 = 0x010d_6940;
const MESSAGE_LAYOUT_BYTE_3: u32 = 0x010d_68d8;
const MESSAGE_MISALIGNED: u32 = 0x010d_68a8;
const MESSAGE_NO_DATA: u32 = 0x010d_6a80;
const MESSAGE_NO_VERSION: u32 = 0x010d_6888;
const MESSAGE_WRONG_VERSION: u32 = 0x010d_6860;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const DONT_DEALLOCATE: u32 = 0x8000_0000;
const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const RESOURCE_VTABLE: u32 = 0x010d_6a94;
// Typed from 00dc0640
pub fn hk_native_packfile_utils_validate_packfile_header(
    e: &mut Engine,
    data: u32,
    error: u32,
) -> u32 {
    let reject = |e: &mut Engine, message: u32| -> u32 {
        if error != 0 {
            e.mem.set_u32(error, message);
        }
        1
    };
    if data == 0 {
        return reject(e, MESSAGE_NO_DATA);
    }
    e.with_stack(0x40, |e, local| {
        e.call(MEM_SET, &args![local, 0xffff_ffffu32, 0x40u32]);
        e.mem.set_u32(local.addr(), 0x57e0_e057);
        e.mem.set_u32(local.addr() + 4, 0x10c0_c010);
        e.mem.set_u8(local.addr() + 0x28, 0);
        if e.mem.u32(data) != 0x57e0_e057 || e.mem.u32(data + 4) != 0x10c0_c010 {
            return reject(e, MESSAGE_BAD_MAGIC);
        }
        let rules = e.mem.u32(LAYOUT_RULES);
        if e.mem.u8(data + 0x10) != rules.to_le_bytes()[0] {
            return reject(e, MESSAGE_LAYOUT_BYTE_0);
        }
        if e.mem.u8(data + 0x11) != (rules >> 8).to_le_bytes()[0] {
            return reject(e, MESSAGE_LAYOUT_BYTE_1);
        }
        if e.mem.u8(data + 0x12) != e.mem.u8(LAYOUT_RULES + 2) {
            return reject(e, MESSAGE_LAYOUT_BYTE_2);
        }
        if e.mem.u8(data + 0x13) != e.mem.u8(LAYOUT_RULES + 3) {
            return reject(e, MESSAGE_LAYOUT_BYTE_3);
        }
        if data & 3 != 0 {
            return reject(e, MESSAGE_MISALIGNED);
        }
        let version = data + 0x28;
        if e.mem.u8(version) == 0xff {
            return reject(e, MESSAGE_NO_VERSION);
        }
        let current = typed_call!(
            FAMILY,
            0x00dc_0fb0,
            crate::havok::registry::hk_version_util_get_current_version(e)
        );
        if typed_call!(
            FAMILY,
            0x00cb_0fa0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                e,
                Ptr::new(version),
                Ptr::new(current)
            )
        ) as u32
            != 0
        {
            return reject(e, MESSAGE_WRONG_VERSION);
        }
        0
    })
}

// Typed from 00dc0cd0
pub fn hk_native_packfile_utils_load_ov2(
    e: &mut Engine,
    data: Ptr,
    second: u32,
    registry: u32,
) -> Ptr {
    e.with_stack(0xc, |e, array| {
        let base = array.addr();
        e.mem.set_u32(base, 0);
        e.mem.set_u32(base + 4, 0);
        e.mem.set_u32(base + 8, DONT_DEALLOCATE);
        let needed = e.call(0x00dc_07d0, &args![data, second]).u32();
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(base + 8) & CAPACITY_MASK;
        if (capacity as i32) < needed as i32 {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if (needed as i32) < doubled as i32 {
                doubled
            } else {
                needed
            };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    array,
                    wanted as i32,
                    1u32 as i32
                )
            );
        }
        let buffer = e.mem.u32(base);
        e.mem.set_u32(base + 4, needed);
        let contents = typed_call!(
            FAMILY,
            0x00dc_0940,
            crate::havok::dispatch_ops::hknativepackfileutils::hk_native_packfile_utils_load(
                e,
                data,
                second,
                Ptr::new(buffer),
                needed as i32,
                registry
            )
        );
        let found = e
            .call(
                MAP_GET_WITH_DEFAULT,
                &args![buffer.wrapping_add(8), contents, 0u32],
            )
            .u32();
        let value = if found != 0 { e.mem.u32(found) } else { 0 };
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let resource = e.vcall(allocator, 4, &args![0x1cu32]).u32();
        e.mem.set_u16(resource + 6, 1);
        e.mem.set_u16(resource + 4, 0x1c);
        e.mem.set_u32(resource, RESOURCE_VTABLE);
        e.mem.set_u32(resource + 8, 0);
        e.mem.set_u32(resource + 0xc, 0);
        e.mem.set_u32(resource + 0x10, DONT_DEALLOCATE);
        e.mem.set_u32(resource + 0x14, contents);
        e.mem.set_u32(resource + 0x18, value);
        typed_call!(
            FAMILY,
            0x00d9_ec10,
            crate::havok::sdk::support_97_swaps_three_words::swaps_three_words(
                e,
                Ptr::new(resource + 8),
                array
            )
        );
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = e.mem.u32(base + 8);
        let allocator = e.mem.u32(router + 0x10);
        e.mem.set_u32(base + 4, 0);
        if (capacity as i32) >= 0 {
            let freed = e.mem.u32(base);
            e.vcall(allocator, 0x10, &args![freed, capacity & CAPACITY_MASK]);
        }
        Ptr::new(resource)
    })
}
