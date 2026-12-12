use engine_core::prelude::*;

// Typed from 00dced50
pub fn runs_the_callee_on_a_non_null_object(e: &mut Engine, object: Ptr, extra: u32) {
    if !object.is_null() {
        e.call(0x00d4_dfc0, &args![object, extra]);
    }
}
