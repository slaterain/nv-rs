use engine_core::prelude::*;
const QUERY: u32 = 0x00df_6a60;
// Typed from 00df6a30
pub fn the_getter_reads_the_float_behind_the_inner_object(e: &mut Engine, this: Ptr) -> f32 {
    let inner = e.mem.u32(this.addr().wrapping_add(8));
    x87_quiet(e.mem.f32(inner.wrapping_add(4)))
}

// Typed from 00df6af0
pub fn the_thunks_forward_to_the_query(
    e: &mut Engine,
    this: Ptr,
    object: Ptr,
    _unused_2: u32,
) -> f32 {
    let shift = i32::from(e.mem.u8(object.addr().wrapping_add(5)) as i8);
    let adjusted = object.addr().wrapping_add(shift as u32);
    e.call(QUERY, &args![this, adjusted]).f32()
}
