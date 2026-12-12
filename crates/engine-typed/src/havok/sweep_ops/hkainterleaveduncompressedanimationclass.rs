use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn release_array(e: &mut Engine, array: u32, element_size: u32) {
    let alloc = allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            alloc,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00dfe360
pub fn hka_interleaved_uncompressed_animation_destructor(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    release_array(e, me + 0x34, 4);
    release_array(e, me + 0x28, 0x30);
    typed_call!(
        FAMILY,
        0x00df_b720,
        crate::havok::query_ops::hkawaveletcompressedanimationclass::hka_animation_destructor(
            e, this
        )
    );
}
