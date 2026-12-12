use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e4a040
pub fn hk_memory_mesh_shape_lock_section(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    flags: u32,
    out: Ptr,
) {
    let sections = e.mem.u32(this.addr() + 8);
    let section = (index << 5).wrapping_add(sections);
    let out = out.addr();
    let primitive_type = e.mem.u8(section + 8);
    e.mem.set_u8(out, primitive_type);
    let count = e.mem.u32(section + 0xc);
    e.mem.set_u32(out + 4, count);
    let primitive_type = u32::from(e.mem.u8(section + 8));
    let count = e.mem.u32(section + 0xc);
    let indices = typed_call!(
        FAMILY,
        0x00e6_0cb0,
        crate::havok::scalar::hk_mesh_primitive_util_calculate_num_indices(
            e,
            primitive_type,
            count
        )
    );
    e.mem.set_u32(out + 8, indices);
    let word = e.mem.u32(section + 0x18);
    e.mem.set_u32(out + 0xc, word);
    let flag_byte = e.mem.u8(section + 0x10);
    e.mem.set_u8(out + 0x14, flag_byte);
    let word = e.mem.u32(section + 0x1c);
    e.mem.set_u32(out + 0x10, word);
    let first = if flags & 2 != 0 {
        e.mem.u32(section)
    } else {
        0
    };
    e.mem.set_u32(out + 0x1c, first);
    e.mem.set_u32(out + 0x18, 0);
    if flags & 1 != 0 && e.mem.u8(section + 0x10) != 0 {
        let word = e.mem.u32(section + 0x14);
        e.mem.set_u32(out + 0x18, word);
    }
    let word = e.mem.u32(section + 4);
    e.mem.set_u32(out + 0x24, index);
    e.mem.set_u32(out + 0x20, word);
}
