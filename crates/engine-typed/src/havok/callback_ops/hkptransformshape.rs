use super::layouts::HkpTransformShape;
use engine_core::prelude::*;

// Typed from 00cf5900
pub fn calc_size_for_spu(
    e: &mut Engine,
    this: Ptr<HkpTransformShape>,
    param: u32,
    limit: i32,
) -> i32 {
    let child = e.get(this, HkpTransformShape::m_childShape);
    let room = limit.wrapping_sub(0x70);
    let size = e.vcall(child.addr(), 0x18, &args![param, room]).i32();
    if !(0..=room).contains(&size) {
        return -1;
    }
    if e.mem.u32(this.addr() + 0x14) == this.addr().wrapping_add(0x70) {
        e.mem.set_u32(this.addr() + 0x18, 0);
        return size.wrapping_add(0x70);
    }
    e.mem.set_i32(this.addr() + 0x18, size);
    0x70
}
