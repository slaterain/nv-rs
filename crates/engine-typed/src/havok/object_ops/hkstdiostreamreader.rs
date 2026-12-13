use engine_core::prelude::*;
const FREAD: u32 = 0x00ec_b3a8;
const FOPEN: u32 = 0x00ec_9a47;
const MODE_READ_BINARY: u32 = 0x0106_e79c;
const STDIO_READER_VTABLE: u32 = 0x010c_e6c0;
// Typed from 00d2bcd0
pub fn hk_stdio_stream_reader_read(e: &mut Engine, this: Ptr, buffer: u32, count: u32) -> i32 {
    let file = e.mem.u32(this.addr() + 0xc);
    let read = e.call(FREAD, &args![buffer, 1u32, count, file]).i32();
    if read < 1 {
        e.mem.set_u8(this.addr() + 0x10, 0);
    }
    read
}

// Typed from 00d2bd60
pub fn the_constructor_opens_the_file_and_records_whether_it_worked(
    e: &mut Engine,
    this: Ptr,
    name: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base + 8, 0xffff_ffff);
    e.mem.set_u32(base, STDIO_READER_VTABLE);
    e.mem.set_u8(base + 0x10, 1);
    let file = e.call(FOPEN, &args![name, MODE_READ_BINARY]).u32();
    e.mem.set_u32(base + 0xc, file);
    e.mem.set_u8(base + 0x10, u8::from(file != 0));
    this
}
