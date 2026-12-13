use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d070e0
pub fn hkp_simulation_island_remove_constraint_from_critical_locked_island(
    e: &mut Engine,
    _this: Ptr,
    constraint: Ptr,
) {
    let owner = e.mem.u32(constraint.addr() + 0x14);
    let world = e.mem.u32(owner + 8);
    typed_call!(FAMILY,0x00cb_3da0, crate::havok::state_ops::hkpworldoperationutil::hkp_world_operation_util_remove_constraint_from_critical_locked_island(e, Ptr::new(world), constraint));
}
