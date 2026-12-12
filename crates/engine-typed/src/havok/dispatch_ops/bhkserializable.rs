use super::layouts::BhkSerializable;
use engine_core::prelude::*;
const VSLOT_POST_INIT: u32 = 0xa4;
const VSLOT_SET_HK_OBJECT: u32 = 0x8c;
const CLONE_LOCK_SECTION: u32 = 0x0126_813c;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const VSLOT_CINFO_SIZE: u32 = 0xa8;
fn create_cinfo(e: &mut Engine, this: u32) -> (u32, u32) {
    e.with_stack(4, |e, created| {
        let cinfo = e.vcall(this, VSLOT_CREATE_CINFO, &args![created]).u32();
        (cinfo, e.mem.u32(created.addr()))
    })
}
const VSLOT_CREATE_CINFO: u32 = 0xb4;
// Typed from 00c876a0
pub fn bhk_serializable_kill(e: &mut Engine, this: Ptr<BhkSerializable>) {
    if e.get(this, BhkSerializable::phkObject).addr() != 0 {
        e.vcall(this.addr(), VSLOT_SET_HK_OBJECT, &args![0u32]);
    }
    e.vcall(this.addr(), VSLOT_POST_INIT, &args![1u32]);
}

// Typed from 00c876f0
pub fn bhk_serializable_clone_crit_lock(e: &mut Engine) {
    e.call(ENTER_CRITICAL_SECTION, &args![CLONE_LOCK_SECTION]);
}

// Typed from 00c87700
pub fn bhk_serializable_clone_crit_unlock(e: &mut Engine) {
    e.call(LEAVE_CRITICAL_SECTION, &args![CLONE_LOCK_SECTION]);
}

// Typed from 00c87710
pub fn bhk_serializable_load_c_info(e: &mut Engine, this: Ptr, stream: Ptr) -> u32 {
    let (cinfo, _) = create_cinfo(e, this.addr());
    let size = e.vcall(this.addr(), VSLOT_CINFO_SIZE, &args![]).u32();
    let file = e.mem.u32(stream.addr() + 0x24c);
    let read = e.mem.u32(file + 8);
    let count = e.call(read, &args![file, cinfo, size, 0u32, 0u32]).u32();
    let total = e.mem.u32(file + 4);
    e.mem.set_u32(file + 4, total.wrapping_add(count));
    size
}
