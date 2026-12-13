use engine_core::prelude::*;

// Typed from 00dba610
pub fn initialises_the_static_once(e: &mut Engine) -> u32 {
    let guard: u32 = e.global(0x0126_9b80);
    if guard & 1 == 0 {
        e.set_global(0x0126_9b80, guard | 1);
        e.mem.set_u16(0x0126_9b7e, 1);
        e.mem.set_u32(0x0126_9b78, 0x010d_6260);
        e.call(0x00ec_658f, &args![0x00fd_e2a0u32]);
    }
    0x0126_9b78
}
