use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const OUT_OF_MEMORY_FLAG: u32 = 0x0126_9200;
const PROFILE_WATCH_DOG: u32 = 0x010c_cb6c;
const PROFILE_END: u32 = 0x010c_41f8;

fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00d01d20
pub fn hkp_world_memory_util_watch_heap_memory(e: &mut Engine, world: Ptr) {
    let w = world.addr();
    if typed_call!(
        FAMILY,
        0x00c9_3570,
        crate::havok::hkpworld_a::memory_watch_dog(e, Ptr::new(w))
    )
    .addr()
        == 0
    {
        return;
    }
    let watch_dog = typed_call!(
        FAMILY,
        0x00c9_3570,
        crate::havok::hkpworld_a::memory_watch_dog(e, Ptr::new(w))
    )
    .addr();
    let size = e.vcall(watch_dog, 0xc, &args![]).u32();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    if !e.vcall(allocator, 0x24, &args![size]).bool() {
        profile_record(e, PROFILE_WATCH_DOG);
        let watch_dog = typed_call!(
            FAMILY,
            0x00c9_3570,
            crate::havok::hkpworld_a::memory_watch_dog(e, Ptr::new(w))
        )
        .addr();
        e.vcall(watch_dog, 0x10, &args![w]);
        profile_record(e, PROFILE_END);
    }
    if e.global::<u32>(OUT_OF_MEMORY_FLAG) != 0 {
        typed_call!(
            FAMILY,
            0x00d8_8040,
            crate::havok::sdk::hkmemoryexceptiontestingutil::hk_set_out_of_memory_state(e, 0u32)
        );
    }
}
