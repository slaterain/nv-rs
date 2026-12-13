use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
fn map_insert(e: &mut Engine, map: u32, key: u32, value: u32) {
    let allocator = router_allocator(e);
    e.call(MAP_INSERT, &args![map, allocator, key, value]);
}
const MAP_INSERT: u32 = 0x00cb_1870;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
const DATA_TAG_POINTER: u32 = 0x011b_7ae8;
const SOURCE_OBJECT_GLOBAL: u32 = 0x0126_8b08;
fn class_has_vtable(e: &mut Engine, class: u32) -> bool {
    e.with_stack(4, |e, out| {
        let result = typed_call!(
            FAMILY,
            0x00d4_70f0,
            crate::havok::reflection::hk_class_has_vtable(e, Ptr::new(class), out)
        );
        e.mem.u8(result) != 0
    })
}
// Typed from 00dbddc0
pub fn hkp_packfile_writer_find_section_for(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    class: u32,
    tag: u32,
) -> u32 {
    let base = this.addr();
    let section = e
        .call(
            MAP_GET_WITH_DEFAULT,
            &args![base + 0x9c, object, 0xffff_ffffu32],
        )
        .u32();
    if section != 0xffff_ffff {
        return section;
    }
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
    );
    let section = typed_call!(
        FAMILY,
        0x00d8_7800,
        crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
            e,
            Ptr::new(base + 0xa8),
            Ptr::new(name),
            0xffff_ffffu32
        )
    );
    if section != 0xffff_ffff {
        return section;
    }
    let mut current = class;
    loop {
        current = typed_call!(
            FAMILY,
            0x00d4_6d50,
            crate::havok::fields::hk_class_get_parent(e, Ptr::new(current))
        );
        if current == 0 {
            return e.call(0x00db_dd40, &args![this, tag]).u32();
        }
        let name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(current))
        );
        let section = typed_call!(
            FAMILY,
            0x00d8_7800,
            crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
                e,
                Ptr::new(base + 0xa8),
                Ptr::new(name),
                0xffff_ffffu32
            )
        );
        if section != 0xffff_ffff {
            return section;
        }
    }
}

// Typed from 00dbdef0
pub fn hkp_packfile_writer_add_section(e: &mut Engine, this: Ptr, tag: u32) -> u32 {
    e.call(0x00db_dd40, &args![this, tag]).u32()
}

// Typed from 00dbdf00
pub fn hkp_packfile_writer_set_section_for_pointer(
    e: &mut Engine,
    this: Ptr,
    pointer: u32,
    tag: u32,
) {
    let index = e.call(0x00db_dd40, &args![this, tag]).u32();
    map_insert(e, this.addr() + 0x9c, pointer, index);
}

// Typed from 00dbdf30
pub fn hkp_packfile_writer_set_section_for_class(e: &mut Engine, this: Ptr, class: u32, tag: u32) {
    let index = e.call(0x00db_dd40, &args![this, tag]).u32();
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
    );
    e.call(STRING_MAP_INSERT, &args![this.addr() + 0xa8, name, index]);
}

// Typed from 00dbe680
pub fn hkp_packfile_writer_set_contents_with_registry(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    class: u32,
    registry: u32,
    rewriter: u32,
) {
    let base = this.addr();
    let used = if registry == 0 {
        let source = e.mem.u32(SOURCE_OBJECT_GLOBAL);
        e.vcall(source, 0x14, &args![]).u32()
    } else {
        registry
    };
    let exact = if class_has_vtable(e, class) {
        e.vcall(used, 0x10, &args![object]).u32()
    } else {
        class
    };
    let tag = e.mem.u32(DATA_TAG_POINTER);
    e.call(
        0x00db_e150,
        &args![this, object, exact, registry, rewriter, tag],
    );
    let object_index = e
        .call(
            MAP_GET_WITH_DEFAULT,
            &args![base + 0x14, object, 0xffff_ffffu32],
        )
        .u32();
    e.mem.set_u32(base + 0x8c, object_index);
    let class_index = e
        .call(
            MAP_GET_WITH_DEFAULT,
            &args![base + 0x14, exact, 0xffff_ffffu32],
        )
        .u32();
    e.mem.set_u32(base + 0x90, class_index);
}
