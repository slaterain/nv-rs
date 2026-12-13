use engine_core::prelude::*;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const LOCK_OWNER_MARK: u32 = 0x23df_4554;
const LOCK_STRUCTURE: u32 = 0x0126_81d4;
const LOCK_TLS_INDEX: u32 = 0x0126_81d8;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TLS_SET_VALUE: u32 = 0x00fd_f04c;
fn remove_references(e: &mut Engine, objects: u32, count: i32, stride: u32) {
    let mut cursor = objects;
    let mut remaining = count;
    while remaining > 0 {
        let object = e.mem.u32(cursor);
        e.call(REMOVE_REFERENCE_UNCHECKED, &args![object]);
        cursor = cursor.wrapping_add(stride);
        remaining -= 1;
    }
}
const REMOVE_REFERENCE_UNCHECKED: u32 = 0x00c9_03b0;
// Typed from 00c90740
pub fn without_the_lock_the_objects_are_released_directly(
    e: &mut Engine,
    objects: Ptr,
    count: i32,
    stride: u32,
) {
    let lock = e.global::<u32>(LOCK_STRUCTURE);
    if e.mem.u32(lock + 8) != 0 {
        let index: u32 = e.global(LOCK_TLS_INDEX);
        if e.call(TLS_GET_VALUE, &args![index]).u32() != LOCK_OWNER_MARK {
            count_main_lock();
            let index: u32 = e.global(LOCK_TLS_INDEX);
            if e.call(TLS_GET_VALUE, &args![index]).u32() == LOCK_OWNER_MARK {
                let holds = e.mem.u32(lock + 0xc);
                e.mem.set_u32(lock + 0xc, holds.wrapping_add(1));
            } else {
                e.call(ENTER_CRITICAL_SECTION, &args![lock + 0x18]);
                e.mem.set_u32(lock + 0xc, 1);
                let index: u32 = e.global(LOCK_TLS_INDEX);
                e.call(TLS_SET_VALUE, &args![index, LOCK_OWNER_MARK]);
            }
            remove_references(e, objects.addr(), count, stride);
            let holds = e.mem.u32(lock + 0xc).wrapping_sub(1);
            e.mem.set_u32(lock + 0xc, holds);
            if (holds as i32) <= 0 {
                let index: u32 = e.global(LOCK_TLS_INDEX);
                e.call(TLS_SET_VALUE, &args![index, 0u32]);
                e.call(LEAVE_CRITICAL_SECTION, &args![lock + 0x18]);
            }
            return;
        }
    }
    remove_references(e, objects.addr(), count, stride);
}
fn count_main_lock() {
    if engine_core::hitch::on() && !engine_core::real_threads::on_other_game_thread() {
        engine_core::hitch::one(engine_core::hitch::Count::HavokRefLocks);
    }
}
