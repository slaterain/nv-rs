use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d2f240
pub fn keeps_the_constructors_answer_when_the_first_key_is_lower(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    let shape_a = e.mem.u32(body_a);
    let first = e.mem.u32(shape_a + 0x14);
    let shape_b = e.mem.u32(body_b);
    let second = e.mem.u32(shape_b + 0x14);
    let first_below = e.mem.i32(first + 0x24) < e.mem.i32(second + 0x24);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x40u32]).u32();
    e.mem.set_u16(block + 4, 0x40);
    let built = typed_call!(FAMILY,0x00d2_f220, crate::havok::sdk::hkpmoppagent::the_constructor_runs_the_base_constructor_and_sets_the_vtable(e, Ptr::new(block), manager)).addr();
    if first_below {
        return built;
    }
    e.mem.set_u32(block, 0x010c_e96c);
    block
}
