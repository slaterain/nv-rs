use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FORMAT_INT: u32 = 0x010a_5824;
fn format_and_write(e: &mut Engine, this: Ptr, format: u32, words: &[u32]) -> Ptr {
    e.with_stack(FORMAT_BUFFER_SIZE, |e, buffer| {
        let mut arguments = vec![buffer.addr(), FORMAT_BUFFER_SIZE, format];
        arguments.extend_from_slice(words);
        e.call(SNPRINTF, &arguments);
        let writer = e.mem.u32(this.addr() + 8);
        typed_call!(
            FAMILY,
            0x00cc_0080,
            crate::havok::dispatch_ops::hkostream::writes_the_text_or_the_null_marker(
                e,
                Ptr::new(writer),
                buffer
            )
        );
    });
    this
}
const FORMAT_BUFFER_SIZE: u32 = 0x2728;
const SNPRINTF: u32 = 0x00cb_0f60;
const OSTREAM_VTABLE: u32 = 0x010c_9314;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00cc0120
pub fn hk_ostream_shl(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    format_and_write(e, this, FORMAT_INT, &[value])
}

// Typed from 00cc01c0
pub fn writes_through_the_writer_and_returns_this(e: &mut Engine, this: Ptr, text: Ptr) -> Ptr {
    let writer = e.mem.u32(this.addr() + 8);
    typed_call!(
        FAMILY,
        0x00cc_0080,
        crate::havok::dispatch_ops::hkostream::writes_the_text_or_the_null_marker(
            e,
            Ptr::new(writer),
            text
        )
    );
    this
}

// Typed from 00cc0630
pub fn hk_ostream_constructor_ov2(e: &mut Engine, this: Ptr, array: Ptr) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), OSTREAM_VTABLE);
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![0x14u32]).u32();
    e.mem.set_u16(block + 4, 0x14);
    let writer = typed_call!(
        FAMILY,
        0x00cc_06f0,
        crate::havok::dispatch_ops::hkostream::hk_array_stream_writer_constructor(
            e,
            Ptr::new(block),
            array,
            1
        )
    )
    .cast::<()>();
    e.mem.set_u32(this.addr() + 8, writer.addr());
    this
}
