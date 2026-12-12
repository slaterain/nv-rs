use engine_core::prelude::*;

// Typed from 00d34d80
pub fn hands_the_floats_through_the_x87_stack(
    e: &mut Engine,
    _unused_0: u32,
    first: u32,
    second: f32,
    third: f32,
    fourth: u32,
) -> u32 {
    e.call(
        0x00da_35f0,
        &args![first, x87_quiet(second), x87_quiet(third), fourth],
    )
    .u32()
}
