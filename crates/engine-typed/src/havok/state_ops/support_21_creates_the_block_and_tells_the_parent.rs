use engine_core::prelude::*;
const ATTACH_BLOCK: u32 = 0x00c9_ecb0;
const BLOCK_CONSTRUCT: u32 = 0x0056_e0b0;
const BLOCK_SIZE: u32 = 0x70;
fn aligned_allocate(e: &mut Engine, size: u32) -> u32 {
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let distance = 0x10 - (block.to_le_bytes()[0] & 0xf);
    let aligned = block.wrapping_add(u32::from(distance));
    e.mem.set_u8(aligned.wrapping_sub(1), distance);
    aligned
}
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00cc2a00
pub fn creates_the_block_and_tells_the_parent(e: &mut Engine, this: u32, created: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let missing = e.mem.u32(this + 0xc) == 0;
    e.mem.set_u8(created, u8::from(missing));
    if missing {
        let block = aligned_allocate(e, BLOCK_SIZE);
        e.call(BLOCK_CONSTRUCT, &args![block]);
        e.mem.set_u32(this + 0xc, block);
        if e.mem.u32(this + 8) != 0 {
            e.call(ATTACH_BLOCK, &args![this, block]);
        }
    }
    let answer = e.mem.u32(this + 0xc);
    e.mem.set_u32(word, saved);
    answer
}
