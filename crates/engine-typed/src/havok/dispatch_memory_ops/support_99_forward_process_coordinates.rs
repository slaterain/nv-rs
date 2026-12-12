use engine_core::prelude::*;
fn target_object(e: &Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_sub(8))
}
// Typed from 00ddc9c0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn forward_process_coordinates(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    arg_4: f32,
    arg_5: f32,
    arg_6: f32,
    arg_7: u32,
) -> u32 {
    let handler = target_object(e, this);
    let words = args![
        arg_1,
        arg_2,
        arg_3,
        x87_quiet_bits(arg_4.to_bits()),
        x87_quiet_bits(arg_5.to_bits()),
        x87_quiet_bits(arg_6.to_bits()),
        arg_7
    ];
    e.vcall(handler, 0x18, &words).u32()
}
