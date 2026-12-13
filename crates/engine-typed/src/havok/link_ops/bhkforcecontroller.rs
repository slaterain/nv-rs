use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONTROLLER_RTTI: u32 = 0x0126_83f4;
const FIND_CONTROLLER: u32 = 0x00a5_c570;
const REMOVE_CONTROLLER: u32 = 0x00a5_c480;
// Typed from 00cb9650
pub fn bhk_force_controller_remove_force(e: &mut Engine, node: u32) {
    if node == 0 {
        return;
    }
    let controller = e.call(FIND_CONTROLLER, &args![node, CONTROLLER_RTTI]).u32();
    if controller != 0 {
        e.call(REMOVE_CONTROLLER, &args![node, controller]);
    }
    let parent = e.vcall(node, 0xc, &args![]).u32();
    if parent == 0 {
        return;
    }
    let mut index = 0u32;
    if e.mem.u16(parent + 0xa6) != 0 {
        loop {
            let children = e.mem.u32(parent + 0xa0);
            let child = e.mem.u32(children.wrapping_add(index * 4));
            typed_call!(
                FAMILY,
                0x00cb_9650,
                crate::havok::link_ops::bhkforcecontroller::bhk_force_controller_remove_force(
                    e, child
                )
            );
            let count = u32::from(e.mem.u16(parent + 0xa6));
            index += 1;
            if index >= count {
                break;
            }
        }
    }
}
