use engine_core::prelude::*;
const FSEEK: u32 = 0x00ec_b65a;
const FTELL: u32 = 0x00ec_b562;
// Typed from 00d2bd30
pub fn hk_stdio_stream_reader_seek(e: &mut Engine, this: Ptr, offset: u32, origin: u32) -> u32 {
    let file = e.mem.u32(this.addr() + 0xc);
    let result = e.call(FSEEK, &args![file, offset, origin]).u32();
    u32::from(result != 0)
}

// Typed from 00d2bd50
pub fn hk_stdio_stream_reader_tell(e: &mut Engine, this: Ptr) -> i32 {
    let file = e.mem.u32(this.addr() + 0xc);
    e.call(FTELL, &args![file]).i32()
}
