use engine_core::prelude::*;
const COPY_VECTOR: u32 = 0x004b_4db0;
const UNARY_COPY_CINFO: u32 = 0x00c8_67d0;
fn havok_action(e: &Engine, this: Ptr) -> u32 {
    if this.addr() != 0 {
        e.mem.u32(this.addr() + 8)
    } else {
        0
    }
}
// Typed from 00c86d20
pub fn bhk_mouse_spring_action_copy_cinfo(e: &mut Engine, this: Ptr, info: u32) {
    e.call(UNARY_COPY_CINFO, &args![this, info]);
    let havok = havok_action(e, this);
    for (from, to) in [(0x40, 0x30), (0x44, 0x34), (0x4c, 0x3c)] {
        let bits = if havok != 0 {
            x87_quiet_bits(e.mem.u32(havok + from))
        } else {
            0
        };
        e.mem.set_u32(info + to, bits);
    }
    if havok != 0 {
        e.call(COPY_VECTOR, &args![info + 0x10, havok + 0x20]);
        e.call(COPY_VECTOR, &args![info + 0x20, havok + 0x30]);
        let bits = x87_quiet_bits(e.mem.u32(havok + 0x48));
        e.mem.set_u32(info + 0x38, bits);
    } else {
        for offset in [0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x38] {
            e.mem.set_u32(info + offset, 0);
        }
    }
}
