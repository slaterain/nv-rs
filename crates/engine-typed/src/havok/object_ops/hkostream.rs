use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const WRITER_NAME: u32 = 0x010c_9330;
const FILE_SYSTEM_GLOBAL: u32 = 0x0126_8364;
const OSTREAM_VTABLE: u32 = 0x010c_9314;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const TRACK_WRITER_VTABLE: u32 = 0x010c_933c;
const NULL_TEXT: u32 = 0x010c_9308;
const ARRAY_DESTRUCTOR: u32 = 0x00d4_6be0;
const BASE_VTABLE: u32 = 0x0102_e388;
// Typed from 00cc0470
pub fn forwards_to_the_writer(e: &mut Engine, this: Ptr, buffer: Ptr, length: u32) -> u32 {
    let writer = e.mem.u32(this.addr() + 8);
    e.vcall(writer, 0x10, &args![buffer, length]).u32()
}

// Typed from 00cc04a0
pub fn hk_ostream_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    let writer = e.mem.u32(this.addr() + 8);
    e.vcall(collector.addr(), 0xc, &args![WRITER_NAME, writer, 0u32]);
}

// Typed from 00cc04d0
pub fn opens_its_writer_through_the_file_system(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), OSTREAM_VTABLE);
    let file_system = e.mem.u32(FILE_SYSTEM_GLOBAL);
    let writer = e.vcall(file_system, 0x10, &args![name]).u32();
    e.mem.set_u32(this.addr() + 8, writer);
    this
}

// Typed from 00cc0500
pub fn hk_ostream_constructor(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), OSTREAM_VTABLE);
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![0x1cu32]).u32();
    e.mem.set_u16(block + 4, 0x1c);
    let writer = typed_call!(FAMILY,0x00d2_74c0, crate::havok::sdk::hkbufferedstreamwriter::hk_buffered_stream_writer_hk_buffered_stream_writer_ov2(e, Ptr::new(block), a, b, c.to_le_bytes()[0])).addr();
    e.mem.set_u32(this.addr() + 8, writer);
    this
}

// Typed from 00cc0550
pub fn builds_a_track_writer(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), OSTREAM_VTABLE);
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![0x10u32]).u32();
    e.mem.set_u16(block + 4, 0x10);
    e.mem.set_u16(block + 6, 1);
    e.mem.set_u32(block, TRACK_WRITER_VTABLE);
    e.mem.set_u32(block + 8, value);
    e.mem.set_u32(block + 0xc, 1);
    e.mem.set_u32(this.addr() + 8, block);
    this
}

// Typed from 00cc05a0
pub fn hk_ostream_shl_ov6(e: &mut Engine, this: Ptr, string: Ptr) -> Ptr {
    let text = e.mem.u32(string.addr()) & 0xffff_fffe;
    let writer = e.mem.u32(this.addr() + 8);
    if text != 0 {
        let length = typed_call!(
            FAMILY,
            0x00cb_0a80,
            crate::havok::object_ops::hkstringptr::hk_string_ptr_get_length(e, string.cast())
        ) as u32;
        let writer = e.mem.u32(this.addr() + 8);
        e.vcall(writer, 0x10, &args![text, length]);
    } else {
        e.vcall(writer, 0x10, &args![NULL_TEXT, 6u32]);
    }
    this
}

// Typed from 00cc05f0
pub fn shl_of_a_sized_string_writes_size_minus_one_or_null(
    e: &mut Engine,
    this: Ptr,
    string: Ptr,
) -> Ptr {
    let data = e.mem.u32(string.addr());
    let writer = e.mem.u32(this.addr() + 8);
    if data != 0 {
        let size = e.mem.u32(string.addr() + 4);
        e.vcall(writer, 0x10, &args![data, size.wrapping_sub(1)]);
    } else {
        e.vcall(writer, 0x10, &args![NULL_TEXT, 6u32]);
    }
    this
}

// Typed from 00cc0690
pub fn hk_memory_track_stream_writer_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.mem.set_u32(this.addr(), TRACK_WRITER_VTABLE);
    if e.mem.u32(this.addr() + 0xc) == 0 {
        let record = e.mem.u32(this.addr() + 8);
        if record != 0 {
            e.call(ARRAY_DESTRUCTOR, &args![record]);
            let heap = allocator(e);
            e.vcall(heap, 8, &args![record, 0x14u32]);
        }
    }
    e.mem.set_u32(this.addr(), BASE_VTABLE);
    if flags & 1 != 0 {
        let heap = allocator(e);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(heap, 8, &args![this, size]);
    }
    this
}
