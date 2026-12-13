use engine_core::prelude::*;

// Typed from 00ca9360
pub fn hk_ufloat8_operator_assign(e: &mut Engine, this: u32, value: u32) -> u32 {
    let bits = e.mem.i32(value);
    if bits < 0x3c23_d70a {
        e.mem.set_u8(this, 0);
        return this;
    }
    let (mut low, mut high) = if bits > 0x4358_cccd {
        (0x010c_7b48u32, 0x010c_7d48u32)
    } else {
        (0x010c_7948u32, 0x010c_7b48u32)
    };
    for _ in 0..6 {
        let middle = (high >> 1).wrapping_add(low >> 1);
        if bits > e.mem.i32(middle) {
            low = middle;
        } else {
            high = middle;
        }
    }
    let mut middle = (high >> 1).wrapping_add(low >> 1);
    if bits > e.mem.i32(middle) && middle < 0x010c_7d44 {
        middle = middle.wrapping_add(4);
    }
    e.mem.set_u8(
        this,
        (middle.wrapping_sub(0x010c_7948) as i32 >> 2).to_le_bytes()[0],
    );
    this
}
