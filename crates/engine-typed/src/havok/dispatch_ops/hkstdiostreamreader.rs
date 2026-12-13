use engine_core::prelude::*;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const FCLOSE: u32 = 0x00ec_9907;
const STDIO_READER_VTABLE: u32 = 0x010c_e6c0;
// Typed from 00d2bda0
pub fn the_destructor_body_closes_an_open_file(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let file = e.mem.u32(base + 0xc);
    e.mem.set_u32(base, STDIO_READER_VTABLE);
    if file != 0 {
        e.call(FCLOSE, &args![file]);
    }
    e.mem.set_u32(base, BASE_OBJECT_VTABLE);
}
