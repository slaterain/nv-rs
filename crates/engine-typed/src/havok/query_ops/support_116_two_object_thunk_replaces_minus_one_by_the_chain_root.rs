use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn chain_root_value(e: &Engine, node: u32) -> u32 {
    let mut root = node;
    loop {
        let parent = e.mem.u32(root.wrapping_add(0xc));
        if parent == 0 {
            break;
        }
        root = parent;
    }
    e.mem.u32(root.wrapping_add(0x1c))
}
// Typed from 00e48ae0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn two_object_thunk_replaces_minus_one_by_the_chain_root(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    _unused_2: u32,
    first_node: u32,
    second_node: u32,
    first_object: u32,
    second_object: u32,
    first_argument: u32,
    second_argument: u32,
) -> u32 {
    let mut first = e.vcall(first_object, 0x10, &args![first_argument]).u32();
    if first == u32::MAX {
        first = chain_root_value(e, first_node);
    }
    let mut second = e.vcall(second_object, 0x10, &args![second_argument]).u32();
    if second == u32::MAX {
        second = chain_root_value(e, second_node);
    }
    typed_call!(FAMILY,0x00e4_8830, crate::havok::dispatch_ops::support_116_destructor_frees_an_owned_block_only::the_group_filter_answers_its_out_pointer(e, Ptr::<()>::new(this.addr().wrapping_sub(0xc)), out, first, second));
    out
}
