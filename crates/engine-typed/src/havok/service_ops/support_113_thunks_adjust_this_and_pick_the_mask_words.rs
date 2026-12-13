use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e45890
pub fn thunks_adjust_this_and_pick_the_mask_words(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    first: u32,
    second: u32,
) -> u32 {
    let first_mask = e.mem.u32(first.wrapping_add(0x1c));
    let second_mask = e.mem.u32(second.wrapping_add(0x1c));
    typed_call!(FAMILY,0x00e4_55f0, crate::havok::dispatch_ops::support_113_the_layer_filter_answers_its_out_pointer::the_layer_filter_answers_its_out_pointer(e, Ptr::<()>::new(this.addr().wrapping_sub(8)), out, first_mask, second_mask));
    out
}

// Typed from 00e458c0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn chain_thunk_walks_to_the_root_node(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    _unused_2: u32,
    node: u32,
    _unused_4: u32,
    object: u32,
    argument: u32,
) -> u32 {
    let against = e.vcall(object, 0x10, &args![argument]).u32();
    let mut root = node;
    loop {
        let parent = e.mem.u32(root.wrapping_add(0xc));
        if parent == 0 {
            break;
        }
        root = parent;
    }
    let layers = e.mem.u32(root.wrapping_add(0x1c));
    typed_call!(FAMILY,0x00e4_55f0, crate::havok::dispatch_ops::support_113_the_layer_filter_answers_its_out_pointer::the_layer_filter_answers_its_out_pointer(e, Ptr::<()>::new(this.addr().wrapping_sub(0xc)), out, layers, against));
    out
}

// Typed from 00e45910
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn two_object_thunk_asks_both_objects(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    first_object: u32,
    second_object: u32,
    first_argument: u32,
    second_argument: u32,
) -> u32 {
    let layers = e.vcall(first_object, 0x10, &args![first_argument]).u32();
    let against = e.vcall(second_object, 0x10, &args![second_argument]).u32();
    typed_call!(FAMILY,0x00e4_55f0, crate::havok::dispatch_ops::support_113_the_layer_filter_answers_its_out_pointer::the_layer_filter_answers_its_out_pointer(e, Ptr::<()>::new(this.addr().wrapping_sub(0xc)), out, layers, against));
    out
}

// Typed from 00e45950
pub fn holder_thunk_reads_the_word_at_0x20(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    holder: u32,
    _unused_3: u32,
    object: u32,
    argument: u32,
) -> u32 {
    let against = e.vcall(object, 0x10, &args![argument]).u32();
    let layers = e.mem.u32(holder.wrapping_add(0x20));
    typed_call!(FAMILY,0x00e4_55f0, crate::havok::dispatch_ops::support_113_the_layer_filter_answers_its_out_pointer::the_layer_filter_answers_its_out_pointer(e, Ptr::<()>::new(this.addr().wrapping_sub(0x10)), out, layers, against));
    out
}

// Typed from 00e45990
pub fn thunks_adjust_this_and_pick_the_mask_words_ov2(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    first: u32,
    second: u32,
) -> u32 {
    let first_mask = e.mem.u32(first.wrapping_add(0x24));
    let second_mask = e.mem.u32(second.wrapping_add(0x1c));
    typed_call!(FAMILY,0x00e4_55f0, crate::havok::dispatch_ops::support_113_the_layer_filter_answers_its_out_pointer::the_layer_filter_answers_its_out_pointer(e, Ptr::<()>::new(this.addr().wrapping_sub(0x14)), out, first_mask, second_mask));
    out
}
