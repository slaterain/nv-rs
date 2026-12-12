use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d632c0
pub fn builds_the_object_and_answers_its_second_base(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x54]).u32();
    e.mem.set_u16(block + 4, 0x54);
    let object = typed_call!(
        FAMILY,
        0x00d6_3280,
        crate::havok::sdk::hkpworldmemoryviewer::hkp_world_memory_viewer_construct(
            e,
            Ptr::new(block),
            0u32,
            Ptr::new(process_contexts)
        )
    )
    .addr();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}
