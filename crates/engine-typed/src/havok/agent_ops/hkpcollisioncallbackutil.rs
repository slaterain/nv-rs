use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_ADDED: u32 = 0x010c_d2e8;
const WORLD_FIRE_ADDED: u32 = 0x00d0_0d40;
fn fire_callbacks(
    e: &mut Engine,
    constraint: Ptr,
    label: u32,
    world_fire: u32,
    entity_fire: impl Fn(&mut Engine, u32, u32),
) {
    profile_record(e, label);
    let data = e.mem.u32(constraint.addr() + 0xc);
    let kind = e.vcall(data, 0x20, &args![]).u32();
    if kind == 0xb {
        let manager = typed_call!(FAMILY,0x00d9_2820, crate::havok::dispatch_ops::hkpsimplecontactconstraintdata::hkp_simple_contact_constraint_data_get_simple_constraint_contact_mgr(e, Ptr::new(data))).addr();
        let entity_a = e.mem.u32(constraint.addr() + 0x14);
        let entity_b = e.mem.u32(constraint.addr() + 0x18);
        e.with_stack(0x10, |e, event| {
            e.mem.set_u32(event.addr(), 2);
            e.mem.set_u32(event.addr() + 4, entity_a);
            e.mem.set_u32(event.addr() + 8, entity_b);
            e.mem.set_u32(event.addr() + 0xc, manager);
            let world = e.mem.u32(entity_a + 8);
            e.call(world_fire, &args![world, event]);
            e.mem.set_u32(event.addr(), 0);
            entity_fire(e, entity_a, event.addr());
            e.mem.set_u32(event.addr(), 1);
            entity_fire(e, entity_b, event.addr());
        });
    }
    profile_record(e, LABEL_END);
}
const LABEL_END: u32 = 0x010c_41f8;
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
const LABEL_REMOVED: u32 = 0x010c_d2f8;
const WORLD_FIRE_REMOVED: u32 = 0x00d0_0de0;
// Typed from 00d0ae80
pub fn hkp_collision_callback_util_constraint_added_callback(
    e: &mut Engine,
    _this: u32,
    constraint: Ptr,
) {
    fire_callbacks(
        e,
        constraint,
        LABEL_ADDED,
        WORLD_FIRE_ADDED,
        |e, entity, event| {
            typed_call!(
                FAMILY,
                0x00cf_ffb0,
                crate::havok::scene_ops::hkpentitycallbackutil::contact_constraint_added_callback(
                    e,
                    Ptr::new(entity),
                    event
                )
            )
        },
    );
}

// Typed from 00d0af60
pub fn hkp_collision_callback_util_constraint_removed_callback(
    e: &mut Engine,
    _this: u32,
    constraint: Ptr,
) {
    fire_callbacks(
        e,
        constraint,
        LABEL_REMOVED,
        WORLD_FIRE_REMOVED,
        |e, entity, event| {
            typed_call!(
                FAMILY,
                0x00d0_0060,
                crate::havok::scene_ops::hkpentitycallbackutil::contact_constraint_removed_callback(
                    e,
                    Ptr::new(entity),
                    event
                )
            )
        },
    );
}
