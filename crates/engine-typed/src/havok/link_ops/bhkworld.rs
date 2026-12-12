use super::layouts::BhkWorld;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const GLOBAL_MULTITHREADED_SYSTEM: u32 = 0x0126_77d0;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const GLOBAL_ADD_PRELUDE_FLAG: u32 = 0x0126_77a1;
const REQUEST_CALLBACK_TABLE: u32 = 0x011a_fe88;
fn object_is_registered(e: &mut Engine, object: Ptr) -> bool {
    let record = e.call(OBJECT_RECORD, &args![object]).u32();
    record != 0 && e.mem.u32(record + 0xc) & 2 != 0
}
const OBJECT_RECORD: u32 = 0x00c4_3490;
const GLOBAL_ACQUIRE_FLAG: u32 = 0x0126_7b2c;
const GLOBAL_PARTIAL_FLUSH_DONE: u32 = 0x0126_77a2;
const GLOBAL_SCHEDULED_DEBUGGER: u32 = 0x0126_77cd;
const GLOBAL_STEP_DELTA: u32 = 0x0126_77ac;
const GLOBAL_STEP_FACTOR: u32 = 0x011a_c3a0;
const GLOBAL_STEP_LENGTH: u32 = 0x011a_fe68;
const GLOBAL_STEP_SCALE: u32 = 0x0126_7b38;
const GLOBAL_STEP_TIME: u32 = 0x011a_fe64;
const GLOBAL_UPDATING: u32 = 0x0126_77a0;
const GLOBAL_WORLD_FLOAT: u32 = 0x0126_77c4;
const GLOBAL_WORLD_INTEGER: u32 = 0x0126_77c8;
fn flush_entity_batch_partially(e: &mut Engine, this: Ptr<BhkWorld>) {
    if e.get(this, BhkWorld::iEntityBatchCount) >= 3000 {
        e.set(this, BhkWorld::iEntityBatchCount, 3000);
    }
    let count = e.get(this, BhkWorld::iEntityBatchCount);
    let limit = e.global::<u32>(GLOBAL_ENTITY_FLUSH_LIMIT);
    let take = count.min(limit);
    let remaining = count - take;
    let entities = e.get(this, BhkWorld::pEntityBatch).addr() + remaining * 4;
    e.call(0x00c6_74d0, &args![this.cast::<()>(), entities, take]);
    e.set(this, BhkWorld::iEntityBatchCount, remaining);
    e.set_global(GLOBAL_PARTIAL_FLUSH_DONE, 1u8);
}
fn hk_world(e: &mut Engine, this: Ptr) -> u32 {
    e.vcall(this.addr(), SLOT_GET_HK_WORLD, &[]).u32()
}
const GLOBAL_ENTITY_FLUSH_LIMIT: u32 = 0x011a_fe80;
const SLOT_GET_HK_WORLD: u32 = 0x94;
// Typed from 00c68de0
pub fn bhk_world_update_debugger(e: &mut Engine, this: Ptr<BhkWorld>) {
    let debugger = e.get(this, BhkWorld::pDebugger);
    if !debugger.is_null() {
        e.vcall(debugger.addr(), 0xc, &args![0.0f32]);
        let slot = e.global::<u32>(0x0126_835c);
        let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
        typed_call!(
            FAMILY,
            0x00cb_0da0,
            crate::havok::scalar::hk_monitor_stream_reset(e, Ptr::new(stream))
        );
        let system = e.global::<u32>(GLOBAL_MULTITHREADED_SYSTEM);
        let monitor = e.mem.u32(system + 0x18);
        if monitor != 0 {
            e.vcall(monitor, 0x24, &[]);
        }
    }
    e.call(0x00c6_88b0, &args![this]);
}

// Typed from 00c68ec0
pub fn conditional_visit_needs_a_record_with_bit_one(
    e: &mut Engine,
    object: Ptr,
    request: Ptr,
    callback: u32,
) -> bool {
    if object.is_null() {
        return false;
    }
    let record = e.call(0x00c4_3490, &args![object]).u32();
    if record == 0 || e.mem.u32(record + 0xc) & 2 == 0 {
        return false;
    }
    e.call(0x00c6_8900, &args![object, request, callback]);
    true
}

// Typed from 00c69e10
pub fn bhk_world_add_objects(
    e: &mut Engine,
    this: Ptr<BhkWorld>,
    object: Ptr,
    flag_a: u8,
    flag_b: u8,
    word: u32,
    skip_check: u8,
) -> bool {
    if object.is_null() {
        return false;
    }
    if skip_check == 0 && !object_is_registered(e, object) {
        return false;
    }
    e.set(this, BhkWorld::bAdded, true);
    e.with_stack(0x1c, |e, request| {
        let base = request.addr();
        e.mem.set_u32(base, this.addr());
        e.mem.set_u8(base + 4, flag_a);
        if e.global::<u8>(GLOBAL_ADD_PRELUDE_FLAG) != 0 {
            e.mem.set_u32(base + 8, 0xa);
            let callback = e.mem.u32(REQUEST_CALLBACK_TABLE + 0xa * 4);
            if callback != 0 {
                e.call(0x00c6_8900, &args![object, request, callback]);
            }
        }
        let attach = flag_b != 0 && e.mem.u32(object.addr() + 0x1c) != 0;
        e.mem.set_u32(base + 8, 0);
        e.mem.set_u32(base + 0xc, attach as u32);
        e.mem.set_u32(base + 0x10, word);
        e.mem.set_u32(base + 0x14, 0);
        e.mem.set_u32(base + 0x18, 1);
        let callback = e.mem.u32(REQUEST_CALLBACK_TABLE);
        if callback != 0 {
            e.call(0x00c6_8900, &args![object, request, callback]);
        }
    });
    true
}

// Typed from 00c6a810
pub fn bhk_world_set_debug_display(e: &mut Engine, this: Ptr<BhkWorld>, object: Ptr, enabled: u8) {
    e.mem.set_u8(this.addr() + 0x16, enabled);
    if !object.is_null() {
        let flag = e.get(this, BhkWorld::bDebugDisplay);
        e.with_stack(0x1c, |e, request| {
            let base = request.addr();
            e.mem.set_u32(base, 0);
            e.mem.set_u8(base + 4, 1);
            e.mem.set_u32(base + 8, 6);
            e.mem.set_u32(base + 0xc, flag as u32);
            let callback = e.mem.u32(REQUEST_CALLBACK_TABLE + 6 * 4);
            if callback != 0 {
                e.call(0x00c6_8900, &args![object, request, callback]);
            }
        });
    }
}

// Typed from 00c6ae70
pub fn bhk_world_update(e: &mut Engine, this: Ptr<BhkWorld>) -> bool {
    let _time = engine_core::hitch::span(engine_core::hitch::Count::HavokNsMain);
    e.set_global(GLOBAL_WORLD_FLOAT, 0.0f32);
    e.set_global(GLOBAL_UPDATING, 1u8);
    e.set_global(GLOBAL_WORLD_INTEGER, 0u32);
    let mut stepped = false;
    if e.get(this, BhkWorld::iEntityBatchCount) != 0 {
        if e.global::<u8>(GLOBAL_PARTIAL_FLUSH_DONE) == 0 {
            flush_entity_batch_partially(e, this);
        }
        e.call(0x00c6_7850, &args![this]);
        e.call(0x00c6_aac0, &args![this]);
    }
    if e.get(this, BhkWorld::bEnabled) && 0.0 < e.global::<f32>(GLOBAL_STEP_LENGTH) {
        let world = hk_world(e, this.cast());
        let multithreaded = e.mem.u32(world + 0xf0) == 3;
        if multithreaded {
            let system = e.global::<u32>(GLOBAL_MULTITHREADED_SYSTEM);
            let flag = e.global::<u8>(GLOBAL_ACQUIRE_FLAG) as u32;
            typed_call!(FAMILY,0x00cb_f6b0, crate::havok::link_ops::bhkmultithreadedsystem::bhk_multithreaded_system_acquire_mt_resources(e, Ptr::new(system), flag));
        }
        let scale = e.global::<f32>(GLOBAL_STEP_SCALE) as f64;
        let factor = e.global::<f32>(GLOBAL_STEP_FACTOR) as f64;
        e.set_global(GLOBAL_STEP_DELTA, crate::native::to_float(scale * factor));
        let step_time = e.global::<f32>(GLOBAL_STEP_TIME);
        e.call(0x00c6_a540, &args![this, step_time]);
        typed_call!(
            FAMILY,
            0x00c6_6a00,
            crate::havok::dispatch_ops::bhkworld::bhk_world_scale_solver_info(e, this.cast::<()>())
        );
        hk_world(e, this.cast());
        if e.mem.u32(world + 0x94) == 0 && e.mem.u8(world + 0x9c) == 0 {
            if e.mem.u32(world + 0x8c) != 0 {
                typed_call!(
                    FAMILY,
                    0x00c9_1120,
                    crate::havok::hkpworld_c::flush_pending_operations(e, Ptr::new(world))
                );
            }
            if e.mem.u32(world + 0xa4) == 1 && e.mem.u32(world + 0x90) != 0 {
                typed_call!(
                    FAMILY,
                    0x00c9_1140,
                    crate::havok::hkpworld_c::flush_body_operations(e, Ptr::new(world))
                );
            }
        }
        hk_world(e, this.cast());
        typed_call!(
            FAMILY,
            0x00c9_1020,
            crate::havok::hkpworld_a::current_time(e, Ptr::new(world))
        );
        let step_time = e.global::<f32>(GLOBAL_STEP_TIME);
        typed_call!(
            FAMILY,
            0x00c9_1040,
            crate::havok::hkpworld_c::set_simulation_time(e, Ptr::new(world), step_time)
        );
        typed_call!(
            FAMILY,
            0x00c9_1bd0,
            crate::havok::hkpworld_d::simulation_slot_18(e, Ptr::new(world))
        );
        while typed_call!(
            FAMILY,
            0x00c9_1060,
            crate::havok::hkpworld_c::simulation_test(e, Ptr::new(world))
        ) & 0xff
            == 0
        {
            typed_call!(
                FAMILY,
                0x00c9_1030,
                crate::havok::hkpworld_a::current_psi_time(e, Ptr::new(world))
            );
            let delta = e.global::<f32>(GLOBAL_STEP_DELTA);
            if multithreaded {
                let system = e.global::<u32>(GLOBAL_MULTITHREADED_SYSTEM);
                let first = e.mem.u32(system + 0x14);
                let second = e.mem.u32(system + 0x18);
                typed_call!(
                    FAMILY,
                    0x00c9_3ae0,
                    crate::havok::hkpworld_e::step_multithreaded(
                        e,
                        Ptr::new(world),
                        first,
                        second,
                        delta
                    )
                );
            } else {
                typed_call!(
                    FAMILY,
                    0x00c9_1b10,
                    crate::havok::hkpworld_e::step_delta_time(e, Ptr::new(world), delta)
                );
            }
        }
        let length = e.global::<f32>(GLOBAL_STEP_LENGTH);
        typed_call!(
            FAMILY,
            0x00c6_6e20,
            crate::havok::dispatch_ops::bhkworld::bhk_world_set_solver_value(
                e,
                this.cast(),
                length
            )
        );
        typed_call!(
            FAMILY,
            0x00c6_8de0,
            crate::havok::link_ops::bhkworld::bhk_world_update_debugger(e, this.cast())
        );
        stepped = true;
    }
    if e.get(this, BhkWorld::iEntityRemoveBatchCount) != 0 {
        e.call(0x00c6_7aa0, &args![this]);
    }
    if e.global::<u8>(GLOBAL_SCHEDULED_DEBUGGER) != 0 {
        e.call(0x00c6_a640, &args![this, 1]);
        e.set_global(GLOBAL_SCHEDULED_DEBUGGER, 0u8);
    }
    e.set_global(GLOBAL_UPDATING, 0u8);
    stepped
}
