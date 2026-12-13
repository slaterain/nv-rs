use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn append_vertex(e: &mut Engine, out: u32, allocator: u32, source: u32) {
    if e.mem.u32(out + 4) == e.mem.u32(out + 8) & 0x3fff_ffff {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(out),
                0x10u32 as i32
            )
        );
    }
    let slot = e
        .mem
        .u32(out + 4)
        .wrapping_mul(16)
        .wrapping_add(e.mem.u32(out));
    copy_vec(e, source, slot);
    let counted = e.mem.u32(out + 4).wrapping_add(1);
    e.mem.set_u32(out + 4, counted);
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00de1d70
pub fn hk_display_convex_get_wireframe_geometry(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    allocator: u32,
) {
    let block = e.mem.u32(this.addr() + 8);
    if block == 0 {
        return;
    }
    let mut record = e.mem.i32(block + 0x10).wrapping_sub(1);
    if record < 0 {
        return;
    }
    loop {
        let block = e.mem.u32(this.addr() + 8);
        let records = e.mem.u32(block + 0xc);
        let at = records.wrapping_add((record as u32).wrapping_mul(16));
        let first = e.mem.u32(at).wrapping_mul(16);
        let second = e.mem.u32(at + 4).wrapping_mul(16);
        let third = e.mem.u32(at + 8).wrapping_mul(16);
        for index in [first, second, first, third, second, third] {
            let vertices = e.mem.u32(e.mem.u32(this.addr() + 8));
            append_vertex(e, out.addr(), allocator, vertices.wrapping_add(index));
        }
        record = record.wrapping_sub(1);
        if record < 0 {
            break;
        }
    }
}
