use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DEFAULT_INTERVAL: u32 = 0x010c_d364;
const DEFAULT_TIME: u32 = 0x010c_d368;
const VTABLE: u32 = 0x010c_d34c;
const LABEL_END: u32 = 0x0107_6f38;
const LABEL_FIRST: u32 = 0x010c_d380;
const LABEL_MAINTENANCE: u32 = 0x010c_d378;
const LABEL_NO_SPLIT: u32 = 0x010c_d36c;
fn pass_is_due(e: &Engine, this: u32, step: u32) -> bool {
    let interval = e.mem.f32(this + 0xc);
    let reached = e.mem.f32(step);
    interval <= reached
}
fn profile_start_record(e: &mut Engine, first: u32, second: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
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
const MINUS_ONE: u32 = 0x0101_2054;
const SLOT_TIME_MOVED: u32 = 0x38;
// Typed from 00d0b230
pub fn hkp_default_world_maintenance_mgr_init(e: &mut Engine, this: Ptr, world: Ptr) {
    let time = x87_quiet_bits(e.mem.u32(this.addr() + 8));
    let simulation = e.mem.u32(world.addr() + 8);
    e.mem.set_u32(simulation + 0x14, time);
    e.mem.set_u32(simulation + 0x18, time);
}

// Typed from 00d0b250
pub fn constructor_takes_its_defaults_from_the_data(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    let time = x87_quiet_bits(e.mem.u32(DEFAULT_TIME));
    e.mem.set_u32(me + 8, time);
    e.mem.set_u16(me + 6, 1);
    let interval = x87_quiet_bits(e.mem.u32(DEFAULT_INTERVAL));
    e.mem.set_u32(me + 0xc, interval);
    e.mem.set_u32(me, VTABLE);
    this
}

// Typed from 00d0b280
pub fn hkp_default_world_maintenance_mgr_perform_maintenance(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    step: Ptr,
) {
    profile_start_record(e, LABEL_FIRST, LABEL_MAINTENANCE);
    typed_call!(FAMILY,0x00cb_6f30, crate::havok::scene_ops::hkpworldoperationutil::hkp_world_operation_util_split_simulation_islands(e, world));
    if pass_is_due(e, this.addr(), step.addr()) {
        profile_record(e, LABEL_NO_SPLIT);
        typed_call!(FAMILY,0x00d0_b3e0, crate::havok::scene_ops::hkpdefaultworldmaintenancemgr::hkp_default_world_maintenance_mgr_reset_world_time(e, this, world, step));
    }
    profile_record(e, LABEL_END);
}

// Typed from 00d0b350
pub fn hkp_default_world_maintenance_mgr_perform_maintenance_no_split(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    step: Ptr,
) {
    profile_start_record(e, LABEL_FIRST, LABEL_NO_SPLIT);
    if pass_is_due(e, this.addr(), step.addr()) {
        typed_call!(FAMILY,0x00d0_b3e0, crate::havok::scene_ops::hkpdefaultworldmaintenancemgr::hkp_default_world_maintenance_mgr_reset_world_time(e, this, world, step));
    }
    profile_record(e, LABEL_END);
}

// Typed from 00d0b3e0
pub fn hkp_default_world_maintenance_mgr_reset_world_time(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    step: Ptr,
) {
    let (world, step) = (world.addr(), step.addr());
    let step_start = e.mem.f32(step);
    let step_end = e.mem.f32(step + 4);
    let delta = crate::native::to_float(f64::from(step_end) - f64::from(step_start));
    let time_bits = x87_quiet_bits(e.mem.u32(this.addr() + 8));
    e.mem.set_u32(world + 0x1d0, time_bits);
    let time = f32::from_bits(e.mem.u32(this.addr() + 8));
    e.mem.set_f32(
        world + 0x1d4,
        crate::native::to_float(f64::from(delta) + f64::from(time)),
    );
    e.mem.set_f32(world + 0x1d8, delta);
    e.mem.set_f32(
        world + 0x1dc,
        crate::native::to_float(1.0 / f64::from(delta)),
    );
    let moved =
        crate::native::to_float(f64::from(e.mem.f32(world + 0x1d0)) - f64::from(step_start));
    let simulation = e.mem.u32(world + 8);
    let sum = f64::from(moved) + f64::from(e.mem.f32(simulation + 0x14));
    e.mem
        .set_f32(simulation + 0x14, crate::native::to_float(sum));
    let start_bits = x87_quiet_bits(e.mem.u32(world + 0x1d0));
    e.mem.set_u32(simulation + 0x18, start_bits);
    let minus_one: f32 = e.global(MINUS_ONE);
    if minus_one != e.mem.f32(simulation + 0x20) {
        let sum = f64::from(e.mem.f32(simulation + 0x20)) + f64::from(moved);
        e.mem
            .set_f32(simulation + 0x20, crate::native::to_float(sum));
    }
    let mut index = 0u32;
    while (e.mem.i32(world + 0x2c)) > index as i32 {
        let island = e.mem.u32(e.mem.u32(world + 0x28) + 4 * index);
        let mut entity_index = 0u32;
        while e.mem.i32(island + 0x4c) > entity_index as i32 {
            let entity = e.mem.u32(e.mem.u32(island + 0x48) + 4 * entity_index);
            let sum = f64::from(moved) + f64::from(e.mem.f32(entity + 0x13c));
            e.mem.set_f32(entity + 0x13c, crate::native::to_float(sum));
            entity_index += 1;
        }
        let args_world_end = x87_quiet_bits(e.mem.u32(world + 0x1d4));
        let args_step_end = x87_quiet_bits(e.mem.u32(step + 4));
        let routine_word = e.mem.u32(world + 0x78);
        typed_call!(
            FAMILY,
            0x00cc_0ed0,
            crate::havok::sdk::hkpworldagentutil::hkp_world_agent_util_warp_time(
                e,
                Ptr::new(island),
                f32::from_bits(args_step_end),
                f32::from_bits(args_world_end),
                routine_word
            )
        );
        index += 1;
    }
    e.vcall(simulation, SLOT_TIME_MOVED, &args![moved]);
    let object = e.mem.u32(world + 0x78);
    for word in 0..4 {
        let value = e.mem.u32(world + 0x1d0 + 4 * word);
        e.mem.set_u32(step + 4 * word, value);
        e.mem.set_u32(object + 0x50 + 4 * word, value);
    }
}
