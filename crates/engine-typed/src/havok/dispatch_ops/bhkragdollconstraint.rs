use engine_core::prelude::*;

// Typed from 00cbd9e0
pub fn hk_hinge_constraint_cinfo_apply_scale(e: &mut Engine, scale: f32, data: Ptr) {
    if data.addr() == 0 || scale == 1.0 {
        return;
    }
    for base in [0x50u32, 0x90] {
        for lane in 0..4 {
            let at = data.addr() + base + 4 * lane;
            let value = e.mem.f32(at);
            e.mem.set_f32(at, engine_core::sse::mul(scale, value));
        }
    }
}
