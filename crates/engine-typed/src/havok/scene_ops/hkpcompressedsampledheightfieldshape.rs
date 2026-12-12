use engine_core::prelude::*;

// Typed from 00e49510
pub fn hkp_compressed_sampled_height_field_shape_calc_size_for_spu(
    e: &mut Engine,
    _unused_this: Ptr,
    _unused_1: u32,
    buffer_size: i32,
) -> u32 {
    let _ = e;
    if buffer_size >= 0x80 {
        0x80
    } else {
        u32::MAX
    }
}
