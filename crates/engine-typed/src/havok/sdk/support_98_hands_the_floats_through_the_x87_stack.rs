use engine_core::prelude::*;
const UPDATE_SHAPE_COLLECTION_FILTER: u32 = 0x00da_48e0;
// Typed from 00da6e30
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

// Typed from 00da6e60
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_block_is_packed_and_handed_to_the_filter_update(
    e: &mut Engine,
    _a0: u32,
    track: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
) {
    let object = e.mem.u32(a3);
    let value = e.vcall(object, 0x10, &args![]).u32();
    e.with_stack(0x20, |e, block| {
        let block = block.addr();
        e.mem.set_u32(block, a2);
        e.mem.set_u32(block + 0xc, value);
        e.mem.set_u32(block + 0x10, a4);
        e.mem.set_u32(block + 0x14, a5);
        e.mem.set_u32(block + 4, a3);
        e.mem.set_u32(block + 0x18, a6);
        e.call(UPDATE_SHAPE_COLLECTION_FILTER, &args![track, block]);
    });
}
