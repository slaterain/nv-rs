use super::layouts::BhkNiCollisionObject;
use engine_core::prelude::*;
const BASE_CONSTRUCTOR_WITH_SCENE_OBJECT: u32 = 0x00a8_10d0;
fn finish_construction(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
) -> Ptr<BhkNiCollisionObject> {
    e.mem.set_u32(this.addr(), VTABLE);
    e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::NULL);
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_add(1));
    e.set(this, BhkNiCollisionObject::m_uFlags, 0x41);
    this
}
const OBJECT_COUNT: u32 = 0x0126_7b60;
const VTABLE: u32 = 0x010c_4314;
// Typed from 00c6b950
pub fn both_constructors_set_vtable_flags_and_count(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    scene_object: Ptr,
) -> Ptr<BhkNiCollisionObject> {
    e.call(
        BASE_CONSTRUCTOR_WITH_SCENE_OBJECT,
        &args![this, scene_object],
    );
    finish_construction(e, this)
}
