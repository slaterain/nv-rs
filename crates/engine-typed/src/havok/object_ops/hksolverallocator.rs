use engine_core::prelude::*;
const CRITICAL_SECTION_CONSTRUCTOR: u32 = 0x00cf_6da0;
const VTABLE: u32 = 0x010d_1110;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
// Typed from 00d5e900
pub fn hk_solver_allocator_hk_solver_allocator(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    for offset in [0x04, 0x08, 0x0c, 0x10, 0x14] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + 0x18, base + 0x24);
    e.mem.set_u32(base + 0x1c, 0);
    e.mem.set_u32(base + 0x20, 0x8000_0020);
    e.call(CRITICAL_SECTION_CONSTRUCTOR, &args![base + 0x124, 0u32]);
    this
}

// Typed from 00d5e960
pub fn hk_solver_allocator_set_buffer(e: &mut Engine, this: Ptr, buffer: u32, size: u32) {
    let base = this.addr();
    e.call(ENTER_CRITICAL_SECTION, &args![base + 0x124]);
    e.mem.set_u32(base + 0x18, base + 0x24);
    e.mem.set_u32(base + 0x20, 0x8000_0020);
    e.mem.set_u32(base + 4, buffer);
    e.mem.set_u32(base + 0xc, buffer);
    e.mem.set_u32(base + 8, buffer.wrapping_add(size));
    e.mem.set_u32(base + 0x10, 0);
    e.call(LEAVE_CRITICAL_SECTION, &args![base + 0x124]);
}
