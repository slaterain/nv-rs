use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn release_array(e: &mut Engine, this: Ptr, base: u32, element_size: u32) {
    let heap = allocator(e);
    let capacity = e.mem.u32(this.addr() + base + 8);
    e.mem.set_u32(this.addr() + base + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(this.addr() + base);
        e.vcall(
            heap,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(this.addr() + base, 0);
    e.mem.set_u32(this.addr() + base + 8, 0x8000_0000);
}
// Typed from 00e028e0
pub fn hk_relocation_info_destructor(e: &mut Engine, this: Ptr) {
    let map = e.mem.u32(this.addr() + 0x30);
    if map != 0 {
        typed_call!(
            FAMILY,
            0x00e0_29d0,
            crate::havok::dispatch_ops::hkrelocationinfo::hk_storage_string_map_clear(
                e,
                Ptr::new(map)
            )
        );
        typed_call!(
            FAMILY,
            0x00d8_77d0,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, Ptr::new(map))
        );
        let heap = allocator(e);
        e.vcall(heap, 8, &args![map, 0x10u32]);
    }
    release_array(e, this, 0x24, 8);
    release_array(e, this, 0x18, 8);
    release_array(e, this, 0x0c, 16);
    release_array(e, this, 0, 8);
}
