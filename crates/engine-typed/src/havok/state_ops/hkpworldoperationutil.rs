use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const WORLD_CONSTRAINT_LISTENERS_SIZE: u32 = 0x144;
// Typed from 00cb3da0
pub fn hkp_world_operation_util_remove_constraint_from_critical_locked_island(
    e: &mut Engine,
    world: Ptr,
    constraint: Ptr,
) {
    if e.mem.u32(world.addr() + WORLD_CONSTRAINT_LISTENERS_SIZE) != 0 {
        typed_call!(
            FAMILY,
            0x00d0_0a00,
            crate::havok::callbacks::fire_constraint_removed(e, world, constraint.addr())
        );
    }
    typed_call!(
        FAMILY,
        0x00d2_7820,
        crate::havok::sdk::hkpworldconstraintutil::hkp_world_constraint_util_remove_constraint(
            e, constraint
        )
    );
}
