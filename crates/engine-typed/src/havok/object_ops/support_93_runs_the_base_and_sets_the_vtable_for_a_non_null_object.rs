use engine_core::prelude::*;

// Typed from 00d49530
pub fn runs_the_base_and_sets_the_vtable_for_a_non_null_object(
    e: &mut Engine,
    object: u32,
    argument: u32,
) {
    if object != 0 {
        e.call(0x00c9_ce00, &args![object, argument]);
        e.mem.set_u32(object, 0x010c_7888);
    }
}
