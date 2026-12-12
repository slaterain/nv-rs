use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DEFAULT_DAMPING: u32 = 0x0101_3ea4;
const DEFAULT_SPRING: u32 = 0x0101_e2bc;
const VTABLE: u32 = 0x010d_0994;

const ACTION_SIZE: u32 = 0x60;

const ENTITY_LINEAR_VELOCITY: u32 = 0x1b0;
const ENTITY_MOTION: u32 = 0xe0;
const ENTITY_TRANSFORM: u32 = 0xf0;
const MINUS_ONE: u32 = 0x0101_2054;
const PROFILE_BEGIN: u32 = 0x010d_09c0;
const SLOT_APPLY_IMPULSE: u32 = 0x50;
const TIME_SCALE: u32 = 0x010d_09b8;
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}

const PROFILE_END: u32 = 0x010c_41f8;
// Typed from 00d4d980
pub fn hkp_dashpot_action_constructor(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
) -> Ptr {
    let me = this.addr();
    typed_call!(
        FAMILY,
        0x00cf_4d80,
        crate::havok::service_ops::hkpbinaryaction::hkp_binary_action_construct(
            e, this, first, second, third
        )
    );
    let spring = e.mem.u32(DEFAULT_SPRING);
    e.mem.set_u32(me + 0x40, x87_quiet_bits(spring));
    e.mem.set_u32(me, VTABLE);
    let damping = e.mem.u32(DEFAULT_DAMPING);
    e.mem.set_u32(me + 0x44, x87_quiet_bits(damping));
    store_vec(e, me + 0x20, [0.0; 4]);
    store_vec(e, me + 0x30, [0.0; 4]);
    this
}

// Typed from 00d4d9d0
pub fn hkp_dashpot_action_clone(e: &mut Engine, this: Ptr, entities: u32, others: u32) -> u32 {
    let me = this.addr();
    if e.mem.u32(entities + 4) != 2 || e.mem.u32(others + 4) != 0 {
        return 0;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![ACTION_SIZE]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([ACTION_SIZE.to_le_bytes()[0], ACTION_SIZE.to_le_bytes()[1]]),
    );
    let data = e.mem.u32(entities);
    let (first, second) = (e.mem.u32(data), e.mem.u32(data + 4));
    let user = e.mem.u32(me + 0x10);
    typed_call!(
        FAMILY,
        0x00d4_d980,
        crate::havok::scene_ops::hkpdashpotaction::hkp_dashpot_action_constructor(
            e,
            Ptr::new(block),
            first,
            second,
            user
        )
    )
    .cast::<()>();
    for offset in [0x20, 0x30, 0x50] {
        let lanes = load_vec(e, me + offset);
        store_vec(e, block + offset, lanes);
    }
    for offset in [0x40, 0x44] {
        let bits = e.mem.u32(me + offset);
        e.mem.set_u32(block + offset, x87_quiet_bits(bits));
    }
    block
}

// Typed from 00d4da60
pub fn hkp_dashpot_action_apply_action(e: &mut Engine, this: Ptr, step_info: Ptr) {
    profile_record(e, PROFILE_BEGIN);
    let me = this.addr();
    let delta = e.mem.f32(step_info.addr() + 8);
    let (entity_a, entity_b) = (e.mem.u32(me + 0x18), e.mem.u32(me + 0x1c));
    let time_scale: f64 = e.global(TIME_SCALE);
    let scaled = crate::native::to_float(f64::from(delta) * time_scale);
    e.with_stack(0x30, |e, block| {
        let (world_b, world_a, reaction) = (block.addr(), block.addr() + 0x10, block.addr() + 0x20);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(world_a),
                Ptr::new(entity_a + ENTITY_TRANSFORM),
                Ptr::new(me + 0x20)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(world_b),
                Ptr::new(entity_b + ENTITY_TRANSFORM),
                Ptr::new(me + 0x30)
            )
        );
        let spring = e.mem.f32(me + 0x40);
        let spring_step = crate::native::to_float(f64::from(spring) * f64::from(scaled));
        let velocity_a = load_vec(e, entity_a + ENTITY_LINEAR_VELOCITY);
        let velocity_b = load_vec(e, entity_b + ENTITY_LINEAR_VELOCITY);
        let relative_velocity = zip_with(velocity_a, velocity_b, |p, q| p - q);
        let damping = e.mem.f32(me + 0x44);
        let damping_step = crate::native::to_float(f64::from(scaled) * f64::from(damping));
        let separation = zip_with(load_vec(e, world_a), load_vec(e, world_b), |p, q| p - q);
        let pull = separation.map(|lane| spring_step * lane);
        store_vec(e, me + 0x50, pull);
        let drag = relative_velocity.map(|lane| damping_step * lane);
        let impulse = zip_with(drag, pull, |p, q| p + q);
        store_vec(e, me + 0x50, impulse);
        let minus_one: f32 = e.global(MINUS_ONE);
        store_vec(e, reaction, impulse.map(|lane| minus_one * lane));
        typed_call!(
            FAMILY,
            0x00c9_c1d0,
            crate::havok::bodies::activate(e, Ptr::new(entity_a))
        );
        e.vcall(
            entity_a + ENTITY_MOTION,
            SLOT_APPLY_IMPULSE,
            &args![reaction, world_a],
        );
        typed_call!(
            FAMILY,
            0x00c9_c1d0,
            crate::havok::bodies::activate(e, Ptr::new(entity_b))
        );
        e.vcall(
            entity_b + ENTITY_MOTION,
            SLOT_APPLY_IMPULSE,
            &args![me + 0x50, world_b],
        );
    });
    profile_record(e, PROFILE_END);
}
