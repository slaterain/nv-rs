use engine_core::prelude::*;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00ccbb50
pub fn frees_the_three_blocks_in_order(e: &mut Engine, this: u32) {
    let (word, saved) = enter_scope(e);
    for offset in [4, 0xc] {
        let block = e.mem.u32(this + offset);
        if block != 0 {
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
        }
    }
    let aligned = e.mem.u32(this + 0x10);
    if aligned != 0 {
        let distance = u32::from(e.mem.u8(aligned.wrapping_sub(1)));
        e.call(
            MEMORY_DEALLOCATE,
            &args![MEMORY_MANAGER, aligned.wrapping_sub(distance)],
        );
    }
    e.mem.set_u32(word, saved);
}
