use engine_core::prelude::*;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const ENTITY_A: u32 = 0x18;
const ENTITY_B: u32 = 0x1c;
const ACTION_VTABLE: u32 = 0x010c_c2fc;
const BASE_VTABLE: u32 = 0x0102_e388;
const BINARY_ACTION_VTABLE: u32 = 0x010c_c320;
const NAME: u32 = 0x14;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
// Typed from 00cf4ca0
pub fn references_are_taken_on_non_null_entities_in_order(e: &mut Engine, this: Ptr) {
    let action = this.addr();
    let entity_a = e.mem.u32(action + ENTITY_A);
    if entity_a != 0 {
        e.call(ADD_REFERENCE, &args![entity_a]);
    }
    let entity_b = e.mem.u32(action + ENTITY_B);
    if entity_b != 0 {
        e.call(ADD_REFERENCE, &args![entity_b]);
    }
}

// Typed from 00cf4de0
pub fn hkp_binary_action_destruct(e: &mut Engine, this: Ptr) {
    let action = this.addr();
    e.mem.set_u32(action, BINARY_ACTION_VTABLE);
    let entity_a = e.mem.u32(action + ENTITY_A);
    if entity_a != 0 {
        e.call(REMOVE_REFERENCE, &args![entity_a]);
        e.mem.set_u32(action + ENTITY_A, 0);
    }
    let entity_b = e.mem.u32(action + ENTITY_B);
    if entity_b != 0 {
        e.call(REMOVE_REFERENCE, &args![entity_b]);
        e.mem.set_u32(action + ENTITY_B, 0);
    }
    e.mem.set_u32(action, ACTION_VTABLE);
    e.call(STRING_PTR_DESTRUCT, &args![action + NAME]);
    e.mem.set_u32(action, BASE_VTABLE);
}
