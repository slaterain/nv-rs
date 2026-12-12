use engine_core::prelude::*;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const DEFAULT_STRENGTH: u32 = 0x0101_3ea4;
const SET_OWNER: u32 = 0x00d2_1ce0;
const VTABLE: u32 = 0x010c_82a4;
const BUILD_JACOBIAN_ATOMS: u32 = 0x00d6_f460;
const BUILD_JACOBIAN_ATOM_0X16: u32 = 0x00d7_2190;
// Typed from 00cdf620
pub fn hkp_malleable_constraint_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    let wrapped = e.mem.u32(this.addr() + 0xc);
    e.vcall(wrapped, 0x3c, &args![info]);
    e.mem.set_u32(info.addr() + 0x10, this.addr() + 0x10);
    e.mem.set_u32(info.addr() + 0x14, 0xc);
}

// Typed from 00cdf650
pub fn hkp_malleable_constraint_data_get_runtime_info(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) {
    let wrapped = e.mem.u32(this.addr() + 0xc);
    e.vcall(wrapped, 0x24, &args![first, second]);
}

// Typed from 00cdf710
pub fn the_constructor_wraps_references_and_sets_the_owner(
    e: &mut Engine,
    this: Ptr,
    wrapped: Ptr,
) -> Ptr {
    let me = this.addr();
    let strength = x87_quiet(e.global::<f32>(DEFAULT_STRENGTH));
    e.mem.set_u32(me + 0xc, wrapped.addr());
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me, VTABLE);
    e.mem.set_u16(me + 0x10, 1);
    e.mem.set_f32(me + 0x1c, strength);
    let wrapped = e.mem.u32(me + 0xc);
    if wrapped != 0 {
        e.call(ADD_REFERENCE, &args![wrapped]);
    }
    e.call(SET_OWNER, &args![me + 0x10, this]);
    this
}

// Typed from 00cdf7c0
pub fn hkp_malleable_constraint_data_build_jacobian(
    e: &mut Engine,
    this: Ptr,
    parameters: Ptr,
    word: u32,
) {
    let strength = x87_quiet(e.mem.f32(this.addr() + 0x1c));
    let wrapped = e.mem.u32(this.addr() + 0xc);
    e.with_stack(0xa8, |e, frame| {
        let info = frame.addr() + 0x10;
        let copy = frame.addr() + 0x28;
        for offset in 0..0x20 {
            let source = e.mem.u32(parameters.addr() + 4 * offset);
            e.mem.set_u32(copy + 4 * offset, source);
        }
        let scaled = (strength as f64) * (x87_quiet(e.mem.f32(copy + 0x24)) as f64);
        e.mem.set_f32(copy + 0x24, crate::native::to_float(scaled));
        e.vcall(wrapped, 0x3c, &args![info]);
        let atoms = e.mem.u32(info + 0x10);
        if e.mem.u16(atoms) == 0x16 {
            e.call(BUILD_JACOBIAN_ATOM_0X16, &args![atoms, copy, 1u32, word]);
        } else {
            let size = e.mem.u32(info + 0x14);
            e.call(BUILD_JACOBIAN_ATOMS, &args![atoms, size, copy, word]);
        }
    });
}
