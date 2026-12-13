use engine_core::prelude::*;

// Typed from 00d92200
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn forward_four_arguments(
    e: &mut Engine,
    _unused_0: u32,
    holder: Ptr,
    first: u32,
    second: u32,
    third: u32,
    _unused_5: u32,
    fourth: u32,
) -> u32 {
    let object = e.mem.u32(holder.addr());
    e.vcall(object, 0x20, &args![first, second, third, fourth])
        .u32()
}

// Typed from 00d92230
pub fn report_held_object(
    e: &mut Engine,
    _unused_0: u32,
    holder: Ptr,
    _unused_2: u32,
    target: Ptr,
) -> u32 {
    let object = e.mem.u32(holder.addr());
    e.vcall(target.addr(), 0xc, &args![0x010d_3db0u32, object, 0u32])
        .u32()
}

// Typed from 00d92270
pub fn forward_two_floats(
    e: &mut Engine,
    _unused_0: u32,
    holder: Ptr,
    first: f32,
    second: f32,
    third: u32,
) -> u32 {
    let object = e.mem.u32(holder.addr());
    e.vcall(
        object,
        0x28,
        &args![x87_quiet(first), x87_quiet(second), third],
    )
    .u32()
}
