use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn outermost_parent(e: &Engine, body: u32) -> u32 {
    let mut current = body;
    let mut next = e.mem.u32(current + 0xc);
    while next != 0 {
        current = next;
        next = e.mem.u32(current + 0xc);
    }
    current
}
// Typed from 00d42800
pub fn asks_both_shapes_with_the_outermost_parents(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    manager: u32,
) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x24u32]).u32();
    e.mem.set_u16(block + 4, 0x24);
    let object = typed_call!(
        FAMILY,
        0x00d4_2790,
        crate::havok::sdk::support_93_finds_the_ends_of_both_chains::finds_the_ends_of_both_chains(
            e,
            Ptr::new(block),
            body_a,
            body_b,
            manager
        )
    )
    .addr();
    if e.mem.u32(object + 0x1c) == 0x1d {
        let shape = e.mem.u32(body_a);
        let outer_b = outermost_parent(e, body_b);
        let outer_a = outermost_parent(e, body_a);
        e.vcall(shape, 0x2c, &args![outer_a, outer_b, input]);
        e.mem.set_u32(object + 0x14, shape);
    }
    if e.mem.u32(object + 0x20) == 0x1d {
        let shape = e.mem.u32(body_b);
        let outer_a = outermost_parent(e, body_a);
        let outer_b = outermost_parent(e, body_b);
        e.vcall(shape, 0x2c, &args![outer_b, outer_a, input]);
        e.mem.set_u32(object + 0x18, shape);
    }
    object
}
