use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00df8d60
pub fn wrapper_follows_the_signed_offset_and_returns_the_limit(
    e: &mut Engine,
    this: Ptr,
    entry: Ptr,
    _unused_1: u32,
) -> f32 {
    let offset = i32::from(e.mem.u8(entry.addr() + 5) as i8);
    let hit = entry.addr().wrapping_add(offset as u32);
    e.with_stack(4, |e, cell| {
        typed_call!(FAMILY,0x00df_8aa0, crate::havok::agent_ops::hkpcpuworldraycastjob::a_null_object_only_clears_the_output_byte(e, this, cell, Ptr::new(hit))).cast::<()>();
    });
    x87_quiet(e.mem.f32(this.addr() + 0x14))
}

// Typed from 00df8d90
pub fn wrapper_moves_this_back_four_and_returns_the_output_cell(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    hit: Ptr,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00df_8aa0,
        crate::havok::agent_ops::hkpcpuworldraycastjob::a_null_object_only_clears_the_output_byte(
            e,
            Ptr::<()>::new(this.addr().wrapping_sub(4)),
            out,
            hit
        )
    );
    out
}

// Typed from 00df8db0
pub fn wrapper_takes_the_entry_from_word_0x20(e: &mut Engine, this: Ptr, object: Ptr) -> f32 {
    let hit = e.mem.u32(object.addr() + 0x20);
    let state = Ptr::<()>::new(this.addr().wrapping_sub(8));
    e.with_stack(4, |e, cell| {
        typed_call!(FAMILY,0x00df_8aa0, crate::havok::agent_ops::hkpcpuworldraycastjob::a_null_object_only_clears_the_output_byte(e, state, cell, Ptr::new(hit))).cast::<()>();
    });
    x87_quiet(e.mem.f32(this.addr() + 0xc))
}

// Typed from 00df8dd0
pub fn wrapper_takes_the_entry_from_word_0xc(e: &mut Engine, this: Ptr, object: Ptr) -> f32 {
    let hit = e.mem.u32(object.addr() + 0xc);
    let state = Ptr::<()>::new(this.addr().wrapping_sub(0xc));
    e.with_stack(4, |e, cell| {
        typed_call!(FAMILY,0x00df_8aa0, crate::havok::agent_ops::hkpcpuworldraycastjob::a_null_object_only_clears_the_output_byte(e, state, cell, Ptr::new(hit))).cast::<()>();
    });
    x87_quiet(e.mem.f32(this.addr() + 8))
}
