use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e44f50
pub fn hkp_projectile_gun_reset(e: &mut Engine, this: Ptr, _unused_0: u32) {
    typed_call!(
        FAMILY,
        0x00e4_4eb0,
        crate::havok::query_ops::hkpprojectilegun::hkp_projectile_gun_clear_projectiles(e, this)
    );
}
