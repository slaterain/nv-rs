use engine_core::prelude::*;
const STIFF_SPRING_VTABLE: u32 = 0x010d_0aac;
// Typed from 00d4f0f0
pub fn hkp_stiff_spring_constraint_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let object = this.addr();
    e.mem.set_u16(object + 6, 1);
    e.mem.set_u32(object + 8, 0);
    e.mem.set_u32(object, STIFF_SPRING_VTABLE);
    e.mem.set_u16(object + 0x10, 3);
    e.mem.set_u16(object + 0x40, 6);
    e.mem.set_f32(object + 0x44, 0.0);
    for lane in 0..8 {
        e.mem.set_u32(object + 0x20 + 4 * lane, 0);
    }
    this
}
