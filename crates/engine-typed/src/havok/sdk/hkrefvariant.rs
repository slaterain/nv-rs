use engine_core::prelude::*;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const CLASS_FINDER_GLOBAL: u32 = 0x0126_9b10;
// Typed from 00d47770
pub fn hk_ref_variant_set(e: &mut Engine, this: Ptr, object: Ptr, _unused_2: u32) {
    if object.addr() != 0 {
        e.call(ADD_REFERENCE, &args![object]);
    }
    let held = e.mem.u32(this.addr());
    if held != 0 {
        e.call(REMOVE_REFERENCE, &args![held]);
    }
    e.mem.set_u32(this.addr(), object.addr());
}

// Typed from 00d477a0
pub fn hk_ref_variant_get_class(e: &mut Engine, this: Ptr) -> u32 {
    let held = e.mem.u32(this.addr());
    if held == 0 {
        return 0;
    }
    let finder = e.mem.u32(CLASS_FINDER_GLOBAL);
    e.vcall(finder, 0x10, &args![held]).u32()
}
