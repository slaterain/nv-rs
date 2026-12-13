use engine_core::prelude::*;

// Typed from 00d9e860
pub fn the_constructor_makes_three_empty_arrays(e: &mut Engine, this: Ptr) -> Ptr {
    let this = this.addr();
    e.mem.set_u16(this + 6, 1);
    e.mem.set_u32(this + 8, 0x010c_cf7c);
    e.mem.set_u32(this, 0x010d_40e0);
    e.mem.set_u32(this + 8, 0x010d_40d0);
    e.mem.set_u32(this + 0xc, 0);
    e.mem.set_u8(this + 0x10, 0);
    for array in [0x14u32, 0x20, 0x2c] {
        e.mem.set_u32(this + array, 0);
        e.mem.set_u32(this + array + 4, 0);
        e.mem.set_u32(this + array + 8, 0x8000_0000);
    }
    Ptr::new(this)
}
