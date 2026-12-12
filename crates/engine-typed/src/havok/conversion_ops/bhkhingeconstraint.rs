use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
const DATA_SIZE: u32 = 0xb0;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
fn havok_allocate(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
// Typed from 00cbdb70
pub fn hk_hinge_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    context: u32,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let source = e.mem.u32(this.addr() + 4);
    let data = if data == 0 {
        let block = havok_allocate(e, DATA_SIZE);
        typed_call!(
            FAMILY,
            0x00cb_e7b0,
            crate::havok::scene_ops::hkphingeconstraintdata::hkp_hinge_constraint_data_construct(
                e,
                Ptr::new(block)
            )
        )
        .addr()
    } else {
        data
    };
    for offset in (0x20..0xa0).step_by(4) {
        let value = e.mem.u32(source + offset);
        e.mem.set_u32(data + offset, value);
    }
    let scale_bits = x87_quiet_bits(e.mem.u32(context + 0x10));
    if f32::from_bits(scale_bits) != 1.0 {
        typed_call!(
            FAMILY,
            0x00cb_d9e0,
            crate::havok::dispatch_ops::bhkragdollconstraint::hk_hinge_constraint_cinfo_apply_scale(
                e,
                f32::from_bits(scale_bits),
                Ptr::new(data)
            )
        );
    }
    let result = e.call(CINFO_CLONE_DATA, &args![this, data, context]).u32();
    e.mem.set_u32(word, saved);
    result
}
