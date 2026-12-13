use super::layouts::BhkNiTriStripsShape;
use engine_core::prelude::*;
const HAVOK_RELEASE: u32 = 0x00c9_05b0;
const MESH_SHAPE_CONSTRUCT: u32 = 0x00ca_4bc0;
fn allocate_aligned(e: &mut Engine, size: u32) -> u32 {
    let raw = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let shift = 0x10 - (raw & 0xf) as u8;
    let block = raw.wrapping_add(u32::from(shift));
    e.mem.set_u8(block.wrapping_sub(1), shift);
    block
}
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
fn enter_context(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, THREAD_CONTEXT_VALUE);
    (word, previous)
}
const THREAD_CONTEXT: u32 = 0x2b4;
const THREAD_CONTEXT_VALUE: u32 = 0x10;
// Typed from 00ca6a80
pub fn bhk_ni_tri_strips_shape_init(e: &mut Engine, this: Ptr<BhkNiTriStripsShape>, argument: u32) {
    let (word, saved) = enter_context(e);
    let block = allocate_aligned(e, 0xc0);
    let shape = e.call(MESH_SHAPE_CONSTRUCT, &args![block, argument]).u32();
    e.vcall(this.addr(), 0x8c, &args![shape]);
    e.call(HAVOK_RELEASE, &args![shape]);
    e.vcall(this.addr(), 0xbc, &args![argument]);
    e.mem.set_u32(word, saved);
}
