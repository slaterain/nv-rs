use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const INFO_SIZE: u32 = 0x98;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SLOT_ALLOCATE: u32 = 4;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e40ec0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn append_footstep_analysis(
    e: &mut Engine,
    this: Ptr,
    count: u32,
    a: f32,
    b: f32,
    c: f32,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
) -> u32 {
    let t = this.addr();
    let allocator = router_allocator(e);
    let block = e.vcall(allocator, SLOT_ALLOCATE, &args![INFO_SIZE]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([INFO_SIZE.to_le_bytes()[0], INFO_SIZE.to_le_bytes()[1]]),
    );
    let object = typed_call!(
        FAMILY,
        0x00e4_0800,
        crate::havok::dispatch_ops::hkafootstepanalysisinfo::hka_footstep_analysis_info(
            e,
            Ptr::new(block),
            count,
            crate::havok::quiet(a),
            crate::havok::quiet(b),
            crate::havok::quiet(c),
            first,
            second,
            third,
            fourth,
            fifth
        )
    )
    .addr();
    if object != 0 {
        e.call(ADD_REFERENCE, &args![object]);
    }
    let array = t + 8;
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let slot = e
        .mem
        .u32(array)
        .wrapping_add(e.mem.u32(array + 4).wrapping_mul(4));
    if slot != 0 {
        if object != 0 {
            e.call(ADD_REFERENCE, &args![object]);
        }
        e.mem.set_u32(slot, object);
    }
    e.mem
        .set_u32(array + 4, e.mem.u32(array + 4).wrapping_add(1));
    e.call(REMOVE_REFERENCE, &args![object]);
    let last = e.mem.u32(
        e.mem
            .u32(array)
            .wrapping_add(e.mem.u32(t + 0xc).wrapping_mul(4))
            .wrapping_sub(4),
    );
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    last
}
