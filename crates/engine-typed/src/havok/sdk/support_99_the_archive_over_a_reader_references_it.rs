use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const IARCHIVE_VTABLE: u32 = 0x010d_7c80;
const READER_FACTORY: u32 = 0x0126_8364;
const MEMORY_STREAM_READER: u32 = 0x00e0_5b40;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
// Typed from 00dd9130
pub fn the_archive_over_a_reader_references_it(
    e: &mut Engine,
    this: u32,
    reader: u32,
    flag: u32,
) -> u32 {
    e.mem.set_u16(this + 6, 1);
    e.mem.set_u32(this, IARCHIVE_VTABLE);
    e.mem.set_u32(this + 8, reader);
    e.mem.set_u8(this + 0xc, flag.to_le_bytes()[0]);
    e.call(ADD_REFERENCE, &args![reader]);
    this
}

// Typed from 00dd9160
pub fn the_archive_by_name_asks_the_global_for_a_reader(
    e: &mut Engine,
    this: u32,
    name: u32,
    flag: u32,
) -> u32 {
    e.mem.set_u16(this + 6, 1);
    e.mem.set_u32(this, IARCHIVE_VTABLE);
    e.mem.set_u8(this + 0xc, flag.to_le_bytes()[0]);
    let factory: u32 = e.global(READER_FACTORY);
    let reader = e.vcall(factory, 0xc, &args![name]).u32();
    e.mem.set_u32(this + 8, reader);
    this
}

// Typed from 00dd91a0
pub fn the_archive_over_memory_builds_a_memory_stream_reader(
    e: &mut Engine,
    this: u32,
    buffer: u32,
    size: u32,
    flag: u32,
) -> u32 {
    e.mem.set_u16(this + 6, 1);
    e.mem.set_u32(this, IARCHIVE_VTABLE);
    e.mem.set_u8(this + 0xc, flag.to_le_bytes()[0]);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x1cu32]).u32();
    e.mem.set_u16(block + 4, 0x1c);
    let reader = e
        .call(MEMORY_STREAM_READER, &args![block, buffer, size, 2u32])
        .u32();
    e.mem.set_u32(this + 8, reader);
    this
}

// Typed from 00dd9240
pub fn the_text_of_an_entry_is_read_inside_the_critical_section_without_its_flag(
    e: &mut Engine,
    this: u32,
    index: u32,
) -> u32 {
    let section = e.mem.u32(this + 0x18);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let table = e.mem.u32(this + 0xc);
    let word = e.mem.u32(table.wrapping_add(index.wrapping_mul(0xc)));
    let section = e.mem.u32(this + 0x18);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    word & 0xffff_fffe
}
