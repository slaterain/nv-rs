use super::layouts::HkpListShape;
use engine_core::prelude::*;

// Typed from 00cf5420
pub fn hkp_list_shape_recalc_aabb_extents(e: &mut Engine, this: Ptr<HkpListShape>) {
    e.with_stack(0x20, |e, scratch| {
        e.call(0x00cf_4fb0, &args![this, scratch]);
    });
}
