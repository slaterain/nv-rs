use engine_core::prelude::*;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
const BALL_AND_SOCKET_VTABLE: u32 = 0x010d_0cd4;
const DEFAULT_MAX_LINEAR_IMPULSE: u32 = 0x0104_da48;
const UFLOAT8_ASSIGN: u32 = 0x00ca_9360;
// Typed from 00d541b0
pub fn hkp_ball_and_socket_constraint_data_set_in_body_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: Ptr,
    pivot_b: Ptr,
) {
    copy_vec(e, pivot_a.addr(), this.addr() + 0x20);
    copy_vec(e, pivot_b.addr(), this.addr() + 0x30);
}

// Typed from 00d541d0
pub fn hkp_ball_and_socket_constraint_data_set_max_linear_impulse(
    e: &mut Engine,
    this: Ptr,
    impulse: f32,
) {
    e.mem.set_f32(this.addr() + 0x44, x87_quiet(impulse));
}

// Typed from 00d54210
pub fn hkp_ball_and_socket_constraint_data_get_constraint_info(
    e: &mut Engine,
    this: Ptr,
    info: u32,
) {
    e.call(
        GET_CONSTRAINT_INFO_UTIL,
        &args![this.addr() + 0x10, 0x38u32, info],
    );
}

// Typed from 00d54290
pub fn hkp_ball_and_socket_constraint_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    // The exe's frame (`AND ESP,0xfffffff0`, `SUB ESP,0xc`, one push): 0x10 bytes from a
    // 16-byte boundary, the 1.0 at +0xc (00d5429e).
    e.with_stack(0x10 + 0x10, |e, raw| {
        let one = ((raw.addr() + 0xf) & !0xf) + 0xc;
        e.mem.set_f32(one, 1.0);
        e.mem.set_u16(base + 6, 1);
        e.mem.set_u32(base + 8, 0);
        e.mem.set_u32(base, BALL_AND_SOCKET_VTABLE);
        e.mem.set_u16(base + 0x10, 3);
        e.mem.set_u8(base + 0x42, 0);
        e.mem.set_u16(base + 0x40, 5);
        e.call(UFLOAT8_ASSIGN, &args![base + 0x43, one]);
    });
    let impulse = x87_quiet(e.mem.f32(DEFAULT_MAX_LINEAR_IMPULSE));
    e.mem.set_f32(base + 0x44, impulse);
    for offset in [0x20, 0x30] {
        for lane in 0..4 {
            e.mem.set_u32(base + offset + 4 * lane, 0);
        }
    }
    this
}
