use super::layouts::ConvexListShape;
use engine_core::prelude::*;
const SLOT_CONVERT_VERTEX_IDS: u32 = 0x3c;
fn child(e: &Engine, this: Ptr<ConvexListShape>, index: u32) -> u32 {
    let list = e.get(this, ConvexListShape::children);
    e.mem.u32(list.wrapping_add(index.wrapping_mul(4)))
}
fn tag_vertex(e: &mut Engine, vertex: u32, child_index: u32) {
    let w = e.mem.u32(vertex + 0xc);
    e.mem.set_u32(
        vertex + 0xc,
        ((w & 0xc0ff_ffff).wrapping_add(child_index << 8)) | 0x3f00_0000,
    );
}
const SLOT_FIRST_VERTEX: u32 = 0x34;
// Typed from 00d5e100
pub fn convert_vertex_ids_asks_the_child_named_by_the_high_byte(
    e: &mut Engine,
    this: Ptr<ConvexListShape>,
    ids: Ptr,
    count: i32,
    out: Ptr,
) {
    let mut id_address = ids.addr();
    let mut out_address = out.addr();
    let mut remaining = count;
    while remaining > 0 {
        let id = u32::from(e.mem.u16(id_address));
        let child_index = id >> 8;
        let low = id & 0xff;
        let target = child(e, this, child_index);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), low);
            e.vcall(
                target,
                SLOT_CONVERT_VERTEX_IDS,
                &args![slot, 1u32, out_address],
            );
        });
        tag_vertex(e, out_address, child_index);
        id_address = id_address.wrapping_add(2);
        out_address = out_address.wrapping_add(0x10);
        remaining -= 1;
    }
}

// Typed from 00d5e180
pub fn first_vertex_is_the_first_childs(e: &mut Engine, this: Ptr<ConvexListShape>, out: Ptr) {
    let first = child(e, this, 0);
    e.vcall(first, SLOT_FIRST_VERTEX, &args![out]);
}
