use super::layouts::BhkPackedNiTriStripsShape;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HAVOK_RELEASE: u32 = 0x00c9_05b0;
fn enter_context(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, THREAD_CONTEXT_VALUE);
    (word, previous)
}
const THREAD_CONTEXT: u32 = 0x2b4;
const THREAD_CONTEXT_VALUE: u32 = 0x10;
fn havok_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00ca5870
pub fn bhk_packed_ni_tri_strips_shape_init(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    argument: u32,
) {
    let (word, saved) = enter_context(e);
    let allocator = havok_allocator(e);
    let block = e.vcall(allocator, 4, &args![0xb0u32]).u32();
    e.mem.set_u16(block + 4, 0xb0);
    let shape = typed_call!(FAMILY,0x00ca_39f0, crate::havok::state_ops::hkpackednitristripsshape::hk_packed_ni_tri_strips_shape_hk_packed_ni_tri_strips_shape(e, block, argument));
    e.vcall(this.addr(), 0x8c, &args![shape]);
    e.call(HAVOK_RELEASE, &args![shape]);
    e.vcall(this.addr(), 0xbc, &args![argument]);
    e.mem.set_u32(word, saved);
}
