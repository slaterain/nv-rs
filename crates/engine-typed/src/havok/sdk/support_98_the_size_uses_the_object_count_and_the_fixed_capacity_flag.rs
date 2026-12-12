use engine_core::prelude::*;

// Typed from 00dd4b80
pub fn the_size_uses_the_object_count_and_the_fixed_capacity_flag(
    e: &mut Engine,
    this: u32,
    object: u32,
) -> i32 {
    let first = e.vcall(object, 0x10, &args![]).i32();
    let n = first.wrapping_add(e.mem.i32(this + 0xc));
    let m = if e.mem.u8(this + 0x1c) != 0 {
        0x1000
    } else {
        n
    };
    m.wrapping_mul(0xe0).wrapping_add(n.wrapping_mul(0x14))
}
