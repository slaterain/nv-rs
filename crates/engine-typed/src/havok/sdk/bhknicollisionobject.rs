use engine_core::prelude::*;
const WORLD_OBJECT_SET_FLAG: u32 = 0x00c8_5d20;
// Typed from 00c6c0e0
pub fn world_object_flag_call_needs_a_collision_object_with_a_world_object(
    e: &mut Engine,
    node: Ptr,
    flag: u32,
) {
    let collision = e.mem.u32(node.addr() + 0x1c);
    if collision != 0 {
        let as_collision = e.vcall(collision, 0x38, &args![]).u32();
        if as_collision != 0 {
            let body = e.mem.u32(as_collision + 0x10);
            if body != 0 {
                e.call(WORLD_OBJECT_SET_FLAG, &args![body, flag]);
            }
        }
    }
}
