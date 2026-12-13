use engine_core::prelude::*;
const CREATE_SEMAPHORE_A: u32 = 0x00fd_f0b4;
// Typed from 00d04350
pub fn hk_semaphore_hk_semaphore(e: &mut Engine, this: Ptr, initial: u32, maximum: u32) -> Ptr {
    let handle = e
        .call(CREATE_SEMAPHORE_A, &args![0u32, initial, maximum, 0u32])
        .u32();
    e.mem.set_u32(this.addr(), handle);
    this
}
