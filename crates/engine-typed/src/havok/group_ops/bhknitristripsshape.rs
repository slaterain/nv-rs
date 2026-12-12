use super::layouts::BhkNiTriStripsShape;
use engine_core::prelude::*;

// Typed from 00ca6780
pub fn bhk_ni_tri_strips_shape_load_c_info(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    stream: Ptr,
) -> u32 {
    let cinfo = e.with_stack(4, |e, created| {
        e.vcall(this.addr(), 0xb4, &args![created]).u32()
    });
    let mut size = e.vcall(this.addr(), 0xa8, &args![]).u32();
    let version = e.mem.u32(stream.addr() + 4);
    if version < 4 {
        size = size.wrapping_sub(0x10);
    }
    let io = e.mem.u32(stream.addr() + 0x24c);
    let read = e.mem.u32(io + 8);
    let count = e.call(read, &args![io, cinfo, size, 0u32, 0u32]).u32();
    let total = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, total.wrapping_add(count));
    if e.mem.u8(stream.addr() + 0x1e5) != 1 && version >= 4 {
        for offset in [0x20u32, 0x24, 0x28, 0x2c] {
            let word = e.mem.u32(cinfo + offset);
            e.mem.set_u32(cinfo + offset, word.swap_bytes());
        }
    }
    size
}
