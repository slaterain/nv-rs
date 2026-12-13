use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d92510
pub fn hkp_simple_contact_constraint_atom_util_allocate_atom(
    e: &mut Engine,
    count: u32,
    user_datas_a: u32,
    user_datas_b: u32,
    max_points: u32,
) -> Ptr {
    let striding = user_datas_a
        .wrapping_add(user_datas_b)
        .wrapping_mul(4)
        .wrapping_add(0x14);
    let size = striding
        .wrapping_add(0x20)
        .wrapping_mul(count)
        .wrapping_add(0x3f)
        & 0xffff_fff0;
    let allocator = memory_allocator(e);
    let rounded = typed_call!(
        FAMILY,
        0x00d9_2440,
        crate::havok::dispatch_ops::hkpconstraintatomutil::atom_size_round_up(e, size as i32)
    );
    let atom = e.vcall(allocator, 4, &args![rounded]).u32();
    e.mem.set_u8(atom + 8, user_datas_a.to_le_bytes()[0]);
    e.mem.set_u16(
        atom + 0xc,
        u16::from_le_bytes([max_points.to_le_bytes()[0], max_points.to_le_bytes()[1]]),
    );
    e.mem.set_u8(atom + 9, user_datas_b.to_le_bytes()[0]);
    e.mem.set_u16(
        atom + 2,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        atom + 6,
        u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]),
    );
    e.mem.set_u8(atom + 0xa, striding.to_le_bytes()[0]);
    e.mem.set_u16(atom + 0x12, 3);
    e.mem.set_u16(atom + 0x10, 0);
    for offset in (0x14..0x30).step_by(4) {
        e.mem.set_u32(atom + offset, 0);
    }
    e.mem.set_u16(atom, 0x16);
    e.mem.set_u16(atom + 4, 0);
    Ptr::new(atom)
}
