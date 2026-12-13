use engine_core::prelude::*;
fn release_mark(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if !checks_on(e, base) {
        return;
    }
    let section: u32 = e.global(CRITICAL_SECTION);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let marks = e.mem.u16(base + 6);
    e.mem.set_u16(base + 6, marks >> 1);
    let count = e.mem.u16(base + 4).wrapping_add(0xffff);
    e.mem.set_u16(base + 4, count);
    if count == 0 {
        e.mem.set_u32(base, NO_OWNER);
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}
const CRITICAL_SECTION: u32 = 0x0126_8794;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const NO_OWNER: u32 = 0xffff_fff1;
fn checks_on(e: &Engine, base: u32) -> bool {
    e.mem.u16(base + 4) >> 15 == 0
}
// Typed from 00cf6c60
pub fn releasing_marks_clears_the_owner_at_zero_1(e: &mut Engine, this: Ptr) {
    release_mark(e, this);
}

// Typed from 00cf6cb0
pub fn releasing_marks_clears_the_owner_at_zero_2(e: &mut Engine, this: Ptr) {
    release_mark(e, this);
}
