use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARCHIVE_CONSTRUCT: u32 = 0x00d6_0830;
const OSTREAM_VTABLE: u32 = 0x010d_7db8;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const WRITE_ARRAY_FLOAT32: u32 = 0x00d6_0b00;
// Typed from 00dda6e0
pub fn hk_display_serialize_o_stream_constructor(e: &mut Engine, this: Ptr, stream: u32) -> Ptr {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let writer = e.vcall(allocator, 4, &args![0x1cu32]).u32();
    e.mem.set_u16(writer + 4, 0x1c);
    let writer = typed_call!(FAMILY,0x00d2_7460, crate::havok::sdk::hkbufferedstreamwriter::hk_buffered_stream_writer_hk_buffered_stream_writer(e, Ptr::new(writer), stream, 0x2000u32)).addr();
    e.call(ARCHIVE_CONSTRUCT, &args![this, writer, 0u32]);
    let held = e.mem.u32(this.addr() + 8);
    e.mem.set_u32(this.addr(), OSTREAM_VTABLE);
    e.call(REMOVE_REFERENCE, &args![held]);
    this
}

// Typed from 00dda730
pub fn the_vector_writer_writes_three_floats(e: &mut Engine, this: Ptr, vector: u32) -> u32 {
    e.call(WRITE_ARRAY_FLOAT32, &args![this, vector, 3u32])
        .u32()
}
