use engine_core::prelude::*;

// Typed from 00d263f0
pub fn asks_the_inner_object_for_a_length(e: &mut Engine, this: Ptr, key: u32, size: u32) -> i32 {
    let base = this.addr();
    let inner = e.mem.u32(base + 0x18);
    let limit = size.wrapping_sub(0x40) as i32;
    let length = e.vcall(inner, 0x18, &args![key, limit]).i32();
    if length < 0 || length > limit {
        return -1;
    }
    if e.mem.u32(base + 0x18) == base + 0x40 {
        e.mem.set_u32(base + 0x1c, 0);
        length.wrapping_add(0x40)
    } else {
        e.mem.set_i32(base + 0x1c, length);
        0x40
    }
}
