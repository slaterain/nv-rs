use engine_core::prelude::*;
const BASE_VTABLE: u32 = 0x010d_7c10;
const OPERATOR_DELETE: u32 = 0x0040_1030;
fn put(e: &mut Engine, address: u32, value: u32) {
    e.mem.set_u32(address, value);
}
fn word(e: &Engine, address: u32) -> u32 {
    e.mem.u32(address)
}
// Typed from 00dd7de0
pub fn hk_free_list_allocator_server_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.mem.set_u32(this.addr(), BASE_VTABLE);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00dd8700
pub fn hk_large_block_allocator_critical_alloc(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    let rounded = size.wrapping_add(0x1f) & 0xffff_fff0;
    let block = e.vcall(this.addr(), 4, &args![rounded]).u32();
    if block != 0 {
        put(e, block, 1);
        return block + 0x10;
    }
    let server = word(e, this.addr() + 0x98);
    let block = e.vcall(server, 0x24, &args![rounded]).u32();
    if block != 0 {
        put(e, block, 0);
        return block + 0x10;
    }
    0
}

// Typed from 00dd8a80
pub fn hk_large_block_allocator_get_allocated_size(
    e: &mut Engine,
    _this: Ptr,
    block: u32,
    _unused_2: u32,
) -> u32 {
    (word(e, block.wrapping_sub(0xc)) & 0xffff_fffc).wrapping_sub(0x10)
}

// Typed from 00dd8b20
pub fn the_heap_walk_visits_every_chunk_and_the_statistics_add_up(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) {
    let base = this.addr();
    let top = word(e, base + 0x10);
    let size = word(e, base + 0x14);
    put(e, top + 4, size | 1);
    let segment = word(e, base + 0xa8);
    if segment == base + 0xa4 {
        put(e, out.addr(), 0);
        return;
    }
    let first = word(e, segment + 0x10);
    put(e, out.addr() + 4, segment);
    let end = word(e, segment + 0x14).wrapping_sub(0x10);
    put(e, out.addr(), first);
    put(e, out.addr() + 8, end);
}
