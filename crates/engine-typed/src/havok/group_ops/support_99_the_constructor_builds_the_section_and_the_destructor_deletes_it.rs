use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DISPLAY_HANDLER_VTABLE: u32 = 0x010d_7cfc;
const HANDLER_INTERFACE_VTABLE: u32 = 0x010d_7d54;
const HANDLER_VTABLE: u32 = 0x010d_7da8;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const ELEMENT_SIZE: u32 = 0x00dd_a850;
const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const DISPLAY_OSTREAM_VTABLE: u32 = 0x010d_7db8;
// Typed from 00dd9cc0
pub fn the_constructor_builds_the_section_and_the_destructor_deletes_it(
    e: &mut Engine,
    this: u32,
    archive: u32,
) -> u32 {
    e.mem.set_u16(this + 6, 1);
    e.mem.set_u32(this + 8, DISPLAY_HANDLER_VTABLE);
    e.mem.set_u32(this, HANDLER_VTABLE);
    e.mem.set_u32(this + 8, HANDLER_INTERFACE_VTABLE);
    e.mem.set_u32(this + 0xc, archive);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x18u32]).u32();
    if block != 0 {
        let section = typed_call!(FAMILY,0x00cf_6da0, crate::havok::dispatch_ops::hkwin32criticalsection::hk_critical_section_hk_critical_section(e, Ptr::new(block), 1000u32)).addr();
        e.mem.set_u32(this + 0x10, section);
        return this;
    }
    e.mem.set_u32(this + 0x10, 0);
    this
}

// Typed from 00dd9d20
pub fn the_constructor_builds_the_section_and_the_destructor_deletes_it_ov2(
    e: &mut Engine,
    this: u32,
) {
    let section = e.mem.u32(this + 0x10);
    e.mem.set_u32(this, HANDLER_VTABLE);
    e.mem.set_u32(this + 8, HANDLER_INTERFACE_VTABLE);
    if section != 0 {
        e.call(DELETE_CRITICAL_SECTION, &args![section]);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![section, 0x18u32]);
    }
    e.mem.set_u32(this, BASE_OBJECT_VTABLE);
    e.mem.set_u32(this + 8, DISPLAY_HANDLER_VTABLE);
}

// Typed from 00dd9d70
pub fn the_geometry_array_size_is_four_plus_the_element_sizes_and_empty_arrays_count_four(
    e: &mut Engine,
    array: u32,
) -> i32 {
    let mut total = 4i32;
    let mut index = 0i32;
    if e.mem.i32(array + 4) > 0 {
        loop {
            let data = e.mem.u32(array);
            let element = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let size = e.call(ELEMENT_SIZE, &args![element]).i32();
            index += 1;
            total = total.wrapping_add(size);
            if index >= e.mem.i32(array + 4) {
                break;
            }
        }
    }
    total
}

// Typed from 00dd9da0
pub fn the_geometry_array_is_written_inside_its_own_section_visit(
    e: &mut Engine,
    this: u32,
    array: u32,
) {
    let section = e.mem.u32(this + 0x10);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let count = e.mem.u32(array + 4);
    let archive = e.mem.u32(this + 0xc);
    e.call(ARCHIVE_WRITE_32, &args![archive, count]);
    let mut index = 0i32;
    if e.mem.i32(array + 4) > 0 {
        loop {
            let data = e.mem.u32(array);
            let element = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let archive = e.mem.u32(this + 0xc);
            typed_call!(FAMILY,0x00dd_a8c0, crate::havok::group_ops::support_99_the_two_lists_are_written_as_vectors_then_as_three_words::the_first_types_write_their_transform_and_vectors(e, archive, element));
            index += 1;
            if index >= e.mem.i32(array + 4) {
                break;
            }
        }
    }
    let section = e.mem.u32(this + 0x10);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}

// Typed from 00dda690
pub fn the_stream_constructor_runs_the_archive_constructor_with_a_cleared_flag_byte(
    e: &mut Engine,
    this: u32,
    writer: u32,
) -> u32 {
    typed_call!(FAMILY,0x00d6_0b40, crate::havok::object_ops::support_94_makes_the_block_and_stores_the_answer::makes_the_block_and_stores_the_answer(e, Ptr::new(this), writer, 0u8); words this, writer, this & 0xffff_ff00);
    e.mem.set_u32(this, DISPLAY_OSTREAM_VTABLE);
    this
}

// Typed from 00dda6b0
pub fn three_words_are_written_one_by_one(e: &mut Engine, this: u32, source: u32) {
    for word in 0..3 {
        let value = e.mem.u32(source + 4 * word);
        e.call(ARCHIVE_WRITE_32, &args![this, value]);
    }
}
