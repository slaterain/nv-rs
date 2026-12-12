use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BLOCK_COPY: u32 = 0x00d2_cb70;
// Typed from 00d27ec0
pub fn inserts_in_the_middle_without_growing(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    source: Ptr,
    count: u32,
) {
    let size = u32::from(e.mem.u16(this.addr() + 4));
    let new_size = size.wrapping_add(count);
    let tail = size.wrapping_sub(index);
    let capacity = u32::from(e.mem.u16(this.addr() + 6) & 0x3fff);
    if (capacity as i32) < (new_size as i32) {
        let doubled = capacity.wrapping_add(capacity);
        let target = if (new_size as i32) < (doubled as i32) {
            doubled
        } else {
            new_size
        };
        typed_call!(FAMILY,0x00d0_6c30, crate::havok::state_ops::support_91_grow_moves_the_elements_and_frees_an_owned_block::grow_moves_the_elements_and_frees_an_owned_block(e, this, target, 0x30u32));
    }
    let data = e.mem.u32(this.addr());
    let offset = index.wrapping_mul(0x30);
    let moved_to = data.wrapping_add(index.wrapping_add(count).wrapping_mul(0x30));
    e.call(
        BLOCK_COPY,
        &args![moved_to, data.wrapping_add(offset), tail.wrapping_mul(0x30)],
    );
    let data = e.mem.u32(this.addr());
    e.call(
        BLOCK_COPY,
        &args![data.wrapping_add(offset), source, count.wrapping_mul(0x30)],
    );
    e.mem.set_u16(
        this.addr() + 4,
        u16::from_le_bytes([new_size.to_le_bytes()[0], new_size.to_le_bytes()[1]]),
    );
}
