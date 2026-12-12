use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn add_word(e: &mut Engine, at: u32, delta: u32) {
    let value = e.mem.u32(at).wrapping_add(delta);
    e.mem.set_u32(at, value);
}
// Typed from 00e09f80
pub fn a_leaf_comes_off_the_second_free_list_with_its_extents(
    e: &mut Engine,
    this: Ptr,
    parent: Ptr,
    items: Ptr,
) -> Ptr {
    let me = this.addr();
    let items_at = items.addr();
    let node = e.mem.u32(me + 0x18);
    let next = e.mem.u32(node);
    e.mem.set_u32(me + 0x18, next);
    add_word(e, me + 0x1c, 0xffff_ffff);
    e.mem.set_u8(node + 0x38, 0);
    e.mem.set_u8(node + 0x39, 0);
    e.mem.set_u32(node + 0x40, 0xffff_ffff);
    e.mem.set_u32(node + 0x5c, 0xffff_ffff);
    for offset in 0x3a..=0x3d {
        e.mem.set_u8(node + offset, 0);
    }
    e.mem.set_u8(node + 4, 1);
    e.mem.set_u32(node, parent.addr());
    let first = e.mem.u32(items_at);
    e.mem.set_u32(node + 0x60, first);
    typed_call!(FAMILY,0x00e0_98b0, crate::havok::dispatch_ops::hkpmoppdefaultsplitter::properties_give_the_ranges_of_the_keys_and_of_each_property(e, this, items, Ptr::new(node)));
    for axis in 0..3u32 {
        let mediator = e.mem.u32(me + 0x28);
        let descriptor = e.mem.u32(me + 0x34).wrapping_add(0x20 * axis);
        let primitives = e.mem.u32(items_at);
        let count = e.mem.u32(items_at + 4);
        let pair = node + 0xc + 8 * axis;
        e.vcall(
            mediator,
            0x1c,
            &args![descriptor, axis, primitives, count, pair, pair + 4],
        );
    }
    Ptr::new(node)
}
