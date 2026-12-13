use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d92690
pub fn hkp_simple_contact_constraint_atom_util_expand_one(
    e: &mut Engine,
    atom: Ptr,
    replaced: Ptr,
) -> Ptr {
    let old = atom.addr();
    let count = u32::from(e.mem.u16(old + 4));
    let mut current = old;
    if count >= u32::from(e.mem.u16(old + 6)) {
        let doubled = count.max(2) * 2;
        let maximum = u32::from(e.mem.u16(old + 0xc));
        let wanted = if doubled < maximum { doubled } else { maximum };
        let user_datas_b = u32::from(e.mem.u8(old + 9));
        let user_datas_a = u32::from(e.mem.u8(old + 8));
        let grown = typed_call!(FAMILY,0x00d9_2510, crate::havok::service_ops::hkpconstraintatomutil::hkp_simple_contact_constraint_atom_util_allocate_atom(e, wanted, user_datas_a, user_datas_b, maximum))
            .cast::<()>();
        typed_call!(FAMILY,0x00d9_25b0, crate::havok::dispatch_ops::hkpconstraintatomutil::hkp_simple_contact_constraint_atom_util_copy_contents(e, grown, atom));
        let size = i32::from(e.mem.u16(old + 2));
        let rounded = typed_call!(
            FAMILY,
            0x00d9_2440,
            crate::havok::dispatch_ops::hkpconstraintatomutil::atom_size_round_up(e, size)
        );
        let allocator = memory_allocator(e);
        e.vcall(allocator, 8, &args![old, rounded]);
        e.mem.set_u8(replaced.addr(), 1);
        current = grown.addr();
    }
    let striding = u32::from(e.mem.u8(current + 0xa));
    e.mem.set_u16(
        current + 4,
        (u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]])).wrapping_add(1),
    );
    let offset = (striding as i32)
        .wrapping_mul(i32::from(
            u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]) as i16,
        )) as u32;
    let mut at = (u32::from(e.mem.u16(current + 6)) << 5)
        .wrapping_add(current.wrapping_add(offset))
        .wrapping_add(0x30);
    for _ in 0..striding >> 2 {
        e.mem.set_u32(at, 0);
        at = at.wrapping_add(4);
    }
    Ptr::new(current)
}

// Typed from 00d92740
pub fn hkp_simple_contact_constraint_atom_util_optimize_capacity(
    e: &mut Engine,
    atom: Ptr,
    extra: i32,
    replaced: Ptr,
) -> Ptr {
    let old = atom.addr();
    let reserved = u32::from(e.mem.u16(old + 6));
    let count = i32::from(e.mem.u16(old + 4));
    if count.wrapping_add(extra).wrapping_mul(2) > reserved as i32 {
        return atom;
    }
    let maximum = u32::from(e.mem.u16(old + 0xc));
    let user_datas_b = u32::from(e.mem.u8(old + 9));
    let user_datas_a = u32::from(e.mem.u8(old + 8));
    let shrunk = typed_call!(FAMILY,0x00d9_2510, crate::havok::service_ops::hkpconstraintatomutil::hkp_simple_contact_constraint_atom_util_allocate_atom(e, reserved >> 1, user_datas_a, user_datas_b, maximum))
        .cast::<()>();
    typed_call!(FAMILY,0x00d9_25b0, crate::havok::dispatch_ops::hkpconstraintatomutil::hkp_simple_contact_constraint_atom_util_copy_contents(e, shrunk, atom));
    let size = i32::from(e.mem.u16(old + 2));
    let rounded = typed_call!(
        FAMILY,
        0x00d9_2440,
        crate::havok::dispatch_ops::hkpconstraintatomutil::atom_size_round_up(e, size)
    );
    let allocator = memory_allocator(e);
    e.vcall(allocator, 8, &args![old, rounded]);
    e.mem.set_u8(replaced.addr(), 1);
    shrunk
}
