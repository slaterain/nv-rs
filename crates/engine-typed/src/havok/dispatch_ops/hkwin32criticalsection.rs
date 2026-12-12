use engine_core::prelude::*;
const INITIALIZE_CRITICAL_SECTION_AND_SPIN_COUNT: u32 = 0x00fd_f130;
// Typed from 00cf6da0
pub fn hk_critical_section_hk_critical_section(e: &mut Engine, this: Ptr, spin_count: u32) -> Ptr {
    e.call(
        INITIALIZE_CRITICAL_SECTION_AND_SPIN_COUNT,
        &args![this, spin_count],
    );
    this
}
