use engine_core::prelude::*;
const PHYSICS_DATA_CLASS: u32 = 0x0126_8b9c;
// Typed from 00cc0d30
pub fn save_physics_data_snapshot(
    e: &mut Engine,
    out: Ptr,
    object: u32,
    tag: u32,
    flag: u32,
    last: u32,
) -> Ptr {
    e.call(
        0x00cc_0bc0,
        &args![out, object, PHYSICS_DATA_CLASS, tag, flag, last],
    )
    .ptr::<()>();
    out
}
