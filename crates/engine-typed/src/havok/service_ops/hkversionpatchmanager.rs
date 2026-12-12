use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dba1e0
pub fn allocates_the_object_and_sets_it_up(e: &mut Engine) -> Ptr {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![0x24u32]).u32();
    e.mem.set_u16(block.wrapping_add(4), 0x24);
    typed_call!(
        FAMILY,
        0x00db_8540,
        crate::havok::dispatch_ops::hkversionpatchmanager::sets_up_the_object_and_its_member(
            e,
            Ptr::new(block)
        )
    )
    .cast::<()>()
}
