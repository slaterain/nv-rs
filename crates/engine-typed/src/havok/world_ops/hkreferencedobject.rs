use engine_core::prelude::*;
const LOCK_RECORD: u32 = 0x0126_81d4;
fn adjust_count(e: &mut Engine, this: Ptr, delta: u16) {
    let count = e.mem.u16(this.addr() + 6);
    e.mem.set_u16(this.addr() + 6, count.wrapping_add(delta));
}
fn count_main_lock() {
    if engine_core::hitch::on() && !engine_core::real_threads::on_other_game_thread() {
        engine_core::hitch::one(engine_core::hitch::Count::HavokRefLocks);
    }
}
fn lock_enter(e: &mut Engine, lock: u32) {
    let index = e.mem.u32(LOCK_TLS_INDEX);
    let owner = e.call(TLS_GET_VALUE, &args![index]).u32();
    if owner == OWNER_MARK {
        let depth = e.mem.u32(lock + 0xc);
        e.mem.set_u32(lock + 0xc, depth.wrapping_add(1));
        return;
    }
    e.call(ENTER_CRITICAL_SECTION, &args![lock + 0x18]);
    e.mem.set_u32(lock + 0xc, 1);
    let index = e.mem.u32(LOCK_TLS_INDEX);
    e.call(TLS_SET_VALUE, &args![index, OWNER_MARK]);
}
fn lock_leave(e: &mut Engine, lock: u32) {
    let depth = (e.mem.u32(lock + 0xc) as i32).wrapping_sub(1);
    e.mem.set_u32(lock + 0xc, depth as u32);
    if depth < 1 {
        let index = e.mem.u32(LOCK_TLS_INDEX);
        e.call(TLS_SET_VALUE, &args![index, 0u32]);
        e.call(LEAVE_CRITICAL_SECTION, &args![lock + 0x18]);
    }
}
fn needs_lock(e: &mut Engine, lock: u32) -> bool {
    if e.mem.u32(lock + 8) != 1 {
        return false;
    }
    let index = e.mem.u32(LOCK_TLS_INDEX);
    e.call(TLS_GET_VALUE, &args![index]).u32() != OWNER_MARK
}
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const LOCK_TLS_INDEX: u32 = 0x0126_81d8;
const OWNER_MARK: u32 = 0x23df_4554;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TLS_SET_VALUE: u32 = 0x00fd_f04c;
// Typed from 00c90510
pub fn add_reference_locks_only_when_enabled_and_not_owner(e: &mut Engine, this: Ptr) {
    if e.mem.u16(this.addr() + 4) == 0 {
        return;
    }
    let lock = e.mem.u32(LOCK_RECORD);
    if needs_lock(e, lock) {
        count_main_lock();
        lock_enter(e, lock);
        adjust_count(e, this, 1);
        lock_leave(e, lock);
    } else {
        adjust_count(e, this, 1);
    }
}

// Typed from 00c905b0
pub fn remove_reference_destroys_the_last_reference_without_locking(e: &mut Engine, this: Ptr) {
    if e.mem.u16(this.addr() + 4) == 0 {
        return;
    }
    if e.mem.u16(this.addr() + 6) == 1 {
        e.mem.set_u16(this.addr() + 6, 0);
        e.vcall(this.addr(), 0, &args![1u32]);
        return;
    }
    let lock = e.mem.u32(LOCK_RECORD);
    if needs_lock(e, lock) {
        count_main_lock();
        lock_enter(e, lock);
        adjust_count(e, this, 0xffff);
        lock_leave(e, lock);
    } else {
        adjust_count(e, this, 0xffff);
    }
}

// Typed from 00c90670
pub fn add_references(e: &mut Engine, objects: Ptr, count: i32, stride: u32) {
    let lock = e.mem.u32(LOCK_RECORD);
    let mut locked = false;
    if e.mem.u32(lock + 8) != 0 {
        let index = e.mem.u32(LOCK_TLS_INDEX);
        locked = e.call(TLS_GET_VALUE, &args![index]).u32() != OWNER_MARK;
    }
    if locked {
        count_main_lock();
        lock_enter(e, lock);
    }
    let mut cursor = objects.addr();
    let mut remaining = count;
    if remaining > 0 {
        loop {
            let object = e.mem.u32(cursor);
            e.call(0x00c9_03a0, &args![object]);
            cursor = cursor.wrapping_add(stride);
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    if locked {
        lock_leave(e, lock);
    }
}
