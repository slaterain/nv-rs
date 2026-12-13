use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d54f90
pub fn plane_shape_cast_ray_with_collector_impl(
    e: &mut Engine,
    this: Ptr,
    input: u32,
    body: u32,
    collector: u32,
) {
    let early_out = x87_quiet(e.mem.f32(collector + 4));
    e.with_stack(0x50, |e, output| {
        let out = output.addr();
        e.mem.set_f32(out + 0x10, early_out);
        e.mem.set_u32(out + 0x14, u32::MAX);
        e.mem.set_u32(out + 0x20, u32::MAX);
        e.mem.set_u32(out + 0x40, 0);
        let hit = e.with_stack(4, |e, flag| {
            e.vcall(this.addr(), 0x20, &args![flag, input, output]);
            e.mem.u8(flag.addr())
        });
        if hit != 0 {
            let motion = e.mem.u32(body + 8);
            // 00d54fe0: `hkVector4::setMul3` (RET 8) on the output's normal (ECX, the same
            // address as the pushed vector): rotated in place by the body's motion.
            typed_call!(
                FAMILY,
                0x00c7_f750,
                crate::havok::maths::set_mul3(e, output, Ptr::new(motion), output)
            );
            e.vcall(collector, 0, &args![body, output]);
        }
    });
}
