use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;
// Typed from 00df7a60
pub fn the_completion_adds_one_and_releases_the_semaphore(e: &mut Engine, this: Ptr) -> u32 {
    let mut eax = e.mem.u32(this.addr().wrapping_add(0x1c));
    if eax != 0 {
        eax = e.call(INTERLOCKED_EXCHANGE_ADD, &args![eax, 1u32]).u32();
    }
    let semaphore = e.mem.u32(this.addr().wrapping_add(0x10));
    if semaphore != 0 {
        eax = typed_call!(FAMILY,0x00d0_43c0, crate::havok::sdk::support_91_passes_the_semaphore_and_count_on::passes_the_semaphore_and_count_on(e, Ptr::new(semaphore), 1u32));
    }
    eax
}

// Typed from 00df7d00
pub fn the_copy_moves_exactly_the_listed_words(e: &mut Engine, source: Ptr, dest: Ptr) {
    for offset in [
        0x14u32, 0x1c, 0x10, 0x20, 0x24, 0x38, 0x28, 0x2c, 0x30, 0x3c, 0x34, 0x40,
    ] {
        let word = e.mem.u32(source.addr().wrapping_add(offset));
        e.mem.set_u32(dest.addr().wrapping_add(offset), word);
    }
}
