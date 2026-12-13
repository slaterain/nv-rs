use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ANGLE_THRESHOLD: u32 = 0x0101_7d00;
const CONJUGATE_MASK: u32 = 0x010c_4c00;
const NEGATE_MASK: u32 = 0x010c_44d0;
const TIME_SCALE: u32 = 0x0101_79e0;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn flip_signs(e: &mut Engine, addr: u32, mask: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(addr + 4 * lane) ^ e.mem.u32(mask + 4 * lane);
        e.mem.set_u32(addr + 4 * lane, word);
    }
}
// Typed from 00d4dcb0
pub fn hkp_angular_dashpot_action_apply_action(e: &mut Engine, this: Ptr, step_info: u32) {
    let base = this.addr();
    let scale =
        crate::native::to_float(f64::from(e.mem.f32(step_info + 8)) * e.mem.f64(TIME_SCALE));
    let body_b = e.mem.u32(base + 0x1c);
    let body_a = e.mem.u32(base + 0x18);
    e.with_stack(0x30, |e, locals| {
        let product = locals.addr();
        let difference = product + 0x10;
        let impulse = product + 0x20;
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(product),
                Ptr::new(body_b + 0x160),
                Ptr::new(base + 0x20)
            )
        );
        copy_vec(e, product, difference);
        flip_signs(e, difference, CONJUGATE_MASK);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(product),
                Ptr::new(body_a + 0x160),
                Ptr::new(difference)
            )
        );
        for lane in 0..4 {
            let offset = 4 * lane;
            let value = e.mem.f32(body_a + 0x1c0 + offset) - e.mem.f32(body_b + 0x1c0 + offset);
            e.mem.set_f32(difference + offset, value);
        }
        let angle = crate::native::to_float(f64::from(typed_call!(
            FAMILY,
            0x00c7_4c20,
            crate::havok::maths::quaternion_angle(e, Ptr::new(product))
        )));
        let mut axis_term = [0.0f32; 4];
        let threshold = e.mem.f32(ANGLE_THRESHOLD);
        // d4dd3d..d4dd46: `TEST AH,5; JP` skips when not below and when unordered.
        if threshold < angle {
            for (lane, term) in axis_term.iter_mut().enumerate() {
                *term = angle
                    * e.mem
                        .f32(product + 4 * u32::try_from(lane).expect("index fits in a game word"));
            }
        }
        let strength_term =
            crate::native::to_float(f64::from(e.mem.f32(base + 0x30)) * f64::from(scale));
        let damping_term =
            crate::native::to_float(f64::from(scale) * f64::from(e.mem.f32(base + 0x34)));
        for (lane, term) in axis_term.iter().enumerate() {
            let offset = 4 * u32::try_from(lane).expect("index fits in a game word");
            let value = damping_term * e.mem.f32(difference + offset) + strength_term * *term;
            e.mem.set_f32(impulse + offset, value);
        }
        typed_call!(
            FAMILY,
            0x00c9_c1d0,
            crate::havok::bodies::activate(e, Ptr::new(body_b))
        );
        e.vcall(body_b + 0xe0, 0x54, &args![impulse]);
        flip_signs(e, impulse, NEGATE_MASK);
        typed_call!(
            FAMILY,
            0x00c9_c1d0,
            crate::havok::bodies::activate(e, Ptr::new(body_a))
        );
        e.vcall(body_a + 0xe0, 0x54, &args![impulse]);
    });
}
