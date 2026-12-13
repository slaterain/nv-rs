use engine_core::prelude::*;
const QUERY: u32 = 0x00df_6a60;
// Typed from 00df6b10
pub fn the_thunks_forward_to_the_query(e: &mut Engine, this: Ptr, object: Ptr) -> f32 {
    let slot = e.mem.u32(object.addr().wrapping_add(0xc));
    e.call(QUERY, &args![this.addr().wrapping_sub(4), slot])
        .f32()
}

// Typed from 00df6b30
pub fn the_thunks_forward_to_the_query_ov2(e: &mut Engine, this: Ptr, out: Ptr, slot: Ptr) -> Ptr {
    e.call(QUERY, &args![this.addr().wrapping_sub(8), slot]);
    e.mem.set_u8(out.addr(), 0);
    out
}
