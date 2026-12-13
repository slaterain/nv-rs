use super::layouts::HkStdioStreamWriter;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CRT_FWRITE: u32 = 0x00ec_b086;
const MODE_WRITE_BINARY: u32 = 0x0106_e798;
const STDIO_STREAM_WRITER_VTABLE: u32 = 0x010c_e6f4;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
// Typed from 00d2be80
pub fn hk_stdio_stream_writer_write(
    e: &mut Engine,
    this: Ptr<HkStdioStreamWriter>,
    buffer: Ptr,
    size: u32,
) -> i32 {
    let file = e.get(this, HkStdioStreamWriter::file);
    if file.is_null() {
        return 0;
    }
    let written = e.call(CRT_FWRITE, &args![buffer, 1u32, size, file]).i32();
    if written < 1 {
        typed_call!(FAMILY,0x00d2_be50, crate::havok::dispatch_ops::hkstdiostreamwriter::closes_only_an_owned_open_file_and_always_clears_it(e, this.cast()));
    }
    written
}

// Typed from 00d2bf70
pub fn file_constructor_opens_a_given_name_for_writing(
    e: &mut Engine,
    this: Ptr<HkStdioStreamWriter>,
    name: Ptr,
) -> Ptr {
    e.set(this, HkStdioStreamWriter::m_referenceCount, 1);
    e.mem.set_u32(this.addr(), STDIO_STREAM_WRITER_VTABLE);
    e.set(this, HkStdioStreamWriter::file, Ptr::NULL);
    e.set(this, HkStdioStreamWriter::closes_file, true);
    if !name.is_null() {
        typed_call!(
            FAMILY,
            0x00d2_be30,
            crate::havok::dispatch_ops::hkstdiostreamwriter::stores_the_file_fopen_returns(
                e,
                this.cast(),
                name,
                Ptr::new(MODE_WRITE_BINARY)
            )
        )
        .cast::<()>();
    }
    this.cast()
}

// Typed from 00d2bfb0
pub fn destructor_closes_the_file_and_leaves_the_base_vtable(
    e: &mut Engine,
    this: Ptr<HkStdioStreamWriter>,
) {
    e.mem.set_u32(this.addr(), STDIO_STREAM_WRITER_VTABLE);
    typed_call!(FAMILY,0x00d2_be50, crate::havok::dispatch_ops::hkstdiostreamwriter::closes_only_an_owned_open_file_and_always_clears_it(e, this.cast()));
    e.mem.set_u32(this.addr(), BASE_OBJECT_VTABLE);
}
