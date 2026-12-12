use engine_core::prelude::*;
fn word(e: &Engine, address: u32) -> u32 {
    e.mem.u32(address)
}
fn put(e: &mut Engine, address: u32, value: u32) {
    e.mem.set_u32(address, value);
}
// Typed from 00dd8750
pub fn hk_large_block_allocator_critical_free(e: &mut Engine, this: Ptr, block: Ptr, size: u32) {
    let header = block.addr().wrapping_sub(0x10);
    match word(e, header) {
        0 => {
            let server = word(e, this.addr() + 0x98);
            let rounded = size.wrapping_add(0x1f) & 0xffff_fff0;
            e.vcall(server, 0x28, &args![header, rounded]);
        }
        1 => {
            e.vcall(this.addr(), 8, &args![header]);
        }
        _ => {}
    }
}

// Typed from 00dd8a90
pub fn hk_large_block_allocator_get_allocated_size_with_overhead(
    e: &mut Engine,
    _this: Ptr,
    block: u32,
    _unused_2: u32,
) -> u32 {
    word(e, block.wrapping_sub(0xc)) & 0xffff_fffc
}

// Typed from 00dd8b60
pub fn the_heap_walk_visits_every_chunk_and_the_statistics_add_up(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    walk: Ptr,
) -> u32 {
    let result = out.addr();
    let walk = walk.addr();
    let chunk = word(e, walk);
    if chunk == 0 {
        e.mem.set_u8(result, 0);
        return result;
    }
    let chunk = chunk.wrapping_add(word(e, chunk + 4) & 0xffff_fffc);
    put(e, walk, chunk);
    if chunk == word(e, walk + 8) {
        let segment = word(e, word(e, walk + 4) + 4);
        if segment == this.addr() + 0xa4 {
            put(e, walk, 0);
            e.mem.set_u8(result, 0);
            return result;
        }
        put(e, walk + 4, segment);
        let first = word(e, segment + 0x10);
        put(e, walk, first);
        let end = word(e, segment + 0x14).wrapping_sub(0x10);
        put(e, walk + 8, end);
    }
    e.mem.set_u8(result, 1);
    result
}
