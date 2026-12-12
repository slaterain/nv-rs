use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VTABLE: u32 = 0x010c_acd0;
// Typed from 00d2c720
pub fn hk_thread_memory_hk_thread_memory(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    for word in 0..0x22u32 {
        e.mem.set_u32(base + 0xc + word * 4, 0);
    }
    typed_call!(
        FAMILY,
        0x00d2_c100,
        crate::havok::dispatch_ops::hkthreadmemory::the_tables_are_filled_from_the_sizes(e, this)
    );
    typed_call!(FAMILY,0x00d2_c3a0, crate::havok::dispatch_ops::hkthreadmemory::the_setter_stores_both_words_or_clears_the_first(e, this, 0, 8));
    this
}
