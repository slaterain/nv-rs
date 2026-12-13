use super::layouts::BhkRigidBody;
use engine_core::prelude::*;
const RIGID_BODY_SET_POSITION: u32 = 0x00ca_8800;
fn lock(e: &mut Engine, this: Ptr<BhkRigidBody>) {
    e.call(EMPTY_LOCK, &args![this]);
}
const EMPTY_LOCK: u32 = 0x00a2_9680;
const RIGID_BODY_SET_ROTATION: u32 = 0x00ca_8830;
// Typed from 00c8d170
pub fn bhk_rigid_body_set_position(e: &mut Engine, this: Ptr<BhkRigidBody>, position: Ptr) {
    if this.is_null() {
        return;
    }
    let body = e.get(this, BhkRigidBody::phkObject);
    if !body.is_null() {
        lock(e, this);
        e.call(RIGID_BODY_SET_POSITION, &args![body, position]);
        lock(e, this);
    }
}

// Typed from 00c8d1a0
pub fn bhk_rigid_body_set_rotation(e: &mut Engine, this: Ptr<BhkRigidBody>, rotation: Ptr) {
    if this.is_null() {
        return;
    }
    let body = e.get(this, BhkRigidBody::phkObject);
    if !body.is_null() {
        lock(e, this);
        e.call(RIGID_BODY_SET_ROTATION, &args![body, rotation]);
        lock(e, this);
    }
}
