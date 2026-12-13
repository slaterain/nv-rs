use engine_core::prelude::*;
const BASE_CONSTRUCT: u32 = 0x00c6_b910;
const CLASS_VTABLE: u32 = 0x0106_6b94;
const OBJECT_SIZE: u32 = 0x14;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
// Typed from 00c87fc0
pub fn builds_the_object_after_a_successful_allocation(e: &mut Engine) -> u32 {
    let block = e.call(HEAP_ALLOCATE, &args![OBJECT_SIZE]).u32();
    if block == 0 {
        return 0;
    }
    e.call(BASE_CONSTRUCT, &args![block]);
    e.mem.set_u32(block, CLASS_VTABLE);
    block
}
