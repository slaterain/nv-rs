use engine_core::prelude::*;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const MOTOR: u32 = 0xac;
const PRISMATIC_VTABLE: u32 = 0x010d_0b3c;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00d4f8d0
pub fn destructor(e: &mut Engine, this: Ptr) {
    let data = this.addr();
    let motor = e.mem.u32(data + MOTOR);
    e.mem.set_u32(data, PRISMATIC_VTABLE);
    if motor != 0 {
        e.call(REMOVE_REFERENCE, &args![motor]);
    }
    e.mem.set_u32(data, BASE_OBJECT_VTABLE);
}

// Typed from 00d4ff60
pub fn atoms_initialiser_sets_the_type_words_and_flags(e: &mut Engine, this: Ptr) -> Ptr {
    let atoms = this.addr();
    e.mem.set_u16(atoms, 2);
    e.mem.set_u16(atoms + 0x90, 0xb);
    e.mem.set_u8(atoms + 0x92, 1);
    e.mem.set_u16(atoms + 0x94, 0);
    e.mem.set_u16(atoms + 0x96, 0);
    e.mem.set_u8(atoms + 0xa2, 1);
    e.mem.set_u16(atoms + 0xa0, 0xa);
    e.mem.set_u16(atoms + 0xa8, 0xd);
    e.mem.set_u16(atoms + 0xac, 7);
    e.mem.set_u16(atoms + 0xb0, 7);
    e.mem.set_u16(atoms + 0xb4, 9);
    this
}
