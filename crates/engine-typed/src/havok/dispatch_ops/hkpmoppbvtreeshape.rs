use engine_core::prelude::*;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const VTABLE_BV_TREE_BASE: u32 = 0x010d_0d70;
const VTABLE_CONTAINER: u32 = 0x010c_6fd0;
const VTABLE_CONTAINER_BASE: u32 = 0x010c_6fb0;
const VTABLE_MOPP_SHAPE: u32 = 0x010d_0dac;
const VTABLE_REFERENCED: u32 = 0x0102_e388;
// Typed from 00d543e0
pub fn the_destructor_releases_the_child_only_when_there_is_one(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, VTABLE_MOPP_SHAPE);
    e.mem.set_u32(me + 0x30, VTABLE_CONTAINER);
    let child = e.mem.u32(me + 0x34);
    if child != 0 {
        e.call(REMOVE_REFERENCE, &args![child]);
    }
    e.mem.set_u32(me + 0x30, VTABLE_CONTAINER_BASE);
    let code = e.mem.u32(me + 0x14);
    e.mem.set_u32(me, VTABLE_BV_TREE_BASE);
    e.call(REMOVE_REFERENCE, &args![code]);
    e.mem.set_u32(me, VTABLE_REFERENCED);
}
