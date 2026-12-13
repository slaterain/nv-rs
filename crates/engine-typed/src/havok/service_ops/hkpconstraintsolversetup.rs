use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn buffer_size_of(e: &mut Engine, state: Ptr) -> u32 {
    e.with_stack(0x80, |e, record| {
        let at = record.addr();
        e.mem.set_u32(at + 0xc, 1);
        e.mem.set_u32(at + 0x10, 1);
        e.mem.set_u32(at + 0x64, 0x8000_0000);
        let size = typed_call!(
            FAMILY,
            0x00d8_83c0,
            crate::havok::dispatch_ops::hkpconstraintsolversetup::calc_buffer_offsets_for_solve(
                e, state, 0, 0, record
            )
        );
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = e.mem.u32(at + 0x64);
        if capacity as i32 >= 0 {
            let allocator = e.mem.u32(router + 0x10);
            let data = e.mem.u32(at + 0x5c);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        size
    })
}
// Typed from 00d889f0
pub fn calc_buffer_size(e: &mut Engine, state: Ptr) -> u32 {
    buffer_size_of(e, state)
}

// Typed from 00d88aa0
pub fn calc_buffer_size_answers_the_lane_offset_for_base_zero_without_freeing(
    e: &mut Engine,
    state: Ptr,
) -> u32 {
    buffer_size_of(e, state)
}
