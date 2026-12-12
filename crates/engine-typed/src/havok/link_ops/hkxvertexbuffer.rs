use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DATA_ARRAYS: [(u32, u32, u32, u32); 5] = [
    (0x38, 0x58, 0, 1),
    (0x2c, 0x54, 1, 2),
    (0x20, 0x50, 2, 4),
    (0x14, 0x4c, 2, 4),
    (0x08, 0x48, 4, 0x10),
];
const DESCRIPTION_EQUALS: u32 = 0x00e3_dee0;
const MEM_COPY: u32 = 0x00cb_1260;
const MEM_SET: u32 = 0x00cb_1280;
// Typed from 00e3e030
pub fn hkx_vertex_buffer_copy_vertex(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
    source: i32,
    destination: i32,
) {
    let (base, other_base) = (this.addr(), other.addr());
    let same = e
        .call(DESCRIPTION_EQUALS, &args![base + 0x5c, other_base + 0x5c])
        .bool();
    e.with_stack(0x410, |e, counts| {
        let counts = counts.addr();
        e.call(MEM_SET, &args![counts, 0u32, 0x404u32]);
        if destination < e.mem.i32(base + 0x44) && source < e.mem.i32(other_base + 0x44) {
            if same {
                for (array, stride, _, _) in DATA_ARRAYS {
                    let size = e.mem.u32(base + stride);
                    if size > 0 {
                        let to = e.mem.u32(base + array);
                        let from = e.mem.u32(other_base + array);
                        e.call(MEM_COPY, &args![to, from, size]);
                    }
                }
            } else if e.mem.i32(base + 0x60) > 0 {
                let mut offset = 0u32;
                let mut index = 0;
                loop {
                    let element = e.mem.u32(base + 0x5c).wrapping_add(offset);
                    let usage = e.mem.u16(element + 6);
                    let slot = counts.wrapping_add(u32::from(usage) * 4);
                    let seen = e.mem.u32(slot);
                    let found = typed_call!(FAMILY,0x00e3_df60, crate::havok::dispatch_ops::hkxvertexbuffer::hkx_vertex_description_get_element_decl(e, Ptr::<()>::new(other_base + 0x5c), usage, seen as i32));
                    if found != 0 && e.mem.u16(element + 4) == e.mem.u16(found + 4) {
                        let seen = e.mem.u32(slot);
                        e.mem.set_u32(slot, seen.wrapping_add(1));
                        let mine =
                            e.call(0x00e3_dfb0, &args![this, element]).u32();
                        let theirs = e.call(0x00e3_e020, &args![other, found]).u32();
                        let size = match e.mem.u16(element + 4) {
                            1..=4 => 4,
                            5 => 8,
                            6 | 7 => 0x10,
                            _ => 0,
                        };
                        let to = e
                            .mem
                            .u32(element + 8)
                            .wrapping_mul(destination as u32)
                            .wrapping_add(mine);
                        let from = e
                            .mem
                            .u32(found + 8)
                            .wrapping_mul(source as u32)
                            .wrapping_add(theirs);
                        e.call(MEM_COPY, &args![to, from, size]);
                    }
                    offset = offset.wrapping_add(0xc);
                    index += 1;
                    if index >= e.mem.i32(base + 0x60) {
                        break;
                    }
                }
            }
        }
    });
}

// Typed from 00e3e670
pub fn hkx_vertex_buffer_copy(e: &mut Engine, this: Ptr, other: Ptr, resize: u8) {
    let (base, other_base) = (this.addr(), other.addr());
    let same = e
        .call(DESCRIPTION_EQUALS, &args![base + 0x5c, other_base + 0x5c])
        .bool();
    if resize != 0 {
        let count = e.mem.i32(other_base + 0x44);
        typed_call!(
            FAMILY,
            0x00e3_e3a0,
            crate::havok::service_ops::hkxvertexbuffer::hkx_vertex_buffer_set_num_vertices(
                e,
                this,
                count,
                Ptr::<()>::new(base + 0x5c)
            )
        );
    }
    if same {
        let mut count = e.mem.u32(other_base + 0x44);
        let mine = e.mem.u32(base + 0x44);
        if count >= mine {
            count = mine;
        }
        for (array, stride, _, _) in DATA_ARRAYS {
            let size = e.mem.u32(base + stride);
            if size > 0 {
                let to = e.mem.u32(base + array);
                let from = e.mem.u32(other_base + array);
                e.call(MEM_COPY, &args![to, from, size.wrapping_mul(count)]);
            }
        }
    } else {
        let mut index = 0u32;
        if e.mem.u32(other_base + 0x44) > 0 {
            loop {
                typed_call!(
                    FAMILY,
                    0x00e3_e030,
                    crate::havok::link_ops::hkxvertexbuffer::hkx_vertex_buffer_copy_vertex(
                        e,
                        this,
                        other,
                        index as i32,
                        index as i32
                    )
                );
                index = index.wrapping_add(1);
                if index >= e.mem.u32(other_base + 0x44) {
                    break;
                }
            }
        }
    }
}
