use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d22090
pub fn hkp_modifier_constraint_atom_add_modifier_data_to_constraint_info(
    e: &mut Engine,
    this: Ptr,
    info: Ptr,
    flags: Ptr,
) -> u32 {
    let index = u32::from(e.mem.u16(this.addr())).wrapping_sub(0x17);
    let (add_lanes, flag) = match index {
        0 => (0, 8),
        1 => (0x50, 1),
        2 => (0, 0x10),
        3 => (0x50, 4),
        4 => return typed_call!(FAMILY,0x00d2_2030, crate::havok::dispatch_ops::hkpconstraintatom::the_ignore_modifier_subtracts_the_sizes_of_the_atom_it_ends_on(e, this, info)),
        5 => (0xd0, 2),
        _ => return 0,
    };
    if add_lanes != 0 {
        let value = e.mem.u32(info.addr() + 4);
        e.mem
            .set_u32(info.addr() + 4, value.wrapping_add(add_lanes));
    }
    let byte = e.mem.u8(flags.addr());
    e.mem.set_u8(flags.addr(), byte | flag);
    0
}
