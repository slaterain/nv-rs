use engine_core::prelude::*;

// Typed from 00c86430
pub fn hkp_motion_get_mass(e: &mut Engine, this: Ptr) -> f32 {
    let inverse_mass = e.mem.f32(this.addr() + 0xcc);
    if inverse_mass == 0.0 {
        return 0.0;
    }
    if inverse_mass.is_nan() {
        return x87_quiet(inverse_mass);
    }
    crate::native::to_float(1.0 / f64::from(inverse_mass))
}

// Typed from 00c864f0
pub fn hkp_motion_apply_linear_impulse(e: &mut Engine, this: Ptr, impulse: Ptr) {
    // `MULPS` with the splatted inverse mass as the destination, `ADDPS` onto the
    // velocity: the SSE NaN rules.
    let inverse_mass = e.mem.f32(this.addr() + 0xcc);
    for lane in 0..4 {
        let scaled = engine_core::sse::mul(inverse_mass, e.mem.f32(impulse.addr() + 4 * lane));
        let velocity = e.mem.f32(this.addr() + 0xd0 + 4 * lane);
        e.mem.set_f32(
            this.addr() + 0xd0 + 4 * lane,
            engine_core::sse::add(scaled, velocity),
        );
    }
}
