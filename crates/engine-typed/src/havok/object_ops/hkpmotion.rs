use engine_core::prelude::*;

// Typed from 00c86330
pub fn hkp_motion_set_mass(e: &mut Engine, this: Ptr, mass: f32) {
    let inverse_mass = if mass == 0.0 {
        0.0
    } else if mass.is_nan() {
        x87_quiet(mass)
    } else {
        crate::native::to_float(1.0 / f64::from(mass))
    };
    e.vcall(this.addr(), 0x10, &args![inverse_mass.to_bits()]);
}
