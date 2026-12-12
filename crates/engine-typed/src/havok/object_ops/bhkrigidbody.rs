use super::layouts::BhkRigidBody;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::types::BSSimpleList;
const WORLD_OBJECT_REGISTER_STREAMABLES: u32 = 0x00c8_5ac0;
const HAVOK_ERROR_OBJECT: u32 = 0x0126_8360;
const HAVOK_ERROR_SLOT_SET_ENABLED: u32 = 0x10;
const AABB_HIGH_FILL: u32 = 0x0101_7d00;
const AABB_LOW_FILL: u32 = 0x0104_ffb8;
const AABB_W_FILL: u32 = 0x0101_1d78;
const VSLOT_GET_TRANSFORM: u32 = 0xf4;
fn lock(e: &mut Engine, this: Ptr<BhkRigidBody>) {
    e.call(EMPTY_LOCK, &args![this]);
}
const EMPTY_LOCK: u32 = 0x00a2_9680;
fn construct_rigid_body(e: &mut Engine) -> u32 {
    let object = e.call(HEAP_ALLOCATE, &args![0x1cu32]).u32();
    if object == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, BHK_SERIALIZABLE_VTABLE);
    e.mem.set_u32(object + 0xc, 0);
    e.mem.set_u32(object + 0x10, 0);
    count_object(e, SERIALIZABLE_COUNT);
    e.mem.set_u32(object, BHK_ENTITY_VTABLE);
    count_object(e, ENTITY_COUNT);
    e.mem.set_u32(object, BHK_RIGID_BODY_VTABLE);
    e.mem.set_u32(object + 0x14, 0);
    e.mem.set_u32(object + 0x18, 0);
    count_object(e, RIGID_BODY_COUNT);
    object
}
const BHK_ENTITY_VTABLE: u32 = 0x0103_02bc;
const BHK_RIGID_BODY_VTABLE: u32 = 0x0103_01b4;
const BHK_SERIALIZABLE_VTABLE: u32 = 0x0103_0394;
const ENTITY_COUNT: u32 = 0x0126_81fc;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const RIGID_BODY_COUNT: u32 = 0x0126_81bc;
const SERIALIZABLE_COUNT: u32 = 0x0126_810c;
fn count_object(e: &mut Engine, counter: u32) {
    let count = e.mem.u32(counter);
    e.mem.set_u32(counter, count.wrapping_add(1));
}
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00c8d090
pub fn bhk_rigid_body_register_streamables(
    e: &mut Engine,
    this: Ptr<BhkRigidBody>,
    stream: u32,
) -> u8 {
    let registered = e
        .call(WORLD_OBJECT_REGISTER_STREAMABLES, &args![this, stream])
        .u8();
    if registered != 0 {
        let mut node = this.at(BhkRigidBody::ActionConstraint);
        loop {
            let item = e.get(node, BSSimpleList::m_item);
            if item == 0 {
                break;
            }
            e.vcall(item, 0x54, &args![stream]);
            node = Ptr::new(e.get(node, BSSimpleList::m_pkNext));
            if node.is_null() {
                break;
            }
        }
    }
    registered
}

// Typed from 00c8d440
pub fn bhk_rigid_body_set_havok_assert_state(e: &mut Engine, _unused_this: Ptr, state: u32) {
    let object = e.mem.u32(HAVOK_ERROR_OBJECT);
    let value = state & 0xff;
    for id in [0xf043_d534u32, 0xf02e_32e1, 0xf02e_32e2, 0xf021_32df] {
        e.vcall(object, HAVOK_ERROR_SLOT_SET_ENABLED, &args![id, value]);
    }
}

// Typed from 00c8e670
pub fn bhk_rigid_body_get_aabb(e: &mut Engine, this: Ptr<BhkRigidBody>, out: Ptr) {
    e.with_stack(0x60, |e, scratch| {
        let transform = scratch.addr();
        let low = transform + 0x40;
        let high = transform + 0x50;
        e.vcall(this.addr(), VSLOT_GET_TRANSFORM, &args![transform]);
        let mut shape = 0;
        let body = e.get(this, BhkRigidBody::phkObject);
        if !body.is_null() {
            lock(e, this);
            lock(e, this);
            shape = e.mem.u32(body.addr() + 0x10);
        }
        if shape != 0 {
            let tolerance = x87_quiet_bits(e.mem.u32(AABB_HIGH_FILL));
            e.vcall(shape, 0x1c, &args![transform, tolerance, out]);
            return;
        }
        let (low_fill, high_fill, w_fill) = (
            e.mem.u32(AABB_LOW_FILL),
            e.mem.u32(AABB_HIGH_FILL),
            e.mem.u32(AABB_W_FILL),
        );
        for (lane, value) in [low_fill, low_fill, low_fill, w_fill]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(
                low + 4 * u32::try_from(lane).expect("index fits in a game word"),
                value,
            );
        }
        for (lane, value) in [high_fill, high_fill, high_fill, w_fill]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(
                high + 4 * u32::try_from(lane).expect("index fits in a game word"),
                value,
            );
        }
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(e, out, Ptr::new(transform), Ptr::new(low))
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(out.addr() + 0x10),
                Ptr::new(transform),
                Ptr::new(high)
            )
        );
    });
}

// Typed from 00c8ed70
pub fn constructs_an_empty_rigid_body(e: &mut Engine) -> u32 {
    construct_rigid_body(e)
}

// Typed from 00c8f670
pub fn frees_the_property_array_and_the_block(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let allocator = memory_allocator(e);
    let base = this.addr();
    let capacity = e.mem.u32(base + 0x14);
    e.mem.set_u32(base + 0x10, 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & 0x3fff_ffff) * 8;
        let data = e.mem.u32(base + 0xc);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u32(base + 0x14, 0x8000_0000);
    if flags & 1 != 0 && base != 0 {
        let shift = u32::from(e.mem.u8(base - 1));
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, base - shift]);
    }
    this
}
