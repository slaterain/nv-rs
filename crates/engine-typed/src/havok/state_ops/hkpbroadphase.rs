use engine_core::prelude::*;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
// Typed from 00d97060
pub fn hkp_broad_phase_unlock_implementation(e: &mut Engine, this: Ptr) {
    let section = e.mem.u32(this.addr() + 0x10);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}
