use engine_core::prelude::*;
const SUB_OBJECT_1C: u32 = 0x1c;
// Typed from 00cd06e0
pub fn hk_free_list_memory_system_garbage_collect(e: &mut Engine, this: Ptr) {
    e.vcall(this.addr() + SUB_OBJECT_1C, 0x40, &args![]);
}
