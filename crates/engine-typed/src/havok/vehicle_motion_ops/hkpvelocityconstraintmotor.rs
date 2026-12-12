use super::layouts::HkpVelocityConstraintMotor;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FIRST_VTABLE: u32 = 0x010c_b76c;
const SECOND_VTABLE: u32 = 0x010c_b780;
const VTABLE: u32 = 0x010c_c0d8;
// Typed from 00d861c0
pub fn clone(
    e: &mut Engine,
    this: Ptr<HkpVelocityConstraintMotor>,
) -> Ptr<HkpVelocityConstraintMotor> {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e
        .vcall(allocator, 4, &args![0x20u32])
        .ptr::<HkpVelocityConstraintMotor>();
    e.mem.set_u32(block.addr(), FIRST_VTABLE);
    e.set(block, HkpVelocityConstraintMotor::m_memory_size, 0x20);
    e.set(block, HkpVelocityConstraintMotor::m_reference_count, 1);
    let kind = e.get(this, HkpVelocityConstraintMotor::m_type);
    e.mem.set_u32(block.addr(), SECOND_VTABLE);
    e.set(block, HkpVelocityConstraintMotor::m_type, kind);
    let min_force = x87_quiet(e.get(this, HkpVelocityConstraintMotor::m_min_force));
    e.set(block, HkpVelocityConstraintMotor::m_min_force, min_force);
    let max_force = x87_quiet(e.get(this, HkpVelocityConstraintMotor::m_max_force));
    e.mem.set_u32(block.addr(), VTABLE);
    e.set(block, HkpVelocityConstraintMotor::m_max_force, max_force);
    let tau = x87_quiet(e.get(this, HkpVelocityConstraintMotor::m_tau));
    e.set(block, HkpVelocityConstraintMotor::m_tau, tau);
    let velocity_target = x87_quiet(e.get(this, HkpVelocityConstraintMotor::m_velocity_target));
    e.set(
        block,
        HkpVelocityConstraintMotor::m_velocity_target,
        velocity_target,
    );
    let flag = e.get(
        this,
        HkpVelocityConstraintMotor::m_use_velocity_target_from_constraint_targets,
    );
    e.set(
        block,
        HkpVelocityConstraintMotor::m_use_velocity_target_from_constraint_targets,
        flag,
    );
    block
}
