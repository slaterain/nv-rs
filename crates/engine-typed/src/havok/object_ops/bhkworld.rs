use engine_core::prelude::*;
const HEAP_ALLOC: u32 = 0x00aa_3e40;
const HEAP_SINGLETON: u32 = 0x011f_6238;
const HEAP_FREE: u32 = 0x00aa_4060;
// Typed from 00c66170
pub fn bhk_memory_allocator_block_alloc(e: &mut Engine, _this: Ptr, size: u32) -> Ptr {
    let raw = e
        .call(HEAP_ALLOC, &args![HEAP_SINGLETON, size.wrapping_add(0x10)])
        .u32();
    let padding = 0x10 - (raw & 0xf);
    let aligned = raw.wrapping_add(padding);
    e.mem.set_u8(aligned - 1, padding.to_le_bytes()[0]);
    Ptr::new(aligned)
}

// Typed from 00c661a0
pub fn bhk_memory_allocator_block_free(e: &mut Engine, _this: Ptr, block: Ptr, _unused_1: u32) {
    if !block.is_null() {
        let padding = e.mem.u8(block.addr() - 1) as u32;
        e.call(
            HEAP_FREE,
            &args![HEAP_SINGLETON, block.addr().wrapping_sub(padding)],
        );
    }
}
