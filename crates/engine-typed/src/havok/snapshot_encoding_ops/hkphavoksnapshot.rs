use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
const TAGFILE_CLASS: u32 = 0x0126_8b54;
// Typed from 00cc0bc0
pub fn hkp_havok_snapshot_save_under_root_level(
    e: &mut Engine,
    out: Ptr,
    object: u32,
    class: u32,
    tag: u32,
    flag: u32,
    last: u32,
) -> Ptr {
    e.with_stack(0xc, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        if e.mem.u32(array + 4) == capacity {
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(
                FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    0xcu32 as i32
                )
            );
        }
        let size = e.mem.u32(array + 4);
        let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(12));
        if slot != 0 {
            e.call(STRING_PTR_CONSTRUCT, &args![slot]);
            e.call(STRING_PTR_CONSTRUCT, &args![slot + 4]);
            e.mem.set_u32(slot + 8, 0);
        }
        let size = e.mem.u32(array + 4);
        let element = e.mem.u32(array).wrapping_add(size.wrapping_mul(12));
        e.mem.set_u32(array + 4, size.wrapping_add(1));
        let name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
        );
        e.call(STRING_PTR_ASSIGN, &args![element, name]);
        let variant = element + 8;
        typed_call!(
            FAMILY,
            0x00d4_7770,
            crate::havok::sdk::hkrefvariant::hk_ref_variant_set(
                e,
                Ptr::new(variant),
                Ptr::new(object),
                class
            )
        );
        let variant_class = typed_call!(
            FAMILY,
            0x00d4_77a0,
            crate::havok::sdk::hkrefvariant::hk_ref_variant_get_class(e, Ptr::new(variant))
        );
        let class_name = if variant_class == 0 {
            0
        } else {
            let variant_class = typed_call!(
                FAMILY,
                0x00d4_77a0,
                crate::havok::sdk::hkrefvariant::hk_ref_variant_get_class(e, Ptr::new(variant))
            );
            typed_call!(
                FAMILY,
                0x00d4_6d40,
                crate::havok::reflection::hk_class_get_name(e, Ptr::new(variant_class))
            )
        };
        e.call(STRING_PTR_ASSIGN, &args![element + 4, class_name]);
        typed_call!(
            FAMILY,
            0x00cc_0b50,
            crate::havok::snapshot_io_ops::hkphavoksnapshot::write_tag_file(
                e,
                out,
                array,
                TAGFILE_CLASS,
                tag,
                flag.to_le_bytes()[0],
                last,
                0
            )
        );
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let count = e.mem.i32(array + 4);
        if count > 0 {
            let mut entry = e.mem.u32(array) + 8;
            for _ in 0..count {
                let variant = e.mem.u32(entry);
                if variant != 0 {
                    e.call(RELEASE_REFERENCE, &args![variant]);
                }
                e.mem.set_u32(entry, 0);
                typed_call!(
                    FAMILY,
                    0x00cb_0c00,
                    crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(entry - 4))
                );
                typed_call!(
                    FAMILY,
                    0x00cb_0c00,
                    crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(entry - 8))
                );
                entry += 0xc;
            }
        }
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) * 12]);
        }
        out
    })
}
