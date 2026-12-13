use super::enter_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HK_MOUSE_SPRING_CONSTRUCT: u32 = 0x00cb_b560;
const HK_SET_MAX_RELATIVE_FORCE: u32 = 0x00cb_b1b0;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn allocate_sized(e: &mut Engine, size: u32) -> u32 {
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

// Typed from 00c87260
pub fn bhk_mouse_spring_action_init(e: &mut Engine, this: Ptr, info: u32) {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let block = allocate_sized(e, 0x60);
    let hk_object = e.mem.u32(info + 4);
    let first = x87_quiet_bits(e.mem.u32(info + 0x30));
    let second = x87_quiet_bits(e.mem.u32(info + 0x34));
    let third = x87_quiet_bits(e.mem.u32(info + 0x3c));
    let force = x87_quiet_bits(e.mem.u32(info + 0x38));
    let action = e.with_stack(0x20, |e, vectors| {
        let second_vector = vectors.addr() + 0x10;
        for lane in 0..4 {
            let low = e.mem.u32(info + 0x10 + 4 * lane);
            let high = e.mem.u32(info + 0x20 + 4 * lane);
            e.mem.set_u32(vectors.addr() + 4 * lane, low);
            e.mem.set_u32(second_vector + 4 * lane, high);
        }
        e.call(
            HK_MOUSE_SPRING_CONSTRUCT,
            &args![
                block,
                vectors,
                second_vector,
                first,
                second,
                third,
                hk_object,
                0u32
            ],
        )
        .u32()
    });
    e.call(HK_SET_MAX_RELATIVE_FORCE, &args![action, force]);
    e.vcall(me, 0x8c, &args![action]);
    e.call(REMOVE_REFERENCE, &args![action]);
    e.vcall(me, 0xbc, &args![info]);
    e.mem.set_u32(word, saved);
}
