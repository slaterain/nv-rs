use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REMOVE_CONSTRAINT_IMMEDIATELY: u32 = 0x00cb_3dd0;
const PIVOT_B: u32 = 0x00d8_4d30;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for word in 0..4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
const ADD_MODIFIER: u32 = 0x00d2_7960;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
// Typed from 00cf3090
pub fn entity_removed_callback(e: &mut Engine, this: Ptr, entity: Ptr) {
    if e.mem.u32(this.addr() + 8) != 0 {
        let world = e.mem.u32(entity.addr() + 8);
        e.call(REMOVE_CONSTRAINT_IMMEDIATELY, &args![world, this, 1u32]);
    }
}

// Typed from 00cf3c90
pub fn transform_pivots(e: &mut Engine, this: Ptr, first_out: Ptr, second_out: Ptr) {
    let data = e.mem.u32(this.addr() + 0xc);
    e.with_stack(0x20, |e, vectors| {
        let first = typed_call!(FAMILY,0x00d8_4ca0, crate::havok::sdk::support_96_locators_follow_both_kinds_of_wrapper::locators_follow_both_kinds_of_wrapper(e, data));
        copy_vector(e, first, vectors.addr());
        let second = e.call(PIVOT_B, &args![data]).u32();
        copy_vector(e, second, vectors.addr() + 0x10);
        let first_entity = e.mem.u32(this.addr() + 0x14);
        let second_entity = e.mem.u32(this.addr() + 0x18);
        let second_transform = e.mem.u32(second_entity + 0x18);
        let first_transform = e.mem.u32(first_entity + 0x18);
        typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, first_out, Ptr::new(first_transform), vectors));
        typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, second_out, Ptr::new(second_transform), Ptr::new(vectors.addr() + 0x10)));
    });
}

// Typed from 00cf3d00
pub fn set_modifier_vectors(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    let found = typed_call!(
        FAMILY,
        0x00d2_77c0,
        crate::havok::sdk::hkpworldconstraintutil::hkp_world_constraint_util_find_modifier(
            e, this, 0x18u32
        )
    );
    if found != 0 {
        copy_vector(e, first.addr(), found + 0x20);
        copy_vector(e, second.addr(), found + 0x30);
        return;
    }
    let allocator = memory_allocator(e);
    let record = e.vcall(allocator, 4, &args![0x40u32]).u32();
    if record != 0 {
        e.mem.set_u16(record, 0x18);
        e.mem.set_u16(record + 0x10, 0x40);
    }
    copy_vector(e, first.addr(), record + 0x20);
    copy_vector(e, second.addr(), record + 0x30);
    let owner = e.mem.u32(this.addr() + 8);
    e.call(ADD_MODIFIER, &args![this, owner, record]);
}

// Typed from 00cf3f40
pub fn construct_empty_instance(e: &mut Engine, this: Ptr, priority: u8) -> Ptr {
    let at = this.addr();
    e.mem.set_u32(at, 0x010c_c040);
    e.mem.set_u32(at + 8, 0);
    e.mem.set_u32(at + 0x10, 0);
    e.mem.set_u16(at + 6, 1);
    e.mem.set_u8(at + 0x1c, priority);
    e.mem.set_u8(at + 0x1d, 1);
    e.mem.set_u8(at + 0x1e, 0);
    e.mem.set_u32(at + 0x20, 0);
    e.mem.set_u16(at + 0x24, 0);
    e.mem.set_u16(at + 0x26, 0x8000);
    e.call(STRING_PTR_CONSTRUCT, &args![at + 0x28]);
    e.mem.set_u32(at + 0x2c, 0);
    e.mem.set_u32(at + 0x30, 0);
    e.mem.set_u32(at + 0x34, 0xffff_fff0);
    this
}
