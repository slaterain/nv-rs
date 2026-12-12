use engine_core::prelude::*;

// Typed from 00d22120
pub fn hkp_modifier_constraint_atom_add_all_modifier_data_to_constraint_info(
    e: &mut Engine,
    atom: Ptr,
    info: Ptr,
    flags: Ptr,
) -> u32 {
    let mut result = 0;
    let mut atom = atom.addr();
    if e.mem.u16(atom) >= 0x17 {
        loop {
            result |= e.call(0x00d2_2090, &args![atom, info, flags,]).u32();
            atom = e.mem.u32(atom + 0x14);
            if e.mem.u16(atom) < 0x17 {
                break;
            }
        }
    }
    result
}
