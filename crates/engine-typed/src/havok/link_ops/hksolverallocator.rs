use engine_core::prelude::*;

// Typed from 00d5ed70
pub fn hk_solver_allocator_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    e.call(0x00d5_e940, &args![this]);
    this
}
