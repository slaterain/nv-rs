use engine_core::prelude::*;

// Typed from 00d33210
pub fn cleanup(e: &mut Engine, this: Ptr) -> u32 {
    let inner = e.mem.u32(this.addr() + 0xc);
    e.vcall(inner, 0x24, &args![]).u32()
}

// Typed from 00d33230
pub fn remove_contact_point(e: &mut Engine, this: Ptr, point_id: u32, owner: u32) -> u32 {
    let inner = e.mem.u32(this.addr() + 0xc);
    e.vcall(inner, 0x14, &args![point_id, owner]).u32()
}

// Typed from 00d33250
pub fn remove_toi(e: &mut Engine, this: Ptr, word_1: u32, word_2: u32) -> u32 {
    let inner = e.mem.u32(this.addr() + 0xc);
    e.vcall(inner, 0x20, &args![word_1, word_2]).u32()
}
