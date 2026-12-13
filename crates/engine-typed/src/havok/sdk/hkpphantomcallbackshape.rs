use engine_core::prelude::*;

// Typed from 00c9e3b0
pub fn hkp_phantom_callback_shape_get_aabb_impl(
    e: &mut Engine,
    _this: Ptr,
    _transform: u32,
    _tolerance: u32,
    out: u32,
) {
    for offset in 0..8 {
        e.mem.set_u32(out + offset * 4, 0);
    }
}
