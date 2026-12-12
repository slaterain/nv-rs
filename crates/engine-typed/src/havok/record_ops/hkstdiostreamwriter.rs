use super::layouts::HkStdioStreamWriter;
use engine_core::prelude::*;
const CRT_FFLUSH: u32 = 0x00ec_da70;
const CRT_FTELL: u32 = 0x00ec_b562;
// Typed from 00d2bec0
pub fn hk_stdio_stream_writer_flush(e: &mut Engine, this: Ptr<HkStdioStreamWriter>) -> i32 {
    let file = e.get(this, HkStdioStreamWriter::file);
    if file.is_null() {
        return 0;
    }
    e.call(CRT_FFLUSH, &args![file]).i32()
}

// Typed from 00d2bed0
pub fn hk_stdio_stream_writer_is_ok(
    e: &mut Engine,
    this: Ptr<HkStdioStreamWriter>,
    out: Ptr,
) -> Ptr {
    let open = !e.get(this, HkStdioStreamWriter::file).is_null();
    e.mem.set_u8(out.addr(), u8::from(open));
    out
}

// Typed from 00d2bf20
pub fn hk_stdio_stream_writer_tell(e: &mut Engine, this: Ptr<HkStdioStreamWriter>) -> i32 {
    let file = e.get(this, HkStdioStreamWriter::file);
    e.call(CRT_FTELL, &args![file]).i32()
}
