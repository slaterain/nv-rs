use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EASY_FREE: u32 = 0x00c8_56c0;
const STRING_DUPLICATE: u32 = 0x00cb_1410;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const NAME_CHUNKS: u32 = 0x010e_29d4;
const NAME_EXPORTS: u32 = 0x010e_a508;
const NAME_IMPORTS: u32 = 0x010e_a500;
const NAME_MEMORY: u32 = 0x010e_a510;
fn add_array(
    e: &mut Engine,
    collector: u32,
    this: u32,
    fields: (u32, u32, u32),
    element: u32,
    name: u32,
) {
    let (data_field, size_field, capacity_field) = fields;
    let capacity_word = e.mem.u32(this + capacity_field);
    if capacity_word & NOT_OWNED != 0 && e.mem.u8(collector + 0x10) == 0 {
        return;
    }
    let data = e.mem.u32(this + data_field);
    let bytes = (capacity_word & CAPACITY_MASK).wrapping_mul(element);
    let allocated = e.call(GET_ALLOCATED_SIZE, &args![data, bytes]).u32();
    let data = e.mem.u32(this + data_field);
    let used = e.mem.u32(this + size_field).wrapping_mul(element);
    e.vcall(collector, 0x14, &args![3u32, name, data, used, allocated]);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
const NOT_OWNED: u32 = 0x8000_0000;
fn copy_into_array(e: &mut Engine, array: u32, source_data_field: u32, this: u32, count: i32) {
    let allocator = router_allocator(e);
    let size = e.mem.i32(array + 4);
    let kept = if count <= size { count } else { size };
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < count {
        let doubled = capacity * 2;
        let grown = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                grown,
                8u32 as i32
            )
        );
    }
    let source = e.mem.u32(this + source_data_field);
    let mut destination = e.mem.u32(array);
    let mut from = source;
    for _ in 0..kept.max(0) {
        copy_pair(e, from, destination);
        from = from.wrapping_add(8);
        destination = destination.wrapping_add(8);
    }
    let offset = (kept as u32).wrapping_mul(8);
    let mut from = e.mem.u32(this + source_data_field).wrapping_add(offset);
    let mut destination = e.mem.u32(array).wrapping_add(offset);
    for _ in 0..(count - kept).max(0) {
        if destination != 0 {
            copy_pair(e, from, destination);
        }
        from = from.wrapping_add(8);
        destination = destination.wrapping_add(8);
    }
    e.mem.set_u32(array + 4, count as u32);
}
fn copy_pair(e: &mut Engine, from: u32, to: u32) {
    let first = e.mem.u32(from);
    e.mem.set_u32(to, first);
    let second = e.mem.u32(from + 4);
    e.mem.set_u32(to + 4, second);
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
const PACKFILE_DATA_VTABLE: u32 = 0x010e_a51c;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SOURCE_OBJECT_GLOBAL: u32 = 0x0126_8b08;
const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
// Typed from 00e05110
pub fn hkp_packfile_data_set_name(e: &mut Engine, this: Ptr, name: u32) {
    let old = e.mem.u32(this.addr() + 0xc);
    let allocator = router_allocator(e);
    e.call(EASY_FREE, &args![allocator, old]);
    let copy = e.call(STRING_DUPLICATE, &args![name]).u32();
    e.mem.set_u32(this.addr() + 0xc, copy);
}

// Typed from 00e05140
pub fn hkp_packfile_data_get_contents_type_name(e: &mut Engine, this: Ptr) -> u32 {
    let contents = e.mem.u32(this.addr() + 8);
    if contents == 0 {
        return 0;
    }
    e.call(
        MAP_GET_WITH_DEFAULT,
        &args![this.addr() + 0x10, contents, 0u32],
    )
    .u32()
}

// Typed from 00e05250
pub fn hkp_packfile_data_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused_2: u32,
) {
    let base = this.addr();
    add_array(e, collector, base, (0x34, 0x38, 0x3c), 4, NAME_MEMORY);
    add_array(e, collector, base, (0x40, 0x44, 0x48), 12, NAME_CHUNKS);
    add_array(e, collector, base, (0x4c, 0x50, 0x54), 8, NAME_EXPORTS);
    add_array(e, collector, base, (0x58, 0x5c, 0x60), 8, NAME_IMPORTS);
}

// Typed from 00e05410
pub fn hkp_packfile_data_get_imports_exports(
    e: &mut Engine,
    this: Ptr,
    imports: Ptr,
    exports: Ptr,
) {
    let base = this.addr();
    let count = e.mem.i32(base + 0x5c);
    copy_into_array(e, imports.addr(), 0x58, base, count);
    let count = e.mem.i32(base + 0x50);
    copy_into_array(e, exports.addr(), 0x4c, base, count);
}

// Typed from 00e05700
pub fn hkp_packfile_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base, PACKFILE_DATA_VTABLE);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u32(base + 0x14, 0);
    e.mem.set_u32(base + 0x18, 0xffff_ffff);
    let allocator = router_allocator(e);
    e.call(MAP_RESERVE, &args![base + 0x10, allocator, 0u32]);
    e.call(STRING_MAP_CONSTRUCT, &args![base + 0x1c, 0u32]);
    e.mem.set_u32(base + 0x2c, 0);
    e.mem.set_u32(base + 0x30, 1);
    for (data, size, capacity) in [
        (0x34, 0x38, 0x3c),
        (0x40, 0x44, 0x48),
        (0x4c, 0x50, 0x54),
        (0x58, 0x5c, 0x60),
    ] {
        e.mem.set_u32(base + data, 0);
        e.mem.set_u32(base + size, 0);
        e.mem.set_u32(base + capacity, NOT_OWNED);
    }
    let source = e.mem.u32(SOURCE_OBJECT_GLOBAL);
    let object = e.vcall(source, 0x10, &args![]).u32();
    if object != 0 {
        e.call(ADD_REFERENCE, &args![object]);
    }
    let previous = e.mem.u32(base + 0x2c);
    if previous != 0 {
        e.call(REMOVE_REFERENCE, &args![previous]);
    }
    e.mem.set_u32(base + 0x2c, object);
    this
}
