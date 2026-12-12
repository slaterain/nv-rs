use super::layouts::HkpUnaryAction;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const ACTION_VTABLE: u32 = 0x010c_c2fc;
const STRING_PTR_CONSTRUCTOR: u32 = 0x00cb_0a60;
const UNARY_ACTION_VTABLE: u32 = 0x010c_e528;
const REFERENCED_OBJECT_VTABLE: u32 = 0x0102_e388;
// Typed from 00d2b1f0
pub fn entity_removed_callback(e: &mut Engine, this: Ptr<HkpUnaryAction>, _unused_1: u32) {
    let world = e.get(this, HkpUnaryAction::m_world);
    if world.addr() != 0 {
        typed_call!(
            FAMILY,
            0x00c9_7510,
            crate::havok::hkpworld_i::remove_action_immediately(e, world, this.addr())
        );
    }
}

// Typed from 00d2b210
pub fn setting_the_entity_swaps_references_and_tells_the_world(
    e: &mut Engine,
    this: Ptr<HkpUnaryAction>,
    entity: Ptr,
) {
    let old = e.get(this, HkpUnaryAction::m_entity);
    if old.addr() != 0 {
        let world = e.get(this, HkpUnaryAction::m_world);
        if world.addr() != 0 {
            // 00d2b223: `00c976a0` is stdcall (RET 8) and does not read ECX.
            typed_call!(
                FAMILY,
                0x00c9_76a0,
                crate::havok::hkpworld_f::move_action_to_island(e, this.addr(), old.addr())
            );
        }
        let old = e.get(this, HkpUnaryAction::m_entity);
        e.call(REMOVE_REFERENCE, &args![old]);
        e.set(this, HkpUnaryAction::m_entity, Ptr::new(0));
    }
    e.set(this, HkpUnaryAction::m_entity, entity);
    e.call(ADD_REFERENCE, &args![entity]);
    let world = e.get(this, HkpUnaryAction::m_world);
    if world.addr() != 0 {
        let entity = e.get(this, HkpUnaryAction::m_entity);
        typed_call!(
            FAMILY,
            0x00c9_2bd0,
            crate::havok::hkpworld_e::add_entity_action(e, world, this.addr(), entity.addr())
        );
    }
}

// Typed from 00d2b260
pub fn hkp_unary_action_hkp_unary_action(
    e: &mut Engine,
    this: Ptr<HkpUnaryAction>,
    entity: Ptr,
    user_data: u32,
) -> Ptr<HkpUnaryAction> {
    e.set(this, HkpUnaryAction::m_user_data, user_data);
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), ACTION_VTABLE);
    e.mem.set_u32(this.addr() + 8, 0);
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.call(STRING_PTR_CONSTRUCTOR, &args![this.addr() + 0x14]);
    e.mem.set_u32(this.addr(), UNARY_ACTION_VTABLE);
    e.set(this, HkpUnaryAction::m_entity, entity);
    if entity.addr() != 0 {
        e.call(ADD_REFERENCE, &args![entity]);
    }
    this
}

// Typed from 00d2b2b0
pub fn hkp_unary_action_destructor(e: &mut Engine, this: Ptr<HkpUnaryAction>) {
    let entity = e.get(this, HkpUnaryAction::m_entity);
    e.mem.set_u32(this.addr(), UNARY_ACTION_VTABLE);
    if entity.addr() != 0 {
        e.call(REMOVE_REFERENCE, &args![entity]);
        e.set(this, HkpUnaryAction::m_entity, Ptr::new(0));
    }
    e.mem.set_u32(this.addr(), ACTION_VTABLE);
    typed_call!(
        FAMILY,
        0x00cb_0c00,
        crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(this.addr() + 0x14))
    );
    e.mem.set_u32(this.addr(), REFERENCED_OBJECT_VTABLE);
}

// Typed from 00d2b2f0
pub fn get_entities(e: &mut Engine, this: Ptr<HkpUnaryAction>, entities: Ptr) {
    let array = entities.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let entity = e.get(this, HkpUnaryAction::m_entity);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), entity.addr());
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
