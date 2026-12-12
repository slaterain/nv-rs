use engine_core::prelude::*;

// Typed from 00d21ce0
pub fn hkp_bridge_constraint_atom_init(e: &mut Engine, this: Ptr, data: Ptr) {
    e.mem.set_u32(this.addr() + 8, data.addr());
    e.mem.set_u32(this.addr() + 4, 0x00d2_1cc0);
}

// Typed from 00d21de0
pub fn record_byte_is_computed_only_for_a_nonzero_flag(
    e: &mut Engine,
    this: Ptr,
    flag: u32,
) -> Ptr {
    if flag != 0 {
        let sum = e
            .mem
            .u8(this.addr() + 9)
            .wrapping_add(e.mem.u8(this.addr() + 8))
            .wrapping_add(5);
        e.mem.set_u8(this.addr() + 10, sum.wrapping_mul(4));
    }
    this
}

// Typed from 00d22030
pub fn the_ignore_modifier_subtracts_the_sizes_of_the_atom_it_ends_on(
    e: &mut Engine,
    this: Ptr,
    info: Ptr,
) -> u32 {
    let mut atom = this.addr();
    let mut word = 0u32;
    if e.mem.u16(atom) >= 0x17 {
        loop {
            word = u32::from(e.mem.u16(atom + 0x12));
            atom = e.mem.u32(atom + 0x14);
            if e.mem.u16(atom) < 0x17 {
                break;
            }
        }
    }
    let kind = e.mem.u16(atom);
    if kind != 0x16 && kind != 1 {
        e.with_stack(0x18, |e, local| {
            e.call(0x00d2_1a60, &args![atom, word, local]);
            for offset in [0xc, 8, 4] {
                let value = e.mem.u32(info.addr() + offset);
                let taken = e.mem.u32(local.addr() + offset);
                e.mem
                    .set_u32(info.addr() + offset, value.wrapping_sub(taken));
            }
        });
    }
    0
}
