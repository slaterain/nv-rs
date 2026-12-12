use super::enter_scope;
use super::push_viewer_string;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HK_SET_POSITIONS: u32 = 0x00d4_d410;
const HK_SPRING_CONSTRUCT: u32 = 0x00d4_d340;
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

const BINARY_GET_VIEWER_STRINGS: u32 = 0x00c8_ad40;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const SPRING_ACTION_RTTI: u32 = 0x0126_85b0;

// Typed from 00cc3050
pub fn bhk_spring_action_init(e: &mut Engine, this: Ptr, info: u32) {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let block = allocate_sized(e, 0x60);
    let first = e.mem.u32(info + 4);
    let second = e.mem.u32(info + 8);
    let action = e
        .call(HK_SPRING_CONSTRUCT, &args![block, first, second, 0u32])
        .u32();
    for (from, to) in [(0x34, 0x54), (0x38, 0x58), (0x30, 0x50)] {
        let bits = x87_quiet_bits(e.mem.u32(info + from));
        e.mem.set_u32(action + to, bits);
    }
    let flag = e.mem.u8(info + 0x3c);
    e.mem.set_u8(action + 0x5c, flag);
    let flag = e.mem.u8(info + 0x3d);
    e.mem.set_u8(action + 0x5d, flag);
    e.with_stack(0x20, |e, vectors| {
        let second_vector = vectors.addr() + 0x10;
        for lane in 0..4 {
            let low = e.mem.u32(info + 0x10 + 4 * lane);
            let high = e.mem.u32(info + 0x20 + 4 * lane);
            e.mem.set_u32(vectors.addr() + 4 * lane, low);
            e.mem.set_u32(second_vector + 4 * lane, high);
        }
        e.call(HK_SET_POSITIONS, &args![action, vectors, second_vector]);
    });
    e.vcall(me, 0x8c, &args![action]);
    e.call(REMOVE_REFERENCE, &args![action]);
    e.vcall(me, 0xbc, &args![info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00cc31c0
pub fn bhk_spring_action_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    e.call(BINARY_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(SPRING_ACTION_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    e.mem.set_u32(word, saved);
}
