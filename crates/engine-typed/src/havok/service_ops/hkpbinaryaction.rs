use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ACTION_VTABLE: u32 = 0x010c_c2fc;
const BINARY_ACTION_VTABLE: u32 = 0x010c_c320;
const ENTITY_A: u32 = 0x18;
const ENTITY_B: u32 = 0x1c;
const NAME: u32 = 0x14;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
const USER_DATA: u32 = 0x10;
const WORLD: u32 = 0x08;
// Typed from 00cf4d80
pub fn hkp_binary_action_construct(
    e: &mut Engine,
    this: Ptr,
    entity_a: u32,
    entity_b: u32,
    user_data: u32,
) -> Ptr {
    let action = this.addr();
    e.mem.set_u32(action + USER_DATA, user_data);
    e.mem.set_u16(action + 6, 1);
    e.mem.set_u32(action, ACTION_VTABLE);
    e.mem.set_u32(action + WORLD, 0);
    e.mem.set_u32(action + 0xc, 0);
    e.call(STRING_PTR_CONSTRUCT, &args![action + NAME]);
    e.mem.set_u32(action, BINARY_ACTION_VTABLE);
    e.mem.set_u32(action + ENTITY_A, entity_a);
    e.mem.set_u32(action + ENTITY_B, entity_b);
    if entity_b != 0 || entity_a != 0 {
        typed_call!(FAMILY,0x00cf_4ca0, crate::havok::dispatch_ops::hkpbinaryaction::references_are_taken_on_non_null_entities_in_order(e, this));
    }
    this
}
