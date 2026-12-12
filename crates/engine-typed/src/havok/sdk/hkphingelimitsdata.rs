use engine_core::prelude::*;
const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
const IS_ORTHONORMAL: u32 = 0x00cb_2e70;
const ORTHONORMAL_TOLERANCE: u32 = 0x0101_7d00;
const HINGE_LIMITS_VTABLE: u32 = 0x010d_0be4;
const MAX_ANGLE_LIMIT: u32 = 0x0102_b3c8;
const MIN_ANGLE_LIMIT: u32 = 0x0106_b648;
// Typed from 00d52f10
pub fn hkp_hinge_limits_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    e.call(
        GET_CONSTRAINT_INFO_UTIL,
        &args![this.addr() + 0x10, 0x84u32, info],
    );
}

// Typed from 00d52f50
pub fn hkp_hinge_limits_data_is_valid(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let tolerance = x87_quiet_bits(e.mem.u32(ORTHONORMAL_TOLERANCE));
    let valid = e.with_stack(8, |e, results| {
        let first = e
            .call(
                IS_ORTHONORMAL,
                &args![this.addr() + 0x20, results.addr(), tolerance],
            )
            .u32();
        if e.mem.u8(first) == 0 {
            return false;
        }
        let tolerance = x87_quiet_bits(e.mem.u32(ORTHONORMAL_TOLERANCE));
        let second = e
            .call(
                IS_ORTHONORMAL,
                &args![this.addr() + 0x50, results.addr() + 1, tolerance],
            )
            .u32();
        e.mem.u8(second) != 0
    });
    e.mem.set_u8(out.addr(), u8::from(valid));
    out
}

// Typed from 00d52fc0
pub fn hkp_hinge_limits_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, HINGE_LIMITS_VTABLE);
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u16(me + 0x10, 4);
    e.mem.set_u8(me + 0x82, 1);
    e.mem.set_u16(me + 0x80, 0xe);
    e.mem.set_u16(me + 0x90, 0xc);
    for word in 0..24 {
        e.mem.set_u32(me + 0x20 + 4 * word, 0);
    }
    let one = 1.0f32.to_bits();
    for offset in [0x20, 0x34, 0x48, 0x50, 0x64, 0x78] {
        e.mem.set_u32(me + offset, one);
    }
    e.mem.set_u8(me + 0x92, 0);
    let low = x87_quiet_bits(e.mem.u32(MIN_ANGLE_LIMIT));
    e.mem.set_u8(me + 0x83, 0);
    e.mem.set_u32(me + 0x84, low);
    let high = x87_quiet_bits(e.mem.u32(MAX_ANGLE_LIMIT));
    e.mem.set_u32(me + 0x88, high);
    e.mem.set_u32(me + 0x8c, one);
    this
}
