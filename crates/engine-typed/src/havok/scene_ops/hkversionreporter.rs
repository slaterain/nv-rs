use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARCHIVE_SIZE: u32 = 0x10;
const ARRAY_ARCHIVE_CONSTRUCTOR: u32 = 0x00dd_a690;
const ARRAY_SIZE: u32 = 0xc;
const COMPILER_NUMBER: u32 = 0x5dc;
const COMPILER_STRING: u32 = 0x010d_15ac;
const EMPTY_ARRAY_CAPACITY: u32 = 0x8000_0000;
const FORMAT_STRING: u32 = 0x010d_15a4;
const PLATFORM_STRING: u32 = 0x010d_15b4;
const REPORT_MARKER: u32 = 0x90;
const STRING_BUF_CONSTRUCTOR: u32 = 0x00cb_bd80;
const STRING_BUF_PRINTF: u32 = 0x00d6_1d00;
const STRING_BUF_SIZE: u32 = 0x8c;
const VERSION_WORD_FIRST: u32 = 0x011b_5dc0;
const VERSION_WORD_SECOND: u32 = 0x011b_5dbc;
const WRITE16_UNSIGNED: u32 = 0x00d6_0920;
const WRITE32: u32 = 0x00d6_0940;
fn cut_length(length: i32) -> u32 {
    if length > MAX_STRING_LENGTH {
        MAX_STRING_LENGTH as u32
    } else {
        length as u32
    }
}
fn release_array(e: &mut Engine, allocator: u32, array: u32) {
    let capacity_word = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity_word as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(allocator, 0x10, &args![data, capacity_word & CAPACITY_MASK]);
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const MAX_STRING_LENGTH: i32 = 0xffff;
// Typed from 00d61290
pub fn hk_version_reporter_send_version_information(e: &mut Engine, writer: Ptr) -> u32 {
    e.with_stack(ARRAY_SIZE, |e, array| {
        let array_address = array.addr();
        e.mem.set_u32(array_address, 0);
        e.mem.set_u32(array_address + 4, 0);
        e.mem.set_u32(array_address + 8, EMPTY_ARRAY_CAPACITY);
        e.with_stack(ARCHIVE_SIZE, |e, report| {
            e.call(ARRAY_ARCHIVE_CONSTRUCTOR, &args![report, array]);
            typed_call!(FAMILY,0x00d6_05d0, crate::havok::callback_ops::hkoarchive::writes_the_low_byte(e, report, REPORT_MARKER.to_le_bytes()[0]));
            let first: u32 = e.global(VERSION_WORD_FIRST);
            e.call(WRITE32, &args![report, first]);
            let second: u32 = e.global(VERSION_WORD_SECOND);
            e.call(WRITE32, &args![report, second]);
            let length = typed_call!(FAMILY,0x00cb_10d0, crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(PLATFORM_STRING)));
            let length = cut_length(length);
            e.call(WRITE16_UNSIGNED, &args![report, length]);
            typed_call!(FAMILY,0x00d6_07b0, crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_raw(e, report, Ptr::new(PLATFORM_STRING), length));
            e.with_stack(STRING_BUF_SIZE, |e, text| {
                e.call(STRING_BUF_CONSTRUCTOR, &args![text]);
                e.call(
                    STRING_BUF_PRINTF,
                    &args![text, FORMAT_STRING, COMPILER_STRING, COMPILER_NUMBER],
                );
                let size = e.mem.i32(text.addr() + 4);
                let length = cut_length(size.wrapping_sub(1));
                e.call(WRITE16_UNSIGNED, &args![report, length]);
                let data = e.mem.u32(text.addr());
                typed_call!(FAMILY,0x00d6_07b0, crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_raw(e, report, Ptr::new(data), length));
                e.with_stack(ARCHIVE_SIZE, |e, stream| {
                    typed_call!(FAMILY,0x00dd_a6e0, crate::havok::object_ops::hkdisplayserializeostream::hk_display_serialize_o_stream_constructor(e, stream, writer.addr()));
                    let size = e.mem.u32(array_address + 4);
                    e.call(WRITE32, &args![stream, size]);
                    let data = e.mem.u32(array_address);
                    typed_call!(FAMILY,0x00d6_07b0, crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_raw(e, stream, Ptr::new(data), size));
                    typed_call!(FAMILY,0x00d6_0590, crate::havok::dispatch_ops::hkoarchive::hk_oarchive_destructor(e, stream));
                });
                let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                let temporary = e.mem.u32(router + 0xc);
                release_array(e, temporary, text.addr());
                e.mem.set_u32(text.addr(), 0);
                e.mem.set_u32(text.addr() + 8, EMPTY_ARRAY_CAPACITY);
            });
            typed_call!(FAMILY,0x00d6_0590, crate::havok::dispatch_ops::hkoarchive::hk_oarchive_destructor(e, report));
        });
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let heap = e.mem.u32(router + 0x10);
        release_array(e, heap, array_address);
    });
    0
}
