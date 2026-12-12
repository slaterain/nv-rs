use super::{load_vec_wrapping as load_vec, store_vec_wrapping as store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];

fn maxps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dest[lane] > source[lane] {
            dest[lane]
        } else {
            source[lane]
        }
    })
}
fn minps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dest[lane] < source[lane] {
            dest[lane]
        } else {
            source[lane]
        }
    })
}

// Typed from 00d9af30
pub fn an_inner_node_takes_the_union_of_its_children_and_tags_them(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    tag: u32,
    last: u32,
) {
    visit_an_inner_node_takes_the_union_of_its_children_and_tags_them(e, this, node, tag, last)
}

fn visit_an_inner_node_takes_the_union_of_its_children_and_tags_them(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    tag: u32,
    last: u32,
) {
    let this = this.addr();
    let flags = e.mem.u32(node + 0x28);
    e.mem.set_u32(node + 0x2c, last);
    if flags & 0x8000_0000 != 0 {
        return;
    }
    let manager = this.wrapping_add(0x1c);
    let first_index = e.mem.u32(node + 0x20);
    let first = typed_call!(
        FAMILY,
        0x00d9_a4c0,
        crate::havok::scalar::triangle_record_address(e, Ptr::new(manager), first_index)
    );
    let second_index = e.mem.u32(node + 0x24);
    let second = typed_call!(
        FAMILY,
        0x00d9_a4c0,
        crate::havok::scalar::triangle_record_address(e, Ptr::new(manager), second_index)
    );
    let word = (e.mem.u32(first + 0x28) & 0x8000_0000) | tag;
    e.mem.set_u32(first + 0x28, word);
    let word = (e.mem.u32(second + 0x28) & 0x8000_0000) | tag;
    e.mem.set_u32(second + 0x28, word);
    let first_index = e.mem.u32(node + 0x20);
    let second_index = e.mem.u32(node + 0x24);
    visit_an_inner_node_takes_the_union_of_its_children_and_tags_them(
        e,
        Ptr::new(this),
        first,
        first_index,
        second_index,
    );
    let second_index = e.mem.u32(node + 0x24);
    visit_an_inner_node_takes_the_union_of_its_children_and_tags_them(
        e,
        Ptr::new(this),
        second,
        second_index,
        last,
    );
    let second_min: Vec4 = load_vec(e, second);
    let first_min: Vec4 = load_vec(e, first);
    store_vec(e, node, minps(first_min, second_min));
    let second_max: Vec4 = load_vec(e, second + 0x10);
    let first_max: Vec4 = load_vec(e, first + 0x10);
    store_vec(e, node + 0x10, maxps(first_max, second_max));
}
