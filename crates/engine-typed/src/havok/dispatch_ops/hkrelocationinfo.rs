use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e029d0
pub fn hk_storage_string_map_clear(e: &mut Engine, this: Ptr) {
    let mut iterator = typed_call!(
        FAMILY,
        0x00d8_7410,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_iterator(e, this.cast())
    ) as u32;
    e.with_stack(4, |e, valid| {
        typed_call!(FAMILY,0x00d8_74b0, crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_is_valid(e, this.cast(), valid, iterator as i32));
        while e.mem.u8(valid.addr()) != 0 {
            let key = typed_call!(FAMILY,0x00d8_7430, crate::havok::state_ops::hkstringmap::hk_cached_hash_map_get_key(e, this.cast(), iterator as i32));
            let heap = allocator(e);
            typed_call!(FAMILY,0x00cb_1190, crate::havok::dispatch_ops::hkstring::frees_through_the_router_with_swapped_arguments(e, Ptr::new(key), heap));
            iterator = typed_call!(FAMILY,0x00d8_7480, crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_next(e, this.cast(), iterator as i32)) as u32;
            typed_call!(FAMILY,0x00d8_74b0, crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_is_valid(e, this.cast(), valid, iterator as i32));
        }
    });
    typed_call!(
        FAMILY,
        0x00d8_7760,
        crate::havok::record_ops::hkstringmap::hk_cached_hash_map_clear(e, this.cast())
    );
}
