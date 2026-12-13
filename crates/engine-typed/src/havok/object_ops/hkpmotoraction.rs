use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d4d860
pub fn hkp_motor_action_apply_action(e: &mut Engine, this: Ptr, step_info: Ptr) {
    let base = this.addr();
    if e.mem.u8(base + 0x38) == 0 {
        return;
    }
    let body = e.mem.u32(base + 0x18);
    let object = body + 0xe0;
    e.with_stack(0x70, |e, frame| {
        let frame = frame.addr();
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(frame + 0x20),
                Ptr::new(body + 0xf0),
                Ptr::new(body + 0x1c0)
            )
        );
        let axis: [f32; 4] = std::array::from_fn(|lane| {
            e.mem
                .f32(base + 0x20 + 4 * u32::try_from(lane).expect("index fits in a game word"))
        });
        let velocity: [f32; 4] = std::array::from_fn(|lane| {
            e.mem
                .f32(frame + 0x20 + 4 * u32::try_from(lane).expect("index fits in a game word"))
        });
        let products = [
            axis[0] * velocity[0],
            axis[1] * velocity[1],
            axis[2] * velocity[2],
        ];
        let along = products[2] + (products[1] + products[0]);
        let target = e.mem.f32(base + 0x30);
        let error = crate::native::to_float(f64::from(target) - f64::from(along));
        let gain = e.mem.f32(base + 0x34);
        let factor = crate::native::to_float(f64::from(error) * f64::from(gain));
        for (lane, component) in axis.into_iter().enumerate() {
            e.mem.set_f32(
                frame + 0x10 + 4 * u32::try_from(lane).expect("index fits in a game word"),
                factor * component,
            );
        }
        e.vcall(object, 0x14, &args![frame + 0x30]);
        typed_call!(
            FAMILY,
            0x00c7_f750,
            crate::havok::maths::set_mul3(
                e,
                Ptr::new(frame + 0x10),
                Ptr::new(frame + 0x30),
                Ptr::new(frame + 0x10)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(frame + 0x10),
                Ptr::new(body + 0xf0),
                Ptr::new(frame + 0x10)
            )
        );
        let time = x87_quiet_bits(e.mem.u32(step_info.addr() + 8));
        typed_call!(
            FAMILY,
            0x00c9_c1d0,
            crate::havok::bodies::activate(e, Ptr::new(body))
        );
        e.vcall(object, 0x60, &args![time, frame + 0x10]);
    });
}
