use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dfb290
pub fn hkp_mopp_bv_tree_shape_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        typed_call!(FAMILY,0x00df_b2d0, crate::havok::dispatch_ops::support_102_mode_zero_writes_the_vtable_only::mode_zero_writes_the_vtable_only(e, object, flag)).cast::<()>();
    }
}
