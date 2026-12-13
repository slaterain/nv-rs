use engine_core::prelude::*;

// Typed from 00d21a30
pub fn hkp_constraint_data_add_instance(
    e: &mut Engine,
    _this: Ptr,
    _constraint: Ptr,
    runtime: Ptr,
    size: u32,
) {
    if !runtime.is_null() {
        e.call(0x00cb_1280, &args![runtime, 0u32, size]);
    }
}
