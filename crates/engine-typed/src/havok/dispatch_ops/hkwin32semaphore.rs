use engine_core::prelude::*;
const CLOSE_HANDLE: u32 = 0x00fd_f07c;
const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
const RELEASE_SEMAPHORE: u32 = 0x00fd_f1b4;
// Typed from 00d04370
pub fn hk_semaphore_destructor(e: &mut Engine, this: Ptr) {
    let handle = e.mem.u32(this.addr());
    e.call(CLOSE_HANDLE, &args![handle]);
}

// Typed from 00d04380
pub fn hk_semaphore_acquire(e: &mut Engine, this: Ptr) {
    let handle = e.mem.u32(this.addr());
    e.call(WAIT_FOR_SINGLE_OBJECT, &args![handle, 0xffff_ffffu32]);
}

// Typed from 00d04390
pub fn hk_semaphore_release(e: &mut Engine, this: Ptr, count: u32) {
    let handle = e.mem.u32(this.addr());
    e.call(RELEASE_SEMAPHORE, &args![handle, count, 0u32]);
}
