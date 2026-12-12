use engine_core::prelude::*;

// Typed from 00d107d0
pub fn sets_count_vtables_and_link(e: &mut Engine, this: Ptr, link: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base + 8, 0x010c_63bc);
    e.mem.set_u32(base, 0x010c_d598);
    e.mem.set_u32(base + 8, 0x010c_d588);
    e.mem.set_u32(base + 0xc, link);
    this
}
