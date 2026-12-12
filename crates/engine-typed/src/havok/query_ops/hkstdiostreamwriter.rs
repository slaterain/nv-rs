use super::layouts::HkStdioStreamWriter;
use engine_core::prelude::*;
const CRT_FSEEK: u32 = 0x00ec_b65a;
const CRT_IOB_FUNC: u32 = 0x00ec_df44;
const STDIO_STREAM_WRITER_VTABLE: u32 = 0x010c_e6f4;
// Typed from 00d2bf00
pub fn hk_stdio_stream_writer_seek(
    e: &mut Engine,
    this: Ptr<HkStdioStreamWriter>,
    offset: i32,
    origin: i32,
) -> u32 {
    let file = e.get(this, HkStdioStreamWriter::file);
    let result = e.call(CRT_FSEEK, &args![file, offset, origin]).u32();
    u32::from(result != 0)
}

// Typed from 00d2bf30
pub fn standard_stream_constructor_picks_the_table_entry_by_which(
    e: &mut Engine,
    this: Ptr<HkStdioStreamWriter>,
    which: i32,
) -> Ptr {
    e.set(this, HkStdioStreamWriter::m_referenceCount, 1);
    e.mem.set_u32(this.addr(), STDIO_STREAM_WRITER_VTABLE);
    e.set(this, HkStdioStreamWriter::closes_file, false);
    let table = e.call(CRT_IOB_FUNC, &args![]).u32();
    let file = if which == 2 {
        table.wrapping_add(0x40)
    } else {
        table.wrapping_add(0x20)
    };
    e.set(this, HkStdioStreamWriter::file, Ptr::new(file));
    this.cast()
}
