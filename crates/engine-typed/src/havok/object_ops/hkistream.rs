use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ISTREAM_VTABLE: u32 = 0x010d_7540;
const MEMORY_STREAM_READER_CONSTRUCTOR: u32 = 0x00e0_5b40;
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
const SKIP_WHITESPACE: u32 = 0x00dc_c1b0;
fn push_character(e: &mut Engine, array: u32, value: u8) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0xc);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 1u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let at = size.wrapping_add(e.mem.u32(array));
    e.mem.set_u8(at, value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
// Typed from 00dcc6a0
pub fn hk_istream_hk_istream(e: &mut Engine, this: Ptr, buffer: u32, length: u32) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), ISTREAM_VTABLE);
    let reader = make_reader(
        e,
        0x1c,
        MEMORY_STREAM_READER_CONSTRUCTOR,
        &[buffer, length, 2],
    );
    e.mem.set_u32(this.addr() + 8, reader);
    this
}

// Typed from 00dcc8e0
pub fn a_word_is_read_up_to_whitespace_and_terminated(e: &mut Engine, this: Ptr, out: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00d6_1cc0,
        crate::havok::object_ops::hkstringbuf::reserves_one_byte_only_for_a_zero_capacity(
            e,
            Ptr::new(out)
        )
    );
    let reader = e.mem.u32(this.addr() + 8);
    e.call(SKIP_WHITESPACE, &args![reader]);
    e.vcall(reader, 0x1c, &args![1u32]);
    let mut character = typed_call!(
        FAMILY,
        0x00cb_1550,
        crate::havok::sdk::hkstreamreader::answers_minus_one_when_nothing_was_read(
            e,
            Ptr::new(reader)
        )
    );
    while character != -1
        && character != 0x20
        && character != 9
        && character != 0xd
        && character != 0xa
    {
        push_character(e, out, character.to_le_bytes()[0]);
        e.vcall(reader, 0x1c, &args![1u32]);
        character = typed_call!(
            FAMILY,
            0x00cb_1550,
            crate::havok::sdk::hkstreamreader::answers_minus_one_when_nothing_was_read(
                e,
                Ptr::new(reader)
            )
        );
    }
    e.vcall(reader, 0x20, &args![]);
    push_character(e, out, 0);
    this
}
