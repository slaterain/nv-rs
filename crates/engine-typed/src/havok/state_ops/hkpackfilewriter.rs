use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SNPRINTF: u32 = 0x00cb_0f60;
const VERSION_FORMAT: u32 = 0x010d_6628;
const VERSION_SUFFIX: u32 = 0x010d_663c;
const SOURCE_OBJECT_GLOBAL: u32 = 0x0126_8b08;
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
const CLASS_OBJECT_A: u32 = 0x0126_cab8;
const CLASS_OBJECT_B: u32 = 0x0126_ca58;
const CLASS_OBJECT_C: u32 = 0x0126_cae8;
const NOT_OWNED: u32 = 0x8000_0000;
const PACKFILE_WRITER_VTABLE: u32 = 0x010d_6708;
const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
fn map_construct(e: &mut Engine, map: u32) {
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
    let allocator = router_allocator(e);
    e.call(MAP_RESERVE, &args![map, allocator, 0u32]);
}
const MAP_RESERVE: u32 = 0x00cb_1fe0;
// Typed from 00dbda20
pub fn hkp_packfile_writer_get_current_version(e: &mut Engine, buffer: u32, size: u32) -> u32 {
    e.call(
        SNPRINTF,
        &args![
            buffer,
            size,
            VERSION_FORMAT,
            7u32,
            1u32,
            0u32,
            VERSION_SUFFIX
        ],
    )
    .u32()
}

// Typed from 00dbda50
pub fn hkp_packfile_writer_set_contents(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    class: u32,
    last: u32,
) {
    let vtable = e.mem.u32(this.addr());
    let source = e.mem.u32(SOURCE_OBJECT_GLOBAL);
    let registry = e.vcall(source, 0x14, &args![]).u32();
    let target = e.mem.u32(vtable + 0xc);
    e.call(target, &args![this, object, class, registry, last]);
}

// Typed from 00dbda80
pub fn hkp_packfile_writer_add_import(e: &mut Engine, this: Ptr, object: u32, name: u32) {
    let base = this.addr();
    let index = e
        .call(
            MAP_GET_WITH_DEFAULT,
            &args![base + 0x14, object, 0xffff_ffffu32],
        )
        .i32();
    if index >= 0 {
        let writes = e.mem.u32(base + 8);
        let slot = writes
            .wrapping_add((index as u32).wrapping_mul(0x18))
            .wrapping_add(0x10);
        e.mem.set_u32(slot, 0xffff_fffe);
    }
    map_insert(e, base + 0x14, object, 0xffff_fffe);
    map_insert(e, base + 0x20, object, name);
}

// Typed from 00dbdae0
pub fn hkp_packfile_writer_add_export(e: &mut Engine, this: Ptr, object: u32, name: u32) {
    map_insert(e, this.addr() + 0x2c, object, name);
}

// Typed from 00dbe4d0
pub fn hkp_packfile_writer_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, PACKFILE_WRITER_VTABLE);
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u32(base + 0x10, NOT_OWNED);
    map_construct(e, base + 0x14);
    map_construct(e, base + 0x20);
    map_construct(e, base + 0x2c);
    e.call(STRING_MAP_CONSTRUCT, &args![base + 0x38, 0u32]);
    e.call(STRING_MAP_CONSTRUCT, &args![base + 0x48, 0u32]);
    map_construct(e, base + 0x58);
    e.mem.set_u32(base + 0x64, 0);
    e.mem.set_u32(base + 0x68, 0);
    e.mem.set_u32(base + 0x6c, NOT_OWNED);
    e.call(STRING_MAP_CONSTRUCT, &args![base + 0x70, 0u32]);
    e.mem.set_u32(base + 0x88, NOT_OWNED);
    e.mem.set_u32(base + 0x80, 0);
    e.mem.set_u32(base + 0x84, 0);
    e.mem.set_u32(base + 0x8c, 0xffff_ffff);
    e.mem.set_u32(base + 0x90, 0xffff_ffff);
    e.mem.set_u32(base + 0x94, 0);
    e.mem.set_u32(base + 0x98, 0);
    map_construct(e, base + 0x9c);
    e.call(STRING_MAP_CONSTRUCT, &args![base + 0xa8, 0u32]);
    typed_call!(FAMILY,0x00dc_9e70, crate::havok::sdk::support_98_the_object_is_cleared_and_its_map_reserves_nothing::the_object_is_cleared_and_its_map_reserves_nothing(e, base + 0xb8));
    for class_object in [CLASS_OBJECT_A, CLASS_OBJECT_B, CLASS_OBJECT_C] {
        map_insert(e, base + 0x14, class_object, 0xffff_ffff);
    }
    this
}
