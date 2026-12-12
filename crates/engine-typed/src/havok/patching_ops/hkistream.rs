use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ISTREAM_VTABLE: u32 = 0x010d_7540;
const STREAM_READER_CONSTRUCTOR: u32 = 0x00d4_66e0;
fn make_reader(e: &mut Engine, size: u32, constructor: u32, words: &[u32]) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    let mut arguments = vec![block];
    arguments.extend_from_slice(words);
    e.call(constructor, &arguments).u32()
}
// Typed from 00dcc6f0
pub fn the_constructors_build_their_readers(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), ISTREAM_VTABLE);
    let reader = make_reader(e, 0x14, STREAM_READER_CONSTRUCTOR, &[source, 2]);
    e.mem.set_u32(this.addr() + 8, reader);
    this
}
