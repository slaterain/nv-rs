use engine_core::prelude::*;

// Typed from 00d68270
pub fn the_listener_calls_forward_this_plus_eight_or_zero_for_a_null_base(
    e: &mut Engine,
    this: Ptr,
    list: Ptr,
) -> u32 {
    let listener = if this.addr().wrapping_sub(0x20) != 0 {
        this.addr().wrapping_add(8)
    } else {
        0
    };
    e.call(0x00c9_3a20, &args![list, listener]).u32()
}

// Typed from 00d682a0
pub fn the_listener_calls_forward_this_plus_eight_or_zero_for_a_null_base_ov2(
    e: &mut Engine,
    this: Ptr,
    list: Ptr,
) -> u32 {
    let listener = if this.addr().wrapping_sub(0x20) != 0 {
        this.addr().wrapping_add(8)
    } else {
        0
    };
    e.call(0x00c9_1a20, &args![list, listener]).u32()
}
