use engine_core::prelude::*;
const INVERSE_INERTIA: u32 = 0xc0;
// Typed from 00d1e320
pub fn hkp_sphere_motion_set_inertia_inv_local(e: &mut Engine, this: Ptr, inertia: Ptr) {
    let first = x87_quiet(e.mem.f32(inertia.addr()));
    let second = x87_quiet(e.mem.f32(inertia.addr() + 0x14));
    let smaller = if second > first { first } else { second };
    let third = x87_quiet(e.mem.f32(inertia.addr() + 0x28));
    let smallest = if third > smaller { smaller } else { third };
    for lane in 0..3 {
        e.mem
            .set_f32(this.addr() + INVERSE_INERTIA + 4 * lane, smallest);
    }
}
