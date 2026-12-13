use engine_core::prelude::*;
fn adjust_count(e: &mut Engine, this: Ptr, delta: u16) {
    let count = e.mem.u16(this.addr() + 6);
    e.mem.set_u16(this.addr() + 6, count.wrapping_add(delta));
}
const LOCK_RECORD: u32 = 0x0126_81d4;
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
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LOCK_TLS_INDEX: u32 = 0x0126_81d8;
const OWNER_MARK: u32 = 0x23df_4554;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TLS_SET_VALUE: u32 = 0x00fd_f04c;
fn lock_leave(e: &mut Engine, lock: u32) {
    let depth = (e.mem.u32(lock + 0xc) as i32).wrapping_sub(1);
    e.mem.set_u32(lock + 0xc, depth as u32);
    if depth < 1 {
        let index = e.mem.u32(LOCK_TLS_INDEX);
        e.call(TLS_SET_VALUE, &args![index, 0u32]);
        e.call(LEAVE_CRITICAL_SECTION, &args![lock + 0x18]);
    }
}
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
// Typed from 00c903a0
pub fn add_reference_lock_unchecked(e: &mut Engine, this: Ptr) {
    if e.mem.u16(this.addr() + 4) != 0 {
        adjust_count(e, this, 1);
    }
}

// Typed from 00c90490
pub fn lock_enter_takes_the_critical_section_once_and_recurses(e: &mut Engine) {
    let lock = e.mem.u32(LOCK_RECORD);
    lock_enter(e, lock);
}

// Typed from 00c904e0
pub fn lock_leave_releases_at_depth_zero(e: &mut Engine) {
    let lock = e.mem.u32(LOCK_RECORD);
    lock_leave(e, lock);
}
