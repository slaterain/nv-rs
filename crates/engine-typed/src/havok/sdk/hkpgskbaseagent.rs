use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MINUS_ONE: u32 = 0x0101_2054;
fn set_lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
    for (i, lane) in value.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane,
        );
    }
}
const GSK_INIT_OTHER: u32 = 0x00da_fcd0;
const GSK_INIT_TYPE_3: u32 = 0x00da_fe70;
// Typed from 00dabe90
pub fn hkp_gsk_base_agent_cleanup(e: &mut Engine, this: Ptr, _unused_2: u32) {
    if this.addr() != 0 {
        e.vcall(this.addr(), 0, &args![1u32]);
    }
}

// Typed from 00dabeb0
pub fn stores_the_constant_and_clears_sixteen_bytes(e: &mut Engine, this: u32, _unused_0: u32) {
    let value: u32 = e.global(0x0101_2054);
    e.mem.set_u32(this + 0x18, x87_quiet_bits(value));
    e.mem.write(this + 0x20, &[0u8; 16]);
}

// Typed from 00dabed0
pub fn hkp_gsk_base_agent_warp_time(
    e: &mut Engine,
    this: Ptr,
    old_time: f32,
    new_time: f32,
    _unused_4: u32,
) {
    let t = this.addr();
    if f64::from(old_time) == f64::from(e.mem.f32(t + 0x18)) {
        e.mem.set_f32(t + 0x18, x87_quiet(new_time));
    } else {
        let minus_one = x87_quiet(e.mem.f32(MINUS_ONE));
        e.mem.set_f32(t + 0x18, minus_one);
        set_lanes(e, t + 0x20, [0.0; 4]);
    }
}

// Typed from 00dabf10
pub fn hkp_gsk_base_agent_hkp_gsk_base_agent(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    third: u32,
) -> Ptr {
    let t = this.addr();
    e.mem.set_u16(t + 6, 1);
    e.mem.set_u32(t + 8, third);
    e.mem.set_u32(t, 0x010d_51cc);
    let shape_b = e.mem.u32(body_b.addr());
    let motion_b = e.mem.u32(body_b.addr() + 8);
    let motion_a = e.mem.u32(body_a.addr() + 8);
    let shape_a = e.mem.u32(body_a.addr());
    e.with_stack(0x40, |e, transform| {
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                transform,
                Ptr::new(motion_a),
                Ptr::new(motion_b)
            )
        );
        let init = if e.mem.u32(shape_b + 0xc) == 3 {
            GSK_INIT_TYPE_3
        } else {
            GSK_INIT_OTHER
        };
        e.call(init, &args![t + 0xc, shape_a, shape_b, transform]);
    });
    let minus_one = x87_quiet(e.mem.f32(MINUS_ONE));
    set_lanes(e, t + 0x20, [0.0; 4]);
    e.mem.set_f32(t + 0x2c, minus_one);
    e.mem.set_f32(t + 0x18, minus_one);
    let mut root_a = body_a.addr();
    while e.mem.u32(root_a + 0xc) != 0 {
        root_a = e.mem.u32(root_a + 0xc);
    }
    let first = x87_quiet(e.mem.f32(root_a + 0x4c));
    let mut root_b = body_b.addr();
    while e.mem.u32(root_b + 0xc) != 0 {
        root_b = e.mem.u32(root_b + 0xc);
    }
    let second = x87_quiet(e.mem.f32(root_b + 0x4c));
    let smaller = if f64::from(second) > f64::from(first) {
        first
    } else {
        second
    };
    e.mem.set_f32(t + 0x1c, smaller);
    this
}
