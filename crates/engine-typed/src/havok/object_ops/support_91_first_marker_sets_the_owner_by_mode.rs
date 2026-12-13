use engine_core::prelude::*;
const CRITICAL_SECTION: u32 = 0x0126_8794;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const NO_OWNER: u32 = 0xffff_fff1;
fn checks_on(e: &Engine, base: u32) -> bool {
    e.mem.u16(base + 4) >> 15 == 0
}
const THREAD_TOKEN: u32 = 0x00d8_7a40;
// Typed from 00cf6b50
pub fn first_marker_sets_the_owner_by_mode(e: &mut Engine, this: Ptr, mode: u32) {
    let base = this.addr();
    if !checks_on(e, base) {
        return;
    }
    let owner = e.mem.u32(base);
    let section: u32 = e.global(CRITICAL_SECTION);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    if owner == 0xffff_ffc1 || owner == 0xffff_ffe1 || owner == NO_OWNER {
        e.mem
            .set_u32(base, if mode != 1 { 0xffff_ffc1 } else { 0xffff_ffe1 });
    }
    let marks = e.mem.u16(base + 6);
    e.mem.set_u16(base + 6, marks << 1);
    let count = e.mem.u16(base + 4);
    e.mem.set_u16(base + 4, count.wrapping_add(1));
    let section: u32 = e.global(CRITICAL_SECTION);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}

// Typed from 00cf6bc0
pub fn take_marker_records_the_thread(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if !checks_on(e, base) {
        return;
    }
    let section: u32 = e.global(CRITICAL_SECTION);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let token = e.call(THREAD_TOKEN, &args![]).u32();
    let marks = e.mem.u16(base + 6);
    let count = e.mem.u16(base + 4);
    e.mem.set_u16(base + 4, count.wrapping_add(1));
    e.mem.set_u16(base + 6, (marks << 1) | 1);
    if e.mem.u32(base) == NO_OWNER {
        e.mem.set_u32(base, token);
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}

// Typed from 00cf6c10
pub fn ownership_check_compares_with_the_thread_token(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    if !checks_on(e, base) {
        return true;
    }
    let section: u32 = e.global(CRITICAL_SECTION);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let token = e.call(THREAD_TOKEN, &args![]).u32();
    let same = e.mem.u32(base) == token;
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    same
}

// Typed from 00cf6d30
pub fn checks_are_toggled_by_bit_fifteen(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if !checks_on(e, base) {
        e.mem.set_u32(base, NO_OWNER);
        e.mem.set_u16(base + 4, 0);
    }
}
