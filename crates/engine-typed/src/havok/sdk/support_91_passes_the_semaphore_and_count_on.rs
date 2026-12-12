use engine_core::prelude::*;
const SEMAPHORE_RELEASE: u32 = 0x00d0_4390;
// Typed from 00d043c0
pub fn passes_the_semaphore_and_count_on(e: &mut Engine, semaphore: Ptr, count: u32) -> u32 {
    e.call(SEMAPHORE_RELEASE, &args![semaphore, count]).u32()
}
