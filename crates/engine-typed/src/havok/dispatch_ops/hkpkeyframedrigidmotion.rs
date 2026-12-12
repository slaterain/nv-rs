use engine_core::prelude::*;
const KEYFRAMED_MOTION_VTABLE: u32 = 0x010c_6bec;
const REFERENCED_OBJECT_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00d1dff0
pub fn hkp_keyframed_rigid_motion_destruct(e: &mut Engine, this: Ptr) {
    let held = e.mem.u32(this.addr() + 0x118);
    e.mem.set_u32(this.addr(), KEYFRAMED_MOTION_VTABLE);
    if held != 0 {
        e.call(REMOVE_REFERENCE, &args![held]);
    }
    e.mem.set_u32(this.addr(), REFERENCED_OBJECT_VTABLE);
}
