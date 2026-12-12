use super::layouts::{BhkRagdollPenetrationUtil, ConstrainedSystem};
use engine_core::prelude::*;
const HEAP_FREE: u32 = 0x00aa_4060;
const HEAP_SINGLETON: u32 = 0x011f_6238;
const RAYCAST_INTERFACE_VTABLE: u32 = 0x010c_7304;
const BUDGET_SECONDS: u32 = 0x0126_82b4;
const FLOAT_TO_INT64: u32 = 0x00ec_62f6;
const GET_TIMER: u32 = 0x00aa_4d80;
const MILLISECONDS: u32 = 0x0101_7b70;
const RESET_DETECTION: u32 = 0x00d1_fa20;
const TICK_SCALE: u32 = 0x011a_c39c;
fn system_at(
    e: &Engine,
    this: Ptr<BhkRagdollPenetrationUtil>,
    index: u32,
) -> Ptr<ConstrainedSystem> {
    let data = e
        .get(this, BhkRagdollPenetrationUtil::pActiveSystems)
        .addr();
    Ptr::new(e.mem.u32(data + 4 * index))
}
const SIMPLE_ARRAY_REALLOC: u32 = 0x00cb_9ce0;
// Typed from 00ca0ca0
pub fn hka_ragdoll_raycast_interface_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.mem.set_u32(this.addr(), RAYCAST_INTERFACE_VTABLE);
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![HEAP_SINGLETON, this]);
    }
    this
}

// Typed from 00ca0cd0
pub fn restarting_detection_marks_every_system_and_resets_the_timer(
    e: &mut Engine,
    this: Ptr<BhkRagdollPenetrationUtil>,
) {
    let mut index = 0;
    while index < e.get(this, BhkRagdollPenetrationUtil::iActiveSystemsSize) {
        let system = system_at(e, this, index);
        e.set(system, ConstrainedSystem::bPenetrating, true);
        let system = system_at(e, this, index);
        let detector = e.get(system, ConstrainedSystem::pDetectionUtil);
        e.call(RESET_DETECTION, &args![detector]);
        index += 1;
    }
    let budget = e.global::<f32>(BUDGET_SECONDS);
    let milliseconds = e.global::<f64>(MILLISECONDS);
    let budget = crate::native::to_float(f64::from(x87_quiet(budget)) * milliseconds);
    let now = e.call(GET_TIMER, &args![]).u64();
    e.set(this, BhkRagdollPenetrationUtil::timerStart, now);
    let scale = e.global::<f32>(TICK_SCALE);
    let ticks = e
        .call(FLOAT_TO_INT64, &args![f64::from(scale) * f64::from(budget)])
        .u64();
    e.set(this, BhkRagdollPenetrationUtil::timerLimit, ticks);
}

// Typed from 00ca0e60
pub fn copying_an_array_resizes_the_target_and_copies_the_words(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
) {
    let source = this.addr();
    let target = target.addr();
    let count = e.mem.u32(source + 8);
    if count == 0 {
        let buffer = e.mem.u32(target + 4);
        if buffer != 0 {
            e.vcall(target, 8, &args![buffer]);
            e.mem.set_u32(target + 4, 0);
            e.mem.set_u32(target + 0xc, 0);
            e.mem.set_u32(target + 8, 0);
        }
    } else {
        let capacity = e.mem.u32(target + 0xc);
        if count > capacity {
            if capacity == 0 {
                let data = e.vcall(target, 4, &args![count]).u32();
                e.mem.set_u32(target + 4, data);
            } else {
                let size = e.mem.u32(target + 8);
                e.call(SIMPLE_ARRAY_REALLOC, &args![target, count, size]);
            }
            e.mem.set_u32(target + 0xc, count);
            e.mem.set_u32(target + 8, count);
        } else if count >= e.mem.u32(target + 8) {
            e.mem.set_u32(target + 8, count);
        } else {
            e.mem.set_u32(target + 8, count);
            if count <= capacity >> 2 {
                e.call(SIMPLE_ARRAY_REALLOC, &args![target, count, count]);
                e.mem.set_u32(target + 0xc, count);
            }
        }
    }
    let mut index = 0;
    while index < e.mem.u32(source + 8) {
        let item = e.mem.u32(e.mem.u32(source + 4) + 4 * index);
        let destination = e.mem.u32(target + 4);
        e.mem.set_u32(destination + 4 * index, item);
        index += 1;
    }
}
