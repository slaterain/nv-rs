use super::{load_vec, store_vec};
use engine_core::prelude::*;

const QUATERNION_SET: u32 = 0x00cb_26e0;
const WRITE_ARRAY_FLOAT32: u32 = 0x00d6_0b00;

// Typed from 00dda740
pub fn hk_display_serialize_o_stream_write_transform(
    e: &mut Engine,
    this: Ptr,
    transform: u32,
) -> u32 {
    e.with_stack(0x80, |e, block| {
        let b = (block.addr() + 0xf) & !0xf;
        let row = load_vec(e, transform);
        store_vec(e, b + 0x30, row);
        for word in 0..4 {
            let value = e.mem.u32(transform + 0x30 + 4 * word);
            e.mem.set_u32(b + 0x10 + 4 * word, value);
        }
        let row = load_vec(e, transform + 0x10);
        store_vec(e, b + 0x40, row);
        let row = load_vec(e, transform + 0x20);
        store_vec(e, b + 0x50, row);
        e.call(QUATERNION_SET, &args![b + 0x20, b + 0x30]);
        e.call(WRITE_ARRAY_FLOAT32, &args![this, b + 0x10, 3u32]);
        e.call(WRITE_ARRAY_FLOAT32, &args![this, b + 0x20, 4u32])
            .u32()
    })
}
